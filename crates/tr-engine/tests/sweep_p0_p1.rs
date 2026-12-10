#![forbid(unsafe_code)]
//! Sweep regressions for P0-2, P0-3, and P1-07..49 engine fixes.

#[path = "timing_transfer_a/common.rs"]
mod common;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use common::{Env, TestResult, add, field, obj, path_value, pattern, shutdown, wait_field};
use log::{LevelFilter, Log, Record};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{sleep, timeout};
use tr_codec::compat::{Style, convert_jsonrpc};
use tr_codec::crypto::sha1_digest;
use tr_codec::json::{Value, parse};
use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};
use tr_codec::url::tracker_log_name;
use tr_codec::wire::bt_msg::{BtMsg, decode_frame, encode};
use tr_codec::wire::handshake_frame::encode_bt_handshake;
use tr_codec::{InfoHash, PeerId};
use tr_engine::discovery::tracker_udp::{TrackerRequest, UdpOptions, UdpTracker};
use tr_engine::net::{FamilyPolicy, ssrf::SsrfPolicy, udp_mux::UdpTx};
use tr_engine::seams::{EnvMode, PrivacyProfile, RngMode};
use tr_engine::{EngineError, EngineHandle, LogRing, TorrentGetReq};

const PIECE: u32 = 16 * 1024;
const WAIT: u64 = 10;
const H0: &str = "0123456789abcdef0123456789abcdef01234567";

struct Peer(TcpStream, Vec<u8>, Vec<u8>);

async fn open_peer(h: &EngineHandle, path: &Path, data: Vec<u8>) -> TestResult<Peer> {
    let hash = parse_torrent(&fs::read(path)?)?.info_hash.ok_or("hash")?;
    let sess = h.session_get(Some(vec!["peer_port".into()])).await?;
    let port = sess.get("peer_port").and_then(Value::as_u64).ok_or("p")? as u16;
    let shake = encode_bt_handshake(Default::default(), &hash, &PeerId(*b"-TR4140-000000000000"));
    let end = Instant::now() + Duration::from_secs(WAIT);
    let mut s = loop {
        let mut c = TcpStream::connect(("127.0.0.1", port)).await?;
        c.write_all(&shake).await?;
        if c.read_exact(&mut [0u8; 68]).await.is_ok() {
            break c;
        }
        assert!(Instant::now() < end, "handshake timeout");
        sleep(Duration::from_millis(40)).await;
    };
    let mut out = Vec::new();
    encode(&BtMsg::Bitfield(&[0xC0]), &mut out)?;
    encode(&BtMsg::Unchoke, &mut out)?;
    s.write_all(&out).await?;
    Ok(Peer(s, Vec::new(), data))
}

async fn serve(p: &mut Peer, want: u32) -> TestResult {
    let end = Instant::now() + Duration::from_secs(WAIT);
    loop {
        while let Some((msg, used)) = decode_frame(&p.1, Some(2))? {
            let req = if let BtMsg::Request {
                index,
                offset,
                length,
            } = msg
            {
                Some((index, offset, length))
            } else {
                None
            };
            p.1.drain(..used);
            let Some((i, o, l)) = req else { continue };
            let off = i as usize * PIECE as usize + o as usize;
            let blk = p.2.get(off..off + l as usize).ok_or("oob")?;
            let mut out = Vec::new();
            encode(
                &BtMsg::Piece {
                    index: i,
                    offset: o,
                    block: blk,
                },
                &mut out,
            )?;
            p.0.write_all(&out).await?;
            if i == want {
                return Ok(());
            }
        }
        assert!(Instant::now() < end, "peer request timeout");
        let mut buf = [0u8; 4096];
        if let Ok(r) = timeout(Duration::from_millis(100), p.0.read(&mut buf)).await {
            let n = r?;
            assert!(n > 0, "peer closed");
            p.1.extend_from_slice(buf.get(..n).unwrap_or_default());
        }
    }
}

fn arr(v: Value) -> Value {
    Value::Array(vec![v])
}
async fn addf(h: &EngineHandle, p: &Path, paused: bool) -> TestResult<i64> {
    let args = vec![("filename", path_value(p)), ("paused", paused.into())];
    add(h, args).await
}
fn tr_has(v: Option<&Value>, s: &str) -> bool {
    let f = |t: &Value| {
        t.get("announce")
            .and_then(Value::as_str)
            .is_some_and(|u| u.contains(s))
    };
    v.and_then(Value::as_array).is_some_and(|a| a.iter().any(f))
}
async fn accept_tr(l: &TcpListener) -> TestResult<String> {
    let (stream, _) = timeout(Duration::from_secs(WAIT), l.accept()).await??;
    let mut r = BufReader::new(stream);
    let mut req = String::new();
    while !req.ends_with("\r\n\r\n") && r.read_line(&mut req).await? > 0 {}
    r.get_mut().write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 23\r\nConnection: close\r\n\r\nd8:intervali60e5:peers0:e").await?;
    Ok(req)
}

#[test]
fn unit_p0_3_p1_15_49_redaction_compat_and_udp_ssrf() -> TestResult {
    let c = tracker_log_name("https://u:p@t.test:8080/SECRETPASSKEY/announce?passkey=xyz");
    assert!(!c.contains("SECRETPASSKEY") && !c.contains("u:p") && !c.contains("xyz"));
    let ring = LogRing::default();
    ring.set_queue_enabled(true);
    ring.set_level(LevelFilter::Info);
    let log_it = |m: &str| ring.log(&Record::builder().args(format_args!("{m}")).build());
    log_it("failed 'https://t.test/tok99/announce'");
    log_it("proxy_url=socks5h://u:p@127.0.0.1:9050");
    let msgs: Vec<_> = ring.drain().into_iter().map(|e| e.message).collect();
    assert!(msgs.first().is_some_and(|m| !m.contains("tok99")));
    assert_eq!(msgs.get(1).map(String::as_str), Some("[redacted]"));
    let env = EnvMode::Fixed(Default::default());
    let cp = PrivacyProfile::UpstreamCompat;
    let ssrf = SsrfPolicy::new(cp, Some(false), false, 9091, &env)?;
    let mut udp = UdpTracker::default().with_ssrf(ssrf);
    let o = UdpOptions {
        family: FamilyPolicy::V4Only,
        profile: cp,
        proxied: false,
        now: Instant::now(),
    };
    let req = TrackerRequest::Scrape(vec![InfoHash::from_bytes([1; 20])]);
    let (tx, mut rng) = (UdpTx::channel().0, RngMode::Seeded(1));
    let addr = "127.0.0.1:6969".parse()?;
    let r = udp.begin(&tx, &mut rng, addr, req, o);
    assert!(matches!(r, Err(EngineError::PrivacyBlocked(_))));
    let tr5 = parse(br#"{"jsonrpc":"2.0","id":1,"error":{"code":3,"message":"e","data":{"error_string":"b","result":{"path":"r","size_bytes":-1,"total_size":-1}}}}"#)?;
    let tr4 = convert_jsonrpc(tr5, Style::Tr4)?;
    assert_eq!(tr4.pointer("/arguments/total_size"), Some(&(-1).into()));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn p0_2_17_18_19_21_36_39_41_move_prealloc_trackers_loc_rename_and_peer_view() -> TestResult {
    let env = Env::new("p02")?;
    let inc = env.root.join("inc");
    fs::create_dir_all(&inc)?;
    let cfg = format!(
        r#","incomplete_dir":{:?},"incomplete_dir_enabled":true,"rename_partial_files":true,"preallocation":2,"speed_limit_up":0,"speed_limit_up_enabled":true,"default_trackers":"https://def.example/announce\nudp://u.example:6969/announce","sequential_download":true"#,
        inc.to_string_lossy()
    );
    let engine = env.start(&cfg).await?;
    let h = engine.handle();
    let (a, b) = (pattern(10_000, 1), pattern(22_768, 2));
    let data1 = [a.as_slice(), b.as_slice()].concat();
    let t1 = env.torrent("bundle", &[("a.bin", a), ("b.bin", b)], PIECE, &[], &[])?;
    let f1 = vec![
        ("filename", path_value(&t1)),
        ("files_unwanted", arr(1.into())),
        ("paused", false.into()),
    ];
    let id1 = add(&h, f1).await?;
    serve(&mut open_peer(&h, &t1, data1).await?, 0).await?;
    let end = Instant::now() + Duration::from_secs(WAIT);
    let (da, db) = (
        env.download.join("bundle/a.bin"),
        env.download.join("bundle/b.bin.part"),
    );
    while !(da.exists() && db.exists()) {
        assert!(Instant::now() < end, "CompleteMove orphaned .part");
        sleep(Duration::from_millis(25)).await;
    }
    assert!(!inc.join("bundle/a.bin").exists() && !inc.join("bundle/b.bin.part").exists());
    assert_eq!(fs::metadata(&db)?.len(), 22_768);
    assert_eq!(field(&h, "sequential_download").await?, Value::Bool(true));
    assert!(tr_has(Some(&field(&h, "trackers").await?), "def.example"));
    let empty = env.root.join("empty");
    fs::create_dir_all(&empty)?;
    let ids = arr(id1.into());
    let (u_empty, mv) = (path_value(&empty), ("move", false.into()));
    let loc = obj([("ids", ids.clone()), ("location", u_empty), mv]);
    h.torrent_set_location(loc).await?;
    wait_field(&h, "status", WAIT, |v| !matches!(v.as_i64(), Some(1 | 2))).await?;
    assert_eq!(field(&h, "have_valid").await?.as_i64(), Some(0));
    assert_eq!(field(&h, "done_date").await?.as_i64(), Some(0));
    env.write(&empty, "bundle/a.bin", b"one")?;
    env.write(&empty, "bundle/b.bin.part", b"two")?;
    let (a_p, b_n) = ("bundle/a.bin".into(), "b.bin".into());
    let ren = obj([("ids", ids.clone()), ("path", a_p), ("name", b_n)]);
    assert!(h.torrent_rename_path(ren).await.is_err());
    assert!(empty.join("bundle/a.bin").exists() && empty.join("bundle/b.bin.part").exists());
    h.torrent_remove(obj([("ids", ids)])).await?;
    let d2 = pattern(PIECE as usize * 2, 7);
    let t2 = env.torrent("view.bin", &[("view.bin", d2.clone())], PIECE, &[], &[])?;
    addf(&h, &t2, false).await?;
    let mut peer = open_peer(&h, &t2, d2).await?;
    serve(&mut peer, 0).await?;
    let pz = i64::from(PIECE);
    wait_field(&h, "have_valid", WAIT, |v| v.as_i64() == Some(pz)).await?;
    let peers = field(&h, "peers").await?;
    let p0 = peers.get(0).ok_or("peer")?;
    let cn = p0.get("client_name").and_then(Value::as_str);
    assert_eq!(cn, Some("Transmission 4.1.4"));
    let rx = p0.get("bytes_to_client").and_then(Value::as_u64);
    assert!(rx >= Some(u64::from(PIECE)));
    serve(&mut peer, 1).await?;
    wait_field(&h, "percent_done", WAIT, |v| v.as_f64() == Some(1.0)).await?;
    shutdown(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn p1_07_10_17_20_26_34_magnet_restart_tcp_disabled_free_space_and_validation() -> TestResult
{
    let env = Env::new("mag")?;
    let l = TcpListener::bind("127.0.0.1:0").await?;
    let p = std::net::UdpSocket::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let cfg = format!(
        r#","peer_port":{p},"tcp_enabled":false,"utp_enabled":true,"scrape_paused_torrents_enabled":false,"default_trackers":"https://def.example/announce""#
    );
    let e1 = env.start(&cfg).await?;
    let sess = e1.handle().session_get(None).await?;
    assert_eq!(sess.get("tcp_enabled"), Some(&Value::Bool(false)));
    let fr = sess.get("download_dir_free_space").and_then(Value::as_i64);
    assert!(fr.is_some_and(|n| n > 0) && std::net::TcpStream::connect(("127.0.0.1", p)).is_err());
    let lp = l.local_addr()?.port();
    let m_url = format!("magnet:?xt=urn:btih:{H0}&tr=http://127.0.0.1:{lp}/announce");
    let m_add = vec![
        ("filename", m_url.into()),
        ("files_unwanted", arr(1.into())),
        ("priority_high", arr(0.into())),
        ("paused", false.into()),
    ];
    add(&e1.handle(), m_add).await?;
    assert!(accept_tr(&l).await?.contains("event=started"));
    let closing = e1.close(Duration::from_secs(WAIT));
    tokio::pin!(closing);
    loop {
        tokio::select! { _ = &mut closing => break, ok = accept_tr(&l) => { let _ = ok; } }
    }
    let e2 = env.start(&cfg).await?;
    let h = e2.handle();
    assert_eq!(h.load_torrents(false).await?, 1);
    assert!(accept_tr(&l).await?.contains("event=started"));
    let hashes = [sha1_digest(&[5u8; 100])];
    let mut pid = 0i64;
    for (name, is_private) in [("priv", true), ("pub", false)] {
        let path = env.root.join(format!("{name}.torrent"));
        let inp = MakemetaInput {
            name,
            files: &[("q.bin", 100)],
            piece_size: PIECE,
            piece_hashes: &hashes,
            is_private,
            ..Default::default()
        };
        fs::write(&path, makemeta(&inp)?)?;
        let id = addf(&h, &path, true).await?;
        pid = if is_private { id } else { pid };
    }
    for (n, k, v) in [
        (1, "bandwidth_priority", "high".into()),
        (2, "files_unwanted", arr("bad".into())),
    ] {
        let m: Value = format!("magnet:?xt=urn:btih:{n:040x}").into();
        assert!(h.torrent_add(obj([("filename", m), (k, v)])).await.is_err());
    }
    let bs = obj([
        ("ids", arr(pid.into())),
        ("bandwidth_priority", 9i64.into()),
    ]);
    assert!(h.torrent_set(bs).await.is_err());
    let req = TorrentGetReq {
        fields: vec!["trackers".into()],
        ..Default::default()
    };
    let r = h.torrent_get(req).await?.torrents;
    let has = |ptr| tr_has(r.pointer(ptr), "def.example");
    assert!(!has("/0/trackers") && !has("/1/trackers") && has("/2/trackers"));
    shutdown(e2).await;
    Ok(())
}
