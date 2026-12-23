//! Self-signed certificate for secure mode. Generated once and stored in the app's
//! data folder; renewed when the computer's address changes or it is close to
//! expiring.

use rcgen::{CertificateParams, DnType, ExtendedKeyUsagePurpose, KeyPair};
use rustls::ServerConfig;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use time::{Duration, OffsetDateTime};

/// iOS rejects certificates with a longer lifetime.
const LIFETIME_DAYS: i64 = 397;
const RENEW_BEFORE_DAYS: i64 = 30;

pub struct Identity {
    pub config: Arc<ServerConfig>,
    /// SHA-256, in groups of two digits.
    pub fingerprint: String,
}

pub fn load(dir: &Path, ip: &str) -> Result<Identity, String> {
    let cert_path = dir.join("cert.pem");
    let key_path = dir.join("key.pem");
    let meta_path = dir.join("cert.txt");
    let now = OffsetDateTime::now_utc();

    // cert.txt: "<address> <expiry, unix seconds>"
    let usable = fs::read_to_string(&meta_path).is_ok_and(|meta| {
        let mut parts = meta.split_whitespace();
        let same_ip = parts.next() == Some(ip);
        let expires = parts.next().and_then(|t| t.parse::<i64>().ok());
        same_ip
            && expires.is_some_and(|t| {
                t - now.unix_timestamp() > Duration::days(RENEW_BEFORE_DAYS).whole_seconds()
            })
    });
    let stored = usable.then(|| read(&cert_path, &key_path).ok()).flatten();

    let (cert, key) = match stored {
        Some(pair) => pair,
        None => {
            let mut params = CertificateParams::new(vec![ip.to_owned(), "localhost".to_owned()])
                .map_err(|e| e.to_string())?;
            params
                .distinguished_name
                .push(DnType::CommonName, "ScreenPier");
            params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
            params.not_before = now - Duration::days(1);
            params.not_after = now + Duration::days(LIFETIME_DAYS - 1);
            let pair = KeyPair::generate().map_err(|e| e.to_string())?;
            let cert = params.self_signed(&pair).map_err(|e| e.to_string())?;

            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            fs::write(&cert_path, cert.pem()).map_err(|e| e.to_string())?;
            fs::write(&key_path, pair.serialize_pem()).map_err(|e| e.to_string())?;
            let meta = format!("{ip} {}", params_expiry(now));
            fs::write(&meta_path, meta).map_err(|e| e.to_string())?;
            read(&cert_path, &key_path)?
        }
    };

    let fingerprint = ring::digest::digest(&ring::digest::SHA256, &cert)
        .as_ref()
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":");

    // The warning only says that ring has no post-quantum key exchange.
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .map_err(|e| e.to_string())?;
    // HTTP/1.1 is enough for WebSocket.
    config.alpn_protocols = vec![b"http/1.1".to_vec()];

    Ok(Identity {
        config: Arc::new(config),
        fingerprint,
    })
}

fn params_expiry(created: OffsetDateTime) -> i64 {
    (created + Duration::days(LIFETIME_DAYS - 1)).unix_timestamp()
}

fn read(
    cert: &Path,
    key: &Path,
) -> Result<(CertificateDer<'static>, PrivateKeyDer<'static>), String> {
    Ok((
        CertificateDer::from_pem_file(cert).map_err(|e| e.to_string())?,
        PrivateKeyDer::from_pem_file(key).map_err(|e| e.to_string())?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_certificate_until_address_changes() {
        let dir = std::env::temp_dir().join(format!("screenpier-tls-{}", std::process::id()));
        let first = load(&dir, "192.0.2.10").unwrap().fingerprint;
        assert_eq!(load(&dir, "192.0.2.10").unwrap().fingerprint, first);
        assert_ne!(load(&dir, "192.0.2.11").unwrap().fingerprint, first);
        fs::remove_dir_all(&dir).unwrap();
    }
}
