// RW-18 (A75, D-8130) table test for tr_session::setSettings (session rewrite 2). Not translated from upstream; no line
// format, no ledger row. It applies each setting the session responds to (force=false through tr_sessionSet, force=true
// through setSettings on the session thread, and the init path), and pins the side effects of setSettings__2 and their
// ORDER through the test-only trace in session.rs (`rw18_trace`), plus the state those steps leave behind.
// The trace steps, in upstream order: log_level, umask, cache_mb, ip_cache4, ip_cache6, trackers, blocklist, peer_port,
// bind4/bind6 or unbind, pf_enabled, pf_local_port_changed, udp, lpd, dht, verify_sleep, bandwidth.
use crate::log::*;
use crate::quark::*;
use crate::session::*;
use crate::transmission::*;
use crate::variant::*;

struct Fx {
    dir: String,
    session: *mut tr_session,
    port: u16,
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn fresh_dir(label: &str) -> String {
    let d = std::env::temp_dir().join(format!("rw18-{}-{}", label, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.to_str().unwrap().to_string()
}

fn base_settings(dir: &str, port: u16) -> tr_variant {
    crate::utils::tr_lib_init();
    let mut settings = tr_sessionGetDefaultSettings();
    {
        let map = settings.get_if::<tr_variant__Map>().unwrap();
        map.insert_or_assign(TR_KEY_port_forwarding_enabled, false);
        map.insert_or_assign(TR_KEY_dht_enabled, false);
        map.insert_or_assign(TR_KEY_lpd_enabled, false);
        map.insert_or_assign(TR_KEY_rpc_enabled, false);
        map.insert_or_assign(TR_KEY_message_level, TR_LOG_ERROR.0 as i64);
        map.insert_or_assign(TR_KEY_peer_port_random_on_start, false);
        map.insert_or_assign(TR_KEY_peer_port, port as i64);
        map.insert_or_assign(TR_KEY_download_dir, dir.as_bytes());
        map.insert_or_assign(TR_KEY_incomplete_dir, dir.as_bytes());
    }
    settings
}

fn start(label: &str) -> (Fx, Vec<String>) {
    let dir = fresh_dir(label);
    let port = free_port();
    let session = tr_sessionInit(dir.as_bytes(), false, &base_settings(&dir, port));
    let init = rw18_trace::take(dir.as_bytes());
    (Fx { dir, session, port }, init)
}

fn sess<'a>(fx: &Fx) -> &'a tr_session {
    // SAFETY: fx.session is live from tr_sessionInit until stop(); the test reads plain fields between calls.
    unsafe { &*fx.session }
}

// the current settings with `edit` applied (preferred_transports is dropped so tcp_enabled/utp_enabled are read)
fn edited(fx: &Fx, edit: &dyn Fn(&mut tr_variant__Map)) -> tr_variant {
    let mut next = tr_sessionGetSettings(sess(fx));
    let map = next.get_if::<tr_variant__Map>().unwrap();
    map.erase(TR_KEY_preferred_transports);
    edit(map);
    next
}

// force=false, through the public entry point (runs setSettings on the session thread and waits)
fn apply(fx: &Fx, edit: &dyn Fn(&mut tr_variant__Map)) -> Vec<String> {
    let next = edited(fx, edit);
    // SAFETY: the session is live; tr_sessionSet waits for the session thread to finish with `next`.
    unsafe { tr_sessionSet(fx.session, &next) };
    rw18_trace::take(fx.dir.as_bytes())
}

// force=true, as initImpl calls it, on the session thread
fn apply_forced(fx: &Fx, edit: &dyn Fn(&mut tr_variant__Map)) -> Vec<String> {
    let mut next = edited(fx, edit);
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let (sp, vp) = (
        SessionPtr::new(fx.session),
        SessionPtr::new(&mut next as *mut tr_variant),
    );
    // SAFETY: the session and `next` stay live until rx returns below; the closure runs on the session thread.
    unsafe {
        tr_session::run_in_session_thread(
            fx.session,
            move || {
                tr_session::setSettings(sp.get(), &*vp.get(), true);
                let _ = tx.send(());
            },
            (),
        );
    }
    let _ = rx.recv();
    rw18_trace::take(fx.dir.as_bytes())
}

fn stop(fx: Fx) {
    // SAFETY: the session is live and closed once.
    unsafe { tr_sessionClose(fx.session, 5) };
    let _ = rw18_trace::take(fx.dir.as_bytes());
    let _ = std::fs::remove_dir_all(&fx.dir);
}

fn v(steps: &[&str]) -> Vec<String> {
    steps.iter().map(|s| s.to_string()).collect()
}

// the steps every force=false call takes when nothing relevant changed (dht is disabled in the base settings)
fn tail(port: u16) -> Vec<String> {
    v(&[
        "blocklist=false",
        &format!("peer_port={} changed=false", port),
        "dht=off",
        "bandwidth",
    ])
}

fn with(head: &[&str], rest: Vec<String>) -> Vec<String> {
    let mut out = v(head);
    out.extend(rest);
    out
}

// The full forced sequence (init path and force=true): every step, in upstream order.
fn forced_steps(port: u16) -> Vec<String> {
    let p = port;
    v(&[
        &format!("log_level={}", TR_LOG_ERROR.0),
        "umask=22",
        "cache_mb=4",
        "ip_cache4",
        "ip_cache6",
        "trackers=",
        "blocklist=false",
        &format!("peer_port={} changed=true", p),
        &format!("bind4={}", p),
        &format!("bind6={}", p),
        "pf_enabled=false",
        "pf_local_port_changed",
        &format!("udp={}", p),
        "lpd=off",
        "dht=off",
        "verify_sleep=milliseconds(100)",
        "bandwidth",
    ])
}

#[test]
fn rw18_init_and_force_true_take_every_step_in_order() {
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-69] log level is process-global
    let saved = tr_logGetLevel();
    let (fx, init) = start("force");
    let p = fx.port;
    assert_eq!(init, forced_steps(p), "init (force=true) sequence");
    assert!(sess(&fx).bound_ipv4_.is_some() && sess(&fx).udp_core_.is_some());

    // force=true with nothing changed: the same full sequence again
    assert_eq!(
        apply_forced(&fx, &|_| {}),
        forced_steps(p),
        "force=true, unchanged settings"
    );

    // force=true with peer_port_random_on_start: a random port replaces peer_port, and every port step follows it
    let got = apply_forced(&fx, &|m| {
        m.insert_or_assign(TR_KEY_peer_port_random_on_start, true);
    });
    let rnd = sess(&fx).local_peer_port_.host();
    let want = forced_steps(rnd);
    assert_eq!(got, want, "force=true with a random port");
    assert_eq!(sess(&fx).advertised_peer_port_.host(), rnd);

    // force=false with random-on-start set keeps the configured port (only force draws a random one)
    let got = apply(&fx, &|m| {
        m.insert_or_assign(TR_KEY_peer_port, p as i64);
    });
    assert_eq!(
        got,
        v(&[
            "blocklist=false",
            &format!("peer_port={} changed=true", p),
            &format!("bind4={}", p),
            &format!("bind6={}", p),
            "pf_local_port_changed",
            &format!("udp={}", p),
            "dht=off",
            "bandwidth",
        ])
    );
    stop(fx);
    tr_logSetLevel(saved);
}

#[test]
fn rw18_each_setting_force_false() {
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-69] log level is process-global
    let saved = tr_logGetLevel();
    let (fx, _) = start("table");
    let p = fx.port;
    let p2 = free_port();
    let s = |fx: &Fx| sess(fx);

    // (name, edit, expected steps, state check)
    type Edit = Box<dyn Fn(&mut tr_variant__Map)>;
    type Check = Box<dyn Fn(&tr_session)>;
    let table: Vec<(&str, Edit, Vec<String>, Check)> = vec![
        ("unchanged", Box::new(|_| {}), tail(p), Box::new(|_| {})),
        (
            "message_level",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_message_level, 3i64);
            }),
            with(&["log_level=3"], tail(p)),
            Box::new(|_| assert_eq!(tr_logGetLevel().0, 3)),
        ),
        (
            "message_level back",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_message_level, TR_LOG_ERROR.0 as i64);
            }),
            with(&[&format!("log_level={}", TR_LOG_ERROR.0)], tail(p)),
            Box::new(|_| assert_eq!(tr_logGetLevel(), TR_LOG_ERROR)),
        ),
        (
            "cache_size_mib",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_cache_size_mib, 8i64);
            }),
            with(&["cache_mb=8"], tail(p)),
            Box::new(|s| assert_eq!(tr_sessionGetCacheLimit_MB(s), 8)),
        ),
        (
            "bind_address_ipv4",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_bind_address_ipv4, b"127.0.0.1".as_slice());
            }),
            v(&[
                "ip_cache4",
                "blocklist=false",
                &format!("peer_port={} changed=false", p),
                &format!("bind4={}", p),
                &format!("udp={}", p),
                "dht=off",
                "bandwidth",
            ]),
            Box::new(|s| assert!(s.bound_ipv4_.is_some())),
        ),
        (
            "bind_address_ipv6",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_bind_address_ipv6, b"::1".as_slice());
            }),
            v(&[
                "ip_cache6",
                "blocklist=false",
                &format!("peer_port={} changed=false", p),
                &format!("bind6={}", p),
                &format!("udp={}", p),
                "dht=off",
                "bandwidth",
            ]),
            Box::new(|_| {}),
        ),
        (
            "default_trackers",
            Box::new(|m| {
                m.insert_or_assign(
                    TR_KEY_default_trackers,
                    b"udp://t.rw18.example:80/announce".as_slice(),
                );
            }),
            with(&["trackers=udp://t.rw18.example:80/announce"], tail(p)),
            Box::new(|s| {
                assert_eq!(
                    s.settings_.default_trackers_str,
                    b"udp://t.rw18.example:80/announce".to_vec()
                )
            }),
        ),
        (
            "blocklist_enabled",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_blocklist_enabled, true);
            }),
            v(&[
                "blocklist=true",
                &format!("peer_port={} changed=false", p),
                "dht=off",
                "bandwidth",
            ]),
            Box::new(|s| assert!(tr_blocklistIsEnabled(s))),
        ),
        (
            "blocklist_enabled back",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_blocklist_enabled, false);
            }),
            tail(p),
            Box::new(|s| assert!(!tr_blocklistIsEnabled(s))),
        ),
        (
            "peer_port",
            Box::new(move |m| {
                m.insert_or_assign(TR_KEY_peer_port, p2 as i64);
            }),
            v(&[
                "blocklist=false",
                &format!("peer_port={} changed=true", p2),
                &format!("bind4={}", p2),
                &format!("bind6={}", p2),
                "pf_local_port_changed",
                &format!("udp={}", p2),
                "dht=off",
                "bandwidth",
            ]),
            Box::new(move |s| {
                assert_eq!(s.local_peer_port_.host(), p2);
                assert_eq!(s.advertised_peer_port_.host(), p2);
            }),
        ),
        (
            "peer_port back",
            Box::new(move |m| {
                m.insert_or_assign(TR_KEY_peer_port, p as i64);
            }),
            v(&[
                "blocklist=false",
                &format!("peer_port={} changed=true", p),
                &format!("bind4={}", p),
                &format!("bind6={}", p),
                "pf_local_port_changed",
                &format!("udp={}", p),
                "dht=off",
                "bandwidth",
            ]),
            Box::new(move |s| assert_eq!(s.local_peer_port_.host(), p)),
        ),
        (
            "tcp off",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_tcp_enabled, false);
            }),
            v(&[
                "blocklist=false",
                &format!("peer_port={} changed=false", p),
                "unbind",
                &format!("udp={}", p),
                "dht=off",
                "bandwidth",
            ]),
            Box::new(|s| assert!(s.bound_ipv4_.is_none() && s.bound_ipv6_.is_none())),
        ),
        (
            "tcp off again (unbind runs every time)",
            Box::new(|_| {}),
            v(&[
                "blocklist=false",
                &format!("peer_port={} changed=false", p),
                "unbind",
                &format!("udp={}", p),
                "dht=off",
                "bandwidth",
            ]),
            Box::new(|_| {}),
        ),
        (
            "tcp on",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_tcp_enabled, true);
            }),
            tail(p),
            Box::new(|s| assert!(s.bound_ipv4_.is_none())),
        ),
        (
            "utp off",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_utp_enabled, false);
            }),
            v(&[
                "blocklist=false",
                &format!("peer_port={} changed=false", p),
                &format!("udp={}", p),
                "dht=off",
                "bandwidth",
            ]),
            Box::new(|s| assert!(s.udp_core_.is_some())),
        ),
        (
            "utp on",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_utp_enabled, true);
            }),
            v(&[
                "blocklist=false",
                &format!("peer_port={} changed=false", p),
                &format!("udp={}", p),
                "dht=off",
                "bandwidth",
            ]),
            Box::new(|_| {}),
        ),
        (
            "lpd on",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_lpd_enabled, true);
            }),
            v(&[
                "blocklist=false",
                &format!("peer_port={} changed=false", p),
                "lpd=on",
                "dht=off",
                "bandwidth",
            ]),
            Box::new(|s| assert!(s.lpd_.is_some())),
        ),
        (
            "lpd off",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_lpd_enabled, false);
            }),
            v(&[
                "blocklist=false",
                &format!("peer_port={} changed=false", p),
                "lpd=off",
                "dht=off",
                "bandwidth",
            ]),
            Box::new(|s| assert!(s.lpd_.is_none())),
        ),
        (
            "dht on",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_dht_enabled, true);
            }),
            v(&[
                "blocklist=false",
                &format!("peer_port={} changed=false", p),
                &format!("dht=on port={}", p),
                "bandwidth",
            ]),
            Box::new(|s| assert!(s.dht_.is_some())),
        ),
        (
            "dht off",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_dht_enabled, false);
            }),
            tail(p),
            Box::new(|s| assert!(s.dht_.is_none())),
        ),
        (
            "port_forwarding on",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_port_forwarding_enabled, true);
            }),
            v(&[
                "blocklist=false",
                &format!("peer_port={} changed=false", p),
                "pf_enabled=true",
                "dht=off",
                "bandwidth",
            ]),
            Box::new(|s| assert!(tr_sessionIsPortForwardingEnabled(s))),
        ),
        (
            "port_forwarding off",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_port_forwarding_enabled, false);
            }),
            v(&[
                "blocklist=false",
                &format!("peer_port={} changed=false", p),
                "pf_enabled=false",
                "dht=off",
                "bandwidth",
            ]),
            Box::new(|s| assert!(!tr_sessionIsPortForwardingEnabled(s))),
        ),
        (
            "sleep_per_seconds_during_verify",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_sleep_per_seconds_during_verify, 50i64);
            }),
            v(&[
                "blocklist=false",
                &format!("peer_port={} changed=false", p),
                "dht=off",
                "verify_sleep=milliseconds(50)",
                "bandwidth",
            ]),
            Box::new(|_| {}),
        ),
        // settings with no step of their own: stored by the swap (and bandwidth refreshed), or loaded after it
        (
            "speed limits",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_speed_limit_up, 77i64);
                m.insert_or_assign(TR_KEY_speed_limit_up_enabled, true);
            }),
            tail(p),
            Box::new(|s| {
                assert_eq!(tr_sessionGetSpeedLimit_KBps(s, TR_UP), 77);
                assert!(tr_sessionIsSpeedLimited(s, TR_UP));
            }),
        ),
        (
            "alt speeds",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_alt_speed_up, 33i64);
            }),
            tail(p),
            Box::new(|s| assert_eq!(tr_sessionGetAltSpeed_KBps(s, TR_UP), 33)),
        ),
        (
            "queue",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_download_queue_size, 9i64);
            }),
            tail(p),
            Box::new(|s| assert_eq!(tr_sessionGetQueueSize(s, TR_DOWN), 9)),
        ),
        (
            "download_dir",
            Box::new(|m| {
                m.insert_or_assign(TR_KEY_download_dir, b"/tmp/rw18-dl".as_slice());
            }),
            tail(p),
            Box::new(|s| {
                assert_eq!(s.settings_.download_dir, b"/tmp/rw18-dl".to_vec());
                assert_eq!(s.download_dir_c_.to_bytes(), b"/tmp/rw18-dl");
            }),
        ),
        // several at once: the cross-step order
        (
            "combined",
            Box::new(move |m| {
                m.insert_or_assign(TR_KEY_message_level, 3i64);
                m.insert_or_assign(TR_KEY_cache_size_mib, 6i64);
                m.insert_or_assign(TR_KEY_bind_address_ipv4, b"0.0.0.0".as_slice());
                m.insert_or_assign(TR_KEY_bind_address_ipv6, b"::".as_slice());
                m.insert_or_assign(TR_KEY_default_trackers, b"".as_slice());
                m.insert_or_assign(TR_KEY_blocklist_enabled, true);
                m.insert_or_assign(TR_KEY_peer_port, p2 as i64);
                m.insert_or_assign(TR_KEY_utp_enabled, false);
                m.insert_or_assign(TR_KEY_lpd_enabled, true);
                m.insert_or_assign(TR_KEY_dht_enabled, true);
                m.insert_or_assign(TR_KEY_sleep_per_seconds_during_verify, 60i64);
            }),
            v(&[
                "log_level=3",
                "cache_mb=6",
                "ip_cache4",
                "ip_cache6",
                "trackers=",
                "blocklist=true",
                &format!("peer_port={} changed=true", p2),
                &format!("bind4={}", p2),
                &format!("bind6={}", p2),
                "pf_local_port_changed",
                &format!("udp={}", p2),
                "lpd=on",
                &format!("dht=on port={}", p2),
                "verify_sleep=milliseconds(60)",
                "bandwidth",
            ]),
            Box::new(move |s| {
                assert!(s.lpd_.is_some() && s.dht_.is_some() && s.udp_core_.is_some());
                assert_eq!(s.local_peer_port_.host(), p2);
            }),
        ),
        (
            "combined back (tcp off, lpd/dht off)",
            Box::new(move |m| {
                m.insert_or_assign(TR_KEY_message_level, TR_LOG_ERROR.0 as i64);
                m.insert_or_assign(TR_KEY_tcp_enabled, false);
                m.insert_or_assign(TR_KEY_utp_enabled, true);
                m.insert_or_assign(TR_KEY_lpd_enabled, false);
                m.insert_or_assign(TR_KEY_dht_enabled, false);
                m.insert_or_assign(TR_KEY_blocklist_enabled, false);
            }),
            v(&[
                &format!("log_level={}", TR_LOG_ERROR.0),
                "blocklist=false",
                &format!("peer_port={} changed=false", p2),
                "unbind",
                &format!("udp={}", p2),
                "lpd=off",
                "dht=off",
                "bandwidth",
            ]),
            Box::new(|s| assert!(s.lpd_.is_none() && s.dht_.is_none() && s.bound_ipv4_.is_none())),
        ),
    ];

    for (name, edit, want, check) in &table {
        let got = apply(&fx, &**edit);
        assert_eq!(&got, want, "case {name}");
        check(s(&fx));
    }
    stop(fx);
    tr_logSetLevel(saved);
}

// ---------------------------------------------------------------------------------------------------------------------
// RW-19 goldens (A88, RW-19-design.md r3 sec. 3; appended, D-697: no line above changed). Not translated from upstream;
// no line format, no ledger row. Each passes on the base (b04c6882) and is killed by its named mutation (logs in
// docs/audit/batches/A88/S0-mutations.md). Review r3 L2: nothing that can panic runs on the session thread or inside a
// callback or observer; those only record, and every assert runs on the test thread after the wait. A failing assert
// therefore leaves the session open (never closed half-way); the test process exits normally.
use crate::blocklist::Blocklists;
use crate::net::tr_address;
use crate::observable::ObserverTag;
use crate::session_alt_speeds::{
    tr_session_alt_speeds, tr_session_alt_speeds__Mediator,
    tr_session_alt_speeds__Mediator__ChangeReason, tr_session_alt_speeds__Settings,
};
use crate::torrent::tr_torrent;
use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const RW19_WAIT: Duration = Duration::from_secs(30);

// Runs `f` on the session thread and returns what it computed (None: no answer in time). `f` must not panic (L2).
fn rw19_on_session<T: Send + 'static>(
    session: *mut tr_session,
    f: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (tx, rx) = std::sync::mpsc::channel::<T>();
    // SAFETY: the session is live; the closure only computes and sends, and rx waits for it below.
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let _ = tx.send(f());
            },
            (),
        )
    };
    rx.recv_timeout(RW19_WAIT).ok()
}

// Polls `cond` on the test thread until it holds or the wait runs out.
fn rw19_poll(mut cond: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + RW19_WAIT;
    while Instant::now() < end {
        if cond() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    cond()
}

// The session's log level is process-global (BUG-69): the rw19 session tests hold the lock the rw18 tests take.
fn rw19_start(label: &str) -> (Fx, std::sync::MutexGuard<'static, ()>, tr_log_level) {
    let g = crate::shim::gtest::global_state_lock();
    let saved = tr_logGetLevel();
    let (fx, _) = start(label);
    (fx, g, saved)
}

fn rw19_stop(fx: Fx, saved: tr_log_level) {
    stop(fx);
    tr_logSetLevel(saved);
}

// --- blocklist fixture (G1a-G1c, review r2 L3) ---
// Address A lies in the one rule (10.0.0.0/8) of the fixture's blocklist file.
const RW19_A: &[u8] = b"10.1.2.3";
type Rw19BlRecords = Arc<Mutex<Vec<(bool, bool)>>>;

// A rule set containing A, loaded with the blocklist off; then an observer on `blocklists_.changed_`, registered AFTER
// the load (load emits too), that records (blocklist_enabled(), blocklists_.contains(A)) per emit.
fn rw19_blocklist_fixture(fx: &Fx) -> (Rw19BlRecords, ObserverTag) {
    let dir = format!("{}/blocklists", fx.dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(format!("{dir}/level1"), "10.5.6.7/8\n").unwrap();
    let sp = fx.session as usize;
    // SAFETY: the live session, on its thread (tr_sessionReloadBlocklists' contract)
    let loaded = rw19_on_session(fx.session, move || unsafe {
        tr_sessionReloadBlocklists(sp as *mut tr_session);
        (
            tr_blocklistGetRuleCount(sp as *const tr_session),
            (*(sp as *const tr_session)).blocklist_enabled(),
        )
    });
    assert_eq!(
        loaded,
        Some((1, false)),
        "fixture: one rule loaded, blocklist off"
    );
    let rec: Rw19BlRecords = Default::default();
    let r = rec.clone();
    let a = tr_address::from_string(RW19_A).unwrap();
    let session = fx.session;
    // SAFETY: the session is live; registering only adds the observer to the signal's list.
    let tag = unsafe {
        (*fx.session).blocklists_.observe_changes(move |()| {
            // SAFETY: the observer runs inside an emit of the live session's blocklists and only reads (L2: no panic)
            let got = unsafe {
                (
                    (*session).blocklist_enabled(),
                    (*session).blocklists_.contains(&a),
                )
            };
            if let Ok(mut v) = r.lock() {
                v.push(got);
            }
        })
    };
    (rec, tag)
}

fn rw19_records<T: Clone>(rec: &Mutex<Vec<T>>) -> Vec<T> {
    rec.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

// RPC request through tr_rpc_request_exec__2; returns the compact JSON response.
fn rw19_rpc(session: *mut tr_session, request: &str) -> String {
    let out: std::rc::Rc<std::cell::RefCell<Option<Vec<u8>>>> = Default::default();
    let out2 = out.clone();
    crate::rpcimpl::tr_rpc_request_exec__2(
        session,
        request.as_bytes(),
        Some(Box::new(move |_s: *mut tr_session, resp: tr_variant| {
            let mut serde_tmp = tr_variant_serde::json();
            let serde = serde_tmp.inplace().compact();
            *out2.borrow_mut() = Some(serde.to_string(&resp));
        })),
    );
    let text = out
        .borrow()
        .as_ref()
        .map(|v| String::from_utf8_lossy(v).to_string());
    text.unwrap_or_else(|| "<no response>".to_string())
}

const RW19_RPC_BLOCKLIST_ON: &str =
    r#"{"method":"session-set","arguments":{"blocklist-enabled":true},"tag":19}"#;
const RW19_RPC_SUCCESS: &str = r#"{"arguments":{},"result":"success","tag":19}"#;

// G1a: entry tr_blocklistSetEnabled: settings write, each blocklist's setEnabled, then the emit.
// Kills: M1 (settings write below set_enabled: enabled false), M1b (emit above the setEnabled loop: contains false),
// M1d (emit removed: no record); at S3 M1c (emit_changed removed at the tr_blocklistSetEnabled site: no record).
#[test]
fn rw19_blocklist_set_enabled_observer() {
    let (fx, _g, saved) = rw19_start("rw19-g1a");
    let (rec, tag) = rw19_blocklist_fixture(&fx);
    let sp = fx.session as usize;
    // SAFETY: the live session, on its thread (the entry's contract)
    let ran = rw19_on_session(fx.session, move || unsafe {
        tr_blocklistSetEnabled(sp as *mut tr_session, true)
    });
    let got = rw19_records(&rec);
    assert!(ran.is_some(), "session thread did not answer");
    assert_eq!(
        got,
        vec![(true, true)],
        "one emit, after the settings write and every setEnabled"
    );
    drop(tag);
    rw19_stop(fx, saved);
}

// G1b: entry tr_sessionSet with blocklist-enabled true -> setSettings__2's blocklist step.
// Kills: M1d (no record); at S3 M1e (emit_changed removed after the quiet call in setSettings__2: no record).
#[test]
fn rw19_session_set_blocklist_observer() {
    let (fx, _g, saved) = rw19_start("rw19-g1b");
    let (rec, tag) = rw19_blocklist_fixture(&fx);
    let _ = apply(&fx, &|m| {
        m.insert_or_assign(TR_KEY_blocklist_enabled, true);
    });
    let got = rw19_records(&rec);
    assert_eq!(
        got,
        vec![(true, true)],
        "one emit from tr_sessionSet, after the write and the setEnabled loop"
    );
    drop(tag);
    rw19_stop(fx, saved);
}

// G1c: RPC session-set {"blocklist-enabled": true} -> the rpcimpl blocklist row.
// Kills: M1d (no record); at S3 M1f (emit removed from the kept wrapper set_blocklist_enabled), at S6 M1g (emit_changed
// removed from the rpcimpl row): no record.
#[test]
fn rw19_rpc_session_set_blocklist_observer() {
    let (fx, _g, saved) = rw19_start("rw19-g1c");
    let (rec, tag) = rw19_blocklist_fixture(&fx);
    let resp = rw19_rpc(fx.session, RW19_RPC_BLOCKLIST_ON);
    let got = rw19_records(&rec);
    assert_eq!(resp, RW19_RPC_SUCCESS);
    assert_eq!(
        got,
        vec![(true, true)],
        "one emit from the RPC row, after the write and the setEnabled loop"
    );
    drop(tag);
    rw19_stop(fx, saved);
}

// G2: setSettings order: setSettings__2, then the alt-speeds load, then the rpc-server load; inside load
// `settings_ = settings` before the forced set_active__2. The alt-speed callback (fired by load, force=true) records
// the session speed limit, the RPC port and its is_active argument.
// Kills: M2 (alt load above setSettings__2: old speed limit), M2b (rpc-server load above the alt load: new RPC port),
// M2c (`settings_ = settings` below set_active__2: old is_active).
type Rw19AltRecords = Mutex<Vec<(usize, u16, bool)>>;

fn rw19_alt_cb(session: *mut tr_session, is_active: bool, _by_user: bool, user_data: *mut c_void) {
    // L2: records only.
    // SAFETY: session is the live session calling back; user_data is the test's leaked record.
    let (rec, got) = unsafe {
        (
            &*(user_data as *const Rw19AltRecords),
            (
                tr_sessionGetSpeedLimit_KBps(&*session, TR_UP),
                tr_sessionGetRPCPort(&*session),
                is_active,
            ),
        )
    };
    if let Ok(mut v) = rec.lock() {
        v.push(got);
    }
}

#[test]
fn rw19_session_set_alt_callback_sees_new_limit_old_rpc() {
    let (fx, _g, saved) = rw19_start("rw19-g2");
    let old_limit = tr_sessionGetSpeedLimit_KBps(sess(&fx), TR_UP);
    let old_rpc = tr_sessionGetRPCPort(sess(&fx));
    let old_active = tr_sessionUsesAltSpeed(sess(&fx));
    let new_limit = old_limit + 11;
    let new_rpc = if old_rpc == 51413 { 51414 } else { 51413 };
    let rec: &'static Rw19AltRecords = Box::leak(Box::default());
    // SAFETY: the session is live; registering stores the function and its data.
    unsafe {
        tr_sessionSetAltSpeedFunc(
            &mut *fx.session,
            Some(rw19_alt_cb),
            rec as *const Rw19AltRecords as *mut c_void,
        )
    };
    let _ = apply(&fx, &|m| {
        m.insert_or_assign(TR_KEY_speed_limit_up, new_limit as i64);
        m.insert_or_assign(TR_KEY_alt_speed_enabled, !old_active);
        m.insert_or_assign(TR_KEY_rpc_port, new_rpc as i64);
    });
    let got = rw19_records(rec);
    assert_eq!(
        got,
        vec![(new_limit, old_rpc, !old_active)],
        "callback: new speed limit, old RPC port, new is_active"
    );
    assert_eq!(
        tr_sessionGetRPCPort(sess(&fx)),
        new_rpc,
        "the RPC port is loaded after the alt speeds"
    );
    // SAFETY: as above
    unsafe { tr_sessionSetAltSpeedFunc(&mut *fx.session, None, std::ptr::null_mut()) };
    rw19_stop(fx, saved);
}

// --- torrent fixture (G3-G6): a paused 64 KiB torrent of four zero pieces, no data on disk ---
fn rw19_torrent(fx: &Fx, name: &[u8]) -> *mut tr_torrent {
    let zero_block_sha1: [u8; 20] = [
        0x89, 0x72, 0x56, 0xb6, 0x70, 0x9e, 0x1a, 0x4d, 0xa9, 0xda, 0xba, 0x92, 0xb6, 0xbd, 0xe3,
        0x9c, 0xcf, 0xcc, 0xd8, 0xc1,
    ];
    let mut benc: Vec<u8> = b"d4:infod6:lengthi65536e4:name".to_vec();
    benc.extend_from_slice(format!("{}:", name.len()).as_bytes());
    benc.extend_from_slice(name);
    benc.extend_from_slice(b"12:piece lengthi16384e6:pieces80:");
    for _ in 0..4 {
        benc.extend_from_slice(&zero_block_sha1);
    }
    benc.extend_from_slice(b"ee");
    let mut ctor = crate::torrent_ctor::tr_ctorNew(sess(fx));
    let mut error = crate::error::tr_error::new();
    assert!(
        crate::torrent_ctor::tr_ctorSetMetainfo(
            &mut ctor,
            benc.as_ptr() as *const std::ffi::c_char,
            benc.len(),
            Some(&mut error)
        ),
        "metainfo rejected"
    );
    crate::torrent_ctor::tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
    let tor: *mut tr_torrent = crate::torrent::tr_torrentNew(Some(&mut ctor), None);
    crate::torrent_ctor::tr_ctorFree(ctor);
    assert!(!tor.is_null(), "torrent not created");
    tor
}

// G3: addTorrent order init_id -> queue add -> tr_peerMgrAddTorrent: the swarm is keyed by the new id.
// Kills: M3 (tr_peerMgrAddTorrent above init_id: the swarm is keyed under the old id, swarm_ptr() null).
#[test]
fn rw19_add_torrent_swarm_keyed_by_new_id() {
    let (fx, _g, saved) = rw19_start("rw19-g3");
    let tor = rw19_torrent(&fx, b"rw19-g3");
    let t = tor as usize;
    // SAFETY: t is the live torrent; read on the session thread
    let got = rw19_on_session(fx.session, move || unsafe {
        let tor = &*(t as *const tr_torrent);
        (tor.id(), !tor.swarm_ptr().is_null(), tor.queue_position())
    });
    let (id, has_swarm, pos) = got.expect("session thread did not answer");
    assert_ne!(id, 0, "the torrent has its id");
    assert!(has_swarm, "the swarm is keyed by the torrent's id");
    assert_eq!(pos, 0, "queue position assigned");
    rw19_stop(fx, saved);
}

// G4: tr_torrentStop on the session thread stops inline (C2): not running on return.
// Kills: M4 (run_for_torrent in tr_torrentStop replaced by queue_session_thread: still running on return).
#[test]
fn rw19_stop_on_session_thread_is_inline() {
    let (fx, _g, saved) = rw19_start("rw19-g4");
    let tor = rw19_torrent(&fx, b"rw19-g4");
    let t = tor as usize;
    // SAFETY: tor is the live torrent; the test thread is its only user here
    crate::torrent::tr_torrentStart(unsafe { &mut *tor });
    let session = fx.session as usize;
    let running = move || {
        // SAFETY: t is the live torrent; read on the session thread
        rw19_on_session(session as *mut tr_session, move || unsafe {
            (*(t as *const tr_torrent)).is_running()
        })
    };
    assert!(
        rw19_poll(|| running() == Some(true)),
        "torrent did not start"
    );
    // SAFETY: t is the live torrent; the call and the read run on the session thread
    let got = rw19_on_session(fx.session, move || unsafe {
        crate::torrent::tr_torrentStop(t as *mut tr_torrent);
        (*(t as *const tr_torrent)).is_running()
    });
    assert_eq!(got, Some(false), "stopped on return");
    rw19_stop(fx, saved);
}

fn rw19_state() -> &'static AtomicI32 {
    Box::leak(Box::new(AtomicI32::new(-1)))
}

// G5: tr_torrentSetLocation on the session thread moves inline: TR_LOC_DONE on return.
// Kills: M5 (the move closure queued: TR_LOC_MOVING on return).
#[test]
fn rw19_set_location_on_session_thread_is_inline() {
    let (fx, _g, saved) = rw19_start("rw19-g5");
    let tor = rw19_torrent(&fx, b"rw19-g5");
    let t = tor as usize;
    let state = rw19_state();
    let loc = std::ffi::CString::new(format!("{}/moved", fx.dir)).unwrap();
    // SAFETY: t is the live torrent; the call and the read run on the session thread
    let got = rw19_on_session(fx.session, move || unsafe {
        crate::torrent::tr_torrentSetLocation(t as *mut tr_torrent, Some(&loc), false, Some(state));
        state.load(Ordering::SeqCst)
    });
    let done = rw19_poll(|| state.load(Ordering::SeqCst) == TR_LOC_DONE as i32);
    assert_eq!(got, Some(TR_LOC_DONE as i32), "moved on return");
    assert!(done);
    rw19_stop(fx, saved);
}

// G5b: off the session thread, TR_LOC_MOVING is stored on the caller's thread before the move is scheduled. The
// session thread is held by a queued task, so the move (queued after it, FIFO) cannot have run when the state is read.
// Kills: M5b (the MOVING store removed: -1 read on return); at S4 M5c (the same store removed from set_location_by_id).
#[test]
fn rw19_set_location_off_thread_stores_moving() {
    let (fx, _g, saved) = rw19_start("rw19-g5b");
    let tor = rw19_torrent(&fx, b"rw19-g5b");
    let state = rw19_state();
    let loc = std::ffi::CString::new(format!("{}/moved", fx.dir)).unwrap();
    // the verify a new torrent gets on add finishes first (review S01 LOW-1), so the call exercises only the store
    let (t, session) = (tor as usize, fx.session as usize);
    let first_done = rw19_poll(|| {
        // SAFETY: t is the live torrent; read on the session thread
        rw19_on_session(session as *mut tr_session, move || unsafe {
            (*(t as *const tr_torrent)).activity()
        }) == Some(TR_STATUS_STOPPED)
    });
    let (held_tx, held_rx) = std::sync::mpsc::channel::<()>();
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    // SAFETY: the session is live; the hold task only waits (no unwrap on the session thread, L2)
    unsafe {
        tr_session::run_in_session_thread(
            fx.session,
            move || {
                let _ = held_tx.send(());
                let _ = release_rx.recv_timeout(RW19_WAIT);
            },
            (),
        )
    };
    let held = held_rx.recv_timeout(RW19_WAIT).is_ok();
    // SAFETY: tor is the live torrent; the session thread is held in the task above and does not touch it
    unsafe { crate::torrent::tr_torrentSetLocation(tor, Some(&loc), false, Some(state)) };
    let seen = state.load(Ordering::SeqCst);
    let _ = release_tx.send(());
    let done = rw19_poll(|| state.load(Ordering::SeqCst) == TR_LOC_DONE as i32);
    assert!(first_done, "the verify on add did not finish");
    assert!(held, "the session thread was not held");
    assert_eq!(
        seen, TR_LOC_MOVING as i32,
        "MOVING stored on the caller's thread before the move is scheduled"
    );
    assert!(done, "the move did not finish");
    rw19_stop(fx, saved);
}

// G6: tr_torrentVerify on the session thread queues the verify inline: TR_STATUS_CHECK_WAIT on return (the worker's
// later state changes are posted to the session thread, which the closure holds).
// Kills: M6 (the verify closure queued: the old activity, TR_STATUS_STOPPED).
#[test]
fn rw19_verify_on_session_thread_is_inline() {
    let (fx, _g, saved) = rw19_start("rw19-g6");
    let tor = rw19_torrent(&fx, b"rw19-g6");
    let t = tor as usize;
    let session = fx.session as usize;
    let idle = || {
        // SAFETY: t is the live torrent; read on the session thread
        rw19_on_session(session as *mut tr_session, move || unsafe {
            (*(t as *const tr_torrent)).activity()
        }) == Some(TR_STATUS_STOPPED)
    };
    // a new torrent without resume data is verified once on add: wait for that one first
    let first_done = rw19_poll(idle);
    // SAFETY: t is the live torrent; the call and the reads run on the session thread
    let got = rw19_on_session(fx.session, move || unsafe {
        let before = (*(t as *const tr_torrent)).activity();
        crate::torrent::tr_torrentVerify(&mut *(t as *mut tr_torrent));
        (before, (*(t as *const tr_torrent)).activity())
    });
    let finished = rw19_poll(idle);
    assert!(first_done, "the verify on add did not finish");
    assert_eq!(
        got,
        Some((TR_STATUS_STOPPED, TR_STATUS_CHECK_WAIT)),
        "verify queued on return"
    );
    assert!(finished, "the verify did not finish");
    rw19_stop(fx, saved);
}

// G7: RPC session-set {"blocklist-enabled": true}: the TR_RPC_SESSION_CHANGED callback runs after the setters and
// sees the new value; the answer is "success".
// Kills: M7 (rpcNotify above the setter loop: the callback sees false).
type Rw19RpcRecords = Mutex<Vec<bool>>;

fn rw19_rpc_cb(
    session: *mut tr_session,
    kind: tr_rpc_callback_type,
    _tor: *mut tr_torrent,
    user_data: *mut c_void,
) -> tr_rpc_callback_status {
    if kind == TR_RPC_SESSION_CHANGED {
        // L2: records only.
        // SAFETY: session is the live session calling back; user_data is the test's leaked record.
        let (rec, enabled) = unsafe {
            (
                &*(user_data as *const Rw19RpcRecords),
                (*session).blocklist_enabled(),
            )
        };
        if let Ok(mut v) = rec.lock() {
            v.push(enabled);
        }
    }
    TR_RPC_OK
}

#[test]
fn rw19_rpc_session_set_notifies_after_setters() {
    let (fx, _g, saved) = rw19_start("rw19-g7");
    let rec: &'static Rw19RpcRecords = Box::leak(Box::default());
    // SAFETY: the session is live; registering stores the function and its data.
    unsafe {
        tr_sessionSetRPCCallback(
            fx.session,
            Some(rw19_rpc_cb),
            rec as *const Rw19RpcRecords as *mut c_void,
        )
    };
    let resp = rw19_rpc(fx.session, RW19_RPC_BLOCKLIST_ON);
    let got = rw19_records(rec);
    // SAFETY: as above
    unsafe { tr_sessionSetRPCCallback(fx.session, None, std::ptr::null_mut()) };
    assert_eq!(resp, RW19_RPC_SUCCESS);
    assert_eq!(
        got,
        vec![true],
        "one SESSION_CHANGED notify, after the setter"
    );
    rw19_stop(fx, saved);
}

// --- Miri tests (design r3 sec. 3): pure Rust, no libevent. Each pins a re-entry shape the design removes in S3: a
// callee reaches its owner through a raw pointer while the owner's method runs. They pass under `cargo test`; under
// Miri the base form is the expected Stacked Borrows error (`MIRI_ONLY=rw19_miri scripts/miri.sh rw18_regress`), and
// after S3 they pass there too. Their call lines are S3's D-697 lines.

// Blocklists' changed_ observer reads the blocklists through the raw root while the emit runs.
#[test]
fn rw19_miri_blocklists_emit_reads_through_raw() {
    let bl: *mut Blocklists = Box::into_raw(Box::new(Blocklists::new()));
    let seen: std::rc::Rc<std::cell::Cell<Option<usize>>> = Default::default();
    let seen2 = seen.clone();
    // SAFETY: bl is the live box; the observer reads it through the raw root only during an emit
    let tag = unsafe {
        (*bl).observe_changes(move |()| {
            // SAFETY: bl is live while the box is (freed below, after the tag)
            seen2.set(Some(unsafe { (*bl).num_rules() }));
        })
    };
    // the call S3 changes (base: `set_enabled(&mut self)`, which emits)
    // SAFETY: bl is the live box
    unsafe {
        (*bl).set_enabled_quiet(true);
        (*bl).emit_changed()
    };
    assert_eq!(seen.get(), Some(0));
    drop(tag);
    // SAFETY: bl came from Box::into_raw above and is freed once
    drop(unsafe { Box::from_raw(bl) });
}

// tr_session_alt_speeds' mediator reads its owner through a raw pointer from the forced set_active__2 inside load.
struct Rw19AltStub {
    owner: std::rc::Rc<std::cell::Cell<*const tr_session_alt_speeds>>,
    seen: std::rc::Rc<std::cell::Cell<Option<f64>>>,
}
impl tr_session_alt_speeds__Mediator for Rw19AltStub {
    fn is_active_changed(
        &mut self,
        _is_active: bool,
        _reason: tr_session_alt_speeds__Mediator__ChangeReason,
    ) {
        let owner = self.owner.get();
        if !owner.is_null() {
            // SAFETY: owner is the live boxed object this mediator belongs to (set right after its Box::into_raw)
            let limit = unsafe { (*owner).speed_limit(TR_UP) };
            let kbps = limit.count(crate::values::SpeedUnits::KByps);
            self.seen.set(Some(kbps));
        }
    }
    fn time(&mut self) -> i64 {
        0
    }
}

#[test]
fn rw19_miri_alt_load_mediator_reads_owner() {
    let owner: std::rc::Rc<std::cell::Cell<*const tr_session_alt_speeds>> =
        std::rc::Rc::new(std::cell::Cell::new(std::ptr::null()));
    let seen: std::rc::Rc<std::cell::Cell<Option<f64>>> = Default::default();
    let stub = Rw19AltStub {
        owner: owner.clone(),
        seen: seen.clone(),
    };
    let p: *mut tr_session_alt_speeds =
        Box::into_raw(Box::new(tr_session_alt_speeds::new(Box::new(stub))));
    owner.set(p);
    let settings = tr_session_alt_speeds__Settings::new();
    // the call S3 changes (base: `load(&mut self)`, whose forced set_active__2 calls the mediator)
    // SAFETY: p is the live box
    unsafe { tr_session_alt_speeds::load(p, settings) };
    // SAFETY: p is the live box
    let want = unsafe { (*p).speed_limit(TR_UP) }.count(crate::values::SpeedUnits::KByps);
    assert_eq!(seen.get(), Some(want));
    // SAFETY: p came from Box::into_raw above and is freed once
    drop(unsafe { Box::from_raw(p) });
}
