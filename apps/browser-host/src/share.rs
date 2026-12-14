use crate::{config::HostConfig, session};
use anyhow::{ensure, Context, Result};
use std::future::Future;
use std::io::Write;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{copy_bidirectional, AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::process::Command;
use tokio::task::JoinSet;
use tokio::time::timeout;

pub(crate) async fn run(cfg: &HostConfig, name: &str, profile: Option<&Path>) -> Result<()> {
    let meta = session::load_meta(cfg, name)?;
    ensure!(
        session::pid_alive(meta.pid),
        "session {name} is not running"
    );
    let target = viewer_addr(cfg, &meta, name)?;
    let stop = shutdown()?;
    tokio::pin!(stop);
    let finished = async {
        loop {
            tokio::select! {
                _ = &mut stop => break,
                _ = tokio::time::sleep(Duration::from_secs(1)) => {
                    if !session::pid_alive(meta.pid) { break; }
                }
            }
        }
    };
    publish(target, profile, finished).await
}

fn viewer_addr(cfg: &HostConfig, meta: &session::SessionMeta, name: &str) -> Result<SocketAddr> {
    ensure!(
        meta.name == name && cfg.base_novnc_port.checked_add(meta.slot) == Some(meta.novnc_port),
        "session name or noVNC port does not match the host configuration"
    );
    let addr = SocketAddr::new(cfg.host_lan_ip.parse()?, meta.novnc_port);
    ensure!(
        !addr.ip().is_unspecified(),
        "set a concrete GNXBOX_HOST_LAN_IP"
    );
    Ok(addr)
}

#[cfg(unix)]
fn shutdown() -> Result<impl Future<Output = ()>> {
    use tokio::signal::unix::{signal, SignalKind};
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    let mut hangup = signal(SignalKind::hangup())?;
    Ok(async move {
        tokio::select! {
            _ = interrupt.recv() => (),
            _ = terminate.recv() => (),
            _ = hangup.recv() => (),
        }
    })
}

#[cfg(not(unix))]
fn shutdown() -> Result<impl Future<Output = ()>> {
    Ok(async {
        let _ = tokio::signal::ctrl_c().await;
    })
}

async fn check_viewer(target: SocketAddr) -> Result<()> {
    let mut stream = TcpStream::connect(target).await?;
    stream
        .write_all(format!("GET /vnc.html HTTP/1.0\r\nHost: {target}\r\n\r\n").as_bytes())
        .await?;
    let mut response = Vec::new();
    stream.take(32768).read_to_end(&mut response).await?;
    let text = String::from_utf8_lossy(&response);
    ensure!(
        text.lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            == Some("200")
            && text
                .split_once("\r\n\r\n")
                .is_some_and(|(_, body)| body.contains("noVNC")),
        "noVNC did not serve /vnc.html"
    );
    Ok(())
}

async fn fungi(
    profile: Option<&Path>,
    action: &str,
    name: &str,
    recipe: Option<&Path>,
) -> Result<()> {
    let mut command = Command::new("fungi");
    command
        .env_remove("GNXBOX_API_TOKEN")
        .env_remove("FC_BROWSER_API_TOKEN");
    #[cfg(unix)]
    command.process_group(0);
    if let Some(dir) = profile {
        command.arg("--fungi-dir").arg(dir);
    }
    command.args(["service", action, name]);
    if let Some(path) = recipe {
        command.arg(path).arg("--start");
    }
    command
        .arg("--yes")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .kill_on_drop(true);
    let status = timeout(Duration::from_secs(30), command.status())
        .await
        .context("Fungi timed out")?
        .context("run fungi from PATH")?;
    ensure!(
        status.success(),
        "fungi service {action} {name} failed: {status}"
    );
    Ok(())
}

// Fungi owns trust and transport. Only this short-lived loopback listener is
// registered, so stopping the share also drops established WebSocket streams.
async fn publish(
    target: SocketAddr,
    profile: Option<&Path>,
    finished: impl Future<Output = ()>,
) -> Result<()> {
    timeout(Duration::from_secs(5), check_viewer(target))
        .await
        .context("noVNC bridge timed out")??;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let port = listener.local_addr()?.port();
    let mut recipe = tempfile::Builder::new()
        .prefix("novnc-")
        .rand_bytes(16)
        .suffix(".fungi.md")
        .tempfile()?;
    let name = recipe
        .path()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .trim_end_matches(".fungi.md")
        .to_ascii_lowercase();
    writeln!(recipe, "---\nfungi: service/v1\nid: {name}\npublish:\n  novnc:\n    tcp:\n      host: 127.0.0.1\n      port: {port}\n    client:\n      kind: web\n      path: /vnc.html\n---")?;
    let result = async {
        fungi(profile, "apply", &name, Some(recipe.path())).await?;
        println!("{name}");
        eprintln!("Open with: quetzal-access novnc {name}@DEVICE · Ctrl+C to stop sharing");
        tokio::select! {
            _ = finished => Ok(()),
            result = forward(listener, target) => result,
        }
    }
    .await;
    if let Err(error) = fungi(profile, "remove", &name, None).await {
        eprintln!("Check the publishing profile and run `fungi service remove {name}`: {error:#}");
        result?;
        return Err(error);
    }
    result
}

async fn forward(listener: TcpListener, target: SocketAddr) -> Result<()> {
    let mut streams = JoinSet::new();
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let (mut local, _) = accepted?;
                streams.spawn(async move {
                    let mut viewer = TcpStream::connect(target).await?;
                    copy_bidirectional(&mut local, &mut viewer).await
                });
            }
            Some(result) = streams.join_next(), if !streams.is_empty() => {
                if let Err(error) = result? {
                    tracing::debug!(%error, "noVNC connection closed");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_configured_session_viewer_can_be_shared() {
        let mut cfg = HostConfig::from_env();
        cfg.host_lan_ip = Ipv4Addr::LOCALHOST.to_string();
        cfg.base_novnc_port = 6080;
        let mut meta = session::SessionMeta::new_for_slot(&cfg, "demo", 0, 1, 512, "about:blank");
        assert_eq!(viewer_addr(&cfg, &meta, "demo").unwrap().port(), 6080);
        assert!(viewer_addr(&cfg, &meta, "other").is_err());
        meta.novnc_port = 9222;
        assert!(viewer_addr(&cfg, &meta, "demo").is_err());
    }

    #[tokio::test]
    async fn withdrawing_share_closes_an_established_stream() -> Result<()> {
        let viewer = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let service = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let addr = service.local_addr()?;
        let task = tokio::spawn(forward(service, viewer.local_addr()?));
        timeout(Duration::from_secs(5), async {
            let mut client = TcpStream::connect(addr).await?;
            let (mut browser, _) = viewer.accept().await?;
            client.write_all(b"input").await?;
            let mut buf = [0; 5];
            browser.read_exact(&mut buf).await?;
            assert_eq!(&buf, b"input");
            browser.write_all(b"frame").await?;
            client.read_exact(&mut buf).await?;
            assert_eq!(&buf, b"frame");
            task.abort();
            assert!(task.await.unwrap_err().is_cancelled());
            assert_eq!(client.read(&mut buf).await?, 0);
            assert_eq!(browser.read(&mut buf).await?, 0);
            Ok(())
        })
        .await?
    }
}
