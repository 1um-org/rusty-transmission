//! Lazy TLS config resolution for the outbound HTTP pump.

use crate::error::EngineError;
use crate::net::tls::SharedTlsConfig;
use crate::seams::EnvMode;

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
        .is_some_and(|p| p.trim_start().to_ascii_lowercase().starts_with("https"));
    url_tls || proxy_tls
}

fn resolve_cached_tls(
    cache: &mut Option<SharedTlsConfig>,
    job: &FetchJob,
) -> Result<Option<SharedTlsConfig>, EngineError> {
    let tls = resolve_op_tls(cache.as_ref(), job_requires_tls(job), &job.env)?;
    if cache.is_none() {
        *cache = tls.clone();
    }
    Ok(tls)
}

pub(in crate::session::actor::actor_fetch) fn resolve_op_tls(
    shared_tls: Option<&SharedTlsConfig>,
    secure: bool,
    env: &EnvMode,
) -> Result<Option<SharedTlsConfig>, EngineError> {
    if let Some(tls) = shared_tls {
        return Ok(Some(tls.clone()));
    }
    match SharedTlsConfig::from_env(env) {
        Ok(tls) => Ok(Some(tls)),
        Err(error) if secure => Err(error),
        Err(_) => Ok(None),
    }
}

impl SessionActor {
    pub(super) fn shared_tls(
        &mut self,
        job: &FetchJob,
    ) -> Result<Option<SharedTlsConfig>, EngineError> {
        resolve_cached_tls(&mut self.network.tls, job)
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use std::{fs, io};

    use http::HeaderMap;
    use rustls::ServerConfig;
    use rustls_pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
    use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;
    use tokio_rustls::LazyConfigAcceptor;
    use tr_codec::InfoHash;
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

    use crate::bandwidth::{BandwidthScope, Direction, TorrentBandwidth, TorrentKey};
    use crate::net::{bind::BindAddresses, ssrf::SsrfPolicy};
    use crate::seams::{EnvMode, ManualClock, PrivacyProfile};
    use crate::session::EngineHandleError;
    use crate::session::actor::actor_fetch::{FetchJob, Operation};
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::session::{actor::SessionActor, on_io::ReadyLayout};
    use crate::spawner::DnsProcPool;
    use crate::torrent::{Torrent, TorrentId, TorrentState, state::TorrentEntry};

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

    fn add_ws(a: &mut SessionActor, id: TorrentId, url: &str) -> TestResult {
        let file = TorrentFile {
            path: "f".into(),
            length: 16_384,
            begin_piece: 0,
            end_piece: 1,
            is_pad: false,
        };
        let meta = TorrentMetainfo {
            info_hash: Some(InfoHash::from_bytes([id.0 as u8; 20])),
            name: "ws".into(),
            piece_size: 16_384,
            piece_count: 1,
            pieces: vec![[id.0 as u8; 20]],
            total_size: 16_384,
            files: vec![file],
            webseeds: vec![url.into()],
            ..Default::default()
        };
        let mut t = Torrent::from_metainfo(id, meta)?;
        t.state = TorrentState::Running;
        let fp = t.file_pieces.clone().ok_or("missing layout")?;
        let entry = TorrentEntry::new(t, String::new(), None, 0);
        a.inbox.state.torrents.torrents.insert(id, entry);
        let bw = TorrentBandwidth::default();
        a.inbox.state.bandwidth.put_torrent(TorrentKey(id.0), bw);
        a.network.active_webseeds.insert(id);
        let layout = ReadyLayout {
            root_path: PathBuf::new(),
            file_pieces: fp,
            paths: vec![PathBuf::from("f")],
            preallocation: Default::default(),
            any_found: false,
            stamps: vec![None],
        };
        a.network.layouts.insert(id, layout);
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn http_to_https_redirect_uses_lazy_tls_and_plain_http_works_without_ca() -> TestResult {
        let ns = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let ca = std::env::temp_dir().join(format!("tr-t04-{}-{ns}.pem", std::process::id()));
        fs::write(&ca, CA_PEM)?;
        let (http_l, https_l, plain_l) = (
            TcpListener::bind("127.0.0.1:0").await?,
            TcpListener::bind("127.0.0.1:0").await?,
            TcpListener::bind("127.0.0.1:0").await?,
        );
        let cfg = ServerConfig::builder_with_provider(rustls_graviola::default_provider().into())
            .with_safe_default_protocol_versions()?
            .with_no_client_auth()
            .with_single_cert(
                vec![CertificateDer::from_pem_slice(CERT_PEM.as_bytes())?],
                PrivateKeyDer::from_pem_slice(KEY_PEM.as_bytes())?,
            )?;
        let loc = https_l.local_addr()?;
        let redir = format!(
            "HTTP/1.1 302 Found\r\nLocation: https://{loc}/ok\r\nContent-Length: 0\r\n\r\n"
        );
        let serve = async {
            let mut s = BufReader::new(http_l.accept().await?.0);
            read_req(&mut s).await?;
            s.get_mut().write_all(redir.as_bytes()).await?;
            let acc = rustls::server::Acceptor::default();
            let hs = LazyConfigAcceptor::new(acc, https_l.accept().await?.0).await?;
            let mut tls = BufReader::new(hs.into_stream(cfg.into()).await?);
            read_req(&mut tls).await?;
            let ok = b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\ntls-ok";
            tls.get_mut().write_all(ok).await?;
            tls.get_mut().shutdown().await?;
            let mut p = BufReader::new(plain_l.accept().await?.0);
            read_req(&mut p).await?;
            let plain_ok = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok";
            p.get_mut().write_all(plain_ok).await
        };
        let ca_env = env_cert(ca.clone().into_os_string());
        let bad_env = env_cert("/nonexistent/ca.pem".into());
        let mut dns = DnsProcPool::new(2);
        let run = async {
            let job = make_job(format!("http://{}/start", http_l.local_addr()?), ca_env)?;
            assert_eq!(job.run_op(&mut dns, None).await?, b"tls-ok");
            let url = format!("http://{}/plain", plain_l.local_addr()?);
            let plain = make_job(url, bad_env.clone())?;
            assert!(resolve_cached_tls(&mut None, &plain)?.is_none());
            assert_eq!(plain.run_op(&mut dns, None).await?, b"ok");
            assert!(resolve_op_tls(None, true, &bad_env).is_err());
            Ok::<(), Box<dyn Error>>(())
        };
        let both = async { tokio::join!(serve, run) };
        let out = tokio::time::timeout(Duration::from_secs(5), both).await;
        let _ = fs::remove_file(&ca);
        let (srv, res) = out?;
        srv?;
        res
    }

    #[tokio::test(flavor = "current_thread")]
    async fn tls_error_backs_off_webseed_breaks_pump_and_tracks_blocklist_metrics() -> TestResult {
        let clock = ManualClock::new(1_700_000_000_000);
        let (mut actor, _tmp) = make_actor(&clock, "t04_tls")?;
        actor.inbox.seams.env = env_cert("/nonexistent/ca.pem".into());
        add_ws(&mut actor, TorrentId(1), "https://127.0.0.1:44443/f")?;
        actor.pump_http();
        assert_eq!(
            (actor.network.http_in_flight.total, actor.work.pending),
            (0, 0)
        );
        assert!(actor.next_webseed_work().is_none());

        if let Some(map) = actor.inbox.config.raw_settings.as_object_mut() {
            map.insert("blocklist_url".into(), "https://127.0.0.1:1/bl.txt".into());
        }
        actor.work.blocklist_updates = 1;
        let (tx, rx) = tokio::sync::oneshot::channel();
        actor.update_blocklist(tx);
        let err = rx.await?.err().ok_or("expected busy")?;
        assert_eq!(
            EngineHandleError::from_engine_error(&err),
            Some(EngineHandleError::Busy)
        );
        actor.work.blocklist_updates = 0;
        let (tx, rx) = tokio::sync::oneshot::channel();
        actor.update_blocklist(tx);
        assert!(rx.await?.is_err());
        assert_eq!(actor.work.blocklist_updates, 0);

        add_ws(&mut actor, TorrentId(2), "http://127.0.0.1:1/f")?;
        let work = actor.next_webseed_work().ok_or("missing webseed work")?;
        let Operation::Webseed(mut task) = work.operation else {
            return Err("expected webseed op".into());
        };
        task.transferred = 16_384;
        let mut batch = Vec::with_capacity(8 + 16_384);
        batch.extend_from_slice(&0u32.to_le_bytes());
        batch.extend_from_slice(&16_384u32.to_le_bytes());
        batch.extend(std::iter::repeat_n(0xABu8, 16_384));
        actor.apply_http_result(Operation::Webseed(task), Ok(batch));
        let e = actor.inbox.state.torrents.torrents.get(&TorrentId(2));
        let e = e.ok_or("missing")?;
        assert_eq!(e.resume.activity_date, Some(1_700_000_000));
        assert_eq!(e.torrent.date_changed(), 1_700_000_000);
        assert!(e.flags.last_active_mono_ms.is_some());
        let ms = i64::try_from(actor.now_utp()).unwrap_or(i64::MAX);
        let bw = &actor.inbox.state.bandwidth;
        for sc in [
            BandwidthScope::Torrent(TorrentKey(2)),
            BandwidthScope::Session,
        ] {
            let r = bw.rates(sc, Direction::Download, ms);
            assert_eq!(r.map(|x| x.piece_bytes_per_second), Some(8_192));
        }
        Ok(())
    }
}
