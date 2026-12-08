//! Lazy TLS config resolution and error cooldown for the outbound HTTP pump.

use std::io;
use std::time::{Duration, Instant};

use crate::error::EngineError;
use crate::net::tls::{LazyTls, SharedTlsConfig};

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

fn check_tls_state(
    cache: Option<&SharedTlsConfig>,
    err_until: Option<Instant>,
    job: &FetchJob,
    now: Instant,
) -> Result<(Option<SharedTlsConfig>, bool), EngineError> {
    let cooled_down = err_until.is_some_and(|until| now < until);
    if job_requires_tls(job) && cache.is_none() && cooled_down {
        return Err(io::Error::other("TLS config unavailable (cooldown)").into());
    }
    Ok((cache.cloned(), cooled_down))
}

fn apply_lazy_tls(
    cache: &mut Option<SharedTlsConfig>,
    err_until: &mut Option<Instant>,
    lazy: LazyTls,
    now: Instant,
) {
    if let Some(tls) = lazy.config {
        cache.get_or_insert(tls);
        *err_until = None;
    } else if lazy.failed {
        *err_until = Some(now + TLS_ERR_COOLDOWN);
    }
}

impl SessionActor {
    pub(super) fn tls_state(
        &self,
        job: &FetchJob,
    ) -> Result<(Option<SharedTlsConfig>, bool), EngineError> {
        check_tls_state(
            self.network.tls.as_ref(),
            self.network.http_in_flight.tls_err_until,
            job,
            Instant::now(),
        )
    }

    pub(super) fn record_lazy_tls(&mut self, lazy: LazyTls) {
        apply_lazy_tls(
            &mut self.network.tls,
            &mut self.network.http_in_flight.tls_err_until,
            lazy,
            Instant::now(),
        );
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::time::{Duration, Instant};
    use std::{fs, io};

    use http::HeaderMap;
    use nix::{errno::Errno, fcntl::OFlag, sys::stat::Mode};
    use rustls::ServerConfig;
    use rustls_pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
    use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;
    use tokio_rustls::LazyConfigAcceptor;

    use crate::error::EngineError;
    use crate::net::tls::test_support::{CA_PEM, CERT_PEM, KEY_PEM, env_cert, tmp_ca};
    use crate::net::{
        bind::BindAddresses,
        http_caps::ResponseKind,
        ssrf::SsrfPolicy,
        tls::{LazyTls, SharedTlsConfig},
    };
    use crate::seams::{EnvMode, PrivacyProfile};
    use crate::session::actor::actor_fetch::FetchJob;
    use crate::spawner::DnsProcPool;

    use super::{apply_lazy_tls, check_tls_state};

    type TestResult = Result<(), Box<dyn Error>>;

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

    async fn reply_http(ln: &TcpListener, resp: &[u8]) -> io::Result<()> {
        let mut s = BufReader::new(ln.accept().await?.0);
        read_req(&mut s).await?;
        s.get_mut().write_all(resp).await
    }

    fn lazy_with(cooled_down: bool) -> LazyTls {
        LazyTls {
            cooled_down,
            ..LazyTls::default()
        }
    }

    async fn run_lazy(
        job: FetchJob,
        dns: &mut DnsProcPool,
        tls: Option<&SharedTlsConfig>,
        lazy: &mut LazyTls,
    ) -> Result<Vec<u8>, EngineError> {
        let mut tx = 0;
        let kind = ResponseKind::General;
        job.run_op_lazy(dns, tls, kind, None, &mut tx, lazy).await
    }

    fn make_job(url: String, env: EnvMode) -> Result<FetchJob, Box<dyn Error>> {
        let p = PrivacyProfile::UpstreamCompat;
        let empty = EnvMode::Fixed(Default::default());
        let policy = SsrfPolicy::new(p, Some(true), false, 9091, &empty)?;
        let bind = BindAddresses::parse("127.0.0.1", "", p)?;
        Ok(FetchJob {
            url,
            headers: HeaderMap::new(),
            cookies: Vec::new(),
            raw_proxy: None,
            env,
            policy,
            profile: p,
            bind,
            ipv6: false,
            now: 1,
        })
    }

    #[tokio::test(flavor = "current_thread")]
    async fn http_to_https_redirect_loads_tls_off_reactor_via_fifo() -> TestResult {
        let ca = tmp_ca("fifo")?;
        nix::unistd::mkfifo(&ca.0, Mode::S_IRUSR | Mode::S_IWUSR)?;
        let http_l = TcpListener::bind("127.0.0.1:0").await?;
        let https_l = TcpListener::bind("127.0.0.1:0").await?;
        let plain_l = TcpListener::bind("127.0.0.1:0").await?;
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
            reply_http(&http_l, redir.as_bytes()).await?;
            let writer = loop {
                match nix::fcntl::open(&ca.0, OFlag::O_WRONLY | OFlag::O_NONBLOCK, Mode::empty()) {
                    Ok(fd) => break fd,
                    Err(Errno::ENXIO) => tokio::time::sleep(Duration::from_millis(5)).await,
                    Err(e) => return Err(io::Error::from(e)),
                }
            };
            tokio::time::sleep(Duration::from_millis(10)).await;
            let mut file = fs::File::from(writer);
            io::Write::write_all(&mut file, CA_PEM.as_bytes())?;
            drop(file);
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
            reply_http(&plain_l, b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok").await?;
            Ok::<bool, io::Error>(true)
        };
        let ca_env = env_cert(ca.0.clone().into_os_string());
        let bad_env = env_cert("/no/ca.pem".into());
        let mut dns = DnsProcPool::new(2);
        let run = async {
            let mut lazy_tls = LazyTls::default();
            let job = make_job(format!("http://{}/start", http_l.local_addr()?), ca_env)?;
            let got = run_lazy(job, &mut dns, None, &mut lazy_tls).await?;
            assert!(got == b"tls-ok" && lazy_tls.config.is_some() && !lazy_tls.failed);
            let plain = make_job(format!("http://{}/plain", plain_l.local_addr()?), bad_env)?;
            assert_eq!(plain.run_op(&mut dns, None).await?, b"ok");
            Ok::<(), Box<dyn Error>>(())
        };
        let (srv, res) =
            tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(serve, run) })
                .await?;
        assert!(srv?);
        res
    }

    #[tokio::test(flavor = "current_thread")]
    async fn failed_redirect_tls_arms_cooldown_and_recovers_after_expiry() -> TestResult {
        let ca = tmp_ca("cd")?;
        let env = env_cert(ca.0.clone().into_os_string());
        let http_l = TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://{}/r", http_l.local_addr()?);
        let redir = "HTTP/1.1 302 Found\r\nLocation: https://127.0.0.1:44443/ok\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let serve = async {
            for _ in 0..2 {
                reply_http(&http_l, redir.as_bytes()).await?;
            }
            Ok::<(), io::Error>(())
        };
        let run = async {
            let (mut cache, mut err_until, t0, mut dns) =
                (None, None, Instant::now(), DnsProcPool::new(2));
            let j1 = make_job(url.clone(), env.clone())?;
            let j2 = make_job(url, env.clone())?;
            let https = make_job("https://127.0.0.1:44443/ok".into(), env.clone())?;
            let (tls, cd) = check_tls_state(cache.as_ref(), err_until, &j1, t0)?;
            assert!(tls.is_none() && !cd);
            let mut lazy1 = lazy_with(cd);
            assert!(
                run_lazy(j1, &mut dns, tls.as_ref(), &mut lazy1)
                    .await
                    .is_err()
            );
            assert!(lazy1.failed && lazy1.config.is_none());
            apply_lazy_tls(&mut cache, &mut err_until, lazy1, t0);
            assert!(cache.is_none() && err_until.is_some());

            fs::write(&ca.0, CA_PEM)?;
            let mid = t0 + Duration::from_secs(59);
            let err = check_tls_state(cache.as_ref(), err_until, &https, mid)
                .err()
                .ok_or("cd")?;
            assert!(err.to_string().contains("cooldown"));
            let (tls, cd) = check_tls_state(cache.as_ref(), err_until, &j2, mid)?;
            assert!(tls.is_none() && cd);
            let mut lazy2 = lazy_with(cd);
            let err = run_lazy(j2, &mut dns, tls.as_ref(), &mut lazy2)
                .await
                .err()
                .ok_or("cd")?;
            assert!(
                err.to_string().contains("cooldown") && lazy2.config.is_none() && !lazy2.failed
            );

            let after = t0 + Duration::from_secs(60);
            let (tls, cd) = check_tls_state(cache.as_ref(), err_until, &https, after)?;
            assert!(tls.is_none() && !cd);
            let mut lazy3 = lazy_with(cd);
            lazy3.get_or_load(&mut dns, &env).await?;
            apply_lazy_tls(&mut cache, &mut err_until, lazy3, after);
            assert!(cache.is_some() && err_until.is_none());
            Ok::<(), Box<dyn Error>>(())
        };
        let (srv, res) =
            tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(serve, run) })
                .await?;
        srv?;
        res
    }
}
