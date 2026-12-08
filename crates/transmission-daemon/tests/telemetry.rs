#![forbid(unsafe_code)]

pub mod common;

use std::fs;
use std::io::{Read as _, Write as _};
use std::net::{IpAddr, Ipv4Addr, TcpListener, TcpStream};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta};

use common::{Daemon, TestResult, bind_test_listener};
use telemetry_support::schema::assert_schema_v1;
use telemetry_support::{
    BASIC, PASS, assert_no_pii, auth_settings, cli, n, rpc, snapshot, telemetry,
};

pub mod telemetry_support;

const NAME: &str = "pii-secret-torrent-9f3a";
const SUBDIR: &str = "pii-secret-dir-7c2e";
const LOOPBACK: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
#[rustfmt::skip]
const NONZERO: [&str; 10] = [
    "/meta/captured_unix_s", "/meta/torrents_total", "/process/open_files_misses", "/rpc/by_method",
    "/process/open_files_peak", "/reactor_disk/verify_completed", "/reactor_disk/disk_jobs_by_kind",
    "/reactor_disk/verify_bytes_hashed", "/rpc/requests_total", "/rpc/http_status",
];

#[test]
fn cli_exports_pure_json_over_tcp_and_unix_without_config_writes() -> TestResult {
    let tcp = Daemon::start("tm-cli-tcp", &auth_settings(0), false)?;
    let unix = Daemon::start("tm-cli-unix", &json!({}), true)?;
    for (d, auth) in [(&tcp, Some(BASIC)), (&unix, None)] {
        std::thread::sleep(Duration::from_millis(300));
        let before = snapshot(&d.directory)?;
        let (raw, http) = telemetry(d, auth)?;
        assert_schema_v1(&http)?;
        assert_no_pii(&raw, &[PASS, "127.0.0.1"]);
        let exported = cli(d, auth.is_some())?;
        assert_schema_v1(&exported)?;
        assert!(
            snapshot(&d.directory)? == before,
            "config bytes/metadata changed"
        );
    }
    Ok(())
}

/// Serves one announce; returns the `port=` the announcing client advertised.
fn serve(mut s: TcpStream, peer: Option<[u8; 6]>) -> TestResult<Option<u16>> {
    s.set_nonblocking(false)?;
    s.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut buf = [0u8; 4096];
    let len = s.read(&mut buf)?;
    let req = String::from_utf8_lossy(buf.get(..len).unwrap_or_default());
    let line = req.lines().next().unwrap_or_default();
    let seeding = line.contains("left=0&") || line.contains("left=0 ");
    let peers: &[u8] = match peer {
        Some(ref bytes) if !seeding => bytes,
        _ => &[],
    };
    let port = line
        .split("port=")
        .nth(1)
        .and_then(|t| t.split(['&', ' ']).next());
    let mut body = format!("d8:intervali1800e5:peers{}:", peers.len()).into_bytes();
    body.extend_from_slice(peers);
    body.push(b'e');
    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
    s.write_all(head.as_bytes())?;
    s.write_all(&body)?;
    Ok(port.and_then(|p| p.parse().ok()))
}

/// Answers pending announces; the first announce (the seeder's) fixes the advertised peer.
fn pump(listener: &TcpListener, peer: &mut Option<[u8; 6]>) {
    while let Ok((stream, _)) = listener.accept() {
        if let Ok(Some(port)) = serve(stream, *peer)
            && peer.is_none()
        {
            let [hi, lo] = port.to_be_bytes();
            *peer = Some([127, 0, 0, 1, hi, lo]);
        }
    }
}

fn wait_for(what: &str, mut ready: impl FnMut() -> TestResult<bool>) -> TestResult {
    let deadline = Instant::now() + Duration::from_secs(40);
    while !ready()? {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

fn add_and_hash(d: &Daemon, auth: Option<&str>, meta: &[u8]) -> TestResult<String> {
    let dir = d.directory.join(SUBDIR);
    let file = d.directory.join("t.torrent");
    fs::write(&file, meta)?;
    let params = json!({"filename": file, "download_dir": dir});
    let v = rpc(d, auth, "torrent_add", &params)?;
    let hash = v.pointer("/result/torrent_added/hash_string");
    Ok(hash.and_then(Value::as_str).ok_or("no hash")?.to_owned())
}

fn done(d: &Daemon, auth: Option<&str>) -> TestResult<bool> {
    let v = rpc(d, auth, "torrent_get", &json!({"fields":["percent_done"]}))?;
    let pct = v.pointer("/result/torrents/0/percent_done");
    Ok(pct.and_then(Value::as_f64).is_some_and(|p| p >= 1.0))
}

#[test]
fn real_transfer_increments_counters_and_leaks_no_pii() -> TestResult {
    let data: Vec<u8> = (0..65_536u32).map(|i| (i % 251) as u8).collect();
    let tracker = bind_test_listener(LOOPBACK)?;
    tracker.set_nonblocking(true)?;
    let mut list = AnnounceList::new();
    list.add(
        &format!("http://127.0.0.1:{}/announce", tracker.local_addr()?.port()),
        0,
    );
    let hashes: Vec<[u8; 20]> = data.chunks(16_384).map(sha1_digest).collect();
    let meta = makemeta(&MakemetaInput {
        name: NAME,
        files: &[(NAME, data.len() as u64)],
        piece_size: 16_384,
        piece_hashes: &hashes,
        announce_list: Some(&list),
        ..MakemetaInput::default()
    })?;
    // Ephemeral listen port: the seeder binds first; its own announce reveals the real port.
    let seeder = Daemon::start("tm-seed", &auth_settings(0), false)?;
    fs::create_dir(seeder.directory.join(SUBDIR))?;
    fs::write(seeder.directory.join(SUBDIR).join(NAME), &data)?;
    let a = Some(BASIC);
    let mut peer = None;
    let hash = add_and_hash(&seeder, a, &meta)?;
    wait_for("seeder verify", || {
        pump(&tracker, &mut peer);
        done(&seeder, a)
    })?;
    wait_for("seeder announce", || {
        pump(&tracker, &mut peer);
        Ok(peer.is_some())
    })?;
    let leech = Daemon::start("tm-leech", &json!({}), false)?;
    add_and_hash(&leech, None, &meta)?;
    wait_for("leecher download", || {
        pump(&tracker, &mut peer);
        done(&leech, None)
    })?;
    let file = leech.directory.join(SUBDIR).join(NAME);
    wait_for("payload on disk", || {
        Ok(fs::read(&file).is_ok_and(|got| got == data))
    })?;
    let mut seen = (String::new(), Value::Null);
    wait_for("seeder upload counters", || {
        seen = telemetry(&seeder, a)?;
        Ok(n(&seen.1, "/swarm/uploaded_bytes") > 0 && n(&seen.1, "/transport/peers_peak") > 0)
    })?;
    let (raw, s) = seen;
    assert_schema_v1(&s)?;
    assert_no_pii(&raw, &[NAME, &hash, SUBDIR, PASS, "127.0.0.1"]);
    let linux = if cfg!(target_os = "linux") {
        "/process/rss_kib_now /process/fds_now /process/threads_now"
    } else {
        ""
    };
    for ptr in NONZERO.into_iter().chain(linux.split_whitespace()) {
        assert!(n(&s, ptr) > 0, "{ptr} must be non-zero: {s}");
    }
    assert!(n(&s, "/meta/torrents_active") + n(&s, "/meta/torrents_seeding") >= 1);
    let (raw, l) = telemetry(&leech, None)?;
    assert_schema_v1(&l)?;
    assert_no_pii(&raw, &[NAME, &hash, SUBDIR, "127.0.0.1"]);
    assert!(n(&l, "/swarm/downloaded_bytes") > 0 && n(&l, "/transport/peers_peak") > 0);
    Ok(())
}
