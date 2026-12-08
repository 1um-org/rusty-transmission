//! Lazy TLS config resolution and error cooldown for the outbound HTTP pump.

use tokio::time::Instant;

use crate::error::EngineError;
use crate::net::tls::{LazyTls, SharedTlsConfig, TlsCooldown, tls_cooldown_error};

use super::{FetchJob, SessionActor};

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
    cooldown: &TlsCooldown,
    job: &FetchJob,
    now: Instant,
) -> Result<Option<SharedTlsConfig>, EngineError> {
    if job_requires_tls(job) && cache.is_none() && cooldown.is_active_at(now) {
        return Err(tls_cooldown_error());
    }
    Ok(cache.cloned())
}

fn apply_lazy_tls(cache: &mut Option<SharedTlsConfig>, cooldown: &TlsCooldown, lazy: LazyTls) {
    if let Some(tls) = lazy.config {
        cache.get_or_insert(tls);
        cooldown.clear();
    }
}

impl SessionActor {
    pub(super) fn tls_state(&self, job: &FetchJob) -> Result<Option<SharedTlsConfig>, EngineError> {
        check_tls_state(
            self.network.tls.as_ref(),
            &self.network.http_in_flight.tls_cooldown,
            job,
            Instant::now(),
        )
    }

    pub(super) fn record_lazy_tls(&mut self, lazy: LazyTls) {
        apply_lazy_tls(
            &mut self.network.tls,
            &self.network.http_in_flight.tls_cooldown,
            lazy,
        );
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::time::Duration;
    use std::{fs, io};

    use http::HeaderMap;
    use nix::{errno::Errno, fcntl::OFlag, sys::stat::Mode};
    use rustls::ServerConfig;
    use rustls_pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
    use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;
    use tokio::time::Instant;
    use tokio_rustls::LazyConfigAcceptor;

    use crate::error::EngineError;
    use crate::net::tls::test_support::{CA_PEM, CERT_PEM, KEY_PEM, env_cert, tmp_ca};
    use crate::net::{
        bind::BindAddresses,
        http_caps::ResponseKind,
        ssrf::SsrfPolicy,
        tls::{LazyTls, SharedTlsConfig, TlsCooldown},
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

    fn lazy_with(cd: &TlsCooldown) -> LazyTls {
        LazyTls {
            config: None,
            cooldown: Some(cd.clone()),
        }
    }

    async fn run_lazy(
        job: FetchJob,
        dns: &mut DnsProcPool,
        tls: Option<&SharedTlsConfig>,
        lazy: &mut LazyTls,
    ) -> Result<Vec<u8>, EngineError> {
        let (mut tx, mut net, k) = (0, Default::default(), ResponseKind::General);
        job.run_op_lazy(dns, tls, k, None, &mut tx, (lazy, &mut net))
            .await
    }

    fn make_job(url: String, env: EnvMode) -> Result<FetchJob, Box<dyn Error>> {
        let (p, empty) = (
            PrivacyProfile::UpstreamCompat,
            EnvMode::Fixed(Default::default()),
        );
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
            assert!(got == b"tls-ok" && lazy_tls.config.is_some());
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
    async fn overlapping_redirects_see_live_tls_cooldown_and_expiry() -> TestResult {
        let ca = tmp_ca("cd")?;
        let env = env_cert(ca.0.clone().into_os_string());
        let (h1, h2, h3) = (
            TcpListener::bind("127.0.0.1:0").await?,
            TcpListener::bind("127.0.0.1:0").await?,
            TcpListener::bind("127.0.0.1:0").await?,
        );
        let redir = "HTTP/1.1 302 Found\r\nLocation: https://127.0.0.1:44443/ok\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let ((r2_tx, r2_rx), (g2_tx, g2_rx)) = (
            tokio::sync::oneshot::channel(),
            tokio::sync::oneshot::channel::<()>(),
        );
        let ((r3_tx, r3_rx), (g3_tx, g3_rx)) = (
            tokio::sync::oneshot::channel(),
            tokio::sync::oneshot::channel::<()>(),
        );
        let (mut cache, cd, t0) = (None, TlsCooldown::default(), Instant::now());
        let (mut d1, mut d2, mut d3) = (
            DnsProcPool::new(2),
            DnsProcPool::new(2),
            DnsProcPool::new(2),
        );
        let j1 = make_job(format!("http://{}/1", h1.local_addr()?), env.clone())?;
        let j2 = make_job(format!("http://{}/2", h2.local_addr()?), env.clone())?;
        let j3 = make_job(format!("http://{}/3", h3.local_addr()?), env.clone())?;
        let https = make_job("https://127.0.0.1:44443/ok".into(), env.clone())?;
        let t1 = check_tls_state(cache.as_ref(), &cd, &j1, t0)?;
        let t2 = check_tls_state(cache.as_ref(), &cd, &j2, t0)?;
        let (mut l1, mut l2, mut l3) = (lazy_with(&cd), lazy_with(&cd), lazy_with(&cd));
        let s1 = reply_http(&h1, redir.as_bytes());
        let s2 = async {
            let mut s = BufReader::new(h2.accept().await?.0);
            read_req(&mut s).await?;
            let _ = r2_tx.send(());
            let _ = g2_rx.await;
            s.get_mut().write_all(redir.as_bytes()).await
        };
        let s3 = async {
            let mut s = BufReader::new(h3.accept().await?.0);
            read_req(&mut s).await?;
            let _ = r3_tx.send(());
            let _ = g3_rx.await;
            s.get_mut().write_all(redir.as_bytes()).await
        };
        let drive12 = async {
            let _ = r2_rx.await;
            let (r1, e1) = tokio::join!(s1, run_lazy(j1, &mut d1, t1.as_ref(), &mut l1));
            r1?;
            assert!(e1.is_err() && l1.config.is_none() && cd.is_active());
            fs::write(&ca.0, CA_PEM)?;
            let mid = t0 + Duration::from_secs(59);
            assert!(check_tls_state(cache.as_ref(), &cd, &https, mid).is_err());
            let _ = g2_tx.send(());
            Ok::<(), Box<dyn Error>>(())
        };
        let (dr, r2, e2) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(drive12, s2, run_lazy(j2, &mut d2, t2.as_ref(), &mut l2))
        })
        .await?;
        dr?;
        r2?;
        let e2 = e2.err().ok_or("cd")?;
        assert!(e2.to_string().contains("cooldown") && l2.config.is_none());
        // j3 starts while cooldown is active, then redirects after cooldown expiry and loads CA.
        cd.arm(Duration::from_millis(30));
        let drive3 = async {
            let _ = r3_rx.await;
            assert!(cd.is_active());
            tokio::time::sleep(Duration::from_millis(50)).await;
            assert!(!cd.is_active());
            let _ = g3_tx.send(());
        };
        let ((), r3, e3) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(drive3, s3, run_lazy(j3, &mut d3, None, &mut l3))
        })
        .await?;
        r3?;
        assert!(
            e3.err()
                .is_some_and(|e| !e.to_string().contains("cooldown"))
        );
        assert!(l3.config.is_some() && !cd.is_active());
        apply_lazy_tls(&mut cache, &cd, l3);
        assert!(cache.is_some());
        Ok(())
    }
}
