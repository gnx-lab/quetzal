use crate::{
    config::HostConfig,
    server::viewer,
    session::{self, SessionMeta},
};
use anyhow::{ensure, Context, Result};
use axum::{
    extract::{
        ws::{rejection::WebSocketUpgradeRejection, WebSocketUpgrade},
        State,
    },
    http::{header, HeaderMap, HeaderValue, StatusCode, Uri},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::future::Future;
use std::{
    fs::{self, File},
    io::{ErrorKind, Write},
    net::{Ipv4Addr, SocketAddr},
    path::Path,
    process::Stdio,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::{
    net::TcpListener,
    process::Command,
    sync::watch,
    time::{interval, timeout},
};

const TTL: Duration = Duration::from_secs(300);
const FILENAME: &str = "viewer-leases.json";
const COOKIE: &str = "gnxbox_share";
const JOIN: &str = include_str!("invite.html");

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lease {
    peer_id: String,
    publication: String,
    expires_unix: u64,
    #[serde(default)]
    owner: Option<Owner>,
}

#[derive(Serialize, Deserialize, Clone, Copy)]
struct Owner {
    pid: u32,
    start_ticks: u64,
}

fn owner() -> Result<Owner> {
    let stat =
        fs::read_to_string("/proc/self/stat").context("viewer publisher requires Linux procfs")?;
    let (_, fields) = stat
        .rsplit_once(") ")
        .context("invalid publisher process record")?;
    let start_ticks = fields
        .split_ascii_whitespace()
        .nth(19)
        .context("missing publisher start time")?
        .parse()?;
    Ok(Owner {
        pid: std::process::id(),
        start_ticks,
    })
}

#[derive(Serialize)]
struct Invitation<'a> {
    version: u8,
    host_peer_id: &'a str,
    recipient_peer_id: &'a str,
    publication: &'a str,
    expires_unix: u64,
    code: &'a str,
}

struct Share {
    cfg: HostConfig,
    session: String,
    pid: i32,
    path: String,
    code: String,
    shutdown: watch::Receiver<bool>,
}

pub(crate) async fn run(
    cfg: &HostConfig,
    name: &str,
    peer: &str,
    profile: &Path,
    out: &Path,
) -> Result<()> {
    let profile = profile.canonicalize().context("open the Fungi profile")?;
    let meta = session::load_meta(cfg, name)?;
    ensure!(
        meta.name == name && session::pid_alive(meta.pid),
        "session {name} is not running"
    );
    ensure!(!out.exists(), "invitation output already exists");
    let peer = fungi(&profile, &["device", "get", peer], None)
        .await?
        .lines()
        .find_map(|line| line.strip_prefix("Device ID: "))
        .map(str::to_owned)
        .context("save the recipient's Fungi device first; do not trust it")?;
    let host = fungi(&profile, &["info", "id"], None).await?;
    let host = host.trim();
    ensure!(host != peer, "recipient must be another Fungi peer");
    let owner = owner()?;
    let code = secret()?;
    let id = secret()?;
    let publication = format!("qtz-viewer-{}", &id[..32]);
    let path = format!("/{publication}/viewer");
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let mut recipe = tempfile::Builder::new().suffix(".fungi.md").tempfile()?;
    writeln!(recipe, "---\nfungi: service/v1\nid: {publication}\npublish:\n  viewer:\n    tcp:\n      host: 127.0.0.1\n      port: {}\n    client:\n      kind: web\n      path: {path}/\n---", listener.local_addr()?.port())?;
    let (closed, shutdown) = watch::channel(false);
    let state = Arc::new(Share {
        cfg: cfg.clone(),
        session: name.to_owned(),
        pid: meta.pid,
        path: path.clone(),
        code: code.clone(),
        shutdown: shutdown.clone(),
    });
    let app = Router::new()
        .route(&format!("{path}/"), get(page))
        .route(&format!("{path}/join"), get(join))
        .route(&format!("{path}/claim"), post(claim))
        .route(&format!("{path}/ws"), get(ws))
        .route("/assets/novnc.js", get(viewer::serve_novnc))
        .with_state(state);
    let mut http = tokio::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                let mut shutdown = shutdown;
                let _ = shutdown.wait_for(|v| *v).await;
            })
            .await
    });
    let mut http_done = false;
    let result = async {
        fungi(&profile, &["service", "apply", &publication], Some(recipe.path())).await?;
        let expires = unix_now()? + TTL.as_secs();
        change_leases(&profile, |leases| leases.push(Lease { peer_id: peer.clone(), publication: publication.clone(), expires_unix: expires, owner: Some(owner) }))?;
        let mut invite = tempfile::NamedTempFile::new_in(out.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")))?;
        serde_json::to_writer(&mut invite, &Invitation { version: 1, host_peer_id: host, recipient_peer_id: &peer, publication: &publication, expires_unix: expires, code: &code })?;
        invite.as_file().sync_all()?;
        invite.persist_noclobber(out).context("write invitation without replacing an existing file")?;
        println!("{publication}");
        eprintln!("Invitation saved to {}; Ctrl+C revokes it", out.display());
        let stop = shutdown_signal()?;
        tokio::pin!(stop);
        let mut poll = interval(Duration::from_millis(200));
        loop {
            tokio::select! {
                _ = &mut stop => break,
                finished = &mut http => { http_done = true; finished??; anyhow::bail!("viewer listener stopped unexpectedly"); },
                _ = poll.tick() => {
                    if unix_now()? >= expires || !session::pid_alive(meta.pid) || !read_leases(&profile)?.iter().any(|lease| lease.publication == publication) { break; }
                }
            }
        }
        Ok::<_, anyhow::Error>(())
    }.await;
    closed.send_replace(true);
    let removed_lease = change_leases(&profile, |leases| {
        leases.retain(|lease| lease.publication != publication)
    });
    if !http_done && timeout(Duration::from_secs(3), &mut http).await.is_err() {
        http.abort();
    }
    let removed_service = fungi(&profile, &["service", "remove", &publication], None).await;
    removed_lease?;
    removed_service.context("viewer stopped locally; Fungi withdrawal not confirmed")?;
    File::create_new(receipt(&profile, &publication))?;
    result?;
    println!("VIEWER_REVOKED {publication}");
    Ok(())
}

pub(crate) async fn revoke(profile: &Path, publication: &str) -> Result<()> {
    ensure!(valid_publication(publication), "invalid viewer publication");
    let profile = profile.canonicalize()?;
    change_leases(&profile, |leases| {
        leases.retain(|lease| lease.publication != publication)
    })?;
    timeout(Duration::from_secs(35), async {
        let mut poll = interval(Duration::from_millis(200));
        loop {
            if receipt(&profile, publication).is_file() {
                break;
            }
            poll.tick().await;
        }
    })
    .await
    .context("permission withdrawn; closure of this publication could not be confirmed")?;
    println!("VIEWER_REVOKED {publication}");
    Ok(())
}

fn receipt(profile: &Path, publication: &str) -> std::path::PathBuf {
    profile.join(format!("{publication}.closed"))
}
fn valid_publication(name: &str) -> bool {
    name.strip_prefix("qtz-viewer-").is_some_and(|id| {
        id.len() == 32
            && id
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}
fn unix_now() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}
fn secret() -> Result<String> {
    viewer::random_token().map_err(|_| anyhow::anyhow!("cannot generate viewer invitation"))
}

fn read_leases(profile: &Path) -> Result<Vec<Lease>> {
    match fs::read(profile.join(FILENAME)) {
        Ok(data) if data.len() <= 256 * 1024 => {
            Ok(serde_json::from_slice(&data).context("invalid Fungi viewer lease snapshot")?)
        }
        Ok(_) => anyhow::bail!("Fungi viewer lease snapshot too large"),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e.into()),
    }
}
fn change_leases(profile: &Path, change: impl FnOnce(&mut Vec<Lease>)) -> Result<()> {
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(profile.join("viewer-leases.lock"))?;
    lock.lock()?;
    let mut rows = read_leases(profile)?;
    let now = unix_now()?;
    rows.retain(|lease| lease.expires_unix > now);
    change(&mut rows);
    let data = serde_json::to_vec(&rows)?;
    ensure!(data.len() <= 256 * 1024, "too many viewer invitations");
    let mut file = tempfile::NamedTempFile::new_in(profile)?;
    file.write_all(&data)?;
    file.as_file().sync_all()?;
    file.persist(profile.join(FILENAME))?;
    Ok(())
}

async fn fungi(profile: &Path, words: &[&str], recipe: Option<&Path>) -> Result<String> {
    let mut command = Command::from(crate::bundle::Helper::Fungi.command()?);
    command.arg("--fungi-dir").arg(profile).args(words);
    if let Some(recipe) = recipe {
        command.arg(recipe).args(["--start", "--yes"]);
    }
    if words.starts_with(&["service", "remove"]) {
        command.arg("--yes");
    }
    command.stdin(Stdio::null()).kill_on_drop(true);
    let output = timeout(Duration::from_secs(30), command.output())
        .await
        .context("Fungi timed out")??;
    ensure!(
        output.status.success(),
        "Fungi {} failed: {}",
        words[..2].join(" "),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?)
}

#[cfg(unix)]
fn shutdown_signal() -> Result<impl Future<Output = ()>> {
    use tokio::signal::unix::{signal, SignalKind};
    let mut int = signal(SignalKind::interrupt())?;
    let mut term = signal(SignalKind::terminate())?;
    let mut hup = signal(SignalKind::hangup())?;
    Ok(async move {
        tokio::select! { _ = int.recv() => (), _ = term.recv() => (), _ = hup.recv() => () }
    })
}
#[cfg(not(unix))]
fn shutdown_signal() -> Result<impl Future<Output = ()>> {
    Ok(async {
        let _ = tokio::signal::ctrl_c().await;
    })
}

fn loopback_host(headers: &HeaderMap) -> bool {
    headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .and_then(|host| host.parse::<SocketAddr>().ok())
        .is_some_and(|host| host.ip().is_loopback())
}
fn active(st: &Share, headers: &HeaderMap) -> Result<SessionMeta, StatusCode> {
    if *st.shutdown.borrow() || !loopback_host(headers) {
        return Err(StatusCode::FORBIDDEN);
    }
    let meta = session::load_meta(&st.cfg, &st.session).map_err(|_| StatusCode::GONE)?;
    if meta.pid != st.pid || !session::pid_alive(meta.pid) {
        return Err(StatusCode::GONE);
    }
    Ok(meta)
}
fn authorized(st: &Share, headers: &HeaderMap) -> bool {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .any(|v| v.trim().split_once('=') == Some((COOKIE, st.code.as_str())))
}
async fn join(State(st): State<Arc<Share>>, headers: HeaderMap) -> Result<Response, StatusCode> {
    active(&st, &headers)?;
    Ok(([
        (header::CACHE_CONTROL, "no-store"), (header::REFERRER_POLICY, "no-referrer"),
        (header::CONTENT_SECURITY_POLICY, "default-src 'none'; script-src 'nonce-admit'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'"),
    ], Html(JOIN)).into_response())
}
async fn claim(
    State(st): State<Arc<Share>>,
    uri: Uri,
    headers: HeaderMap,
    code: axum::body::Bytes,
) -> Result<Response, StatusCode> {
    active(&st, &headers)?;
    if viewer::origin_scheme(&headers, &uri).is_none() || code.as_ref() != st.code.as_bytes() {
        return Err(StatusCode::FORBIDDEN);
    }
    let cookie = HeaderValue::from_str(&format!(
        "{COOKIE}={}; Path={}/; Max-Age=300; HttpOnly; SameSite=Strict",
        st.code, st.path
    ))
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok((
        StatusCode::NO_CONTENT,
        [
            (header::SET_COOKIE, cookie),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
    )
        .into_response())
}
async fn page(State(st): State<Arc<Share>>, headers: HeaderMap) -> Result<Response, StatusCode> {
    active(&st, &headers)?;
    if !authorized(&st, &headers) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    viewer::render_viewer().map_err(|(status, _)| status)
}
async fn ws(
    State(st): State<Arc<Share>>,
    uri: Uri,
    headers: HeaderMap,
    upgrade: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
) -> Result<Response, StatusCode> {
    let meta = active(&st, &headers)?;
    if !authorized(&st, &headers) || viewer::origin_scheme(&headers, &uri).is_none() {
        return Err(StatusCode::FORBIDDEN);
    }
    viewer::connect_viewer(meta, upgrade, Some(st.shutdown.clone()))
        .await
        .map_err(|(status, _)| status)
}
