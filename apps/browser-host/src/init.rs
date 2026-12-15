use anyhow::{bail, Result};
use std::path::PathBuf;

#[cfg(target_os = "linux")]
use crate::{bundle::HostBundle, config::HostConfig, doctor};
#[cfg(target_os = "linux")]
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
    process::Command,
};

#[cfg(target_os = "linux")]
const SERVICE_API: &str = include_str!("../deploy/gnxbox-api.service");
#[cfg(target_os = "linux")]
const SERVICE_SESSION: &str = include_str!("../deploy/gnxbox@.service");

pub fn run_init(
    yes: bool,
    base_dir_override: Option<String>,
    allowed_clients_override: Option<String>,
    idle_freeze_override: Option<u64>,
    bundle_dir: PathBuf,
) -> Result<()> {
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (
            yes,
            base_dir_override,
            allowed_clients_override,
            idle_freeze_override,
            bundle_dir,
        );
        bail!("`gnxbox init` sets up a Linux KVM host. On macOS/Windows, use `gnxbox login` and `gnxbox install-mcp`.");
    }

    #[cfg(target_os = "linux")]
    {
        if !is_root() {
            bail!("Run as root: sudo gnxbox init");
        }
        if !Path::new("/dev/kvm").exists() {
            bail!("/dev/kvm not found — enable KVM / nested virtualization on this host first.");
        }

        println!("\n🔥 Gnxbox Interactive Host Setup\n");

        let default_base =
            base_dir_override.unwrap_or_else(|| "/opt/firecracker-browser".to_string());
        let base_dir = if yes {
            default_base
        } else {
            prompt("Data directory", &default_base)?
        };

        let host_ip = detect_host_ip().unwrap_or_else(|| "127.0.0.1".to_string());
        let host_ip = if yes {
            host_ip
        } else {
            prompt("Host LAN IP (for Web UI, API & noVNC)", &host_ip)?
        };

        let lan_iface = detect_default_iface().unwrap_or_else(|| "eth0".to_string());
        let default_clients = allowed_clients_override.unwrap_or_else(|| {
            let mut list = vec![host_ip.clone()];
            if let Ok(ssh_client) = std::env::var("SSH_CLIENT") {
                if let Some(ip) = ssh_client.split_whitespace().next() {
                    if !ip.is_empty() && !list.contains(&ip.to_string()) {
                        list.push(ip.to_string());
                    }
                }
            }
            list.join(",")
        });
        let allowed_clients = if yes {
            default_clients
        } else {
            prompt(
                "Allowed client IPs/CIDRs for :18085 & CDP (comma-separated)",
                &default_clients,
            )?
        };

        let default_idle = idle_freeze_override.unwrap_or(15).to_string();
        let idle_freeze: u64 = if yes {
            default_idle.parse().unwrap_or(15)
        } else {
            prompt(
                "Auto-idle freeze timeout in minutes (0 = off)",
                &default_idle,
            )?
            .parse()
            .unwrap_or(15)
        };

        if std::env::consts::ARCH != "x86_64" {
            bail!("the Chrome host bundle requires Linux x86_64");
        }
        let missing: Vec<_> = doctor::HOST_TOOLS
            .into_iter()
            .chain(["systemctl"])
            .filter(|tool| !doctor::has_bin(tool))
            .collect();
        if !missing.is_empty() {
            bail!(
                "host prerequisites missing: {}; install them from local OS media",
                missing.join(", ")
            );
        }
        println!("==> 1/3 Verifying and installing {}", bundle_dir.display());
        HostBundle::verify(&bundle_dir)?.install(Path::new(&base_dir))?;

        println!("==> 2/3 Writing /etc/gnxbox.env and systemd units...");
        let env_path = Path::new("/etc/gnxbox.env");
        let token = match read_existing_token(env_path) {
            Some(token) => token,
            None => generate_hex_token()?,
        };
        let env_body = format!(
            "GNXBOX_DIR={base_dir}\n\
             GNXBOX_HOST_LAN_IP={host_ip}\n\
             GNXBOX_LAN_CIDR=192.168.0.0/16\n\
             GNXBOX_PROXY_HOST_IP={host_ip}\n\
             GNXBOX_ALLOWED_CLIENT_IPS={allowed_clients}\n\
             GNXBOX_LAN_IF={lan_iface}\n\
             GNXBOX_BUILTIN_PROXY=true\n\
             GNXBOX_API_PORT=18085\n\
             GNXBOX_IDLE_FREEZE_MIN={idle_freeze}\n\
             GNXBOX_API_TOKEN={token}\n"
        );
        fs::write(env_path, env_body)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(env_path, fs::Permissions::from_mode(0o600))?;
        }

        fs::write("/etc/systemd/system/gnxbox-api.service", SERVICE_API)?;
        fs::write("/etc/systemd/system/gnxbox@.service", SERVICE_SESSION)?;
        let status = Command::new("systemctl").arg("daemon-reload").status()?;
        if !status.success() {
            bail!("systemctl daemon-reload failed: {status}");
        }
        let status = Command::new("systemctl")
            .args(["enable", "--now", "gnxbox-api.service"])
            .status()?;
        if !status.success() {
            bail!("could not start gnxbox-api.service: {status}");
        }

        println!("==> 3/3 Running gnxbox doctor:\n");
        let mut cfg = HostConfig::from_env();
        cfg.base_dir = base_dir.into();
        let report = doctor::run_doctor(&cfg);
        for c in &report.checks {
            let mark = if c.ok {
                "OK  "
            } else if c.required {
                "FAIL"
            } else {
                "WARN"
            };
            println!("  [{mark}] {:24} {}", c.name, c.detail);
        }

        if !report.ok {
            bail!("required host checks failed; review the results above");
        }
        println!("\n✅ Gnxbox is ready!");
        println!("  Web UI:     http://{host_ip}:18085/");
        println!("  Token file: /etc/gnxbox.env (GNXBOX_API_TOKEN)");
        println!("\nConnect your laptop / coding agent in 2 commands:");
        println!("  gnxbox login --url http://{host_ip}:18085 --token <GNXBOX_API_TOKEN>");
        println!("  gnxbox install-mcp antigravity --auto-route   # or: claude-code | cursor | codex | opencode");
        Ok(())
    }
}

#[cfg(target_os = "linux")]
fn is_root() -> bool {
    Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "0")
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn prompt(label: &str, default: &str) -> Result<String> {
    print!("  {label} [{default}]: ");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    let trimmed = line.trim();
    if trimmed.is_empty() {
        Ok(default.to_string())
    } else {
        Ok(trimmed.to_string())
    }
}

#[cfg(target_os = "linux")]
fn detect_host_ip() -> Option<String> {
    let out = Command::new("hostname").arg("-I").output().ok()?;
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .next()
        .map(|s| s.to_string())
}

#[cfg(target_os = "linux")]
fn detect_default_iface() -> Option<String> {
    let out = Command::new("ip")
        .args(["route", "show", "default"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .windows(2)
        .find(|w| w[0] == "dev")
        .map(|w| w[1].to_string())
}

#[cfg(target_os = "linux")]
fn read_existing_token(env_path: &Path) -> Option<String> {
    let raw = fs::read_to_string(env_path).ok()?;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("GNXBOX_API_TOKEN=") {
            let tok = rest.trim().trim_matches('"').trim_matches('\'');
            if !tok.is_empty() {
                return Some(tok.to_string());
            }
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn generate_hex_token() -> Result<String> {
    if let Ok(out) = Command::new("openssl")
        .args(["rand", "-hex", "24"])
        .output()
    {
        if out.status.success() {
            let t = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !t.is_empty() {
                return Ok(t);
            }
        }
    }
    let mut bytes = [0; 24];
    fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
