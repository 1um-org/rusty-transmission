#![allow(clippy::disallowed_types)]
//! The TLS provider and trust configuration shared by outbound connectors.

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use rustls::{ClientConfig, RootCertStore};
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, ServerName};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::time::Instant;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;

use super::dns::DnsSource;
use crate::error::EngineError;
use crate::seams::EnvMode;
use crate::spawner::{DnsProcPool, submit_dns};

const SYSTEM_CA_BUNDLES: [&str; 5] = [
    "/etc/ssl/certs/ca-certificates.crt",
    "/etc/pki/tls/certs/ca-bundle.crt",
    "/etc/ssl/ca-bundle.pem",
    "/etc/pki/ca-trust/extracted/pem/tls-ca-bundle.pem",
    "/etc/ssl/cert.pem",
];

/// The feature floor is checked before the provider can execute cryptographic code.
pub fn require_cpu_floor(env: &EnvMode) -> Result<(), EngineError> {
    if supported_cpu(env) {
        Ok(())
    } else {
        Err(EngineError::TlsCpuFloor)
    }
}

#[cfg(target_arch = "aarch64")]
fn supported_cpu(env: &EnvMode) -> bool {
    use std::arch::is_aarch64_feature_detected as has;
    let feats = [has!("aes"), has!("sha2"), has!("pmull"), has!("neon")];
    env.var_os("TR_MASK_ARM64_CRYPTO").is_none() && feats.into_iter().all(|ok| ok)
}

#[cfg(target_arch = "x86_64")]
fn supported_cpu(_: &EnvMode) -> bool {
    use std::arch::is_x86_feature_detected as has;
    let lo = [has!("aes"), has!("ssse3"), has!("avx"), has!("avx2")];
    let hi = [has!("adx"), has!("bmi1"), has!("bmi2"), has!("pclmulqdq")];
    lo.into_iter().chain(hi).all(|ok| ok)
}

#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
fn supported_cpu(_: &EnvMode) -> bool {
    false
}

#[derive(Debug, Clone)]
pub struct SharedTlsConfig(Arc<ClientConfig>);

impl SharedTlsConfig {
    pub fn from_env(env: &EnvMode) -> Result<Self, EngineError> {
        require_cpu_floor(env)?;
        let bundle = resolve_ca_bundle(env)?;
        let roots = load_roots(&bundle)?;
        let provider = Arc::new(rustls_graviola::default_provider());
        let mut config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(invalid_data)?
            .with_root_certificates(roots)
            .with_no_client_auth();
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        Ok(Self(Arc::new(config)))
    }

    /// True when both handles share one parsed configuration (the CA bundle is read once).
    pub fn shares_config_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// The certificate is verified for the original URL hostname, even for a pinned dial.
    pub async fn connect<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        host: &str,
        stream: S,
    ) -> Result<TlsStream<S>, EngineError> {
        let name = ServerName::try_from(host.to_owned())
            .map_err(|_| EngineError::InvalidUrl("invalid TLS server name".into()))?;
        Ok(TlsConnector::from(self.0.clone())
            .connect(name, stream)
            .await?)
    }

    pub async fn load_via_pool(pool: &mut DnsProcPool, env: EnvMode) -> Result<Self, EngineError> {
        while pool.active() >= 2 && pool.wait_next().await {}
        let reply = pool
            .try_submit_cancellable(move || Self::from_env(&env))
            .map_err(|error| io::Error::new(ErrorKind::WouldBlock, error))?;
        let out = reply
            .await
            .map_err(|e| EngineError::from(io::Error::new(ErrorKind::BrokenPipe, e)))?;
        pool.pump();
        out
    }

    pub async fn load_via_dns(dns: &mut DnsSource<'_>, env: EnvMode) -> Result<Self, EngineError> {
        match dns {
            DnsSource::Pool(pool) => Self::load_via_pool(pool, env).await,
            DnsSource::Handle(handle) => {
                let reply = submit_dns(handle, move || Self::from_env(&env))?;
                reply
                    .await
                    .map_err(|e| EngineError::from(io::Error::new(ErrorKind::BrokenPipe, e)))?
            }
        }
    }
}

pub const TLS_ERR_COOLDOWN: Duration = Duration::from_secs(60);

pub fn tls_cooldown_error() -> EngineError {
    io::Error::other("TLS config unavailable (cooldown)").into()
}

#[derive(Debug, Clone)]
pub struct TlsCooldown {
    origin: Instant,
    until_ms: Arc<AtomicU64>,
}

impl Default for TlsCooldown {
    fn default() -> Self {
        Self {
            origin: Instant::now(),
            until_ms: Arc::new(AtomicU64::new(0)),
        }
    }
}

impl TlsCooldown {
    pub fn is_active(&self) -> bool {
        self.is_active_at(Instant::now())
    }
    pub fn is_active_at(&self, now: Instant) -> bool {
        let until = self.until_ms.load(Ordering::Acquire);
        until != 0 && now.saturating_duration_since(self.origin).as_millis() < u128::from(until)
    }
    pub fn arm(&self, duration: Duration) {
        self.arm_at(Instant::now(), duration);
    }
    pub fn arm_at(&self, now: Instant, duration: Duration) {
        let ms = now
            .saturating_duration_since(self.origin)
            .saturating_add(duration)
            .as_millis();
        let val = u64::try_from(ms).unwrap_or(u64::MAX).max(1);
        self.until_ms.store(val, Ordering::Release);
    }
    pub fn clear(&self) {
        self.until_ms.store(0, Ordering::Release);
    }
}

#[derive(Debug, Default)]
pub struct LazyTls {
    pub config: Option<SharedTlsConfig>,
    pub cooldown: Option<TlsCooldown>,
}

impl LazyTls {
    pub async fn get_or_load(
        &mut self,
        dns: &mut DnsSource<'_>,
        env: &EnvMode,
    ) -> Result<&SharedTlsConfig, EngineError> {
        if self.config.is_none() {
            if self.cooldown.as_ref().is_some_and(TlsCooldown::is_active) {
                return Err(tls_cooldown_error());
            }
            match SharedTlsConfig::load_via_dns(dns, env.clone()).await {
                Ok(cfg) => {
                    if let Some(cd) = &self.cooldown {
                        cd.clear();
                    }
                    self.config = Some(cfg);
                }
                Err(err) => {
                    if let Some(cd) = &self.cooldown {
                        cd.arm(TLS_ERR_COOLDOWN);
                    }
                    return Err(err);
                }
            }
        }
        self.config
            .as_ref()
            .ok_or_else(|| io::Error::other("TLS config unavailable").into())
    }
}

fn resolve_ca_bundle(env: &EnvMode) -> Result<PathBuf, EngineError> {
    for key in ["CURL_CA_BUNDLE", "SSL_CERT_FILE"] {
        if let Some(bundle) = env.var_os(key).filter(|bundle| !bundle.is_empty()) {
            return Ok(PathBuf::from(bundle));
        }
    }
    SYSTEM_CA_BUNDLES
        .into_iter()
        .find(|&path| Path::new(path).is_file())
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(ErrorKind::NotFound, "no system CA bundle found").into())
}

pub(super) fn load_roots(path: &Path) -> Result<RootCertStore, EngineError> {
    let mut store = RootCertStore::empty();
    let certificates = CertificateDer::pem_file_iter(path).map_err(pem_error)?;
    let mut parsed = Vec::new();
    for certificate in certificates {
        match certificate {
            Ok(certificate) => parsed.push(certificate),
            Err(rustls_pki_types::pem::Error::Io(error)) => return Err(error.into()),
            Err(err) => log::warn!("Skipping malformed PEM block in {}: {err}", path.display()),
        }
    }
    let (added, ignored) = store.add_parsable_certificates(parsed);
    if ignored > 0 {
        log::warn!("Skipped {ignored} unparsable cert(s) in {}", path.display());
    }
    if store.is_empty() {
        return Err(invalid_data("CA bundle has no certificates"));
    }
    log::debug!("Loaded {added} root cert(s) from {}", path.display());
    Ok(store)
}

fn pem_error(error: rustls_pki_types::pem::Error) -> EngineError {
    match error {
        rustls_pki_types::pem::Error::Io(error) => error.into(),
        error => invalid_data(error),
    }
}

fn invalid_data(error: impl ToString) -> EngineError {
    io::Error::new(ErrorKind::InvalidData, error.to_string()).into()
}

#[cfg(test)]
pub mod test_support {
    use std::error::Error;
    use std::ffi::OsString;
    use std::path::PathBuf;

    use crate::seams::EnvMode;

    pub const CA_PEM: &str = "-----BEGIN CERTIFICATE-----\n\
MIIBizCCATKgAwIBAgIUP6ymFMBKPzMSqYsk9R+MgxL5zMgwCgYIKoZIzj0EAwIw\nJDEiMCAGA1UEAwwZdHItZW5naW\
5lIHRyYWNrZXIgdGVzdCBDQTAeFw0yMDAxMDEw\nMDAwMDBaFw00MDAxMDEwMDAwMDBaMCQxIjAgBgNVBAMMGXRyLWVu\
Z2luZSB0cmFj\na2VyIHRlc3QgQ0EwWTATBgcqhkjOPQIBBggqhkjOPQMBBwNCAARMdvrms6Qnksqo\nibD5X2Ny2Mxz\
QeYoW2pAUyC1ERYxs0EnGYRRNS0hAcpi0u98x4oQmw5m51oajMCI\naV4UfXivo0IwQDAPBgNVHRMBAf8EBTADAQH/MA\
4GA1UdDwEB/wQEAwICBDAdBgNV\nHQ4EFgQUDaog7aWblQafetqRzVQlz0eq+6kwCgYIKoZIzj0EAwIDRwAwRAIgEuv+\
\ntRSyqmB/4HWp1YE1MTAHs+lEuLvi0g0eHwwXeYcCIFSZ8T3zUmRLGNlIDXyGcyGs\nqwu+rJGNsxszchH4X2VI\n\
-----END CERTIFICATE-----\n";
    pub const CERT_PEM: &str = "-----BEGIN CERTIFICATE-----\n\
MIIBwjCCAWigAwIBAgIUd7//lqCZdcho8K8TTBneYBlpogAwCgYIKoZIzj0EAwIw\nJDEiMCAGA1UEAwwZdHItZW5naW\
5lIHRyYWNrZXIgdGVzdCBDQTAeFw0yMDAxMDEw\nMDAwMDBaFw00MDAxMDEwMDAwMDBaMBQxEjAQBgNVBAMMCWxvY2Fs\
aG9zdDBZMBMG\nByqGSM49AgEGCCqGSM49AwEHA0IABDSsmNi9FFr1/qVX268LeLYBKHOIkACXA8jm\nlsU6AP5BsPMX\
hJoUACN0SPqLr6rerU7GkaVSHtfJBcONpxyGkNqjgYcwgYQwDAYD\nVR0TAQH/BAIwADAOBgNVHQ8BAf8EBAMCB4AwEw\
YDVR0lBAwwCgYIKwYBBQUHAwEw\nDwYDVR0RBAgwBocEfwAAATAdBgNVHQ4EFgQUOrFVBDkR4z44xlXh3DpMQ+7yafAw\
\nHwYDVR0jBBgwFoAUDaog7aWblQafetqRzVQlz0eq+6kwCgYIKoZIzj0EAwIDSAAw\nRQIhAOobI0d2XP2RXrq6G05p\
Zzpx+5TjPVWnZ7/9x+IpFMVNAiBkLIc/qOWZ0r6R\nFup7KJCsqc9NmRnaMgoFLfa0zRAZ4Q==\n\
-----END CERTIFICATE-----\n";
    pub const KEY_PEM: &str = "-----BEGIN PRIVATE KEY-----\n\
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQgwm1ArVmeEY1Sr/Ic\nlYSicrjen4Ip+XOSDEAao7Oouo\
yhRANCAAQ0rJjYvRRa9f6lV9uvC3i2AShziJAA\nlwPI5pbFOgD+QbDzF4SaFAAjdEj6i6+q3q1OxpGlUh7XyQXDjacch\
pDa\n-----END PRIVATE KEY-----\n";

    pub struct TempCa(pub PathBuf);
    impl Drop for TempCa {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    pub fn tmp_ca(tag: &str) -> Result<TempCa, Box<dyn Error>> {
        Ok(TempCa(
            crate::seams::temp_root::unique_temp_root(&format!("tr-{tag}")).with_extension("pem"),
        ))
    }

    pub fn env_cert(val: OsString) -> EnvMode {
        EnvMode::Fixed([("SSL_CERT_FILE".into(), val)].into())
    }
}
