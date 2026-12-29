use std::{
    net::SocketAddr,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, anyhow, bail, ensure};
use clap::{Args, Parser, Subcommand};
use fungi_daemon_grpc::fungi_daemon_grpc::{
    AttachServiceAccessRequest, DetachServiceAccessRequest, DeviceInfo, Empty,
    ListServiceAccessesRequest, RemotePeerRequest, fungi_daemon_client::FungiDaemonClient,
};
use serde::Deserialize;
use tonic::transport::{Channel, Endpoint};

#[derive(Parser)]
#[command(
    version,
    bin_name = "gnxbox access",
    about = "Open services on your trusted devices using the local Fungi daemon"
)]
struct Cli {
    #[arg(long, global = true, env = "FUNGI_DIR")]
    fungi_dir: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show the Fungi version and the local device identity.
    Status,
    #[command(subcommand)]
    Device(DeviceCommand),
    #[command(subcommand)]
    Service(ServiceCommand),
    /// Open a viewer invitation addressed to this device.
    Invite {
        file: PathBuf,
        #[arg(long, value_parser = clap::value_parser!(u16).range(1..))]
        local_port: Option<u16>,
    },
}

#[derive(Args)]
struct OpenTarget {
    #[arg(value_name = "SERVICE@DEVICE")]
    target: String,
    #[arg(long, value_name = "PORT", value_parser = clap::value_parser!(u16).range(1..))]
    local_port: Option<u16>,
}

const VIEWER_ENTRY: &str = "viewer";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Invitation {
    version: u8,
    host_peer_id: String,
    recipient_peer_id: String,
    publication: String,
    expires_unix: u64,
    code: String,
}

impl Invitation {
    fn validate(&self, recipient: &str) -> Result<()> {
        let hex = |s: &str, len: usize| {
            s.len() == len
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        };
        ensure!(
            self.version == 1
                && hex(&self.code, 64)
                && self
                    .publication
                    .strip_prefix("qtz-viewer-")
                    .is_some_and(|id| hex(id, 32)),
            "invalid viewer invitation"
        );
        ensure!(
            self.recipient_peer_id == recipient,
            "this invitation belongs to another device"
        );
        ensure!(
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() < self.expires_unix,
            "viewer invitation expired"
        );
        Ok(())
    }
}

#[derive(Subcommand)]
enum DeviceCommand {
    /// List devices saved in Fungi.
    List,
    /// List devices discovered on the LAN, without trusting or saving them.
    Discover,
}

#[derive(Subcommand)]
enum ServiceCommand {
    /// List services on a saved device (or on this device if omitted).
    List { device: Option<String> },
    /// Open a local listener for an existing remote service.
    Open {
        #[command(flatten)]
        target: OpenTarget,
        #[arg(long)]
        entry: Option<String>,
    },
    /// Show saved service accesses on this device.
    Accesses,
    /// Disconnect local listeners while keeping the saved access preferences.
    Close {
        #[arg(value_name = "SERVICE@DEVICE")]
        target: String,
    },
}

#[derive(Deserialize)]
struct ServiceAccess {
    endpoints: Vec<ServiceEndpoint>,
}

#[derive(Deserialize)]
struct ServiceEndpoint {
    name: String,
    local_host: std::net::IpAddr,
    local_port: u16,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let fungi_dir = cli
        .fungi_dir
        .or_else(|| home::home_dir().map(|home| home.join(fungi_config::STABLE_FUNGI_DIR)))
        .context("cannot determine Fungi directory; pass --fungi-dir")?;
    let mut client = connect(&fungi_dir).await?;
    match cli.command {
        Command::Status => {
            let version = client.version(Empty {}).await?.into_inner();
            let id = client.peer_id(Empty {}).await?.into_inner();
            println!("Fungi {}\nDevice {}", version.version, id.peer_id);
        }
        Command::Device(command) => {
            let devices = match command {
                DeviceCommand::List => client.list_devices(Empty {}).await?,
                DeviceCommand::Discover => client.list_mdns_devices(Empty {}).await?,
            }
            .into_inner()
            .devices;
            for device in devices {
                let name = if device.name.is_empty() {
                    &device.hostname
                } else {
                    &device.name
                };
                println!("{name}\t{}", device.peer_id);
            }
        }
        Command::Invite { file, local_port } => {
            use std::io::Read;
            let mut data = Vec::new();
            std::fs::File::open(file)?
                .take(4097)
                .read_to_end(&mut data)?;
            ensure!(data.len() <= 4096, "viewer invitation too large");
            let invite: Invitation =
                serde_json::from_slice(&data).context("invalid viewer invitation")?;
            let peer = client.peer_id(Empty {}).await?.into_inner().peer_id;
            invite.validate(&peer)?;
            let host = lookup_device(&mut client, &invite.host_peer_id).await?;
            ensure!(
                host == invite.host_peer_id,
                "save the invitation host by PeerId"
            );
            let access = attach_service(
                &mut client,
                host,
                invite.publication.clone(),
                VIEWER_ENTRY.into(),
                local_port,
            )
            .await?;
            let addr = viewer_addr(&access)?;
            println!(
                "http://{addr}/{}/viewer/join#{}",
                invite.publication, invite.code
            );
        }
        Command::Service(command) => match command {
            ServiceCommand::List { device } => {
                let response = if let Some(device) = device {
                    let peer_id = lookup_device(&mut client, &device).await?;
                    client
                        .remote_list_services(RemotePeerRequest { peer_id })
                        .await?
                } else {
                    client.list_services(Empty {}).await?
                };
                print_json(&response.into_inner().services_json)?;
            }
            ServiceCommand::Open { target, entry } => {
                let access = attach(&mut client, target, entry.unwrap_or_default()).await?;
                for endpoint in access.endpoints {
                    let addr = SocketAddr::new(endpoint.local_host, endpoint.local_port);
                    println!("{}\t{addr}", endpoint.name);
                }
            }
            ServiceCommand::Accesses => {
                let response = client
                    .list_service_accesses(ListServiceAccessesRequest {
                        peer_id: String::new(),
                    })
                    .await?;
                print_json(&response.into_inner().service_accesses_json)?;
            }
            ServiceCommand::Close { target } => {
                let (service_name, peer_id) = resolve_target(&mut client, &target).await?;
                client
                    .detach_service_access(DetachServiceAccessRequest {
                        peer_id,
                        service_name,
                    })
                    .await?;
                println!("Disconnected {target}");
            }
        },
    }
    Ok(())
}

async fn connect(dir: &Path) -> Result<FungiDaemonClient<Channel>> {
    let endpoint = fungi_config::read_daemon_endpoint(dir).with_context(|| {
        format!(
            "no Fungi daemon endpoint in {}; start `gnxbox fungi daemon` for that profile",
            dir.display()
        )
    })?;
    local_rpc_addr(&endpoint)?;
    let channel = Endpoint::from_shared(endpoint)?
        .connect_timeout(Duration::from_secs(3))
        .timeout(Duration::from_secs(30))
        .connect()
        .await
        .context("could not connect to the local Fungi daemon")?;
    let mut client = FungiDaemonClient::new(channel);
    let config = fungi_config::FungiConfig::try_read_from_dir(dir)?;
    let active = client.config_file_path(Empty {}).await?.into_inner();
    let expected = config.config_file_path().canonicalize()?;
    ensure!(
        Path::new(&active.config_file_path)
            .canonicalize()
            .ok()
            .as_ref()
            == Some(&expected),
        "the local daemon is not using the selected Fungi directory"
    );
    Ok(client)
}

fn local_rpc_addr(endpoint: &str) -> Result<SocketAddr> {
    let address = endpoint
        .strip_prefix("http://")
        .context("unsupported Fungi RPC endpoint")?;
    let address: SocketAddr = address
        .parse()
        .context("invalid Fungi RPC socket address")?;
    ensure!(address.ip().is_loopback(), "Fungi RPC must be on loopback");
    Ok(address)
}

fn service_target(target: &str) -> Result<(&str, &str)> {
    let (service, device) = target.split_once('@').context("expected SERVICE@DEVICE")?;
    ensure!(
        !service.trim().is_empty() && !device.trim().is_empty() && !device.contains('@'),
        "expected SERVICE@DEVICE"
    );
    Ok((service, device))
}

async fn resolve_target(
    client: &mut FungiDaemonClient<Channel>,
    target: &str,
) -> Result<(String, String)> {
    let (service, device) = service_target(target)?;
    let peer_id = lookup_device(client, device).await?;
    Ok((service.into(), peer_id))
}

async fn attach(
    client: &mut FungiDaemonClient<Channel>,
    target: OpenTarget,
    entry: String,
) -> Result<ServiceAccess> {
    let (service_name, peer_id) = resolve_target(client, &target.target).await?;
    attach_service(client, peer_id, service_name, entry, target.local_port).await
}

async fn attach_service(
    client: &mut FungiDaemonClient<Channel>,
    peer_id: String,
    service_name: String,
    entry: String,
    port: Option<u16>,
) -> Result<ServiceAccess> {
    let response = client
        .attach_service_access(AttachServiceAccessRequest {
            peer_id,
            service_name,
            entry,
            local_port: i32::from(port.unwrap_or_default()),
        })
        .await?
        .into_inner();
    serde_json::from_str(&response.service_access_json)
        .context("invalid service access response from Fungi")
}

fn viewer_addr(access: &ServiceAccess) -> Result<SocketAddr> {
    let mut entries = access
        .endpoints
        .iter()
        .filter(|endpoint| endpoint.name == VIEWER_ENTRY);
    let endpoint = entries.next().context("missing viewer entry")?;
    ensure!(entries.next().is_none(), "duplicate viewer entry");
    let addr = SocketAddr::new(endpoint.local_host, endpoint.local_port);
    ensure!(
        addr.ip().is_loopback() && addr.port() != 0,
        "viewer needs a loopback address with a valid port: {addr}"
    );
    Ok(addr)
}

async fn lookup_device(client: &mut FungiDaemonClient<Channel>, name: &str) -> Result<String> {
    let devices = client.list_devices(Empty {}).await?.into_inner().devices;
    resolve_device(&devices, name)
}

fn resolve_device(devices: &[DeviceInfo], name: &str) -> Result<String> {
    let mut candidates = devices
        .iter()
        .filter(|device| device.name == name || device.peer_id == name);
    let found = candidates
        .next()
        .ok_or_else(|| anyhow!("unknown saved device {name}; use `fungi device add` first"))?;
    if candidates.any(|other| other.peer_id != found.peer_id) {
        bail!("ambiguous device {name}; use its peer ID");
    }
    Ok(found.peer_id.clone())
}

fn print_json(payload: &str) -> Result<()> {
    let value: serde_json::Value =
        serde_json::from_str(payload).context("invalid JSON response from Fungi")?;
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewer_selects_the_named_entry_and_accepts_both_ip_families() {
        let mut access: ServiceAccess = serde_json::from_str(
            r#"{"endpoints":[
                {"name":"web","local_host":"127.0.0.1","local_port":8080},
                {"name":"viewer","local_host":"::1","local_port":6080}
            ]}"#,
        )
        .unwrap();
        assert_eq!(viewer_addr(&access).unwrap(), "[::1]:6080".parse().unwrap());
        access.endpoints[1].local_host = "127.0.0.1".parse().unwrap();
        assert_eq!(
            viewer_addr(&access).unwrap(),
            "127.0.0.1:6080".parse().unwrap()
        );
    }

    #[test]
    fn viewer_rejects_missing_ambiguous_or_unusable_listeners() {
        let entry = |name: &str, host: &str, local_port| ServiceEndpoint {
            name: name.into(),
            local_host: host.parse().unwrap(),
            local_port,
        };
        for endpoints in [
            vec![entry("web", "127.0.0.1", 8080)],
            vec![entry("viewer", "::1", 6080), entry("viewer", "::1", 6081)],
            vec![entry("viewer", "127.0.0.1", 0)],
            vec![entry("viewer", "0.0.0.0", 6080)],
            vec![entry("viewer", "192.0.2.1", 6080)],
            vec![entry("viewer", "2001:db8::1", 6080)],
        ] {
            assert!(viewer_addr(&ServiceAccess { endpoints }).is_err());
        }
    }

    #[test]
    fn rpc_never_leaves_loopback() {
        assert!(local_rpc_addr("http://127.0.0.1:1234").is_ok());
        assert!(local_rpc_addr("http://[::1]:1234").is_ok());
        for endpoint in [
            "http://0.0.0.0:1234",
            "http://192.0.2.1:1234",
            "http://localhost:1234",
            "http://127.0.0.1:1234/path",
        ] {
            assert!(local_rpc_addr(endpoint).is_err(), "{endpoint}");
        }
    }

    #[test]
    fn parses_service_at_device() {
        assert_eq!(service_target("panel@nas").unwrap(), ("panel", "nas"));
        for target in ["panel", "@nas", "panel@", "panel@nas@other"] {
            assert!(service_target(target).is_err(), "{target}");
        }
    }

    #[test]
    fn resolves_saved_peers_without_guessing_between_aliases() {
        let device = |peer_id: &str| DeviceInfo {
            name: "nas".into(),
            peer_id: peer_id.into(),
            ..DeviceInfo::default()
        };
        let devices = [device("one"), device("two")];
        assert!(resolve_device(&devices, "nas").is_err());
        assert!(resolve_device(&devices, "unknown").is_err());
        assert_eq!(resolve_device(&devices, "two").unwrap(), "two");
        assert_eq!(resolve_device(&devices[..1], "nas").unwrap(), "one");
    }
}
