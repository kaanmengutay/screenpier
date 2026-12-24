//! Local server that phones and tablets on the same network connect to.
//!
//! Every session address contains a random token. Even a device that knows the
//! address gets no picture until it is approved on the computer.
//! With secure mode off the connection setup is not encrypted; with it on, only
//! HTTPS is accepted (see `tls`). What a device gets is in `viewer`.

use crate::access::Access;
use crate::audio::Sound;
use crate::i18n::tr;
use crate::input::Screen;
use crate::tls;
use crate::video::Hub;
use crate::viewer;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Router};
use axum_server::tls_rustls::RustlsConfig;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::net::{SocketAddr, TcpListener, UdpSocket};
use std::path::{Path as FsPath, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

const HTTP_PORT: u16 = 8765;
const HTTPS_PORT: u16 = 8766;
fn secure_failed() -> &'static str {
    tr(
        "Güvenli bağlantı başlatılamadı",
        "Could not start a secure connection",
    )
}

/// Text sent to the phone is in the phone's language, not the computer's.
pub fn for_phone(
    headers: &HeaderMap,
    turkish: &'static str,
    english: &'static str,
) -> &'static str {
    let turkish_phone = headers
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.to_ascii_lowercase().starts_with("tr"));
    if turkish_phone { turkish } else { english }
}

/// The part of a session that is exposed to viewers.
#[derive(Clone)]
pub struct Shared {
    pub hub: Hub,
    pub access: Arc<Access>,
    pub sound: Sound,
    /// What an allowed device controls. `None`: the source cannot be controlled.
    pub screen: Option<Screen>,
}

/// Called when a new device is waiting for approval.
/// `true`: do not interrupt, a device was denied moments ago.
pub type Notify = Arc<dyn Fn(bool) + Send + Sync>;

/// From token to session.
pub type Registry = Arc<RwLock<HashMap<String, Shared>>>;

pub fn find(registry: &Registry, token: &str) -> Option<Shared> {
    registry.read().ok()?.get(token).cloned()
}

/// The running servers. HTTP and HTTPS serve the same sessions; secure mode
/// decides which one is used.
pub struct Server {
    http_port: u16,
    data_dir: PathBuf,
    https: Result<Https, String>,
    secure: Arc<AtomicBool>,
    settings: PathBuf,
}

struct Https {
    port: u16,
    config: RustlsConfig,
    /// The address the certificate was made for, and its fingerprint.
    current: Mutex<(String, String)>,
}

impl Server {
    pub fn secure(&self) -> bool {
        self.secure.load(Ordering::Relaxed)
    }

    /// Certificate fingerprint; an error if HTTPS could not be started.
    pub fn fingerprint(&self) -> Result<String, String> {
        let https = self.https.as_ref().map_err(Clone::clone)?;
        self.refresh(https, &local_ip())?;
        Ok(https.current.lock().map_err(|e| e.to_string())?.1.clone())
    }

    /// Address of new sessions. Never falls back to HTTP while secure mode is on.
    /// The computer's address can change, so it is looked up every time.
    pub fn base_url(&self) -> Result<String, String> {
        let ip = local_ip();
        if !self.secure() {
            return Ok(format!("http://{ip}:{}", self.http_port));
        }
        let failed = |error| format!("{}: {error}", secure_failed());
        let https = self.https.as_ref().map_err(|e| failed(e.clone()))?;
        self.refresh(https, &ip).map_err(failed)?;
        Ok(format!("https://{ip}:{}", https.port))
    }

    /// Renews the certificate if the address changed. Without a network the old one
    /// is kept, or phones would see a new warning for nothing.
    fn refresh(&self, https: &Https, ip: &str) -> Result<(), String> {
        let mut current = https.current.lock().map_err(|e| e.to_string())?;
        if current.0 != ip && ip != OFFLINE_IP {
            let identity = tls::load(&self.data_dir, ip)?;
            https.config.reload_from_config(identity.config);
            *current = (ip.to_owned(), identity.fingerprint);
        }
        Ok(())
    }

    pub fn set_secure(&self, secure: bool) -> Result<(), String> {
        if let (true, Err(error)) = (secure, &self.https) {
            return Err(format!("{}: {error}", secure_failed()));
        }
        if let Some(dir) = self.settings.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&self.settings, json!({ "secure": secure }).to_string())
            .map_err(|e| e.to_string())?;
        self.secure.store(secure, Ordering::Relaxed);
        Ok(())
    }
}

/// Starts the servers. `data_dir` is where settings and the certificate are stored.
pub fn start(registry: Registry, data_dir: &FsPath, notify: Notify) -> Result<Server, String> {
    let settings = data_dir.join("settings.json");
    let secure = std::fs::read_to_string(&settings)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .is_some_and(|value| value["secure"] == true);
    let secure = Arc::new(AtomicBool::new(secure));

    let router = Router::new()
        .route("/{token}", get(viewer::page))
        .route("/{token}/ws", get(viewer::upgrade))
        .layer(Extension(notify))
        .with_state(registry);

    let (listener, http_port) = bind(HTTP_PORT)?;
    let plain = router.clone().layer(middleware::from_fn_with_state(
        secure.clone(),
        refuse_if_secure,
    ));
    tauri::async_runtime::spawn(async move {
        let result = match tokio::net::TcpListener::from_std(listener) {
            Ok(listener) => {
                let service = plain.into_make_service_with_connect_info::<SocketAddr>();
                axum::serve(listener, service).await
            }
            Err(error) => Err(error),
        };
        if let Err(error) = result {
            eprintln!("server stopped: {error}");
        }
    });

    let https = start_https(router, data_dir, &local_ip());
    if let Err(error) = &https {
        eprintln!("could not start HTTPS: {error}");
    }

    Ok(Server {
        http_port,
        data_dir: data_dir.to_owned(),
        https,
        secure,
        settings,
    })
}

fn start_https(router: Router, data_dir: &FsPath, ip: &str) -> Result<Https, String> {
    let identity = tls::load(data_dir, ip)?;
    let (listener, port) = bind(HTTPS_PORT)?;
    let config = RustlsConfig::from_config(identity.config);
    let served = config.clone();
    tauri::async_runtime::spawn(async move {
        let service = router.into_make_service_with_connect_info::<SocketAddr>();
        let result = match axum_server::from_tcp_rustls(listener, served) {
            Ok(server) => server.serve(service).await,
            Err(error) => Err(error),
        };
        if let Err(error) = result {
            eprintln!("secure server stopped: {error}");
        }
    });
    Ok(Https {
        port,
        config,
        current: Mutex::new((ip.to_owned(), identity.fingerprint)),
    })
}

/// Binds the preferred port, or any free port if it is taken.
fn bind(preferred: u16) -> Result<(TcpListener, u16), String> {
    let listener = TcpListener::bind(("0.0.0.0", preferred))
        .or_else(|_| TcpListener::bind(("0.0.0.0", 0)))
        .map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    Ok((listener, port))
}

async fn refuse_if_secure(
    State(secure): State<Arc<AtomicBool>>,
    request: Request,
    next: Next,
) -> Response {
    if secure.load(Ordering::Relaxed) {
        let text = for_phone(
            request.headers(),
            "Güvenli mod açık. Bilgisayardaki yeni QR kodunu okut.",
            "Secure mode is on. Scan the new QR code on the computer.",
        );
        return (StatusCode::FORBIDDEN, text).into_response();
    }
    next.run(request).await
}

const OFFLINE_IP: &str = "127.0.0.1";

/// Address of the default network interface. UDP `connect` sends no packet,
/// it only picks which address would be used.
fn local_ip() -> String {
    UdpSocket::bind("0.0.0.0:0")
        .and_then(|socket| {
            socket.connect("8.8.8.8:80")?;
            socket.local_addr()
        })
        .map(|address| address.ip().to_string())
        .unwrap_or_else(|_| OFFLINE_IP.into())
}
