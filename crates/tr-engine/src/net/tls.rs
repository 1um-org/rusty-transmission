#![allow(clippy::disallowed_types)]
//! The TLS provider and trust configuration shared by outbound connectors.

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rustls::{ClientConfig, RootCertStore};
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, ServerName};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;

use crate::error::EngineError;
use crate::seams::EnvMode;

const SYSTEM_CA_BUNDLE: &str = "/etc/ssl/certs/ca-certificates.crt";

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
    env.var_os("TR_MASK_ARM64_CRYPTO").is_none()
        && has!("aes")
        && has!("sha2")
        && has!("pmull")
        && has!("neon")
}

#[cfg(target_arch = "x86_64")]
fn supported_cpu(_: &EnvMode) -> bool {
    use std::arch::is_x86_feature_detected as has;
    has!("aes")
        && has!("ssse3")
        && has!("avx")
        && has!("avx2")
        && has!("adx")
        && has!("bmi1")
        && has!("bmi2")
        && has!("pclmulqdq")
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
        let bundle = env
            .var_os("CURL_CA_BUNDLE")
            .filter(|bundle| !bundle.is_empty())
            .map_or_else(|| PathBuf::from(SYSTEM_CA_BUNDLE), PathBuf::from);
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
}

pub(super) fn load_roots(path: &Path) -> Result<RootCertStore, EngineError> {
    let mut store = RootCertStore::empty();
    let certificates = CertificateDer::pem_file_iter(path).map_err(pem_error)?;
    for certificate in certificates {
        store
            .add(certificate.map_err(pem_error)?)
            .map_err(invalid_data)?;
    }
    if store.is_empty() {
        return Err(invalid_data("CA bundle has no certificates"));
    }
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
