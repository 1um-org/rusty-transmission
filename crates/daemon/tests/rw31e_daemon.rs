// RW-31e golden tests (C87). Not translated from upstream. They pin the daemon's signal and stop behaviour across the
// move from signalfd to signal-hook handlers in a mio Poll: RPC session-close, a session-close racing SIGTERM, a
// SIGTERM that arrives while the daemon still waits for the config-dir lock, SIGHUP log reopening, and the per-thread
// signal masks (main and every thread block HUP/INT/TERM; exactly one thread, `tr-signals`, does not). Real
// HUP/INT/TERM go only to `transmission-daemon` child processes, never to this test binary. Linux only (/proc).
#![cfg(target_os = "linux")]
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_transmission-daemon"))
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rw31e-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Ports handed out in this test process, and the probe sockets that keep them reserved (HK-48, after HK-35
/// `held_port` in libtransmission's rw31d_common.rs).
static HANDED_OUT: std::sync::Mutex<Vec<u16>> = std::sync::Mutex::new(Vec::new());
static HELD: std::sync::Mutex<Vec<i32>> = std::sync::Mutex::new(Vec::new());

/// A port no other test in this process was given, kept reserved until the process exits (HK-48). The probe is a
/// bound, never-listening SO_REUSEADDR socket on 0.0.0.0: while it lives, no process gets the port from bind(0) or an
/// outgoing connect (a parallel test's daemon cannot take it, and a stray request to it is refused, not answered by
/// another daemon), yet the daemon's own bind+listen still succeeds on Linux because it also sets SO_REUSEADDR (RPC
/// listener: rpc_conn.rs Listener::bind_tcp -> bind_socket(.., reuse = true); peer listener: net.rs
/// sys_make_listen_socket_reuseable) and the probe never listens. So the first bind cannot lose its port and the 5 s
/// retry (rpc_server.rs) is not entered. Holding to process exit is fine: a test process starts a few dozen daemons.
fn held_port() -> u16 {
    loop {
        // SAFETY: plain socket calls on an fd owned here; sockaddr_in is plain data and the sizes match.
        let (fd, port) = unsafe {
            let fd = libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0);
            assert!(fd >= 0);
            let one: libc::c_int = 1;
            assert_eq!(
                libc::setsockopt(
                    fd,
                    libc::SOL_SOCKET,
                    libc::SO_REUSEADDR,
                    &one as *const _ as *const libc::c_void,
                    std::mem::size_of::<libc::c_int>() as libc::socklen_t
                ),
                0
            );
            let mut sa: libc::sockaddr_in = std::mem::zeroed();
            sa.sin_family = libc::AF_INET as libc::sa_family_t;
            let len = std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t;
            assert_eq!(
                libc::bind(fd, &sa as *const _ as *const libc::sockaddr, len),
                0
            );
            let mut got = len;
            assert_eq!(
                libc::getsockname(fd, &mut sa as *mut _ as *mut libc::sockaddr, &mut got),
                0
            );
            (fd, u16::from_be(sa.sin_port))
        };
        let mut seen = HANDED_OUT.lock().unwrap_or_else(|e| e.into_inner());
        if !seen.contains(&port) {
            seen.push(port);
            HELD.lock().unwrap_or_else(|e| e.into_inner()).push(fd);
            return port;
        }
        // SAFETY: fd was opened above and is not stored anywhere.
        unsafe { libc::close(fd) };
    }
}

/// Two distinct ports, each held (round 293: two sequential free_port() calls gave -p and -P the same port; HK-48:
/// dropping the probes before the daemon bound let a parallel test's daemon or probe take the port).
fn two_free_ports() -> (u16, u16) {
    (held_port(), held_port())
}

struct Daemon {
    child: Child,
    out: PathBuf,
    err: PathBuf,
    rpc_port: u16,
}

impl Drop for Daemon {
    fn drop(&mut self) {
        // A daemon left running by a failed assertion must not outlive the test (SIGKILL, never a catchable signal).
        if let Ok(None) = self.child.try_wait() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

fn start(cfg: &Path, tag: &str, extra: &[&str]) -> Daemon {
    let out = cfg.join(format!("{tag}.stdout"));
    let err = cfg.join(format!("{tag}.stderr"));
    let (rpc_port, peer_port) = two_free_ports();
    let child = bin()
        .env("HOME", cfg)
        .args(["-f", "-g", cfg.join("conf").to_str().unwrap()])
        .args(["-p", &rpc_port.to_string(), "-P", &peer_port.to_string()])
        .args(["-O", "-Y", "-M", "-T", "--log-level=info"])
        .args(extra)
        .stdin(Stdio::null())
        .stdout(std::fs::File::create(&out).unwrap())
        .stderr(std::fs::File::create(&err).unwrap())
        .spawn()
        .unwrap();
    Daemon {
        child,
        out,
        err,
        rpc_port,
    }
}

impl Daemon {
    fn pid(&self) -> i32 {
        self.child.id() as i32
    }
    fn stderr(&self) -> String {
        std::fs::read_to_string(&self.err).unwrap_or_default()
    }
    fn stdout(&self) -> String {
        std::fs::read_to_string(&self.out).unwrap_or_default()
    }
    fn signal(&self, sig: i32) {
        // SAFETY: kill() takes plain integers; the pid is our live child.
        assert_eq!(unsafe { libc::kill(self.pid(), sig) }, 0);
    }
    fn wait(&mut self, secs: u64) -> Option<i32> {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            if let Some(st) = self.child.try_wait().unwrap() {
                return st.code();
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        None
    }
}

fn wait_for(secs: u64, what: &str, mut f: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end {
        if f() {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("timeout waiting for {what}");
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

/// The CSRF session id from a 409 answer; waits until the RPC server accepts connections. First waits until main has
/// written conf/settings.json. Kept as a harmless guard (D-10210..D-10213): since BUG-89 the RPC callback is set inside
/// tr_sessionInit, before the server answers, so a session-close can no longer be lost in a startup gap.
fn session_id(d: &Daemon, cfg: &Path) -> String {
    let port = d.rpc_port;
    let settings = cfg.join("conf").join("settings.json");
    let end = Instant::now() + Duration::from_secs(30);
    while !settings.exists() {
        assert!(
            Instant::now() < end,
            "settings.json not written within 30 s: {}",
            d.stderr()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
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
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("RPC server did not answer within 30 s: {}", d.stderr());
}

const SESSION_CLOSE: &str = "{\"method\":\"session-close\"}";

// RPC session-close (409, then with the session id) ends the daemon with exit 0 and the normal shutdown line.
#[test]
fn rw31e_rpc_session_close_exits_zero() {
    let cfg = tmp("rpc");
    let mut d = start(&cfg, "a", &[]);
    let sid = session_id(&d, &cfg);
    let (status, resp) = rpc_post(d.rpc_port, SESSION_CLOSE, Some(&sid));
    assert_eq!(status, 200, "{resp}");
    assert_eq!(d.wait(30), Some(0), "{}", d.stderr());
    assert!(
        d.stdout()
            .contains("Closing transmission session... done.\n"),
        "{:?}",
        d.stdout()
    );
    let _ = std::fs::remove_dir_all(&cfg);
}

/// `start` with the child pinned to one CPU (the lowest one this thread may run on), set in the child before exec.
fn start_pinned(cfg: &Path, tag: &str) -> Daemon {
    use std::os::unix::process::CommandExt;
    let out = cfg.join(format!("{tag}.stdout"));
    let err = cfg.join(format!("{tag}.stderr"));
    let (rpc_port, peer_port) = two_free_ports();
    // SAFETY: cpu_set_t is plain data (all-zero is the empty set); sched_getaffinity (pid 0: the calling thread) writes
    // at most its size into `allowed`; the CPU_* macros index below CPU_SETSIZE.
    let one: libc::cpu_set_t = unsafe {
        let mut allowed: libc::cpu_set_t = std::mem::zeroed();
        assert_eq!(
            libc::sched_getaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &mut allowed),
            0
        );
        let cpu = (0..libc::CPU_SETSIZE as usize)
            .find(|&c| libc::CPU_ISSET(c, &allowed))
            .expect("no allowed CPU");
        let mut one: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_SET(cpu, &mut one);
        one
    };
    let mut cmd = bin();
    cmd.env("HOME", cfg)
        .args(["-f", "-g", cfg.join("conf").to_str().unwrap()])
        .args(["-p", &rpc_port.to_string(), "-P", &peer_port.to_string()])
        .args(["-O", "-Y", "-M", "-T", "--log-level=info"])
        .stdin(Stdio::null())
        .stdout(std::fs::File::create(&out).unwrap())
        .stderr(std::fs::File::create(&err).unwrap());
    // SAFETY: the hook runs in the forked child before exec and only makes one async-signal-safe system call
    // (sched_setaffinity on the child itself) on a set copied into the closure.
    unsafe {
        cmd.pre_exec(move || {
            if libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &one) == 0 {
                Ok(())
            } else {
                Err(std::io::Error::last_os_error())
            }
        });
    }
    Daemon {
        child: cmd.spawn().unwrap(),
        out,
        err,
        rpc_port,
    }
}

// RW-31e session_close fix (GRPC close-http.0002, d163-*-close, GS u8-watch): the RPC session-close always gets its 200
// before the daemon exits 0. Before the fix the stop woke main at once and tr_sessionClose could drop the RPC server
// (evhttp_free) before the session thread wrote the buffered reply: 0 bytes. The daemon runs on one CPU, which makes the
// session thread's preemption after the wake (the loss window) likely. Rounds: 20, or RW31E_CLOSE_ROUNDS.
#[test]
fn rw31e_session_close_always_answers_200() {
    let rounds: usize = std::env::var("RW31E_CLOSE_ROUNDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20);
    let mut failed = Vec::new();
    for round in 0..rounds {
        let cfg = tmp(&format!("close{round}"));
        let mut d = start_pinned(&cfg, "a");
        let sid = session_id(&d, &cfg);
        let (status, resp) = rpc_post(d.rpc_port, SESSION_CLOSE, Some(&sid));
        let code = d.wait(30);
        if status != 200 || code != Some(0) {
            failed.push(format!(
                "round {round}: status {status} ({} bytes), exit {code:?}",
                resp.len()
            ));
        }
        let _ = std::fs::remove_dir_all(&cfg);
    }
    eprintln!(
        "rw31e_session_close_always_answers_200: {} of {rounds} rounds failed",
        failed.len()
    );
    assert!(
        failed.is_empty(),
        "{} of {rounds} rounds failed: {failed:#?}",
        failed.len()
    );
}

// RPC session-close (session thread) and SIGTERM (signal path) at the same time: the daemon exits 0 every round.
// Rounds: 10, or RW31E_RACE_ROUNDS (the hang loop uses 500).
#[test]
fn rw31e_session_close_racing_sigterm() {
    let rounds: usize = std::env::var("RW31E_RACE_ROUNDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(10);
    for round in 0..rounds {
        let cfg = tmp(&format!("race{round}"));
        let mut d = start(&cfg, "a", &[]);
        let sid = session_id(&d, &cfg);
        let port = d.rpc_port;
        let closer = std::thread::spawn(move || rpc_post(port, SESSION_CLOSE, Some(&sid)));
        // Alternate which side starts first; both land within a few milliseconds.
        if round % 2 == 1 {
            std::thread::sleep(Duration::from_millis(2));
        }
        d.signal(libc::SIGTERM);
        let code = d.wait(30);
        let _ = closer.join();
        assert_eq!(code, Some(0), "round {round}: {}", d.stderr());
        assert!(
            d.stdout()
                .contains("Closing transmission session... done.\n"),
            "round {round}: {:?}",
            d.stdout()
        );
        let _ = std::fs::remove_dir_all(&cfg);
    }
}

// A SIGTERM that arrives while the second daemon waits for the first one's config-dir lock is kept, and handled once
// the second daemon's loop runs: after the first daemon exits, the second starts, stops and exits 0.
#[test]
fn rw31e_sigterm_during_startup_is_handled_after_start() {
    let cfg = tmp("startup");
    let mut a = start(&cfg, "a", &[]);
    wait_for(30, "first daemon", || {
        a.stderr().contains("Loading settings from '")
    });
    let mut b = start(&cfg, "b", &[]);
    wait_for(30, "second daemon waits for the lock", || {
        b.stderr()
            .contains("Waiting for another process to release '")
    });
    b.signal(libc::SIGTERM);
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        b.child.try_wait().unwrap().is_none(),
        "SIGTERM ended the second daemon during the lock wait: {}",
        b.stderr()
    );
    a.signal(libc::SIGTERM);
    assert_eq!(a.wait(30), Some(0), "{}", a.stderr());
    assert_eq!(b.wait(30), Some(0), "{}", b.stderr());
    let berr = b.stderr();
    assert!(
        !berr.contains("Another process is already using '"),
        "{berr}"
    );
    assert!(
        b.stdout()
            .contains("Closing transmission session... done.\n"),
        "{:?}",
        b.stdout()
    );
    let _ = std::fs::remove_dir_all(&cfg);
}

// SIGHUP reopens the -e log file (log rotation): after a rename, the reload message lands in a new file at the path.
#[test]
fn rw31e_sighup_reopens_log_file() {
    let cfg = tmp("hup");
    let log = cfg.join("log");
    let rotated = cfg.join("log.1");
    let mut d = start(&cfg, "a", &["-e", log.to_str().unwrap()]);
    wait_for(30, "start in the log file", || {
        std::fs::read_to_string(&log)
            .unwrap_or_default()
            .contains("Loading settings from '")
    });
    std::thread::sleep(Duration::from_millis(500));
    std::fs::rename(&log, &rotated).unwrap();
    d.signal(libc::SIGHUP);
    wait_for(30, "reload message in the new log file", || {
        std::fs::read_to_string(&log)
            .unwrap_or_default()
            .contains("Reloading settings from '")
    });
    assert!(
        d.child.try_wait().unwrap().is_none(),
        "daemon exited on SIGHUP"
    );
    d.signal(libc::SIGTERM);
    assert_eq!(d.wait(30), Some(0), "{}", d.stderr());
    let _ = std::fs::remove_dir_all(&cfg);
}

const SIG_BITS: u64 =
    (1 << (libc::SIGHUP - 1)) | (1 << (libc::SIGINT - 1)) | (1 << (libc::SIGTERM - 1));

/// (tid, comm, SigBlk) of every task of `pid`; tasks that end while being read are skipped.
fn tasks(pid: i32) -> Vec<(i32, String, u64)> {
    let mut v = Vec::new();
    let Ok(dir) = std::fs::read_dir(format!("/proc/{pid}/task")) else {
        return v;
    };
    for e in dir.flatten() {
        let Ok(tid) = e.file_name().to_string_lossy().parse::<i32>() else {
            continue;
        };
        let Ok(status) = std::fs::read_to_string(e.path().join("status")) else {
            continue;
        };
        let Ok(comm) = std::fs::read_to_string(e.path().join("comm")) else {
            continue;
        };
        let Some(blk) = status.lines().find_map(|l| l.strip_prefix("SigBlk:")) else {
            continue;
        };
        v.push((
            tid,
            comm.trim().to_string(),
            u64::from_str_radix(blk.trim(), 16).unwrap(),
        ));
    }
    v
}

/// Checks one sample: main blocks HUP/INT/TERM, exactly one task named `tr-signals` blocks none, every other blocks all.
fn check_masks(pid: i32, sample: &[(i32, String, u64)], when: &str) {
    let main = sample
        .iter()
        .find(|t| t.0 == pid)
        .unwrap_or_else(|| panic!("{when}: no main task in {sample:?}"));
    assert_eq!(
        main.2 & SIG_BITS,
        SIG_BITS,
        "{when}: main does not block HUP/INT/TERM: {sample:?}"
    );
    let sig: Vec<_> = sample.iter().filter(|t| t.1 == "tr-signals").collect();
    assert_eq!(
        sig.len(),
        1,
        "{when}: expected exactly one tr-signals task: {sample:?}"
    );
    assert_eq!(
        sig[0].2 & SIG_BITS,
        0,
        "{when}: tr-signals blocks a signal: {sample:?}"
    );
    for t in sample.iter().filter(|t| t.1 != "tr-signals") {
        assert_eq!(
            t.2 & SIG_BITS,
            SIG_BITS,
            "{when}: task {} ({}) does not block HUP/INT/TERM: {sample:?}",
            t.0,
            t.1
        );
    }
}

// Per-thread masks (design 2.3). Phase 1: no watch dir, no torrents, 10 samples 100 ms apart. Phase 2: a watch dir, a
// torrent whose 64 MiB of data is present, and `torrent-added-verify-mode: "full"`, so the add queues a full verify
// and the verify thread starts (a complete new torrent is a "new seed": with the default "fast" mode no verify runs,
// torrent.cc:876-885). Samples from the drop until 2 s after the `.added` rename and until a task beyond the baseline
// (the verify thread) was seen; the test fails if none is seen within 60 s. Every sampled task is checked.
#[test]
fn rw31e_signal_mask_per_thread() {
    let cfg = tmp("mask");
    let pidfile = cfg.join("d.pid");
    let mut d = start(&cfg, "a", &["-x", pidfile.to_str().unwrap()]);
    wait_for(30, "pid file", || d.stderr().contains("Saved pidfile"));
    std::thread::sleep(Duration::from_secs(2));
    for i in 0..10 {
        check_masks(d.pid(), &tasks(d.pid()), &format!("phase 1 sample {i}"));
        std::thread::sleep(Duration::from_millis(100));
    }
    d.signal(libc::SIGTERM);
    assert_eq!(d.wait(30), Some(0), "{}", d.stderr());

    // Phase 2.
    let watch = cfg.join("watch");
    let data = cfg.join("data");
    std::fs::create_dir_all(&watch).unwrap();
    std::fs::create_dir_all(&data).unwrap();
    let payload = data.join("payload.bin");
    {
        let mut f = std::fs::File::create(&payload).unwrap();
        let chunk: Vec<u8> = (0..1u32 << 20)
            .map(|i| (i.wrapping_mul(2654435761) >> 13) as u8)
            .collect();
        for _ in 0..64 {
            f.write_all(&chunk).unwrap();
        }
    }
    // Full verify of added torrents. Phase 1 saved settings.json at exit: its "fast" value becomes "full" (or the key is
    // added when the file lacks it); the daemon reads the file at start.
    let settings = cfg.join("conf").join("settings.json");
    let json = std::fs::read_to_string(&settings).unwrap();
    let key = "\"torrent-added-verify-mode\"";
    let json = match json.find(key) {
        Some(k) => {
            let v = k
                + key.len()
                + json[k + key.len()..]
                    .find("\"fast\"")
                    .unwrap_or_else(|| panic!("{key} is not \"fast\": {json}"));
            assert_eq!(
                json[k + key.len()..v].trim(),
                ":",
                "{key} is not \"fast\": {json}"
            );
            format!("{}\"full\"{}", &json[..v], &json[v + "\"fast\"".len()..])
        }
        None => {
            let open = json.find('{').expect("settings.json has no object");
            format!(
                "{}{{\n    {key}: \"full\",{}",
                &json[..open],
                &json[open + 1..]
            )
        }
    };
    std::fs::write(&settings, json).unwrap();
    let staged = cfg.join("t.torrent");
    {
        let mut builder = libtransmission::makemeta::tr_metainfo_builder::new(
            payload.to_str().unwrap().as_bytes(),
        );
        let err = builder.make_checksums().get();
        assert!(!err.operator_bool(), "make_checksums failed");
        assert!(
            builder.save(staged.to_str().unwrap().as_bytes(), None),
            "save failed"
        );
    }
    let mut d = start(
        &cfg,
        "b",
        &[
            "-x",
            pidfile.to_str().unwrap(),
            "-c",
            watch.to_str().unwrap(),
            "-w",
            data.to_str().unwrap(),
        ],
    );
    wait_for(30, "pid file", || d.stderr().contains("Saved pidfile"));
    std::thread::sleep(Duration::from_secs(1));
    let baseline = tasks(d.pid()).len();
    check_masks(d.pid(), &tasks(d.pid()), "phase 2 before the drop");
    std::fs::rename(&staged, watch.join("t.torrent")).unwrap();
    let added = watch.join("t.torrent.added");
    let mut max_tasks = baseline;
    let mut samples = 0;
    let mut after: Option<Instant> = None;
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        let s = tasks(d.pid());
        max_tasks = max_tasks.max(s.len());
        check_masks(d.pid(), &s, &format!("phase 2 sample {samples}"));
        samples += 1;
        if after.is_none() && added.exists() {
            after = Some(Instant::now());
        }
        if max_tasks > baseline && after.is_some_and(|t| t.elapsed() > Duration::from_secs(2)) {
            break;
        }
        assert!(
            Instant::now() < end,
            "within 60 s: .added rename seen {}, tasks baseline {baseline}, max {max_tasks} (the verify thread was never sampled): {}",
            after.is_some(),
            d.stderr()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    eprintln!("rw31e_signal_mask_per_thread phase 2: {samples} samples, tasks baseline {baseline}, max {max_tasks} (more than baseline: the verify thread was sampled)");
    assert!(max_tasks > baseline);
    d.signal(libc::SIGTERM);
    assert_eq!(d.wait(30), Some(0), "{}", d.stderr());
    let _ = std::fs::remove_dir_all(&cfg);
}
