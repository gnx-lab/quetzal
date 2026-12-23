use super::{bad_req, check_auth, AppState};
use crate::session::{self, SessionMeta};
use axum::extract::ws::{
    rejection::WebSocketUpgradeRejection, CloseFrame, Message, WebSocket, WebSocketUpgrade,
};
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::{future::Either, SinkExt, StreamExt};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::{
    client::IntoClientRequest, protocol::CloseFrame as GuestClose, Message as GuestMessage,
};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};
use tracing::warn;

const COOKIE: &str = "gnxbox_viewer";
const TTL: Duration = Duration::from_secs(300);
const MAX_GRANTS: usize = 1024;
const VIEWER_HTML: &str = include_str!("viewer.html");
const NOVNC_JS: &str = include_str!("vendor/novnc.js");
type ApiError = (StatusCode, Json<Value>);
type GuestSocket = WebSocketStream<MaybeTlsStream<TcpStream>>;

struct Grant {
    name: String,
    pid: i32,
    expires: Instant,
}

#[derive(Default)]
pub(super) struct Grants(HashMap<String, Grant>);

impl Grants {
    fn insert(
        &mut self,
        token: String,
        name: String,
        pid: i32,
        now: Instant,
    ) -> Result<(), ApiError> {
        self.0.retain(|_, grant| grant.expires > now);
        if self.0.len() >= MAX_GRANTS {
            return Err(error(
                StatusCode::TOO_MANY_REQUESTS,
                "too many active viewer grants",
            ));
        }
        self.0.insert(
            token,
            Grant {
                name,
                pid,
                expires: now + TTL,
            },
        );
        Ok(())
    }

    fn get(&self, token: &str, name: &str, now: Instant) -> Option<i32> {
        self.0
            .get(token)
            .filter(|grant| grant.name == name && grant.expires > now)
            .map(|grant| grant.pid)
    }
}

pub(super) fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/sessions/{name}/viewer/grant", post(grant_viewer))
        .route("/sessions/{name}/viewer/", get(viewer_page))
        .route("/sessions/{name}/viewer/ws", get(viewer_ws))
        .route("/assets/novnc.js", get(serve_novnc))
}

fn error(status: StatusCode, message: &'static str) -> ApiError {
    (status, Json(json!({ "error": message })))
}

pub(crate) fn random_token() -> Result<String, ApiError> {
    // The runtime already relies on Linux (/proc and Firecracker).
    let mut bytes = [0; 32];
    File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .map_err(|err| {
            warn!("viewer: could not obtain OS randomness: {err}");
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "viewer randomness unavailable",
            )
        })?;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut token = String::with_capacity(2 * bytes.len());
    for byte in bytes {
        token.push(HEX[(byte >> 4) as usize] as char);
        token.push(HEX[(byte & 15) as usize] as char);
    }
    Ok(token)
}

fn grant_cookie(name: &str, token: &str, secure: bool) -> HeaderValue {
    let secure = if secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{COOKIE}={token}; Path=/sessions/{name}/viewer/; Max-Age={}; HttpOnly; SameSite=Strict{secure}",
        TTL.as_secs(),
    )).expect("validated session name and hex token are safe cookie characters")
}

fn cookie_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .find_map(|cookie| {
            let (key, token) = cookie.trim().split_once('=')?;
            (key == COOKIE).then_some(token)
        })
}

pub(crate) fn origin_scheme(headers: &HeaderMap, uri: &Uri) -> Option<&'static str> {
    let exactly_one = |name| {
        let mut values = headers.get_all(name).iter();
        let value = values.next()?.to_str().ok()?;
        values.next().is_none().then_some(value)
    };
    let (scheme, origin_authority) = exactly_one(header::ORIGIN)?.split_once("://")?;
    let (scheme, default_port) = match scheme {
        "http" => ("http", ":80"),
        "https" => ("https", ":443"),
        _ => return None,
    };
    if origin_authority.contains(['/', '?', '#', '@']) {
        return None;
    }
    let origin_authority = origin_authority
        .parse::<axum::http::uri::Authority>()
        .ok()?;
    // A reverse proxy must retain the public Host/:authority. Forwarding headers
    // cannot be trusted to choose an allowed origin without a trusted-proxy list.
    let authority = match uri.authority() {
        Some(authority) => authority.as_str(),
        None => exactly_one(header::HOST)?,
    };
    let origin = origin_authority.as_str();
    let origin = origin.strip_suffix(default_port).unwrap_or(origin);
    let authority = authority.strip_suffix(default_port).unwrap_or(authority);
    origin.eq_ignore_ascii_case(authority).then_some(scheme)
}

async fn grant_viewer(
    State(st): State<Arc<AppState>>,
    Path(name): Path<String>,
    uri: Uri,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    check_auth(&headers, &st.token)?;
    let meta = session::load_meta(&st.cfg, &name).map_err(bad_req)?;
    if !session::pid_alive(meta.pid) {
        return Err(error(StatusCode::CONFLICT, "session is not running"));
    }
    let token = random_token()?;
    let secure =
        uri.scheme_str() == Some("https") || origin_scheme(&headers, &uri) == Some("https");
    let cookie = grant_cookie(&name, &token, secure);
    st.viewer_grants
        .lock()
        .unwrap()
        .insert(token, name, meta.pid, Instant::now())?;
    Ok((
        StatusCode::NO_CONTENT,
        [
            (header::SET_COOKIE, cookie),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
    )
        .into_response())
}

fn authorized_session(
    st: &AppState,
    name: &str,
    headers: &HeaderMap,
) -> Result<SessionMeta, ApiError> {
    let unauthorized = || {
        error(
            StatusCode::UNAUTHORIZED,
            "missing, expired or invalid viewer grant",
        )
    };
    let token = cookie_token(headers).ok_or_else(unauthorized)?;
    let pid = st
        .viewer_grants
        .lock()
        .unwrap()
        .get(token, name, Instant::now())
        .ok_or_else(unauthorized)?;
    let meta = session::load_meta(&st.cfg, name).map_err(|_| unauthorized())?;
    if meta.pid != pid || !session::pid_alive(meta.pid) {
        return Err(unauthorized());
    }
    Ok(meta)
}

async fn viewer_page(
    State(st): State<Arc<AppState>>,
    Path(name): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    authorized_session(&st, &name, &headers)?;
    render_viewer()
}

pub(crate) fn render_viewer() -> Result<Response, ApiError> {
    let nonce = random_token()?;
    let csp = format!(
        "default-src 'none'; script-src 'self' 'nonce-{nonce}'; style-src 'nonce-{nonce}'; connect-src 'self'; img-src 'self' data: blob:; frame-ancestors 'self'; base-uri 'none'; form-action 'none'"
    );
    Ok((
        [
            (header::CACHE_CONTROL, "no-store"),
            (header::CONTENT_SECURITY_POLICY, csp.as_str()),
            (header::REFERRER_POLICY, "no-referrer"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (header::X_FRAME_OPTIONS, "SAMEORIGIN"),
        ],
        Html(VIEWER_HTML.replace("__VIEWER_NONCE__", &nonce)),
    )
        .into_response())
}

pub(crate) async fn serve_novnc() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (
                HeaderName::from_static("cross-origin-resource-policy"),
                "same-origin",
            ),
        ],
        NOVNC_JS,
    )
        .into_response()
}

async fn viewer_ws(
    State(st): State<Arc<AppState>>,
    Path(name): Path<String>,
    uri: Uri,
    headers: HeaderMap,
    ws: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
) -> Result<Response, ApiError> {
    if origin_scheme(&headers, &uri).is_none() {
        return Err(error(
            StatusCode::FORBIDDEN,
            "viewer WebSocket requires a same-origin Origin",
        ));
    }
    let meta = authorized_session(&st, &name, &headers)?;
    connect_viewer(meta, ws, None).await
}

pub(crate) async fn connect_viewer(
    meta: SessionMeta,
    ws: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
    shutdown: Option<tokio::sync::watch::Receiver<bool>>,
) -> Result<Response, ApiError> {
    let name = &meta.name;
    let ws = match ws {
        Ok(ws) => ws,
        Err(rejection) => return Ok(rejection.into_response()),
    };
    let unreachable = || error(StatusCode::BAD_GATEWAY, "guest viewer unavailable");
    let ip = meta.guest_ip.parse::<IpAddr>().map_err(|_| unreachable())?;
    let addr = SocketAddr::new(ip, 6080);
    let mut request = format!("ws://{addr}/websockify")
        .into_client_request()
        .map_err(|_| unreachable())?;
    request.headers_mut().insert(
        header::SEC_WEBSOCKET_PROTOCOL,
        HeaderValue::from_static("binary"),
    );
    let (guest, _) = match timeout(
        Duration::from_secs(5),
        tokio_tungstenite::connect_async(request),
    )
    .await
    {
        Ok(Ok(connection)) => connection,
        Ok(Err(err)) => {
            warn!("viewer: guest WebSocket for {name:?} failed: {err}");
            return Err(unreachable());
        }
        Err(_) => return Err(unreachable()),
    };
    Ok(ws
        .protocols(["binary"])
        .on_upgrade(move |browser| bridge(browser, guest, meta.pid, shutdown)))
}

async fn wait_for_guest_exit(pid: i32) {
    loop {
        if !session::pid_alive(pid) {
            return;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn bridge(
    browser: WebSocket,
    guest: GuestSocket,
    pid: i32,
    mut shutdown: Option<tokio::sync::watch::Receiver<bool>>,
) {
    let (mut browser_tx, mut browser_rx) = browser.split();
    let (mut guest_tx, mut guest_rx) = guest.split();
    let to_guest = async {
        while let Some(Ok(message)) = browser_rx.next().await {
            match message {
                Message::Binary(bytes) => {
                    if guest_tx.send(GuestMessage::Binary(bytes)).await.is_err() {
                        break;
                    }
                }
                Message::Close(frame) => {
                    return frame.map(|frame| GuestClose {
                        code: frame.code.into(),
                        reason: frame.reason.as_str().into(),
                    })
                }
                _ => {} // Ping/Pong are handled independently on each hop.
            }
        }
        None
    };
    let to_browser = async {
        while let Some(Ok(message)) = guest_rx.next().await {
            match message {
                GuestMessage::Binary(bytes) => {
                    if browser_tx.send(Message::Binary(bytes)).await.is_err() {
                        break;
                    }
                }
                GuestMessage::Close(frame) => {
                    return frame.map(|frame| CloseFrame {
                        code: frame.code.into(),
                        reason: frame.reason.as_str().into(),
                    })
                }
                _ => {}
            }
        }
        None
    };
    let close = tokio::select! {
        close = to_guest => Either::Left(close),
        close = to_browser => Either::Right(close),
        _ = async {
            match &mut shutdown {
                Some(shutdown) => { let _ = shutdown.wait_for(|closed| *closed).await; }
                None => std::future::pending::<()>().await,
            }
        } => Either::Right(Some(CloseFrame {
            code: 1001,
            reason: "Viewer invitation ended".into(),
        })),
        // Killing Firecracker removes the TAP without closing the guest TCP
        // socket. Do not leave an authenticated viewer waiting for a TCP timeout.
        _ = wait_for_guest_exit(pid) => Either::Right(Some(CloseFrame {
            code: 1001,
            reason: "Session stopped".into(),
        })),
    };
    // Propagate the real close code/reason, and flush the automatic close reply
    // on the originating hop. Do not wait indefinitely for either peer.
    let _ = timeout(Duration::from_secs(1), async {
        match close {
            Either::Left(frame) => {
                let _ = tokio::join!(
                    guest_tx.send(GuestMessage::Close(frame)),
                    browser_tx.flush()
                );
            }
            Either::Right(frame) => {
                let _ = tokio::join!(browser_tx.send(Message::Close(frame)), guest_tx.flush());
            }
        }
    })
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::HostConfig;
    use axum::extract::FromRequestParts;
    use axum::http::Request;
    use std::sync::Mutex;

    #[test]
    fn viewer_cookie_is_scoped_to_the_session_viewer() {
        assert_eq!(
            grant_cookie("my-session", "token", true).to_str().unwrap(),
            "gnxbox_viewer=token; Path=/sessions/my-session/viewer/; Max-Age=300; HttpOnly; SameSite=Strict; Secure",
        );
        assert!(!grant_cookie("my-session", "token", false)
            .to_str()
            .unwrap()
            .contains("Secure"));
    }

    #[test]
    fn viewer_grant_reconnect_expires_and_cannot_authorize_another_session() {
        let mut grants = Grants::default();
        let now = Instant::now();
        grants
            .insert("token".into(), "first".into(), 123, now)
            .unwrap();
        assert_eq!(grants.get("token", "first", now), Some(123));
        assert_eq!(
            grants.get("token", "first", now + TTL - Duration::from_secs(1)),
            Some(123)
        );
        assert_eq!(grants.get("token", "second", now), None);
        assert_eq!(grants.get("token", "first", now + TTL), None);
    }

    #[test]
    fn websocket_origin_matches_public_authority_not_forwarding_headers() {
        let mut headers = HeaderMap::new();
        let uri = Uri::from_static("/sessions/first/viewer/ws");
        headers.insert(header::HOST, HeaderValue::from_static("panel.test:443"));
        headers.insert(
            header::ORIGIN,
            HeaderValue::from_static("https://PANEL.test"),
        );
        assert_eq!(origin_scheme(&headers, &uri), Some("https"));
        headers.insert(header::HOST, HeaderValue::from_static("panel.test:8080"));
        headers.insert(
            header::ORIGIN,
            HeaderValue::from_static("http://panel.test:8080"),
        );
        assert_eq!(origin_scheme(&headers, &uri), Some("http"));
        headers.insert(
            "x-forwarded-host",
            HeaderValue::from_static("other.test:8080"),
        );
        for origin in [
            "http://other.test:8080",
            "http://panel.test:8081",
            "http://panel.test:8080/path",
            "null",
        ] {
            headers.insert(header::ORIGIN, HeaderValue::from_static(origin));
            assert_eq!(origin_scheme(&headers, &uri), None, "accepted {origin}");
        }
    }

    #[tokio::test]
    async fn viewer_routes_reject_missing_bearer_cookie_and_origin() {
        let st = Arc::new(AppState {
            cfg: HostConfig::from_env(),
            token: "secret".into(),
            idle_freeze_min: 0,
            proxies: Mutex::default(),
            idle: Mutex::default(),
            viewer_grants: Mutex::default(),
        });
        let session = "first";
        let grant_uri = Uri::from_static("/sessions/first/viewer/grant");
        let result = grant_viewer(
            State(st.clone()),
            Path(session.into()),
            grant_uri,
            HeaderMap::new(),
        )
        .await;
        assert_eq!(result.unwrap_err().0, StatusCode::UNAUTHORIZED);

        let ws_uri = Uri::from_static("/sessions/first/viewer/ws");
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static("panel.test"));
        for (origin, status) in [
            (None, StatusCode::FORBIDDEN),
            (Some("https://panel.test"), StatusCode::UNAUTHORIZED),
        ] {
            if let Some(origin) = origin {
                headers.insert(header::ORIGIN, HeaderValue::from_static(origin));
            }
            let (mut parts, _) = Request::new(()).into_parts();
            let upgrade = WebSocketUpgrade::from_request_parts(&mut parts, &st).await;
            let result = viewer_ws(
                State(st.clone()),
                Path(session.into()),
                ws_uri.clone(),
                headers.clone(),
                upgrade,
            )
            .await;
            assert_eq!(result.unwrap_err().0, status);
        }
    }
}
