#![forbid(unsafe_code)]

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use rustls::ServerConfig;
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, PrivateKeyDer};
use tokio::net::TcpListener;
use tokio::time::timeout;
use tokio_rustls::LazyConfigAcceptor;
use tr_engine::net::http_client::HttpClient;
use tr_engine::net::tls::SharedTlsConfig;
use tr_engine::seams::EnvMode;
use tr_engine::spawner::DnsProcPool;

use super::{REPLY, STRICT, TIMEOUT, TestResult, client, policy, request, serve_tracker, tracker};

// Test-only CA and loopback identity. The leaf key has no authority outside this fixture.
const CA_PEM: &str = r#"-----BEGIN CERTIFICATE-----
MIIBizCCATKgAwIBAgIUP6ymFMBKPzMSqYsk9R+MgxL5zMgwCgYIKoZIzj0EAwIw
JDEiMCAGA1UEAwwZdHItZW5naW5lIHRyYWNrZXIgdGVzdCBDQTAeFw0yMDAxMDEw
MDAwMDBaFw00MDAxMDEwMDAwMDBaMCQxIjAgBgNVBAMMGXRyLWVuZ2luZSB0cmFj
a2VyIHRlc3QgQ0EwWTATBgcqhkjOPQIBBggqhkjOPQMBBwNCAARMdvrms6Qnksqo
ibD5X2Ny2MxzQeYoW2pAUyC1ERYxs0EnGYRRNS0hAcpi0u98x4oQmw5m51oajMCI
aV4UfXivo0IwQDAPBgNVHRMBAf8EBTADAQH/MA4GA1UdDwEB/wQEAwICBDAdBgNV
HQ4EFgQUDaog7aWblQafetqRzVQlz0eq+6kwCgYIKoZIzj0EAwIDRwAwRAIgEuv+
tRSyqmB/4HWp1YE1MTAHs+lEuLvi0g0eHwwXeYcCIFSZ8T3zUmRLGNlIDXyGcyGs
qwu+rJGNsxszchH4X2VI
-----END CERTIFICATE-----
"#;
const CERT_PEM: &str = r#"-----BEGIN CERTIFICATE-----
MIIBwjCCAWigAwIBAgIUd7//lqCZdcho8K8TTBneYBlpogAwCgYIKoZIzj0EAwIw
JDEiMCAGA1UEAwwZdHItZW5naW5lIHRyYWNrZXIgdGVzdCBDQTAeFw0yMDAxMDEw
MDAwMDBaFw00MDAxMDEwMDAwMDBaMBQxEjAQBgNVBAMMCWxvY2FsaG9zdDBZMBMG
ByqGSM49AgEGCCqGSM49AwEHA0IABDSsmNi9FFr1/qVX268LeLYBKHOIkACXA8jm
lsU6AP5BsPMXhJoUACN0SPqLr6rerU7GkaVSHtfJBcONpxyGkNqjgYcwgYQwDAYD
VR0TAQH/BAIwADAOBgNVHQ8BAf8EBAMCB4AwEwYDVR0lBAwwCgYIKwYBBQUHAwEw
DwYDVR0RBAgwBocEfwAAATAdBgNVHQ4EFgQUOrFVBDkR4z44xlXh3DpMQ+7yafAw
HwYDVR0jBBgwFoAUDaog7aWblQafetqRzVQlz0eq+6kwCgYIKoZIzj0EAwIDSAAw
RQIhAOobI0d2XP2RXrq6G05pZzpx+5TjPVWnZ7/9x+IpFMVNAiBkLIc/qOWZ0r6R
Fup7KJCsqc9NmRnaMgoFLfa0zRAZ4Q==
-----END CERTIFICATE-----
"#;
const KEY_PEM: &str = r#"-----BEGIN PRIVATE KEY-----
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQgwm1ArVmeEY1Sr/Ic
lYSicrjen4Ip+XOSDEAao7OouoyhRANCAAQ0rJjYvRRa9f6lV9uvC3i2AShziJAA
lwPI5pbFOgD+QbDzF4SaFAAjdEj6i6+q3q1OxpGlUh7XyQXDjacchpDa
-----END PRIVATE KEY-----
"#;

struct Bundle(PathBuf);

impl Drop for Bundle {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[tokio::test(flavor = "current_thread")]
async fn https_announce_uses_ca_bundle_and_omits_strict_ip_parameters() -> TestResult {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let bundle = Bundle(
        std::env::temp_dir().join(format!("tr-tracker-ca-{}-{stamp}.pem", std::process::id())),
    );
    fs::write(&bundle.0, CA_PEM)?;
    let env = EnvMode::Fixed([("CURL_CA_BUNDLE".into(), bundle.0.clone().into_os_string())].into());
    let tls = SharedTlsConfig::from_env(&env)?;
    let config = ServerConfig::builder_with_provider(rustls_graviola::default_provider().into())
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from_pem_slice(CERT_PEM.as_bytes())?],
            PrivateKeyDer::from_pem_slice(KEY_PEM.as_bytes())?,
        )?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("https://{}/announce", listener.local_addr()?);
    let policy = policy()?;
    let client = HttpClient {
        tls: Some(&tls),
        ..client(&policy)
    };
    let tracker = tracker(&client, STRICT);
    let server = async {
        let (socket, _) = listener.accept().await?;
        let handshake =
            LazyConfigAcceptor::new(rustls::server::Acceptor::default(), socket).await?;
        let stream = handshake.into_stream(config.into()).await?;
        serve_tracker(stream, REPLY).await
    };
    let mut dns = DnsProcPool::new(2);
    let request = request();
    let (result, received) = timeout(TIMEOUT, async {
        tokio::join!(tracker.announce(&mut dns, &url, &request), server)
    })
    .await?;
    assert_eq!(result?.interval, Some(60));
    let received = received?;
    assert!(received.starts_with("GET /announce?info_hash=hhhhhhhhhhhhhhhhhhhh"));
    assert!(!received.contains("&ipv4="));
    assert!(!received.contains("&ipv6="));
    Ok(())
}
