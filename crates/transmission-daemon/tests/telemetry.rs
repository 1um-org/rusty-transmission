#![forbid(unsafe_code)]

pub mod common;

use std::io::{Read as _, Write as _};
use std::net::{IpAddr, Ipv4Addr, TcpListener, TcpStream};
use std::process::Command;
use std::time::{Duration, Instant};
use std::{collections::BTreeSet, fs, path::Path};

use serde_json::{Value, json};
use tr_codec::crypto::{sha1_digest, ssha1::hash_with_salt};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta};

use common::{Daemon, Response, SESSION_ID, TestResult, bind_test_listener};

const PATH: &str = "/transmission/telemetry";
const PASS: &str = "pii-secret-pass-8b4d";
const NAME: &str = "pii-secret-torrent-9f3a";
const SUBDIR: &str = "pii-secret-dir-7c2e";
const SECTIONS: &str = "meta process reactor_disk transport swarm discovery network_privacy rpc";
const LOOPBACK: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
#[rustfmt::skip]
const NONZERO: [&str; 10] = [
    "/meta/captured_unix_s", "/meta/torrents_total", "/process/open_files_misses", "/rpc/by_method",
    "/process/open_files_peak", "/reactor_disk/verify_completed", "/reactor_disk/disk_jobs_by_kind",
    "/reactor_disk/verify_bytes_hashed", "/rpc/requests_total", "/rpc/http_status",
];
const BASIC: &str = "Basic dXNlcjpwaWktc2VjcmV0LXBhc3MtOGI0ZA==";

fn auth_settings(peer_port: u16) -> Value {
    json!({
        "rpc_authentication_required": true, "rpc_username": "user", "peer_port": peer_port,
        "rpc_password": hash_with_salt(PASS, "testSalt"),
    })
}

type Creds<'a> = (Option<&'a str>, Option<&'a str>);

fn send(
    d: &Daemon,
    m: &str,
    path: &str,
    host: &str,
    c: Creds,
    body: &[u8],
) -> TestResult<Response> {
    let mut h = Vec::new();
    h.extend(c.0.map(|a| ("Authorization", a)));
    h.extend(c.1.map(|t| (SESSION_ID, t)));
    d.endpoint.request(m, path, host, &h, body)
}

fn get(d: &Daemon, host: &str, auth: Option<&str>, token: Option<&str>) -> TestResult<Response> {
    send(d, "GET", PATH, host, (auth, token), b"")
}

fn csrf(r: &Response) -> TestResult<String> {
    assert_eq!(r.status, 409);
    Ok(r.header(SESSION_ID).ok_or("missing session id")?.to_owned())
}

fn ok_json(r: &Response) -> TestResult<(String, Value)> {
    assert_eq!(r.status, 200);
    let ctype = r.header("content-type").unwrap_or_default();
    assert!(ctype.starts_with("application/json"), "{ctype}");
    Ok((String::from_utf8(r.body.clone())?, r.json()?))
}

fn telemetry(d: &Daemon, auth: Option<&str>) -> TestResult<(String, Value)> {
    let token = csrf(&get(d, "localhost", auth, None)?)?;
    ok_json(&get(d, "localhost", auth, Some(&token))?)
}

fn rpc(d: &Daemon, auth: Option<&str>, method: &str, params: &Value) -> TestResult<Value> {
    let post = |token, body: &[u8]| send(d, "POST", common::RPC, "localhost", (auth, token), body);
    let token = csrf(&post(None, b"")?)?;
    let body = json!({"jsonrpc":"2.0","id":1,"method":method,"params":params});
    let r = post(Some(&token), &serde_json::to_vec(&body)?)?;
    assert_eq!(r.status, 200);
    let v = r.json()?;
    assert!(v.get("error").is_none(), "{method}: {v}");
    Ok(v)
}

fn files_under(dir: &Path) -> TestResult<BTreeSet<String>> {
    let (mut out, mut stack) = (BTreeSet::new(), vec![dir.to_path_buf()]);
    while let Some(cur) = stack.pop() {
        for entry in fs::read_dir(&cur)? {
            let path = entry?.path();
            out.insert(path.strip_prefix(dir)?.display().to_string());
            stack.extend(path.is_dir().then_some(path));
        }
    }
    Ok(out)
}

fn n(v: &Value, ptr: &str) -> u64 {
    match v.pointer(ptr) {
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_u64).sum(),
        other => other.and_then(Value::as_u64).unwrap_or(0),
    }
}

fn assert_sections(v: &Value) {
    assert_eq!(n(v, "/meta/schema_version"), 1);
    for s in SECTIONS.split(' ') {
        assert!(v.get(s).is_some_and(Value::is_object), "missing {s}");
    }
}

fn assert_leaves(v: &Value, path: &str) {
    match v {
        Value::Object(m) => m
            .iter()
            .for_each(|(k, c)| assert_leaves(c, &format!("{path}/{k}"))),
        Value::Array(a) => assert!(a.iter().all(Value::is_u64), "{path}"),
        Value::String(s) => {
            let ok = path == "/meta/privacy_profile"
                && ["upstream_compat", "vpn_strict"].contains(&s.as_str());
            assert!(ok, "string leaf {path}");
        }
        other => assert!(other.is_u64(), "non-u64 leaf {path}: {other}"),
    }
}

fn assert_no_pii(raw: &str, sentinels: &[&str]) {
    let hay = raw.to_ascii_lowercase();
    let leaked = sentinels
        .iter()
        .find(|s| hay.contains(&s.to_ascii_lowercase()));
    assert!(leaked.is_none(), "PII leaked: {leaked:?}");
}

fn cli(d: &Daemon, auth: bool) -> TestResult<Value> {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"));
    cmd.env_clear()
        .args(["--telemetry", "-g"])
        .arg(&d.directory);
    if auth {
        cmd.env("TR_AUTH", format!("user:{PASS}"));
    }
    let out = cmd.output()?;
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{err}");
    Ok(serde_json::from_slice(&out.stdout)?)
}

#[test]
fn gate_enforces_csrf_auth_ip_and_host_on_telemetry() -> TestResult {
    let hosts = json!({"rpc_host_whitelist_enabled":true,"rpc_host_whitelist":"ok.example"});
    let d = Daemon::start("tm-csrf-host", &hosts, false)?;
    assert_eq!(get(&d, "bad.example", None, None)?.status, 421);
    let token = csrf(&get(&d, "ok.example", None, None)?)?;
    assert_sections(&ok_json(&get(&d, "ok.example", None, Some(&token))?)?.1);

    let acl = json!({"rpc_whitelist_enabled":true,"rpc_whitelist":"192.0.2.5"});
    let ip = Daemon::start("tm-ip", &acl, false)?;
    assert_eq!(get(&ip, "localhost", None, None)?.status, 403);

    let auth = Daemon::start("tm-auth", &auth_settings(0), false)?;
    assert_eq!(get(&auth, "localhost", None, None)?.status, 401);
    assert_sections(&telemetry(&auth, Some(BASIC))?.1);
    Ok(())
}

#[test]
fn cli_exports_pure_json_over_tcp_and_unix_without_config_writes() -> TestResult {
    let tcp = Daemon::start("tm-cli-tcp", &auth_settings(0), false)?;
    let unix = Daemon::start("tm-cli-unix", &json!({}), true)?;
    for (d, auth) in [(&tcp, Some(BASIC)), (&unix, None)] {
        std::thread::sleep(Duration::from_millis(300));
        let before = files_under(&d.directory)?;
        let (raw, http) = telemetry(d, auth)?;
        assert_sections(&http);
        assert_no_pii(&raw, &[PASS, "127.0.0.1"]);
        let exported = cli(d, auth.is_some())?;
        assert_sections(&exported);
        assert_leaves(&exported, "");
        assert!(files_under(&d.directory)? == before, "config dir changed");
    }
    Ok(())
}

fn serve(mut s: TcpStream, peer: [u8; 6]) -> TestResult {
    s.set_nonblocking(false)?;
    s.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut buf = [0u8; 4096];
    let len = s.read(&mut buf)?;
    let req = String::from_utf8_lossy(buf.get(..len).unwrap_or_default());
    let line = req.lines().next().unwrap_or_default();
    let seeding = line.contains("left=0&") || line.contains("left=0 ");
    let peers: &[u8] = if seeding { &[] } else { &peer };
    let mut body = format!("d8:intervali1800e5:peers{}:", peers.len()).into_bytes();
    body.extend_from_slice(peers);
    body.push(b'e');
    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
    s.write_all(head.as_bytes())?;
    Ok(s.write_all(&body)?)
}

fn pump(listener: &TcpListener, peer: [u8; 6]) {
    while let Ok((stream, _)) = listener.accept() {
        drop(serve(stream, peer));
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
    let seed_sock = bind_test_listener(LOOPBACK)?;
    let tracker = bind_test_listener(LOOPBACK)?;
    tracker.set_nonblocking(true)?;
    let [hi, lo] = seed_sock.local_addr()?.port().to_be_bytes();
    let (port, peer) = (u16::from_be_bytes([hi, lo]), [127, 0, 0, 1, hi, lo]);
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
    drop(seed_sock);
    let seeder = Daemon::start("tm-seed", &auth_settings(port), false)?;
    fs::create_dir(seeder.directory.join(SUBDIR))?;
    fs::write(seeder.directory.join(SUBDIR).join(NAME), &data)?;
    let a = Some(BASIC);
    let hash = add_and_hash(&seeder, a, &meta)?;
    wait_for("seeder verify", || {
        pump(&tracker, peer);
        done(&seeder, a)
    })?;
    let leech = Daemon::start("tm-leech", &json!({}), false)?;
    add_and_hash(&leech, None, &meta)?;
    wait_for("leecher download", || {
        pump(&tracker, peer);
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
    assert_sections(&s);
    assert_leaves(&s, "");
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
    assert_leaves(&l, "");
    assert_no_pii(&raw, &[NAME, &hash, SUBDIR, "127.0.0.1"]);
    assert!(n(&l, "/swarm/downloaded_bytes") > 0 && n(&l, "/transport/peers_peak") > 0);
    Ok(())
}
