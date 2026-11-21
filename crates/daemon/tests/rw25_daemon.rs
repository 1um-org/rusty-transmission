// RW-25 golden tests. Not translated from upstream. They pin the behaviour of transmission-daemon (settings dump,
// option table, pid file, SIGHUP reload, lock contention, shutdown) so the daemon rewrite can be checked against
// the 1:1 version. Linux only (the daemon uses signalfd).
#![cfg(target_os = "linux")]
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_transmission-daemon"))
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rw25-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn dump(cfg: &Path, extra: &[&str]) -> (i32, String, String) {
    let out = bin()
        .env("HOME", cfg)
        .env("XDG_DOWNLOAD_DIR", cfg.join("dl"))
        .args(["-d", "-g", cfg.to_str().unwrap()])
        .args(extra)
        .output()
        .unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

// Every option of the parse table maps to the same settings key/value as the 1:1 version.
#[test]
fn rw25_toggle_table_maps_to_settings() {
    let cfg = tmp("toggles");
    let table: &[(&[&str], &[&str])] = &[
        (
            &["-a", "10.0.0.*"],
            &[
                "\"rpc_whitelist\": \"10.0.0.*\"",
                "\"rpc_whitelist_enabled\": true",
            ],
        ),
        (&["-b"], &["\"blocklist_enabled\": true"]),
        (&["-B"], &["\"blocklist_enabled\": false"]),
        (
            &["-c", "/w"],
            &["\"watch_dir\": \"/w\"", "\"watch_dir_enabled\": true"],
        ),
        (&["-C"], &["\"watch_dir_enabled\": false"]),
        (
            &["--incomplete-dir", "/inc"],
            &[
                "\"incomplete_dir\": \"/inc\"",
                "\"incomplete_dir_enabled\": true",
            ],
        ),
        (
            &["--no-incomplete-dir"],
            &["\"incomplete_dir_enabled\": false"],
        ),
        (
            &["--default-trackers", "udp://t/a"],
            &["\"default_trackers\": \"udp://t/a\""],
        ),
        (
            &["--sequential-download"],
            &["\"sequential_download\": true"],
        ),
        (
            &["--no-sequential-download"],
            &["\"sequential_download\": false"],
        ),
        (&["-p", "12345"], &["\"rpc_port\": 12345"]),
        (&["-P", "23456"], &["\"peer_port\": 23456"]),
        (&["-t"], &["\"rpc_authentication_required\": true"]),
        (&["-T"], &["\"rpc_authentication_required\": false"]),
        (&["-u", "bob"], &["\"rpc_username\": \"bob\""]),
        (&["-v", "pw"], &["\"rpc_password\": \"pw\""]),
        (&["-w", "/dl2"], &["\"download_dir\": \"/dl2\""]),
        (&["-o"], &["\"dht_enabled\": true"]),
        (&["-O"], &["\"dht_enabled\": false"]),
        (&["-y"], &["\"lpd_enabled\": true"]),
        (&["-Y"], &["\"lpd_enabled\": false"]),
        (&["-m"], &["\"port_forwarding_enabled\": true"]),
        (&["-M"], &["\"port_forwarding_enabled\": false"]),
        (&["-L", "77"], &["\"peer_limit_global\": 77"]),
        (&["-l", "33"], &["\"peer_limit_per_torrent\": 33"]),
        (&["--paused"], &["\"start_paused\": true"]),
        (&["--encryption-required"], &["\"encryption\": 2"]),
        (&["--encryption-preferred"], &["\"encryption\": 1"]),
        (&["--encryption-tolerated"], &["\"encryption\": 0"]),
        (&["-i", "1.2.3.4"], &["\"bind_address_ipv4\": \"1.2.3.4\""]),
        (&["-I", "::1"], &["\"bind_address_ipv6\": \"::1\""]),
        (
            &["-r", "127.0.0.2"],
            &["\"rpc_bind_address\": \"127.0.0.2\""],
        ),
        (
            &["--global-seedratio", "2.5"],
            &["\"ratio_limit\": 2.5", "\"ratio_limit_enabled\": true"],
        ),
        (
            &["--no-global-seedratio"],
            &["\"ratio_limit_enabled\": false"],
        ),
        (&["-x", "/p.pid"], &["\"pidfile\": \"/p.pid\""]),
        (&["--log-level=trace"], &["\"message_level\": 6"]),
        (&["--log-error"], &["\"message_level\": 2"]),
        (&["--log-info"], &["\"message_level\": 4"]),
        (&["--log-debug"], &["\"message_level\": 5"]),
        (
            &["--preferred-transports", "utp,tcp"],
            &["\"preferred_transports\": [", "\"utp\"", "\"tcp\""],
        ),
        (&["--utp"], &["\"utp_enabled\": true"]),
        (&["--no-utp"], &["\"utp_enabled\": false"]),
        (&["-L", "-5"], &["\"peer_limit_global\": 200"]),
        (&["-p", "notanumber"], &["\"rpc_port\": 9091"]),
    ];
    for (args, expect) in table {
        let (code, out, err) = dump(&cfg, args);
        assert_eq!(code, 0, "args {args:?} stderr {err}");
        for e in *expect {
            assert!(out.contains(e), "args {args:?}: missing {e:?} in\n{out}");
        }
    }
    let _ = std::fs::remove_dir_all(&cfg);
}

#[test]
fn rw25_deprecation_and_bad_log_level_messages() {
    let cfg = tmp("msgs");
    let (_, _, err) = dump(&cfg, &["--log-error"]);
    assert!(
        err.contains("WARN: --log-error is deprecated. Use --log-level=error\n"),
        "{err}"
    );
    let (_, _, err) = dump(&cfg, &["--log-level=bogus"]);
    assert!(err.contains("Couldn't parse log level 'bogus'\n"), "{err}");
    let out = bin().arg("-V").output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("transmission-daemon "));
    let _ = std::fs::remove_dir_all(&cfg);
}

// Full `--dump-settings` output, byte for byte, with the config dir replaced by a placeholder.
#[test]
fn rw25_dump_settings_golden() {
    let cfg = tmp("golden");
    let (code, out, err) = dump(
        &cfg,
        &[
            "-p",
            "9999",
            "-u",
            "u",
            "-x",
            "/p.pid",
            "--paused",
            "--log-level=debug",
        ],
    );
    assert_eq!(code, 0, "{err}");
    let norm = out.replace(cfg.to_str().unwrap(), "<CFG>");
    let golden_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/rw25_dump_settings.json");
    if !golden_path.exists() {
        std::fs::write(&golden_path, &norm).unwrap();
    }
    let golden = std::fs::read_to_string(&golden_path).unwrap();
    assert_eq!(norm, golden);
    let _ = std::fs::remove_dir_all(&cfg);
}

/// Two distinct free ports: both probe listeners are held at once, so the kernel cannot hand out the same port twice
/// (same fix as rw31e_daemon.rs, round-293 finding: two sequential free_port() calls gave -p and -P the same port).
fn two_free_ports() -> (u16, u16) {
    let a = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let b = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    (
        a.local_addr().unwrap().port(),
        b.local_addr().unwrap().port(),
    )
}

struct Daemon {
    child: Child,
    out: PathBuf,
    err: PathBuf,
}

thread_local! {
    /// stderr files of the daemons this test thread started; `wait_for` prints them when it times out.
    static STDERR_FILES: std::cell::RefCell<Vec<PathBuf>> = const { std::cell::RefCell::new(Vec::new()) };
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
    STDERR_FILES.with(|f| f.borrow_mut().push(err.clone()));
    Daemon { child, out, err }
}

impl Daemon {
    fn stderr(&self) -> String {
        std::fs::read_to_string(&self.err).unwrap_or_default()
    }
    fn stdout(&self) -> String {
        std::fs::read_to_string(&self.out).unwrap_or_default()
    }
    fn signal(&self, sig: i32) {
        // SAFETY: kill() takes plain integers; the pid is our live child.
        assert_eq!(unsafe { libc::kill(self.child.id() as i32, sig) }, 0);
    }
    fn wait(&mut self, secs: u64) -> Option<i32> {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            if let Some(st) = self.child.try_wait().unwrap() {
                return st.code();
            }
            std::thread::sleep(Duration::from_millis(50));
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
        std::thread::sleep(Duration::from_millis(50));
    }
    let logs: String = STDERR_FILES.with(|f| {
        f.borrow()
            .iter()
            .map(|p| {
                format!(
                    "\n--- {} ---\n{}",
                    p.display(),
                    std::fs::read_to_string(p).unwrap_or_default()
                )
            })
            .collect()
    });
    panic!("timeout waiting for {what}{logs}");
}

// Pid file written at start and removed at shutdown; shutdown order is: save settings, close session, remove pid
// file; the stdout line is `Closing transmission session... done.`; SIGTERM exits 0.
#[test]
fn rw25_pidfile_and_shutdown_order() {
    let cfg = tmp("pid");
    std::fs::create_dir_all(cfg.join("conf")).unwrap();
    let pidfile = cfg.join("d.pid");
    let settings = cfg.join("conf/settings.json");
    let mut d = start(&cfg, "a", &["-x", pidfile.to_str().unwrap()]);
    wait_for(30, "pid file", || pidfile.exists());
    wait_for(30, "event loop", || d.stderr().contains("Saved pidfile"));
    let pid: u32 = std::fs::read_to_string(&pidfile)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert_eq!(pid, d.child.id());
    assert!(
        d.stderr().contains("Loading settings from '"),
        "{}",
        d.stderr()
    );
    assert!(
        d.stderr()
            .contains(&format!("Saved pidfile '{}'", pidfile.display())),
        "{}",
        d.stderr()
    );
    // the settings file is saved again at shutdown: remove it now and expect it back (save before close)
    wait_for(30, "settings saved", || settings.exists());
    std::fs::remove_file(&settings).unwrap();
    d.signal(libc::SIGTERM);
    assert_eq!(d.wait(30), Some(0), "{}", d.stderr());
    assert!(
        d.stdout()
            .contains("Closing transmission session... done.\n"),
        "{:?}",
        d.stdout()
    );
    assert!(settings.exists(), "settings.json not saved at shutdown");
    assert!(!pidfile.exists(), "pid file not removed");
    let _ = std::fs::remove_dir_all(&cfg);
}

#[test]
fn rw25_sigint_exits_zero() {
    let cfg = tmp("int");
    let mut d = start(&cfg, "a", &[]);
    wait_for(30, "start", || {
        d.stderr().contains("Loading settings from '")
    });
    std::thread::sleep(Duration::from_millis(500));
    d.signal(libc::SIGINT);
    assert_eq!(d.wait(30), Some(0), "{}", d.stderr());
    assert!(d
        .stdout()
        .contains("Closing transmission session... done.\n"));
    let _ = std::fs::remove_dir_all(&cfg);
}

#[test]
fn rw25_sighup_reloads_settings() {
    let cfg = tmp("hup");
    let mut d = start(&cfg, "a", &[]);
    wait_for(30, "start", || {
        d.stderr().contains("Loading settings from '")
    });
    std::thread::sleep(Duration::from_millis(500));
    d.signal(libc::SIGHUP);
    wait_for(30, "reload message", || {
        d.stderr().contains("Reloading settings from '")
    });
    assert!(
        d.child.try_wait().unwrap().is_none(),
        "daemon exited on SIGHUP"
    );
    d.signal(libc::SIGTERM);
    assert_eq!(d.wait(30), Some(0), "{}", d.stderr());
    assert!(d
        .stdout()
        .contains("Closing transmission session... done.\n"));
    let _ = std::fs::remove_dir_all(&cfg);
}

// A second daemon on a config dir that another process holds waits, then exits 1.
#[test]
fn rw25_lock_contended_start_exits_1() {
    let cfg = tmp("lock");
    let mut a = start(&cfg, "a", &[]);
    wait_for(30, "first daemon", || {
        a.stderr().contains("Loading settings from '")
    });
    let mut b = start(&cfg, "b", &[]);
    let code = b.wait(60);
    let berr = b.stderr();
    a.signal(libc::SIGTERM);
    assert_eq!(a.wait(30), Some(0));
    assert_eq!(code, Some(1), "{berr}");
    assert!(
        berr.contains("Waiting for another process to release '"),
        "{berr}"
    );
    assert!(
        berr.contains("Another process is already using '"),
        "{berr}"
    );
    let _ = std::fs::remove_dir_all(&cfg);
}
