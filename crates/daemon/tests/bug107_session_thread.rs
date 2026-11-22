// BUG-107 (A106) regression tests. Not translated from upstream. The daemon's main thread used to reach into session state
// on its own thread: the SIGHUP blocklist reload (G1), tr_sessionSaveSettings (G2, which also reads the bandwidth groups),
// tr_sessionConfigDirIsContended (S1) and the watch-dir add's ctor (G3). Each entry now runs on the session thread and the
// daemon waits. The deterministic pattern: park the session thread in a queued closure; an entry that runs on the session
// thread cannot finish while it is parked (it finishes after the release), an entry that runs on the caller's thread
// finishes during the park (the base behaviour, which these tests fail). `bug107_g1_reload_stress_vs_reader` is the
// probabilistic companion for ASan: a session-thread reader of the rule list against a stream of reloads; it has no
// deterministic assertion of its own (the base can report a use after free under ASan, the head cannot).
// Linux only (the daemon crate is).
#![cfg(target_os = "linux")]
// The TR_KEY_* quark constants (quark.rs) are a chain of `previous + 1` consts, so evaluating one needs a query stack as deep
// as its position in the chain (about 258 levels at TR_KEY_rpc_enabled); that overflows the default limit of 128 and the
// compiler's own suggestion of 256. 512 is the next step and compiles.
#![recursion_limit = "512"]
use daemon::daemon::{on_file_added, SessionRef, SessionThreadRefused};
use libtransmission::quark::*;
use libtransmission::session::*;
use libtransmission::variant::*;
use libtransmission::watchdir::Watchdir__Action;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

/// A one-file, one-piece torrent: valid metainfo, no tracker.
const TORRENT: &[u8] =
    b"d4:infod6:lengthi1e4:name1:a12:piece lengthi16384e6:pieces20:AAAAAAAAAAAAAAAAAAAAee";

/// How long an entry is given to finish while the session thread is parked.
const PARK: Duration = Duration::from_millis(700);
/// An upper bound for "returns at once" and for the wait after the release.
const LONG: Duration = Duration::from_secs(20);

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bug107-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

struct Fixture {
    session: *mut tr_session,
    cfg: PathBuf,
}

impl Fixture {
    fn new(tag: &str) -> Fixture {
        let cfg = tmp(tag);
        let mut settings = tr_sessionGetDefaultSettings();
        {
            let map = settings.get_if::<tr_variant__Map>().unwrap();
            for key in [
                TR_KEY_rpc_enabled,
                TR_KEY_dht_enabled,
                TR_KEY_lpd_enabled,
                TR_KEY_pex_enabled,
                TR_KEY_utp_enabled,
                TR_KEY_port_forwarding_enabled,
                TR_KEY_start_added_torrents,
            ] {
                map.insert_or_assign(key, false);
            }
            for key in [TR_KEY_blocklist_enabled, TR_KEY_peer_port_random_on_start] {
                map.insert_or_assign(key, true);
            }
        }
        let session = tr_sessionInit(cfg.to_str().unwrap().as_bytes(), false, &settings);
        assert!(!session.is_null());
        Fixture { session, cfg }
    }
    fn addr(&self) -> usize {
        self.session as usize
    }
    fn settings_json(&self) -> PathBuf {
        self.cfg.join("settings.json")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        // SAFETY: the session is live and this is its last use.
        unsafe { tr_sessionClose(self.session, 15) };
    }
}

/// The session as the daemon holds it, rebuilt on any thread from the address.
fn sref(addr: usize) -> SessionRef {
    // SAFETY: `addr` is the live session of a Fixture that outlives the thread (every test joins or receives before it ends).
    unsafe { SessionRef::from_raw(addr as *mut tr_session) }
}

/// Parks the session thread in a queued closure until the returned sender fires (or is dropped). Returns once it is parked.
fn park(addr: usize) -> mpsc::Sender<()> {
    let (parked_tx, parked_rx) = mpsc::channel::<()>();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    // SAFETY: `addr` is the live session of the caller's Fixture; queue_session_thread uses it only as the loop registry key.
    unsafe {
        tr_session::queue_session_thread(addr as *mut tr_session, move || {
            let _ = parked_tx.send(());
            let _ = release_rx.recv();
        })
    };
    parked_rx
        .recv_timeout(LONG)
        .expect("the session thread parks");
    release_tx
}

/// Runs `entry` on a helper thread while the session thread is parked and checks that it did not finish during the park and
/// did finish after the release; returns its result.
fn entry_waits_for_session_thread<R: Send + 'static>(
    addr: usize,
    entry: impl FnOnce(usize) -> R + Send + 'static,
) -> R {
    let release = park(addr);
    let (done_tx, done_rx) = mpsc::channel::<R>();
    let t = std::thread::spawn(move || {
        let _ = done_tx.send(entry(addr));
    });
    assert!(
        matches!(
            done_rx.recv_timeout(PARK),
            Err(mpsc::RecvTimeoutError::Timeout)
        ),
        "the entry finished while the session thread was parked: it ran on the caller's thread"
    );
    release.send(()).unwrap();
    let r = done_rx
        .recv_timeout(LONG)
        .expect("the entry finishes after the release");
    t.join().unwrap();
    r
}

#[test]
fn bug107_g1_reload_waits_for_session_thread() {
    let fx = Fixture::new("g1");
    assert!(entry_waits_for_session_thread(fx.addr(), |a| sref(a).reload_blocklists()));
}

#[test]
fn bug107_g2_save_waits_for_session_thread_and_saves() {
    let fx = Fixture::new("g2");
    let _ = std::fs::remove_file(fx.settings_json());
    let cfg = fx.cfg.to_str().unwrap().as_bytes().to_vec();
    // the settings are built on the helper thread (a tr_variant is not Send)
    let saved = entry_waits_for_session_thread(fx.addr(), move |a| {
        sref(a).save_settings(&cfg, &tr_sessionGetDefaultSettings())
    });
    assert!(saved);
    assert!(fx.settings_json().exists(), "the save wrote settings.json");
}

#[test]
fn bug107_s1_contended_check_waits_for_session_thread() {
    let fx = Fixture::new("s1");
    assert_eq!(
        entry_waits_for_session_thread(fx.addr(), |a| sref(a).config_dir_is_contended()),
        Ok(false)
    );
}

#[test]
fn bug107_g3_watch_dir_add_runs_through_the_posted_closure() {
    let fx = Fixture::new("g3");
    let dir = fx.cfg.join("watch");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.torrent"), TORRENT).unwrap();
    let d = dir.to_str().unwrap().as_bytes().to_vec();
    let action = entry_waits_for_session_thread(fx.addr(), move |a| {
        on_file_added(sref(a), &d, b"a.torrent")
    });
    assert!(matches!(action, Watchdir__Action::Done));
    assert!(
        dir.join("a.torrent.added").exists(),
        "the add succeeded: the file was renamed"
    );
    assert!(!dir.join("a.torrent").exists());
    // SAFETY: the session is live and the add has returned.
    assert_eq!(tr_sessionGetAllTorrents(unsafe { &*fx.session }).len(), 1);
}

#[test]
fn bug107_refused_post_returns_the_error_at_once() {
    // No session loop is registered for this address: every post is refused and its closure is dropped unrun.
    let bogus = 0x10usize;
    let tmpdir = tmp("refused");
    std::fs::write(tmpdir.join("a.torrent"), TORRENT).unwrap();
    let d = tmpdir.to_str().unwrap().as_bytes().to_vec();
    let (tx, rx) = mpsc::channel::<(bool, Result<bool, SessionThreadRefused>, bool, bool)>();
    let t = std::thread::spawn(move || {
        // SAFETY: 0x10 is not a session and is never dereferenced: no session loop is registered under it, and the four methods called here only post by address (a miss drops the closure unrun), so `from_raw`'s second case (an address with no session loop registered, posting methods only) holds.
        let s = unsafe { SessionRef::from_raw(bogus as *mut tr_session) };
        let reload = s.reload_blocklists();
        let contended = s.config_dir_is_contended();
        let save = s.save_settings(b"/nonexistent", &tr_sessionGetDefaultSettings());
        let add = matches!(on_file_added(s, &d, b"a.torrent"), Watchdir__Action::Done);
        let _ = tx.send((reload, contended, save, add));
    });
    let (reload, contended, save, add) =
        rx.recv_timeout(LONG).expect("a refused post does not hang");
    t.join().unwrap();
    assert!(!reload);
    assert_eq!(contended, Err(SessionThreadRefused));
    assert!(!save);
    // the add logs "Couldn't add torrent file" and returns Done; the file is left alone
    assert!(add);
    assert!(tmpdir.join("a.torrent").exists());
    assert!(!tmpdir.join("a.torrent.added").exists());
}

#[test]
fn bug107_g1_reload_stress_vs_reader() {
    let fx = Fixture::new("stress");
    let dir = fx.cfg.join("blocklists");
    std::fs::create_dir_all(&dir).unwrap();
    let rules: String = (0..200)
        .map(|i| format!("r{i}:10.{}.0.0-10.{}.255.255\n", i % 250, i % 250))
        .collect();
    std::fs::write(dir.join("list.txt"), rules).unwrap();
    assert!(sref(fx.addr()).reload_blocklists());
    let (done_tx, done_rx) = mpsc::channel::<usize>();
    let addr = fx.addr();
    // the reader: on the session thread, walks the rule list over and over
    // SAFETY: `addr` is the live session of fx; queue_session_thread uses it as the loop registry key, and the closure (an unsafe context under this block) dereferences it only on the session thread, where the session is live.
    unsafe {
        tr_session::queue_session_thread(addr as *mut tr_session, move || {
            let mut seen = 0;
            for _ in 0..200_000 {
                seen += tr_blocklistGetRuleCount(&*(addr as *const tr_session));
            }
            let _ = done_tx.send(seen);
        })
    };
    for _ in 0..100 {
        assert!(sref(addr).reload_blocklists());
    }
    assert!(done_rx.recv_timeout(LONG).unwrap() > 0);
}
