#![forbid(unsafe_code)]
//! A failed `torrent-remove` keeps the torrent, so it must keep announcing.

use std::error::Error;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tr_codec::crypto::sha1_digest;
use tr_codec::json::{Value, parse};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta};
use tr_engine::{
    Engine, EngineConfig, EngineSeams, EnvMode, PrivacyProfile, StorageRoots, TorrentAction,
    TorrentGetFormat, TorrentGetIds, TorrentGetReq, acquire_config_lock,
};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

const REPLY: &[u8] = b"d8:completei1e10:incompletei0e8:intervali1e12:min intervali1e5:peers0:e";
const WAIT: Duration = Duration::from_secs(20);

async fn next_announce(rx: &mut mpsc::Receiver<String>) -> TestResult<String> {
    Ok(tokio::time::timeout(WAIT, rx.recv())
        .await?
        .ok_or("tracker closed")?)
}

async fn status(handle: &tr_engine::EngineHandle) -> TestResult<i64> {
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec!["status".to_owned()],
        format: TorrentGetFormat::Object,
    };
    let rows = handle.torrent_get(req).await?.torrents;
    rows.as_array()
        .and_then(|rows| rows.first())
        .and_then(|row| row.get("status"))
        .and_then(Value::as_i64)
        .ok_or_else(|| "missing status".into())
}

#[tokio::test(flavor = "current_thread")]
async fn failed_remove_keeps_tracker_alive() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/announce", listener.local_addr()?);
    let (tx, mut rx) = mpsc::channel::<String>(64);
    let tracker = async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut buf = vec![0u8; 8192];
            let n = stream.read(&mut buf).await.unwrap_or(0);
            let head = String::from_utf8_lossy(buf.get(..n).unwrap_or_default()).into_owned();
            let line = head.lines().next().unwrap_or_default();
            if line.contains("/announce") {
                let _ = tx.try_send(line.to_owned());
            }
            let head = format!("HTTP/1.0 200 OK\r\nContent-Length: {}\r\n\r\n", REPLY.len());
            let _ = stream.write_all(head.as_bytes()).await;
            let _ = stream.write_all(REPLY).await;
        }
    };
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let name = format!("tr-persona-rmfail-{}-{stamp}", std::process::id());
    let root = std::env::temp_dir().canonicalize()?.join(name);
    let (config, download) = (root.join("config"), root.join("download"));
    fs::create_dir_all(&config)?;
    fs::create_dir(&download)?;
    let data: Vec<u8> = (0..96 * 1024u32)
        .map(|i| (i as u8).wrapping_mul(31))
        .collect();
    fs::write(download.join("p.bin"), &data)?;
    let hashes: Vec<[u8; 20]> = data.chunks(32 * 1024).map(sha1_digest).collect();
    let tiers = AnnounceList::from_tiers(&[vec![url]]);
    let meta = makemeta(&MakemetaInput {
        name: "p.bin",
        files: &[("p.bin", data.len() as u64)],
        piece_size: 32 * 1024,
        piece_hashes: &hashes,
        announce_list: Some(&tiers),
        ..MakemetaInput::default()
    })?;
    let torrent = root.join("p.torrent");
    fs::write(&torrent, meta)?;
    let env = EnvMode::Fixed(Default::default());
    let roots = StorageRoots::new(&download, None, None, &env)?.with_config_dir(&config)?;
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let text = format!(
        r#"{{"download_dir":{:?},"peer_port":{port},"bind_address_ipv4":"127.0.0.1","bind_address_ipv6":"","utp_enabled":false,"dht_enabled":false,"lpd_enabled":false,"port_forwarding_enabled":false}}"#,
        download.to_string_lossy()
    );
    let cfg = EngineConfig {
        raw_settings: parse(text.as_bytes())?,
        config_dir: config.clone(),
        profile: PrivacyProfile::UpstreamCompat,
        roots,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: true,
        allow_any_fetch_target: true,
        allowed_redirect_origins: Vec::new(),
    };
    let seams = EngineSeams {
        env,
        ..EngineSeams::default()
    };
    let engine = Engine::start(cfg, seams, acquire_config_lock(&config)?).await?;
    let handle = engine.handle();
    let driver = async {
        let args = Value::Object(
            [
                (
                    "filename".to_owned(),
                    torrent.to_string_lossy().as_ref().into(),
                ),
                (
                    "download_dir".to_owned(),
                    download.to_string_lossy().as_ref().into(),
                ),
                ("paused".to_owned(), false.into()),
            ]
            .into_iter()
            .collect(),
        );
        handle.torrent_add(args).await?;
        let first = next_announce(&mut rx).await?;
        assert!(first.contains("event=started"), "first announce: {first}");
        // Removal unlinks the stored .torrent copy; a read-only directory makes that fail.
        let store = config.join("torrents");
        fs::set_permissions(&store, fs::Permissions::from_mode(0o555))?;
        let failed = handle
            .torrent_remove(Value::Object(
                [("ids".to_owned(), Value::Array(vec![1i64.into()]))]
                    .into_iter()
                    .collect(),
            ))
            .await;
        fs::set_permissions(&store, fs::Permissions::from_mode(0o755))?;
        assert!(failed.is_err(), "removal must fail: {failed:?}");
        assert!(matches!(status(&handle).await?, 4..=6), "torrent must stay");
        while !next_announce(&mut rx).await?.contains("event=stopped") {}
        let again = next_announce(&mut rx).await?;
        assert!(!again.contains("event=stopped"), "re-announce: {again}");
        handle
            .torrent_action(TorrentGetIds::All, TorrentAction::Reannounce)
            .await?;
        let manual = next_announce(&mut rx).await?;
        assert!(
            !manual.contains("event=stopped"),
            "after reannounce: {manual}"
        );
        TestResult::Ok(())
    };
    let outcome = tokio::select! {
        done = driver => done,
        () = tracker => Err("tracker stopped".into()),
    };
    let _ = engine.close(Duration::from_secs(10)).await;
    let _ = fs::remove_dir_all(&root);
    outcome
}
