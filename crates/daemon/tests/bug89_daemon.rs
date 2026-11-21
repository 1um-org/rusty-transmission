// The hook this test drives (`bug89_test_gap` in daemon.rs) exists only in debug builds, so the whole file is debug-only.
#![cfg(debug_assertions)]
// BUG-89 regression test (B95, D-19047). Not translated from upstream. The RPC server starts inside tr_sessionInit; the
// daemon used to register its RPC callback only after tr_sessionInit returned, so a session-close answered in that gap
// got 200 and was ignored (the daemon kept running). The debug-build hook TR_DAEMON_BUG89_GAP_MS (daemon.rs,
// `bug89_test_gap`, cfg(debug_assertions)) holds main for that many ms right after tr_sessionInit returns, before
// settings.json is written, so the request below lands in the gap every time.
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Daemon {
    child: Child,
    err: PathBuf,
}

impl Drop for Daemon {
    fn drop(&mut self) {
        // A daemon left running by a failed assertion must not outlive the test (SIGKILL).
        if let Ok(None) = self.child.try_wait() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// Two distinct free ports: both probe listeners are held at once, so the kernel cannot hand out the same port twice
/// (same fix as rw25_daemon.rs, HK-31: two sequential free_port() calls could give -p and -P the same port).
fn two_free_ports() -> (u16, u16) {
    let a = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let b = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    (
        a.local_addr().unwrap().port(),
        b.local_addr().unwrap().port(),
    )
}

/// One HTTP/1.1 POST to the RPC endpoint. Returns (status, raw response); (0, "") when the connection fails.
fn rpc_post(port: u16, body: &str, session_id: Option<&str>) -> (u16, String) {
    let Ok(mut s) = std::net::TcpStream::connect(("127.0.0.1", port)) else {
        return (0, String::new());
    };
    s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    let sid = session_id
        .map(|id| format!("X-Transmission-Session-Id: {id}\r\n"))
        .unwrap_or_default();
    let req = format!(
        "POST /transmission/rpc HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{sid}\r\n{body}",
        body.len()
    );
    if s.write_all(req.as_bytes()).is_err() {
        return (0, String::new());
    }
    let mut resp = Vec::new();
    let _ = s.read_to_end(&mut resp);
    let resp = String::from_utf8_lossy(&resp).into_owned();
    let status = resp
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    (status, resp)
}

/// The CSRF session id from the first 409 answer (no wait for settings.json: the point is to be early).
fn session_id(d: &Daemon, port: u16) -> String {
    let end = Instant::now() + Duration::from_secs(30);
    while Instant::now() < end {
        let (status, resp) = rpc_post(port, "{\"method\":\"session-get\"}", None);
        if status == 409 {
            for line in resp.lines() {
                if let Some((k, v)) = line.split_once(':') {
                    if k.trim().eq_ignore_ascii_case("X-Transmission-Session-Id") {
                        return v.trim().to_string();
                    }
                }
            }
            panic!("409 without a session id: {resp}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!(
        "RPC server did not answer within 30 s: {}",
        std::fs::read_to_string(&d.err).unwrap_or_default()
    );
}

fn wait_exit(d: &mut Daemon, secs: u64) -> Option<i32> {
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end {
        if let Some(st) = d.child.try_wait().unwrap() {
            return st.code();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bug89-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn start(cfg: &Path, rpc_port: u16, peer_port: u16, gap_ms: u64) -> Daemon {
    let err = cfg.join("daemon.stderr");
    let child = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"))
        .env("HOME", cfg)
        .env("TR_DAEMON_BUG89_GAP_MS", gap_ms.to_string())
        .args(["-f", "-g", cfg.join("conf").to_str().unwrap()])
        .args(["-p", &rpc_port.to_string(), "-P", &peer_port.to_string()])
        .args(["-O", "-Y", "-M", "-T", "--log-level=info"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(std::fs::File::create(&err).unwrap())
        .spawn()
        .unwrap();
    Daemon { child, err }
}

// A session-close answered while main is still between tr_sessionInit and the end of start-up must stop the daemon.
#[cfg(debug_assertions)]
#[test]
fn bug89_session_close_in_startup_gap_stops_daemon() {
    let cfg = tmp("gap");
    let (rpc_port, peer_port) = two_free_ports();
    let mut d = start(&cfg, rpc_port, peer_port, 4000);
    let settings = cfg.join("conf").join("settings.json");
    let sid = session_id(&d, rpc_port);
    let (status, resp) = rpc_post(rpc_port, "{\"method\":\"session-close\"}", Some(&sid));
    assert_eq!(status, 200, "{resp}");
    // settings.json is written only after the gap: its absence proves the request was answered inside it.
    assert!(
        !settings.exists(),
        "the session-close was not sent in the start-up gap (is the debug hook present?)"
    );
    let code = wait_exit(&mut d, 20);
    let stderr = std::fs::read_to_string(&d.err).unwrap_or_default();
    assert_eq!(
        code,
        Some(0),
        "session-close answered 200 in the start-up gap did not stop the daemon within 20 s: {stderr}"
    );
    let _ = std::fs::remove_dir_all(&cfg);
}
