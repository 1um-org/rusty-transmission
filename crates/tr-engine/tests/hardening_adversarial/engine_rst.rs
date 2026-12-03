use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{sleep, timeout};
use tr_codec::json::{self, Value};
use tr_engine::{
    Engine, EngineConfig, EngineSeams, EnvMode, PrivacyProfile, StorageRoots, acquire_config_lock,
};

use super::TestResult;

const WAIT: Duration = Duration::from_secs(15);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> TestResult<Self> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-hardening-rst-{}-{stamp}", std::process::id()));
        fs::create_dir_all(root.join("download"))?;
        fs::create_dir_all(root.join("config"))?;
        Ok(Self(root))
    }

    fn config(&self, peer_port: u16) -> TestResult<EngineConfig> {
        let settings = json::parse(
            format!(
                r#"{{"peer_port":{peer_port},"dht_enabled":false,"lpd_enabled":false,
                "port_forwarding_enabled":false,"utp_enabled":false}}"#
            )
            .as_bytes(),
        )?;
        let download = self.0.join("download");
        Ok(EngineConfig {
            raw_settings: settings,
            config_dir: self.0.join("config"),
            profile: PrivacyProfile::UpstreamCompat,
            roots: StorageRoots::new(&download, None, None, &EnvMode::Fixed(Default::default()))?,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: true,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        })
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

async fn free_port() -> TestResult<u16> {
    Ok(TcpListener::bind("127.0.0.1:0").await?.local_addr()?.port())
}

/// Connects and aborts immediately with a TCP RST instead of a FIN.
async fn connect_and_reset(addr: SocketAddr) -> TestResult {
    let stream = TcpStream::connect(addr).await?;
    stream.set_zero_linger()?;
    drop(stream);
    Ok(())
}

async fn serve_tracker(listener: &TcpListener, peer: SocketAddr) -> TestResult {
    let (mut socket, _) = listener.accept().await?;
    let mut request = Vec::new();
    let mut chunk = [0u8; 512];
    while !request.windows(4).any(|window| window == b"\r\n\r\n") {
        let read = socket.read(&mut chunk).await?;
        if read == 0 {
            break;
        }
        request.extend_from_slice(chunk.get(..read).ok_or("short read")?);
    }
    let SocketAddr::V4(peer) = peer else {
        return Err("expected an IPv4 peer".into());
    };
    let mut body = b"d8:intervali1800e5:peers6:".to_vec();
    body.extend_from_slice(&peer.ip().octets());
    body.extend_from_slice(&peer.port().to_be_bytes());
    body.push(b'e');
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    socket.write_all(head.as_bytes()).await?;
    socket.write_all(&body).await?;
    socket.shutdown().await?;
    Ok(())
}

async fn assert_alive(engine: &Engine) -> TestResult {
    assert_eq!(*engine.died().borrow(), None);
    let handle = engine.handle();
    let fields = Some(vec!["peer-port".to_string()]);
    assert!(handle.session_get(fields).await?.is_object());
    assert!(handle.session_stats().await?.is_object());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn tcp_rst_on_inbound_and_outbound_connections_leaves_engine_alive() -> TestResult {
    let fixture = Fixture::new()?;
    let port = free_port().await?;
    let config = fixture.config(port)?;
    let seams = EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    };
    let lock = acquire_config_lock(&config.config_dir)?;
    let engine = Engine::start(config, seams, lock).await?;
    assert_alive(&engine).await?;

    // Outbound: a tracker hands the engine a peer that resets every connection.
    let tracker = TcpListener::bind("127.0.0.1:0").await?;
    let victim = TcpListener::bind("127.0.0.1:0").await?;
    let (tracker_addr, victim_addr) = (tracker.local_addr()?, victim.local_addr()?);
    let magnet = format!(
        "magnet:?xt=urn:btih:{}&tr=http://{tracker_addr}/announce",
        "ab".repeat(20)
    );
    let download = fixture.0.join("download");
    let args: Value = json::parse(
        format!(
            r#"{{"filename":"{magnet}","download_dir":"{}"}}"#,
            download.display()
        )
        .as_bytes(),
    )?;
    let handle = engine.handle();
    timeout(WAIT, handle.torrent_add(args))
        .await
        .map_err(|_| "torrent-add timed out")??;
    let mut announces = 0u32;
    let dialed = timeout(WAIT, async {
        loop {
            tokio::select! {
                accepted = victim.accept() => return TestResult::Ok(accepted?.0),
                served = serve_tracker(&tracker, victim_addr) => {
                    served?;
                    announces += 1;
                }
            }
        }
    })
    .await
    .map_err(|_| format!("engine never dialed the peer after {announces} announces"))??;
    let stream = dialed;
    stream.set_zero_linger()?;
    drop(stream);
    sleep(Duration::from_millis(200)).await;
    assert_alive(&engine).await?;

    // Inbound: a burst of connections that are reset before sending a single byte.
    let listen: SocketAddr = ([127, 0, 0, 1], port).into();
    for _ in 0..40 {
        connect_and_reset(listen).await?;
    }
    sleep(Duration::from_millis(200)).await;
    assert_alive(&engine).await?;

    let (_report, _lock) = engine.close(WAIT).await;
    Ok(())
}
