//! Lazy TLS config resolution and error cooldown for the outbound HTTP pump.

use std::io;
use std::time::{Duration, Instant};

use crate::error::EngineError;
use crate::net::tls::SharedTlsConfig;
use crate::seams::EnvMode;

use super::{FetchJob, SessionActor};

const TLS_ERR_COOLDOWN: Duration = Duration::from_secs(60);

fn job_requires_tls(job: &FetchJob) -> bool {
    let url_tls = job
        .url
        .trim_start()
        .get(..8)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("https://"));
    let proxy_tls = job
        .raw_proxy
        .as_deref()
        .and_then(|p| p.trim_start().get(..5))
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("https"));
    url_tls || proxy_tls
}

fn resolve_cached_tls(
    cache: &mut Option<SharedTlsConfig>,
    err_until: &mut Option<Instant>,
    job: &FetchJob,
    now: Instant,
) -> Result<Option<SharedTlsConfig>, EngineError> {
    if !job_requires_tls(job) {
        return Ok(cache.clone());
    }
    if let Some(tls) = cache.as_ref() {
        return Ok(Some(tls.clone()));
    }
    if err_until.is_some_and(|until| now < until) {
        return Err(io::Error::other("TLS config unavailable (cooldown)").into());
    }
    match SharedTlsConfig::from_env(&job.env) {
        Ok(tls) => {
            (*cache, *err_until) = (Some(tls.clone()), None);
            Ok(Some(tls))
        }
        Err(error) => {
            *err_until = Some(now + TLS_ERR_COOLDOWN);
            Err(error)
        }
    }
}

pub(in crate::session::actor::actor_fetch) fn resolve_op_tls(
    shared_tls: Option<&SharedTlsConfig>,
    secure: bool,
    env: &EnvMode,
) -> Result<Option<SharedTlsConfig>, EngineError> {
    if !secure {
        return Ok(shared_tls.cloned());
    }
    match shared_tls {
        Some(tls) => Ok(Some(tls.clone())),
        None => SharedTlsConfig::from_env(env).map(Some),
    }
}

impl SessionActor {
    pub(super) fn shared_tls(
        &mut self,
        job: &FetchJob,
    ) -> Result<Option<SharedTlsConfig>, EngineError> {
        resolve_cached_tls(
            &mut self.network.tls,
            &mut self.network.http_in_flight.tls_err_until,
            job,
            Instant::now(),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use std::{fs, io, path::PathBuf};

    use http::HeaderMap;
    use rustls::ServerConfig;
    use rustls_pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
    use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;
    use tokio_rustls::LazyConfigAcceptor;

    use crate::net::{bind::BindAddresses, http_caps::ResponseKind, ssrf::SsrfPolicy};
    use crate::seams::{EnvMode, PrivacyProfile};
    use crate::session::actor::actor_fetch::FetchJob;
    use crate::spawner::DnsProcPool;

    use super::{resolve_cached_tls, resolve_op_tls};

    type TestResult = Result<(), Box<dyn Error>>;

    const CA_PEM: &str = "-----BEGIN CERTIFICATE-----\n\
MIIBizCCATKgAwIBAgIUP6ymFMBKPzMSqYsk9R+MgxL5zMgwCgYIKoZIzj0EAwIw\nJDEiMCAGA1UEAwwZdHItZW5naW\
5lIHRyYWNrZXIgdGVzdCBDQTAeFw0yMDAxMDEw\nMDAwMDBaFw00MDAxMDEwMDAwMDBaMCQxIjAgBgNVBAMMGXRyLWVu\
Z2luZSB0cmFj\na2VyIHRlc3QgQ0EwWTATBgcqhkjOPQIBBggqhkjOPQMBBwNCAARMdvrms6Qnksqo\nibD5X2Ny2Mxz\
QeYoW2pAUyC1ERYxs0EnGYRRNS0hAcpi0u98x4oQmw5m51oajMCI\naV4UfXivo0IwQDAPBgNVHRMBAf8EBTADAQH/MA\
4GA1UdDwEB/wQEAwICBDAdBgNV\nHQ4EFgQUDaog7aWblQafetqRzVQlz0eq+6kwCgYIKoZIzj0EAwIDRwAwRAIgEuv+\
\ntRSyqmB/4HWp1YE1MTAHs+lEuLvi0g0eHwwXeYcCIFSZ8T3zUmRLGNlIDXyGcyGs\nqwu+rJGNsxszchH4X2VI\n\
-----END CERTIFICATE-----\n";
    const CERT_PEM: &str = "-----BEGIN CERTIFICATE-----\n\
MIIBwjCCAWigAwIBAgIUd7//lqCZdcho8K8TTBneYBlpogAwCgYIKoZIzj0EAwIw\nJDEiMCAGA1UEAwwZdHItZW5naW\
5lIHRyYWNrZXIgdGVzdCBDQTAeFw0yMDAxMDEw\nMDAwMDBaFw00MDAxMDEwMDAwMDBaMBQxEjAQBgNVBAMMCWxvY2Fs\
aG9zdDBZMBMG\nByqGSM49AgEGCCqGSM49AwEHA0IABDSsmNi9FFr1/qVX268LeLYBKHOIkACXA8jm\nlsU6AP5BsPMX\
hJoUACN0SPqLr6rerU7GkaVSHtfJBcONpxyGkNqjgYcwgYQwDAYD\nVR0TAQH/BAIwADAOBgNVHQ8BAf8EBAMCB4AwEw\
YDVR0lBAwwCgYIKwYBBQUHAwEw\nDwYDVR0RBAgwBocEfwAAATAdBgNVHQ4EFgQUOrFVBDkR4z44xlXh3DpMQ+7yafAw\
\nHwYDVR0jBBgwFoAUDaog7aWblQafetqRzVQlz0eq+6kwCgYIKoZIzj0EAwIDSAAw\nRQIhAOobI0d2XP2RXrq6G05p\
Zzpx+5TjPVWnZ7/9x+IpFMVNAiBkLIc/qOWZ0r6R\nFup7KJCsqc9NmRnaMgoFLfa0zRAZ4Q==\n\
-----END CERTIFICATE-----\n";
    const KEY_PEM: &str = "-----BEGIN PRIVATE KEY-----\n\
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQgwm1ArVmeEY1Sr/Ic\nlYSicrjen4Ip+XOSDEAao7Oouo\
yhRANCAAQ0rJjYvRRa9f6lV9uvC3i2AShziJAA\nlwPI5pbFOgD+QbDzF4SaFAAjdEj6i6+q3q1OxpGlUh7XyQXDjacch\
pDa\n-----END PRIVATE KEY-----\n";

    async fn read_req<S: AsyncRead + Unpin>(s: &mut BufReader<S>) -> io::Result<()> {
        let mut line = String::new();
        while s.read_line(&mut line).await? != 0 {
            if line == "\r\n" {
                return Ok(());
            }
            line.clear();
        }
        Err(io::ErrorKind::UnexpectedEof.into())
    }

    fn env_cert(val: std::ffi::OsString) -> EnvMode {
        EnvMode::Fixed([("SSL_CERT_FILE".into(), val)].into())
    }

    struct TempCa(PathBuf);
    impl Drop for TempCa {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    fn tmp_ca(tag: &str) -> Result<TempCa, Box<dyn Error>> {
        let ns = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        Ok(TempCa(
            std::env::temp_dir().join(format!("tr-{tag}-{}-{ns}.pem", std::process::id())),
        ))
    }

    fn make_job(url: String, env: EnvMode) -> Result<FetchJob, Box<dyn Error>> {
        let p = PrivacyProfile::UpstreamCompat;
        let policy = SsrfPolicy::new(
            p,
            Some(true),
            false,
            9091,
            &EnvMode::Fixed(Default::default()),
        )?;
        let bind = BindAddresses::parse("127.0.0.1", "", p)?;
        let (headers, cookies, raw_proxy) = (HeaderMap::new(), Vec::new(), None);
        Ok(FetchJob {
            url,
            headers,
            cookies,
            raw_proxy,
            env,
            policy,
            profile: p,
            bind,
            ipv6: false,
            now: 1,
        })
    }

    #[tokio::test(flavor = "current_thread")]
    async fn http_to_https_redirect_uses_lazy_tls_and_plain_http_works_without_ca() -> TestResult {
        let ca = tmp_ca("t04")?;
        let (http_l, https_l, plain_l) = (
            TcpListener::bind("127.0.0.1:0").await?,
            TcpListener::bind("127.0.0.1:0").await?,
            TcpListener::bind("127.0.0.1:0").await?,
        );
        let cert = vec![CertificateDer::from_pem_slice(CERT_PEM.as_bytes())?];
        let key = PrivateKeyDer::from_pem_slice(KEY_PEM.as_bytes())?;
        let cfg = ServerConfig::builder_with_provider(rustls_graviola::default_provider().into())
            .with_safe_default_protocol_versions()?
            .with_no_client_auth()
            .with_single_cert(cert, key)?;
        let redir = format!(
            "HTTP/1.1 302 Found\r\nLocation: https://{}/ok\r\nContent-Length: 0\r\n\r\n",
            https_l.local_addr()?
        );
        let serve = async {
            let mut s = BufReader::new(http_l.accept().await?.0);
            read_req(&mut s).await?;
            fs::write(&ca.0, CA_PEM)?;
            s.get_mut().write_all(redir.as_bytes()).await?;
            let hs = LazyConfigAcceptor::new(
                rustls::server::Acceptor::default(),
                https_l.accept().await?.0,
            )
            .await?;
            let mut tls = BufReader::new(hs.into_stream(cfg.into()).await?);
            read_req(&mut tls).await?;
            tls.get_mut()
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\ntls-ok")
                .await?;
            tls.get_mut().shutdown().await?;
            let mut p = BufReader::new(plain_l.accept().await?.0);
            read_req(&mut p).await?;
            p.get_mut()
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok")
                .await
        };
        let (ca_env, bad_env) = (
            env_cert(ca.0.clone().into_os_string()),
            env_cert("/nonexistent/ca.pem".into()),
        );
        let mut dns = DnsProcPool::new(2);
        let run = async {
            let (mut lazy_tls, mut tx) = (None, 0);
            let job = make_job(format!("http://{}/start", http_l.local_addr()?), ca_env)?;
            let got = job
                .run_op_lazy(
                    &mut dns,
                    None,
                    ResponseKind::General,
                    None,
                    &mut tx,
                    &mut lazy_tls,
                )
                .await?;
            assert!(got == b"tls-ok" && lazy_tls.is_some());
            let plain = make_job(
                format!("http://{}/plain", plain_l.local_addr()?),
                bad_env.clone(),
            )?;
            let (mut cache, mut err_until, t0) = (None, None, Instant::now());
            assert!(
                resolve_cached_tls(&mut cache, &mut err_until, &plain, t0)?.is_none()
                    && err_until.is_none()
            );
            assert!(resolve_op_tls(None, false, &bad_env)?.is_none());
            assert_eq!(plain.run_op(&mut dns, None).await?, b"ok");
            assert!(resolve_op_tls(None, true, &bad_env).is_err());
            Ok::<(), Box<dyn Error>>(())
        };
        let (srv, res) =
            tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(serve, run) })
                .await?;
        srv?;
        res
    }

    #[test]
    fn https_tls_failure_sets_cooldown_and_recovers_after_expiry() -> TestResult {
        let ca = tmp_ca("cd")?;
        let env = env_cert(ca.0.clone().into_os_string());
        let (https, plain) = (
            make_job("https://127.0.0.1:44443/f".into(), env.clone())?,
            make_job("http://127.0.0.1:8080/f".into(), env)?,
        );
        let (mut cache, mut err_until, t0) = (None, None, Instant::now());
        assert!(
            resolve_cached_tls(&mut cache, &mut err_until, &plain, t0)?.is_none()
                && err_until.is_none()
        );
        assert!(
            resolve_cached_tls(&mut cache, &mut err_until, &https, t0).is_err()
                && err_until.is_some()
        );
        fs::write(&ca.0, CA_PEM)?;
        let mid = t0 + Duration::from_secs(59);
        let err = resolve_cached_tls(&mut cache, &mut err_until, &https, mid)
            .err()
            .ok_or("cooldown")?;
        assert!(err.to_string().contains("cooldown") && cache.is_none());
        assert!(resolve_cached_tls(&mut cache, &mut err_until, &plain, mid)?.is_none());
        assert!(
            resolve_cached_tls(
                &mut cache,
                &mut err_until,
                &https,
                t0 + Duration::from_secs(60)
            )?
            .is_some()
        );
        assert!(cache.is_some() && err_until.is_none());
        Ok(())
    }
}
