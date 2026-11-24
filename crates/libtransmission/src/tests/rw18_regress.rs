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
// 2026-11-22 HK-45 (D-647 grant): the G2, G5, G5b and G7 tests below own their record or move state (a Box lent via Box::into_raw, freed via Box::from_raw after the callback is unset or after rw19_stop) instead of Box::leak; no assertion line changed.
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
            tr_blocklistGetRuleCount(&*(sp as *const tr_session)),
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
    let out: std::sync::Arc<std::sync::Mutex<Option<Vec<u8>>>> = Default::default();
    let out2 = out.clone();
    // SAFETY: `session` is the live session the test passes in; the call returns before the test ends it (moved unsafe: the callee became `unsafe fn`, RS-18)
    unsafe {
        crate::rpcimpl::tr_rpc_request_exec__2(
            session,
            request.as_bytes(),
            Some(Box::new(move |_s: *mut tr_session, resp: tr_variant| {
                let mut serde_tmp = tr_variant_serde::json();
                let serde = serde_tmp.inplace().compact();
                *out2.lock().unwrap() = Some(serde.to_string(&resp));
            })),
        )
    };
    let text = out
        .lock()
        .unwrap()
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
    // SAFETY: session is the live session calling back; user_data is the test's record, alive until the callback is unset.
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
    // HK-45 (D-647 grant): owned by the test, freed after the callback is unset below
    let p = Box::into_raw(Box::<Rw19AltRecords>::default());
    // SAFETY: p is freed (Box::from_raw) only after the callback is unset below; a panic before that leaks the record instead of freeing storage the callback can still reach
    let rec: &'static Rw19AltRecords = unsafe { &*p };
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
    // SAFETY: p is from Box::into_raw above; nothing can reach it any more (callback unset or session closed)
    drop(unsafe { Box::from_raw(p) });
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
    unsafe { crate::torrent::tr_torrentStart(tor) };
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

// HK-45 (D-647 grant): the move state is owned by the test (a Box); each test lends it as the `&'static` that
// tr_torrent__LocationState requires (Box::into_raw) and frees it after rw19_stop (Box::from_raw).
fn rw19_state() -> Box<AtomicI32> {
    Box::new(AtomicI32::new(-1))
}

// G5: tr_torrentSetLocation on the session thread moves inline: TR_LOC_DONE on return.
// Kills: M5 (the move closure queued: TR_LOC_MOVING on return).
#[test]
fn rw19_set_location_on_session_thread_is_inline() {
    let (fx, _g, saved) = rw19_start("rw19-g5");
    let tor = rw19_torrent(&fx, b"rw19-g5");
    let t = tor as usize;
    let p = Box::into_raw(rw19_state());
    // SAFETY: p is freed (Box::from_raw) only after rw19_stop below, when no thread can use the reference; a panic before that leaks it
    let state: &'static AtomicI32 = unsafe { &*p };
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
    // SAFETY: p is from Box::into_raw above; nothing can reach it any more (callback unset or session closed)
    drop(unsafe { Box::from_raw(p) });
}

// G5b: off the session thread, TR_LOC_MOVING is stored on the caller's thread before the move is scheduled. The
// session thread is held by a queued task, so the move (queued after it, FIFO) cannot have run when the state is read.
// Kills: M5b (the MOVING store removed: -1 read on return); at S4 M5c (the same store removed from set_location_by_id).
#[test]
fn rw19_set_location_off_thread_stores_moving() {
    let (fx, _g, saved) = rw19_start("rw19-g5b");
    let tor = rw19_torrent(&fx, b"rw19-g5b");
    let p = Box::into_raw(rw19_state());
    // SAFETY: p is freed (Box::from_raw) only after rw19_stop below, when no thread can use the reference; a panic before that leaks it
    let state: &'static AtomicI32 = unsafe { &*p };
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
    // SAFETY: p is from Box::into_raw above; nothing can reach it any more (callback unset or session closed)
    drop(unsafe { Box::from_raw(p) });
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
        crate::torrent::tr_torrentVerify(t as *mut tr_torrent);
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
        // SAFETY: session is the live session calling back; user_data is the test's record, alive until the callback is unset.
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
    // HK-45 (D-647 grant): owned by the test, freed after the callback is unset below
    let p = Box::into_raw(Box::<Rw19RpcRecords>::default());
    // SAFETY: p is freed (Box::from_raw) only after the callback is unset below; a panic before that leaks the record instead of freeing storage the callback can still reach
    let rec: &'static Rw19RpcRecords = unsafe { &*p };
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
    // SAFETY: p is from Box::into_raw above; nothing can reach it any more (callback unset or session closed)
    drop(unsafe { Box::from_raw(p) });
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
        &self,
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

// ---------------------------------------------------------------------------------------------------------------------
// 2026-11-22 HK-45 (D-647 grant): the G32a-G32d tests below own their record (a Box lent as &'static, freed after rw19_stop) instead of Box::leak; no assertion line changed.
// RW-19b goldens (A92, RW-19b-design.md r3 sec. 4; appended, D-697: no line above changed). Not translated from
// upstream; no line format, no ledger row. Each builds its whole state itself and runs all its steps in ONE
// session-thread closure, which ends by taking a snapshot of the records and returns it with any values read; asserts
// run on the test thread on that snapshot (design F4, C9). Nothing on the session thread or in a callback/observer can
// panic (L2). Each passes on the base (f3c2ce21) and is killed by its named base mutation
// (docs/audit/batches/A92/RW-19b-S0-note.md, ci-logs/A92-S0-mutations.log).
use crate::block_info::tr_block_info;

// (is_active, by_user, tr_sessionUsesAltSpeed) per alt-speed callback
type Rw19bAltRecords = Mutex<Vec<(bool, bool, bool)>>;

fn rw19b_alt_cb(session: *mut tr_session, is_active: bool, by_user: bool, user_data: *mut c_void) {
    // L2: records only.
    // SAFETY: session is the live session calling back; user_data is the test's record, alive until the callback is unset.
    let (rec, got) = unsafe {
        (
            &*(user_data as *const Rw19bAltRecords),
            (is_active, by_user, tr_sessionUsesAltSpeed(&*session)),
        )
    };
    if let Ok(mut v) = rec.lock() {
        v.push(got);
    }
}

fn rw19b_snapshot<T: Clone>(rec: &Mutex<Vec<T>>) -> Vec<T> {
    if let Ok(v) = rec.lock() {
        v.clone()
    } else {
        Vec::new()
    }
}

// Installs the recorder on the live session (session thread).
/// # Safety
/// `s` is the live session and the caller runs on its thread.
// SAFETY: the caller upholds the `# Safety` contract above
unsafe fn rw19b_alt_install(s: *mut tr_session, rec: &'static Rw19bAltRecords) {
    // SAFETY: s is the live session (caller's contract); the `&mut` ends with the statement
    unsafe {
        tr_sessionSetAltSpeedFunc(
            &mut *s,
            Some(rw19b_alt_cb),
            rec as *const Rw19bAltRecords as *mut c_void,
        )
    };
}

/// # Safety
/// As rw19b_alt_install.
// SAFETY: the caller upholds the `# Safety` contract above
unsafe fn rw19b_alt_remove(s: *mut tr_session) {
    // SAFETY: as rw19b_alt_install
    unsafe { tr_sessionSetAltSpeedFunc(&mut *s, None, std::ptr::null_mut()) };
}

// G32a's steps: Day(0), Begin(0), End(0), UseAltSpeedTime(true) (empty schedule: no record), then Day(ALL)
// (begin 0 / end 0 = every minute of every day: the scheduler turns alt speeds on whatever the clock).
/// # Safety
/// As rw19b_alt_install.
// SAFETY: the caller upholds the `# Safety` contract above
unsafe fn rw19b_alt_schedule_all(s: *mut tr_session) {
    // SAFETY: s is the live session, on its thread (caller's contract)
    unsafe {
        tr_sessionSetAltSpeedDay(s, tr_sched_day(0));
        tr_sessionSetAltSpeedBegin(s, 0);
        tr_sessionSetAltSpeedEnd(s, 0);
        tr_sessionUseAltSpeedTime(s, true);
        tr_sessionSetAltSpeedDay(s, TR_SCHED_ALL);
    }
}

// G32a: the setter path applies the scheduler decision inline.
// Kills: base M32a (set_weekdays' field write below update_scheduler: []); at S1 M32b (apply removed at the
// tr_sessionSetAltSpeedDay site: []).
#[test]
fn rw19b_alt_setter_applies_schedule_inline() {
    let (fx, _g, saved) = rw19_start("rw19b-g32a");
    // HK-45 (D-647 grant): owned by the test, freed after rw19_stop (the callback is removed by then)
    let p = Box::into_raw(Box::<Rw19bAltRecords>::default());
    // SAFETY: p is freed (Box::from_raw) only after rw19_stop below; a panic before that leaks the record instead of freeing storage the callback can still reach
    let rec: &'static Rw19bAltRecords = unsafe { &*p };
    let sp = fx.session as usize;
    // SAFETY: the live session, on its thread (the entries' contract)
    let got = rw19_on_session(fx.session, move || unsafe {
        let s = sp as *mut tr_session;
        rw19b_alt_install(s, rec);
        rw19b_alt_schedule_all(s);
        let snap = rw19b_snapshot(rec);
        rw19b_alt_remove(s);
        snap
    });
    assert_eq!(
        got,
        Some(vec![(true, false, true)]),
        "the empty schedule changes nothing; Day(ALL) turns alt speeds on, by the scheduler"
    );
    rw19_stop(fx, saved);
    // SAFETY: p is from Box::into_raw above; nothing can reach it any more (callback unset or session closed)
    drop(unsafe { Box::from_raw(p) });
}

// G32b: G32a, then UseAltSpeed(false) emits inline, by the user.
// Kills: base M32c (tr_sessionUseAltSpeed's set_active queued: the 2nd record is missing); at S1 M32d (reason
// Scheduler: by_user false).
#[test]
fn rw19b_alt_use_alt_speed_user_inline() {
    let (fx, _g, saved) = rw19_start("rw19b-g32b");
    // HK-45 (D-647 grant): owned by the test, freed after rw19_stop (the callback is removed by then)
    let p = Box::into_raw(Box::<Rw19bAltRecords>::default());
    // SAFETY: p is freed (Box::from_raw) only after rw19_stop below; a panic before that leaks the record instead of freeing storage the callback can still reach
    let rec: &'static Rw19bAltRecords = unsafe { &*p };
    let sp = fx.session as usize;
    // SAFETY: the live session, on its thread (the entries' contract)
    let got = rw19_on_session(fx.session, move || unsafe {
        let s = sp as *mut tr_session;
        rw19b_alt_install(s, rec);
        rw19b_alt_schedule_all(s);
        tr_sessionUseAltSpeed(s, false);
        let snap = rw19b_snapshot(rec);
        rw19b_alt_remove(s);
        snap
    });
    assert_eq!(
        got,
        Some(vec![(true, false, true), (false, true, false)]),
        "the user's UseAltSpeed(false) emits inline with by_user true"
    );
    rw19_stop(fx, saved);
    // SAFETY: p is from Box::into_raw above; nothing can reach it any more (callback unset or session closed)
    drop(unsafe { Box::from_raw(p) });
}

// G32c: the now timer applies a scheduler change, and records it (F3).
// R1 (G32a), R2 UseAltSpeed(false), the record forgotten (S0 hook), timer -> R3, UseAltSpeed(false) -> R4, timer:
// the record equals the decision, nothing.
// Kills: base M32e (record write removed in check_scheduler: the last timer flips again, a 5th record); base M32f
// (check_scheduler call removed from on_now_timer: [R1, R2]); at S1 M32g (apply removed at on_now_timer: [R1, R2]).
#[test]
fn rw19b_now_timer_applies_scheduler_change() {
    let (fx, _g, saved) = rw19_start("rw19b-g32c");
    // HK-45 (D-647 grant): owned by the test, freed after rw19_stop (the callback is removed by then)
    let p = Box::into_raw(Box::<Rw19bAltRecords>::default());
    // SAFETY: p is freed (Box::from_raw) only after rw19_stop below; a panic before that leaks the record instead of freeing storage the callback can still reach
    let rec: &'static Rw19bAltRecords = unsafe { &*p };
    let sp = fx.session as usize;
    // SAFETY: the live session, on its thread (the entries' contract); the hook's `&mut` of the alt_speeds_ field ends
    // with its statement
    let got = rw19_on_session(fx.session, move || unsafe {
        let s = sp as *mut tr_session;
        rw19b_alt_install(s, rec);
        rw19b_alt_schedule_all(s);
        tr_sessionUseAltSpeed(s, false);
        (*s).alt_speeds_.rw19b_forget_scheduler_record();
        tr_session::on_now_timer(s);
        tr_sessionUseAltSpeed(s, false);
        tr_session::on_now_timer(s);
        let snap = rw19b_snapshot(rec);
        rw19b_alt_remove(s);
        snap
    });
    assert_eq!(
        got,
        Some(vec![
            (true, false, true),
            (false, true, false),
            (true, false, true),
            (false, true, false),
        ]),
        "R1 scheduler, R2 user, R3 timer (scheduler), R4 user; the last timer keeps the user's choice"
    );
    rw19_stop(fx, saved);
    // SAFETY: p is from Box::into_raw above; nothing can reach it any more (callback unset or session closed)
    drop(unsafe { Box::from_raw(p) });
}

// G32d: tr_session::setSettings (tr_sessionSet's step, force false) loads the alt speeds: the scheduler apply flips
// false -> true, then the forced LoadSettings set re-emits the now-true flag.
// Kills: base M32h (load's forced set_active__2 above update_scheduler: [(false,false,false),(true,false,true)]); at
// S1 M32i (the scheduler apply moved below the forced call: the same).
#[test]
fn rw19b_session_set_alt_schedule_order() {
    let (fx, _g, saved) = rw19_start("rw19b-g32d");
    // HK-45 (D-647 grant): owned by the test, freed after rw19_stop (the callback is removed by then)
    let p = Box::into_raw(Box::<Rw19bAltRecords>::default());
    // SAFETY: p is freed (Box::from_raw) only after rw19_stop below; a panic before that leaks the record instead of freeing storage the callback can still reach
    let rec: &'static Rw19bAltRecords = unsafe { &*p };
    let next = edited(&fx, &|m| {
        m.insert_or_assign(TR_KEY_alt_speed_time_enabled, true);
        m.insert_or_assign(TR_KEY_alt_speed_time_day, TR_SCHED_ALL.0 as i64);
        m.insert_or_assign(TR_KEY_alt_speed_time_begin, 0i64);
        m.insert_or_assign(TR_KEY_alt_speed_time_end, 0i64);
        m.insert_or_assign(TR_KEY_alt_speed_enabled, false);
    });
    let sp = fx.session as usize;
    let np = Box::into_raw(Box::new(next)) as usize;
    // SAFETY: the live session, on its thread (setSettings' contract); `next` is boxed and freed only by the closure,
    // after setSettings (which borrows it), so it outlives the call even if the wait below times out
    let got = rw19_on_session(fx.session, move || unsafe {
        let s = sp as *mut tr_session;
        rw19b_alt_install(s, rec);
        tr_session::setSettings(s, &*(np as *const tr_variant), false);
        drop(Box::from_raw(np as *mut tr_variant));
        let snap = rw19b_snapshot(rec);
        rw19b_alt_remove(s);
        snap
    });
    assert_eq!(
        got,
        Some(vec![(true, false, true), (true, false, true)]),
        "scheduler apply first (false -> true), then the forced LoadSettings emit of the new flag"
    );
    rw19_stop(fx, saved);
    // SAFETY: p is from Box::into_raw above; nothing can reach it any more (callback unset or session closed)
    drop(unsafe { Box::from_raw(p) });
}

// --- blocklist fixture without A (G35a, G35b): level1 holds one rule that does not contain A ---
fn rw19b_blocklist_fixture_without_a(fx: &Fx) -> String {
    let dir = format!("{}/blocklists", fx.dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(format!("{dir}/level1"), "192.0.2.0/24\n").unwrap();
    dir
}

// Registers the A88-shape observer (blocklist_enabled(), blocklists_.contains(A)) on the live session's blocklists.
/// # Safety
/// As rw19b_alt_install.
// SAFETY: the caller upholds the `# Safety` contract above
unsafe fn rw19b_bl_observe(s: *mut tr_session, a: tr_address, rec: Rw19BlRecords) -> ObserverTag {
    let sp = s as usize;
    // SAFETY: s is the live session (caller's contract); registering only adds the observer to the signal's list
    unsafe {
        (*s).blocklists_.observe_changes(move |()| {
            let session = sp as *const tr_session;
            // SAFETY: the observer runs inside an emit of the live session's blocklists and only reads (L2: no panic)
            let got = unsafe {
                (
                    (*session).blocklist_enabled(),
                    (*session).blocklists_.contains(&a),
                )
            };
            if let Ok(mut v) = rec.lock() {
                v.push(got);
            }
        })
    }
}

// G35a: tr_sessionReloadBlocklists emits after the lists are replaced.
// Kills: base M35a (emit above `blocklists_ = load_folder(..)` in Blocklists::load: the old lists, [(true,false)]); at
// S3b M35c (emit removed at the tr_sessionReloadBlocklists site: []).
#[test]
fn rw19b_reload_blocklists_observer() {
    let (fx, _g, saved) = rw19_start("rw19b-g35a");
    let dir = rw19b_blocklist_fixture_without_a(&fx);
    let a = tr_address::from_string(RW19_A).unwrap();
    let rec: Rw19BlRecords = Default::default();
    let sp = fx.session as usize;
    // SAFETY: the live session, on its thread (the entries' contract)
    let got = rw19_on_session(fx.session, move || unsafe {
        let s = sp as *mut tr_session;
        tr_blocklistSetEnabled(s, true);
        tr_sessionReloadBlocklists(s);
        let tag = rw19b_bl_observe(s, a, rec.clone());
        let wrote = std::fs::write(format!("{dir}/level1"), "10.5.6.7/8\n").is_ok();
        tr_sessionReloadBlocklists(s);
        let snap = rw19b_snapshot(&*rec);
        drop(tag);
        (wrote, snap)
    });
    assert_eq!(
        got,
        Some((true, vec![(true, true)])),
        "one emit, after the new lists (containing A) are in place"
    );
    rw19_stop(fx, saved);
}

// G35b: tr_blocklistSetContent emits after the primary list is pushed, and not when the file cannot be read.
// Kills: base M35b (emit above the push in update_primary_blocklist: [(true,false)]); at S3b M35d (emit removed at
// the tr_blocklistSetContent site: []), M35e (emit made unconditional there: a 2nd record on the failing call).
#[test]
fn rw19b_set_content_observer() {
    let (fx, _g, saved) = rw19_start("rw19b-g35b");
    let _ = rw19b_blocklist_fixture_without_a(&fx);
    let content = format!("{}/rw19b-content.txt", fx.dir);
    std::fs::write(&content, "10.5.6.7/8\n").unwrap();
    let missing = format!("{}/rw19b-missing.txt", fx.dir);
    let a = tr_address::from_string(RW19_A).unwrap();
    let rec: Rw19BlRecords = Default::default();
    let sp = fx.session as usize;
    // SAFETY: the live session, on its thread (the entries' contract)
    let got = rw19_on_session(fx.session, move || unsafe {
        let s = sp as *mut tr_session;
        tr_blocklistSetEnabled(s, true);
        tr_sessionReloadBlocklists(s);
        let tag = rw19b_bl_observe(s, a, rec.clone());
        let n1 = tr_blocklistSetContent(s, Some(content.as_bytes()));
        let snap1 = rw19b_snapshot(&*rec);
        let n2 = tr_blocklistSetContent(s, Some(missing.as_bytes()));
        let snap2 = rw19b_snapshot(&*rec);
        drop(tag);
        (n1, snap1, n2, snap2)
    });
    assert_eq!(
        got,
        Some((1, vec![(true, true)], 0, vec![(true, true)])),
        "one emit after the push (A now blocked); none on the failing call"
    );
    rw19_stop(fx, saved);
}

// G26b: a peer read crossing a block boundary flushes the cached block it covers before reading the disk.
// Block 1 is written to disk, block 0 is cached; the read [BlockSize-8, BlockSize+8) is not a cache hit (F6).
// Kills: base M26a (flush_range removed from Cache::read: [0 x 8, 0x5A x 8], block 0 still cached); at S2 M26c (the
// flush range starts at `last`: the same).
#[test]
fn rw19b_peer_read_flushes_overlapping_cache() {
    let (fx, _g, saved) = rw19_start("rw19b-g26b");
    let tor = rw19_torrent(&fx, b"rw19b-g26b");
    let (t, session) = (tor as usize, fx.session as usize);
    // the verify a new torrent gets on add finishes first, so nothing else touches its files
    let first_done = rw19_poll(|| {
        // SAFETY: t is the live torrent; read on the session thread
        rw19_on_session(session as *mut tr_session, move || unsafe {
            (*(t as *const tr_torrent)).activity()
        }) == Some(TR_STATUS_STOPPED)
    });
    let bs = tr_block_info::BlockSize as usize;
    // SAFETY: the live session and torrent, on the session thread; each `&mut` (torrent, cache) ends with its statement
    let got = rw19_on_session(fx.session, move || unsafe {
        let s = session as *mut tr_session;
        let tor = t as *mut tr_torrent;
        let loc1 = (*tor).block_loc(1);
        let w1 = crate::inout::tr_ioWrite(tor, &loc1, &vec![0x5Au8; bs]);
        let w0 = match (*s).cache.as_deref_mut() {
            Some(c) => c.write_block_in(
                &(*s).torrents_,
                (*tor).id(),
                0,
                Some(Box::new(vec![0xA5u8; bs])),
            ),
            None => -1,
        };
        let loc = (*tor).byte_loc((bs - 8) as u64);
        let mut buf = [0u8; 16];
        let (rc, len) = match (*s).cache.as_deref_mut() {
            Some(c) => (
                c.read_block_slice(&(*s).torrents_, &*tor, &loc, &mut buf),
                c.len(),
            ),
            None => (-1, usize::MAX),
        };
        (w1, w0, rc, buf, len)
    });
    let mut want = [0x5Au8; 16];
    want[..8].fill(0xA5);
    assert!(first_done, "the verify on add did not finish");
    assert_eq!(
        got,
        Some((0, 0, 0, want, 0)),
        "rc 0, bytes [0xA5 x 8, 0x5A x 8], the cache flushed (len 0)"
    );
    rw19_stop(fx, saved);
}

// --- RW-19b Miri tests (design r3 sec. 4): session-less, pub API only. Under `cargo test` they pass; under Miri
// (`MIRI_ONLY=rw19b_miri scripts/miri.sh rw18_regress`) the base form is the expected Stacked Borrows error, rc 0
// after their stage (S1, S3b), whose D-697 lines are the marked call lines and the stub's signature line.

// Alt setter at base: `set_weekdays(&mut self)` stays protected while the scheduler's set_active reaches the
// mediator, which reads the owner through the raw root (Rw19AltStub; time() = 0 is in every minute of the
// begin 0 / end 0 schedule).
#[test]
fn rw19b_miri_alt_setter_reads_owner() {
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
    let mut settings = tr_session_alt_speeds__Settings::new();
    settings.scheduler_enabled = true;
    settings.use_on_these_weekdays = 0;
    settings.minute_begin = 0;
    settings.minute_end = 0;
    // SAFETY: p is the live box; load holds no reference across its mediator call
    unsafe { tr_session_alt_speeds::load(p, settings) };
    seen.set(None);
    // the call S1 changes (base: what tr_sessionSetAltSpeedDay calls)
    // SAFETY: p is the live box
    unsafe {
        let d = (*p).set_weekdays_decide(TR_SCHED_ALL);
        if let Some(a) = d {
            tr_session_alt_speeds::set_active__2(
                p,
                a,
                tr_session_alt_speeds__Mediator__ChangeReason::Scheduler,
                false,
            )
        }
    };
    // SAFETY: p is the live box
    let (active, want) = unsafe {
        (
            (*p).is_active(),
            (*p).speed_limit(TR_UP)
                .count(crate::values::SpeedUnits::KByps),
        )
    };
    assert!(active, "the scheduler turned alt speeds on");
    assert_eq!(seen.get(), Some(want));
    // SAFETY: p came from Box::into_raw above and is freed once
    drop(unsafe { Box::from_raw(p) });
}

// Alt user set at base: `set_active(&mut self)` stays protected while the mediator reads the owner through the raw
// root. No libc.
#[test]
fn rw19b_miri_alt_use_alt_speed_reads_owner() {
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
    // the call S1 changes (base: what tr_sessionUseAltSpeed calls)
    // SAFETY: p is the live box
    unsafe {
        tr_session_alt_speeds::set_active__2(
            p,
            true,
            tr_session_alt_speeds__Mediator__ChangeReason::User,
            false,
        )
    };
    // SAFETY: p is the live box
    let want = unsafe { (*p).speed_limit(TR_UP) }.count(crate::values::SpeedUnits::KByps);
    assert_eq!(seen.get(), Some(want));
    // SAFETY: p came from Box::into_raw above and is freed once
    drop(unsafe { Box::from_raw(p) });
}

// Mediator re-entry (32c): the stub's is_active_changed calls set_active on its owner once. At base the outer
// mediator call holds a protected `&mut` of the stub and the inner one reborrows it from the same Box.
struct Rw19bReenterStub {
    owner: std::rc::Rc<std::cell::Cell<*mut tr_session_alt_speeds>>,
    done: std::cell::Cell<bool>,
}
impl tr_session_alt_speeds__Mediator for Rw19bReenterStub {
    fn is_active_changed(
        &self,
        is_active: bool,
        _reason: tr_session_alt_speeds__Mediator__ChangeReason,
    ) {
        let owner = self.owner.get();
        if !self.done.get() && !owner.is_null() {
            self.done.set(true);
            // SAFETY: owner is the live boxed object this mediator belongs to (set right after its Box::into_raw)
            unsafe {
                (*owner).set_active(
                    !is_active,
                    tr_session_alt_speeds__Mediator__ChangeReason::User,
                )
            };
        }
    }
    fn time(&mut self) -> i64 {
        0
    }
}

#[test]
fn rw19b_miri_alt_mediator_reenters() {
    let owner: std::rc::Rc<std::cell::Cell<*mut tr_session_alt_speeds>> =
        std::rc::Rc::new(std::cell::Cell::new(std::ptr::null_mut()));
    let stub = Rw19bReenterStub {
        owner: owner.clone(),
        done: std::cell::Cell::new(false),
    };
    let p: *mut tr_session_alt_speeds =
        Box::into_raw(Box::new(tr_session_alt_speeds::new(Box::new(stub))));
    owner.set(p);
    // outer call, the same at S0 and S1: load holds no reference to the object across its forced set_active__2
    // SAFETY: p is the live box
    unsafe { tr_session_alt_speeds::load(p, tr_session_alt_speeds__Settings::default()) };
    // SAFETY: p is the live box
    let active = unsafe { (*p).is_active() };
    assert!(active, "the re-entering mediator flipped the flag once");
    // SAFETY: p came from Box::into_raw above and is freed once
    drop(unsafe { Box::from_raw(p) });
}

// Blocklists::load at base: `load(&mut self)` stays protected across its emit, and the observer reads the
// blocklists through the raw root.
#[test]
fn rw19b_miri_blocklists_load_emit_reads_through_raw() {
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
    let folder =
        std::env::temp_dir().join(format!("rw19b-miri-no-such-dir-{}", std::process::id()));
    let folder = folder.to_string_lossy().into_owned();
    // the call S3b changes (base: `load(&mut self)`, which emits)
    // SAFETY: bl is the live box
    unsafe {
        (*bl).load_quiet(folder.as_bytes(), true);
        (*bl).emit_changed();
    }
    assert_eq!(seen.get(), Some(0));
    drop(tag);
    // SAFETY: bl came from Box::into_raw above and is freed once
    drop(unsafe { Box::from_raw(bl) });
}

// --- RW-19b S2 code review F2: own-path write-error order (read, flush_file, stop). Appended (D-697: no line above
// changed). A two-file torrent `D` (files D/a, D/b, 32 KiB each) whose path `<download_dir>/D` is a regular file, so
// every write of the torrent fails with ENOTDIR, also as root (the cacheTrimErrorGoesToOwningTorrent recipe). Block 0
// is cached, then the case flushes it through the caller's own torrent reference. The snapshot pins: the write rc, the
// case rc, the cache length after, the torrent's error type and message, is_running_, and the queued log records of
// this torrent in order (local error before the stop, the nested close-flush of stop_now, then the outer EIO or
// discard). Passes on S2 (5191ec48) and on its parent b322833d (ci-logs/A92-S2-errpath-goldens-*.log).

// (w0, rc, cache len, error type, errmsg, is_running_, [(level, message)]); the fixture dir reads `<dir>` in messages
type Rw19bErrSnap = (i32, i32, usize, i32, String, bool, Vec<(i32, String)>);

fn rw19b_two_file_torrent(fx: &Fx) -> *mut tr_torrent {
    let mut benc: Vec<u8> = b"d4:infod5:filesld6:lengthi32768e4:pathl1:aeed6:lengthi32768e4:pathl1:beee4:name1:D12:piece lengthi16384e6:pieces80:".to_vec();
    benc.extend_from_slice(&[0x5Au8; 80]);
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

// The snapshot of one case, on the session thread (drains this torrent's log records).
// RW-19b S8a (R2, BUG-93): moved out of the case's closure unchanged, so mode 0 can take it one task later.
// SAFETY: callers pass the live session and torrent and run on the session thread (the closure's own contract)
unsafe fn rw19b_own_flush_error_snap(
    s: *mut tr_session,
    tor: *mut tr_torrent,
    dir: String,
    top: std::path::PathBuf,
    w0: i32,
    rc: i32,
) -> Rw19bErrSnap {
    // SAFETY: callers pass the live session and torrent (this fn's caller contract, see the SAFETY note on the fn)
    let id = unsafe { (*tor).id() };
    // SAFETY: callers pass the live session and torrent (this fn's caller contract, see the SAFETY note on the fn)
    let len = unsafe { (*s).cache.as_deref() }.map_or(usize::MAX, |c| c.len());
    // SAFETY: callers pass the live session and torrent (this fn's caller contract, see the SAFETY note on the fn)
    let et = unsafe { (*tor).error().error_type() }.0 as i32;
    // SAFETY: callers pass the live session and torrent (this fn's caller contract, see the SAFETY note on the fn)
    let em = String::from_utf8_lossy(unsafe { (*tor).error().errmsg() }).into_owned();
    // SAFETY: callers pass the live session and torrent (this fn's caller contract, see the SAFETY note on the fn)
    let running = unsafe { (*tor).is_running_ };
    // this torrent's records only: its name, its path, or its id in the cache/session flush messages
    let flush = format!("Failed to flush torrent {id};");
    let discard = format!("Discarding unflushed cached blocks of torrent {id}");
    let logs: Vec<(i32, String)> = tr_logGetQueue_vec()
        .into_iter()
        .map(|m| {
            (
                m.level.0 as i32,
                m.name,
                String::from_utf8_lossy(&m.message).into_owned(),
            )
        })
        .filter(|(_, name, msg)| {
            name.as_slice() == b"D"
                || msg.contains(&dir)
                || msg.starts_with(&flush)
                || *msg == discard
        })
        .map(|(level, _, msg)| (level, msg.replace(&dir, "<dir>")))
        .collect();
    let _ = std::fs::remove_file(&top);
    (w0, rc, len, et, em, running, logs)
}

// mode 0: read_block_slice of [bs-8, bs+8); 1: flush_file(file 0); 2: tr_torrentStop
fn rw19b_own_flush_error_case(label: &'static str, mode: u8) -> (bool, Option<Rw19bErrSnap>) {
    let (fx, _g, saved) = rw19_start(label);
    let tor = rw19b_two_file_torrent(&fx);
    let (t, session) = (tor as usize, fx.session as usize);
    // the verify a new torrent gets on add finishes first, so nothing else touches its files
    let first_done = rw19_poll(|| {
        // SAFETY: t is the live torrent; read on the session thread
        rw19_on_session(session as *mut tr_session, move || unsafe {
            (*(t as *const tr_torrent)).activity()
        }) == Some(TR_STATUS_STOPPED)
    });
    tr_logSetLevel(TR_LOG_INFO);
    tr_logSetQueueEnabled(true);
    let bs = tr_block_info::BlockSize as usize;
    // SAFETY: the live session and torrent, on the session thread; each `&mut` (cache, fd pool) ends with its
    // statement, and tr_torrentStop gets the raw torrent pointer
    let got = rw19_on_session(fx.session, move || unsafe {
        let s = session as *mut tr_session;
        let tor = t as *mut tr_torrent;
        let id = (*tor).id();
        (*s).open_files_.close_torrent(id);
        let dir = String::from_utf8_lossy((*tor).current_dir().sv()).into_owned();
        let top = std::path::Path::new(&dir).join("D");
        let _ = std::fs::remove_dir_all(&top);
        let _ = std::fs::write(&top, b"x");
        let _ = tr_logGetQueue_vec();
        let w0 = match (*s).cache.as_deref_mut() {
            Some(c) => c.write_block_in(&(*s).torrents_, id, 0, Some(Box::new(vec![0xA5u8; bs]))),
            None => -1,
        };
        let rc = match mode {
            0 => {
                let loc = (*tor).byte_loc((bs - 8) as u64);
                let mut buf = [0u8; 16];
                tr_session::cache_read(s, &*tor, &loc, &mut buf)
            }
            1 => tr_session::cache_flush_file(s, (*tor).id(), 0),
            _ => {
                crate::torrent::tr_torrentStop(tor);
                0
            }
        };
        // mode 0 (RW-19b S8a, R2): the read's error step is queued, so its snapshot is taken in the next task
        if mode == 0 {
            return Err((w0, rc, dir, top));
        }
        Ok(rw19b_own_flush_error_snap(s, tor, dir, top, w0, rc))
    });
    let got = match got {
        // SAFETY: the live session and torrent, on the session thread (as above)
        Some(Err((w0, rc, dir, top))) => rw19_on_session(fx.session, move || unsafe {
            rw19b_own_flush_error_snap(
                session as *mut tr_session,
                t as *mut tr_torrent,
                dir,
                top,
                w0,
                rc,
            )
        }),
        Some(Ok(snap)) => Some(snap),
        None => None,
    };
    tr_logSetQueueEnabled(false);
    rw19_stop(fx, saved);
    (first_done, got)
}

fn rw19b_err_log(level: tr_log_level, msg: &str) -> (i32, String) {
    (level.0 as i32, msg.to_string())
}

const RW19B_ERR_MSG: &str = "Couldn't get 'D/a': Not a directory (20)";

fn rw19b_err_open() -> (i32, String) {
    rw19b_err_log(
        TR_LOG_ERROR,
        "Couldn't create '<dir>/D': File is in the way: <dir>/D (20)",
    )
}

#[test]
fn rw19b_own_flush_error_read() {
    let (first_done, got) = rw19b_own_flush_error_case("rw19b-errread", 0);
    assert!(first_done, "the verify on add did not finish");
    let logs = vec![
        rw19b_err_open(),
        rw19b_err_log(TR_LOG_INFO, "Pausing torrent"),
        rw19b_err_open(),
        rw19b_err_log(
            TR_LOG_ERROR,
            "Failed to flush torrent 1; its unwritten data is lost",
        ),
        rw19b_err_log(
            TR_LOG_ERROR,
            "Discarding unflushed cached blocks of torrent 1",
        ),
    ];
    assert_eq!(
        got,
        Some((0, libc::EIO, 0, 3, RW19B_ERR_MSG.to_string(), false, logs)),
        "read: EIO, cache empty, local error, stopped; error then stop, nested close-flush, discard"
    );
}

#[test]
fn rw19b_own_flush_error_flush_file() {
    let (first_done, got) = rw19b_own_flush_error_case("rw19b-errffile", 1);
    assert!(first_done, "the verify on add did not finish");
    let logs = vec![
        rw19b_err_open(),
        rw19b_err_log(TR_LOG_INFO, "Pausing torrent"),
        rw19b_err_open(),
        rw19b_err_log(
            TR_LOG_ERROR,
            "Failed to flush torrent 1; its unwritten data is lost",
        ),
        rw19b_err_log(
            TR_LOG_ERROR,
            "Discarding unflushed cached blocks of torrent 1",
        ),
    ];
    assert_eq!(
        got,
        Some((0, libc::ENOTDIR, 0, 3, RW19B_ERR_MSG.to_string(), false, logs)),
        "flush_file: the errno, cache empty, local error, stopped; error then stop, nested close-flush, discard"
    );
}

#[test]
fn rw19b_own_flush_error_stop() {
    let (first_done, got) = rw19b_own_flush_error_case("rw19b-errstop", 2);
    assert!(first_done, "the verify on add did not finish");
    let logs = vec![
        rw19b_err_log(TR_LOG_INFO, "Pausing torrent"),
        rw19b_err_open(),
        rw19b_err_log(TR_LOG_INFO, "Pausing torrent"),
        rw19b_err_open(),
        rw19b_err_log(
            TR_LOG_ERROR,
            "Failed to flush torrent 1; its unwritten data is lost",
        ),
        rw19b_err_log(
            TR_LOG_ERROR,
            "Discarding unflushed cached blocks of torrent 1",
        ),
        rw19b_err_log(
            TR_LOG_ERROR,
            "Failed to flush torrent 1; its unwritten data is lost",
        ),
        rw19b_err_log(
            TR_LOG_ERROR,
            "Discarding unflushed cached blocks of torrent 1",
        ),
    ];
    assert_eq!(
        got,
        Some((0, 0, 0, 3, RW19B_ERR_MSG.to_string(), false, logs)),
        "stop: rc 0, cache empty, local error, stopped; outer stop, error then nested stop, two close-flushes"
    );
}

// G35c: tr_sessionInit loads the blocklist folder (initImpl's `blocklists_.load`, moved to the init closure by S3a).
// Kills: at S3a M35f (the init load line removed from tr_sessionInit's closure: 0 rules).
#[test]
fn rw19b_init_loads_blocklist() {
    let _g = crate::shim::gtest::global_state_lock();
    let saved = tr_logGetLevel();
    let dir = fresh_dir("rw19b-g35c");
    std::fs::create_dir_all(format!("{dir}/blocklists")).unwrap();
    std::fs::write(format!("{dir}/blocklists/level1"), "10.5.6.7/8\n").unwrap();
    let port = free_port();
    let session = tr_sessionInit(dir.as_bytes(), false, &base_settings(&dir, port));
    let _ = rw18_trace::take(dir.as_bytes());
    let fx = Fx { dir, session, port };
    let sp = fx.session as usize;
    // SAFETY: the live session, on its thread; the closure only reads
    let got = rw19_on_session(fx.session, move || unsafe {
        tr_blocklistGetRuleCount(&*(sp as *const tr_session))
    });
    assert_eq!(got, Some(1), "the init load read the blocklist folder");
    rw19_stop(fx, saved);
}

// G30 (RW-19b S5, design sec. 4): tr_torrentNew registers the torrent (session `addTorrent`: table, queue, swarm) before
// the resume load, so the resume `add_pex` finds the swarm. One closure: the resume file of the torrent (only `peers2`,
// two public IPv4 peers) is written, then tr_torrentNew. Snapshot: (resume written, metainfo set, returned pointer,
// `torrents_.get(id)`, swarm non-null, queue position, the swarm's interesting connectable peers, sorted).
// Kills: at S5 M30a (the addTorrent call moved below `init_load_resume_`: the resume `add_pex` runs before the swarm
// exists, `expect("the torrent has a swarm")` in tr_peerMgrAddPex panics on the session thread; container only).
type Rw19bG30Snap = (bool, bool, usize, usize, bool, usize, Vec<String>);

#[test]
fn rw19b_add_torrent_from_new_registers_root() {
    let (fx, _g, saved) = rw19_start("rw19b-g30");
    let zero_block_sha1: [u8; 20] = [
        0x89, 0x72, 0x56, 0xb6, 0x70, 0x9e, 0x1a, 0x4d, 0xa9, 0xda, 0xba, 0x92, 0xb6, 0xbd, 0xe3,
        0x9c, 0xcf, 0xcc, 0xd8, 0xc1,
    ];
    let mut benc: Vec<u8> =
        b"d4:infod6:lengthi65536e4:name9:rw19b-g3012:piece lengthi16384e6:pieces80:".to_vec();
    for _ in 0..4 {
        benc.extend_from_slice(&zero_block_sha1);
    }
    benc.extend_from_slice(b"ee");
    let session = fx.session as usize;
    // SAFETY: the live session, on its thread; the ctor is created, used and freed in the closure; tr_torrentNew gets
    // the ctor by `&mut` and returns the raw torrent, which is only read here (each `&` ends with its statement)
    let got: Option<Rw19bG30Snap> = rw19_on_session(fx.session, move || unsafe {
        let s = session as *mut tr_session;
        let mut ctor = crate::torrent_ctor::tr_ctorNew(&*s);
        let mut error = crate::error::tr_error::new();
        let set = crate::torrent_ctor::tr_ctorSetMetainfo(
            &mut ctor,
            benc.as_ptr() as *const std::ffi::c_char,
            benc.len(),
            Some(&mut error),
        );
        crate::torrent_ctor::tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
        let pex: Vec<crate::peer_mgr::tr_pex> = [&b"1.2.3.4:51413"[..], &b"5.6.7.8:6881"[..]]
            .iter()
            .filter_map(|a| crate::net::tr_socket_address::from_string(a))
            .map(|a| crate::peer_mgr::tr_pex::new__2(a, 0))
            .collect();
        let mut map = tr_variant__Map::new__2(1);
        map.insert_or_assign(TR_KEY_peers2, crate::peer_mgr::tr_pex::to_variant__2(&pex));
        let path = ctor.metainfo().resume_file((*s).resumeDir());
        let wrote =
            pex.len() == 2 && tr_variant_serde::benc().to_file(&tr_variant::new__2(map), &path);
        let tor: *mut tr_torrent = crate::torrent::tr_torrentNew(Some(&mut ctor), None);
        crate::torrent_ctor::tr_ctorFree(ctor);
        if tor.is_null() {
            return (wrote, set, 0, 0, false, usize::MAX, Vec::new());
        }
        let in_table = (*s).torrents_.get((*tor).id()) as usize;
        let has_swarm = !(*tor).swarm_ptr().is_null();
        let pos = (*tor).queue_position();
        let mut peers: Vec<String> = if has_swarm {
            crate::peer_mgr::tr_peerMgrGetPeers(
                &*tor,
                crate::net::TR_AF_INET.0,
                crate::peer_mgr::TR_PEERS_INTERESTING,
                50,
            )
            .iter()
            .map(|p| String::from_utf8_lossy(&p.display_name()).into_owned())
            .collect()
        } else {
            Vec::new()
        };
        peers.sort();
        (wrote, set, tor as usize, in_table, has_swarm, pos, peers)
    });
    let (wrote, set, tor, in_table, has_swarm, pos, peers) =
        got.expect("session thread did not answer");
    assert!(wrote && set, "fixture: resume file written, metainfo set");
    assert_ne!(tor, 0, "torrent created");
    assert_eq!(
        in_table, tor,
        "the table holds the pointer tr_torrentNew returned"
    );
    assert!(has_swarm, "addTorrent made the swarm");
    assert_eq!(pos, 0, "queue position assigned");
    assert_eq!(
        peers,
        vec!["1.2.3.4:51413".to_string(), "5.6.7.8:6881".to_string()],
        "the resume peers reached the swarm's connectable pool"
    );
    rw19_stop(fx, saved);
}

// G15 (RW-19b S6, design sec. 4): the metadata completion of a magnet torrent runs its effects in the upstream order of
// `set_metainfo`: the `got_metainfo_` observer, then `session->onMetadataCompleted` (the session metadata callback),
// then the dirty/edited tail; the metadata download is reset only after all of them. Two paths in one closure: item 15
// (`on_have_all_metainfo`, the step the queued completion runs, after the last metadata piece was stored) and item 15b
// (`tr_torrentSetMetainfoFromFile`). Each probe records the torrent's state as it sees it. Snapshot: (piece set complete,
// from-file result, probe lines, end lines).
// Kills: base and S6 M15 (in `set_metainfo_raw` the drain moved below `set_metainfo_session_`: "cb" before "got");
// S6 M15r / M15f (the metadata download reset moved above the raw `set_metainfo_raw` call in `on_have_all_metainfo` /
// `tr_torrentSetMetainfoFromFile`; base: above `set_metainfo` in `use_new_metainfo` / `use_metainfo_from_file`): dl=false.
static RW19B_G15_REC: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn rw19b_g15_line(tag: &str, t: &tr_torrent) -> String {
    let exists = |p: Vec<u8>| std::path::Path::new(&*String::from_utf8_lossy(&p)).exists();
    format!(
        "{tag} id={} meta={} dl={} dirty={} edited={} tfile={} mfile={}",
        t.id(),
        t.has_metainfo(),
        t.metadata_download_.is_some(),
        t.is_dirty(),
        t.date_edited_ != 0,
        exists(t.torrent_file()),
        exists(t.magnet_file())
    )
}

fn rw19b_g15_rec(line: String) {
    if let Ok(mut v) = RW19B_G15_REC.lock() {
        v.push(line);
    }
}

fn rw19b_g15_metadata_cb(_s: *mut tr_session, tor: *mut tr_torrent, _ud: *mut c_void) {
    // L2: records only.
    // SAFETY: tor is the live torrent onMetadataCompleted passes; read only, the `&` ends with the statement
    rw19b_g15_rec(rw19b_g15_line("cb", unsafe { &*tor }));
}

// The info dict of a 64 KiB torrent of four zero pieces named `name`.
fn rw19b_g15_info(name: &[u8]) -> Vec<u8> {
    let zero_block_sha1: [u8; 20] = [
        0x89, 0x72, 0x56, 0xb6, 0x70, 0x9e, 0x1a, 0x4d, 0xa9, 0xda, 0xba, 0x92, 0xb6, 0xbd, 0xe3,
        0x9c, 0xcf, 0xcc, 0xd8, 0xc1,
    ];
    let mut info: Vec<u8> = b"d6:lengthi65536e4:name".to_vec();
    info.extend_from_slice(format!("{}:", name.len()).as_bytes());
    info.extend_from_slice(name);
    info.extend_from_slice(b"12:piece lengthi16384e6:pieces80:");
    for _ in 0..4 {
        info.extend_from_slice(&zero_block_sha1);
    }
    info.extend_from_slice(b"e");
    info
}

type Rw19bG15Snap = (bool, bool, Vec<String>, Vec<String>);

#[test]
fn rw19b_metainfo_completion_order() {
    let (fx, _g, saved) = rw19_start("rw19b-g15");
    if let Ok(mut v) = RW19B_G15_REC.lock() {
        v.clear();
    }
    let info_a = rw19b_g15_info(b"rw19b-g15a");
    let info_b = rw19b_g15_info(b"rw19b-g15b");
    let mut torrent_b: Vec<u8> = b"d4:info".to_vec();
    torrent_b.extend_from_slice(&info_b);
    torrent_b.extend_from_slice(b"e");
    let path_b = format!("{}/rw19b-g15b-source.torrent", fx.dir);
    std::fs::write(&path_b, &torrent_b).unwrap();
    let session = fx.session as usize;
    // SAFETY: the live session, on its thread; both torrents are created here and stay live until rw19_stop; every
    // `(*t)` / `&mut *s` reborrow ends with its statement; the observers and the metadata callback only record
    let got: Option<Rw19bG15Snap> = rw19_on_session(fx.session, move || unsafe {
        let s = session as *mut tr_session;
        let magnet = |info: &[u8]| -> *mut tr_torrent {
            let hash = crate::crypto_utils::tr_sha1::digest((info,));
            let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
            let mut ctor = crate::torrent_ctor::tr_ctorNew(&*s);
            let ok = ctor.set_metainfo_from_magnet_link(hex.as_bytes(), None);
            crate::torrent_ctor::tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
            let tor = if ok {
                crate::torrent::tr_torrentNew(Some(&mut ctor), None)
            } else {
                std::ptr::null_mut()
            };
            crate::torrent_ctor::tr_ctorFree(ctor);
            tor
        };
        let (tor_a, tor_b) = (magnet(&info_a), magnet(&info_b));
        if tor_a.is_null() || tor_b.is_null() {
            return (false, false, Vec::new(), Vec::new());
        }
        tr_sessionSetMetadataCallback(&mut *s, Some(rw19b_g15_metadata_cb), std::ptr::null_mut());
        let mut tags = Vec::new();
        for (t, size) in [(tor_a, info_a.len()), (tor_b, info_b.len())] {
            (*t).maybe_start_metadata_transfer(size as i64);
            (*t).set_dirty(false);
            (*t).date_edited_ = 0;
            let tp = t as usize;
            tags.push((*t).got_metainfo_.observe(Box::new(move |_a| {
                rw19b_g15_rec(rw19b_g15_line("got", &*(tp as *const tr_torrent)))
            })));
        }
        // item 15: the last metadata piece is stored, then the completion step the queued closure runs
        let full = (*tor_a)
            .metadata_download_
            .as_deref_mut()
            .map(|m| m.set_metadata_piece(0, &info_a))
            .unwrap_or(false);
        if full {
            tr_torrent::on_have_all_metainfo(tor_a);
        }
        // item 15b
        let mut metainfo = crate::torrent_metainfo::tr_torrent_metainfo::new();
        let parsed = metainfo.parse_benc(&torrent_b, None);
        let set = match std::ffi::CString::new(path_b) {
            Ok(c) if parsed => crate::torrent::tr_torrentSetMetainfoFromFile(tor_b, &metainfo, &c),
            _ => false,
        };
        drop(tags);
        tr_sessionSetMetadataCallback(&mut *s, None, std::ptr::null_mut());
        let end = vec![
            rw19b_g15_line("end", &*tor_a),
            rw19b_g15_line("end", &*tor_b),
        ];
        (full, set, rw19b_snapshot(&RW19B_G15_REC), end)
    });
    let (full, set, rec, end) = got.expect("session thread did not answer");
    for l in rec.iter().chain(end.iter()) {
        println!("G15 {l}");
    }
    assert!(full, "the one metadata piece completes the download");
    assert!(set, "tr_torrentSetMetainfoFromFile accepted the metainfo");
    let probe = |tag: &str, id: i32, dl: bool, tail: bool| {
        format!("{tag} id={id} meta=true dl={dl} dirty={tail} edited={tail} tfile=true mfile=false")
    };
    assert_eq!(
        rec,
        vec![
            probe("got", 1, true, false),
            probe("cb", 1, true, false),
            probe("got", 2, true, false),
            probe("cb", 2, true, false),
        ],
        "probe order: got_metainfo_, then onMetadataCompleted, both before the tail and the download reset"
    );
    assert_eq!(
        end,
        vec![probe("end", 1, false, true), probe("end", 2, false, true)],
        "end state: tail run, download reset"
    );
    rw19_stop(fx, saved);
}

// --- RW-19b S7a goldens (design RW-19b-S7-design.md r3 sec. 5: G24a, G24k, G24h). Appended (D-697: no line above
// changed). One session-thread closure each (one `unsafe` block), snapshot returned, asserts on the test thread; own
// static counters; every session callback set in the closure is reset there; a removed torrent is only looked up by id.
use super::test_fixtures::{torr, torr_mut};

// A two-file torrent `name` (files a and b, 16 KiB each, one zero piece each) whose data is written before the add:
// `corrupt_a` writes file a with ones (piece 0 fails the verify: TR_LEECH, file b complete), else both files hold zeros
// (TR_SEED). The mtimes are moved one hour ahead so the add verifies the data (as test_fixtures.014, BUG-63). Returns the
// torrent once the verify on add has finished (paused, stopped, piece 1 checked).
fn rw19b_s7_torrent(fx: &Fx, name: &str, corrupt_a: bool) -> *mut tr_torrent {
    let zero_block_sha1: [u8; 20] = [
        0x89, 0x72, 0x56, 0xb6, 0x70, 0x9e, 0x1a, 0x4d, 0xa9, 0xda, 0xba, 0x92, 0xb6, 0xbd, 0xe3,
        0x9c, 0xcf, 0xcc, 0xd8, 0xc1,
    ];
    let dir = std::path::Path::new(&fx.dir).join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let later = std::time::SystemTime::now() + Duration::from_secs(3600);
    for (f, byte) in [("a", u8::from(corrupt_a)), ("b", 0u8)] {
        let p = dir.join(f);
        std::fs::write(&p, vec![byte; 16384]).unwrap();
        std::fs::OpenOptions::new()
            .write(true)
            .open(&p)
            .unwrap()
            .set_modified(later)
            .unwrap();
    }
    let mut benc: Vec<u8> = format!(
        "d4:infod5:filesld6:lengthi16384e4:pathl1:aeed6:lengthi16384e4:pathl1:beee4:name{}:{}12:piece lengthi16384e6:pieces40:",
        name.len(),
        name
    )
    .into_bytes();
    benc.extend_from_slice(&zero_block_sha1);
    benc.extend_from_slice(&zero_block_sha1);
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
    let (t, session) = (tor as usize, fx.session as usize);
    let verified = rw19_poll(|| {
        rw19_on_session(session as *mut tr_session, move || {
            let tor = torr(t as *const tr_torrent);
            tor.activity() == TR_STATUS_STOPPED && tor.has_piece(1)
        }) == Some(true)
    });
    assert!(verified, "the verify on add did not finish");
    tor
}

// G24a: tr_torrentStart on the session thread starts inline: `date_started_` (set only in start_in_session_thread) is 0
// before the call and set on return. Snapshot (before == 0, after != 0).
// Kills: M24a base (`start`: run_for_torrent -> queue_session_thread), M24b at S7a (the same in `start_by_id`): (true, false).
#[test]
fn rw19b_start_on_session_thread_is_inline() {
    let (fx, _g, saved) = rw19_start("rw19b-g24a");
    let tor = rw19b_s7_torrent(&fx, "rw19b-g24a", false);
    let t = tor as usize;
    // SAFETY: t is the live torrent (owned by the session); the call and the reads run on the session thread, and every
    // `(*t)` / `&mut *t` reborrow ends with its statement
    let got = rw19_on_session(fx.session, move || unsafe {
        let t = t as *mut tr_torrent;
        let before = (*t).date_started_;
        crate::torrent::tr_torrentStart(t);
        (before == 0, (*t).date_started_ != 0)
    });
    assert_eq!(got, Some((true, true)), "started on return");
    rw19_stop(fx, saved);
}

static RW19B_G24K_HITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn rw19b_g24k_completeness(
    tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    RW19B_G24K_HITS.fetch_add(1, Ordering::SeqCst);
    // tr_torrentRemove runs inline on the session thread and frees the torrent before it returns
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { crate::torrent::tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
}

// G24k: a start whose completeness callback removes (frees) the torrent: start_in_session_thread returns at the BUG-86
// gone check and nothing reads or writes the torrent afterwards. Complete stopped torrent, `completeness_` forced to
// TR_LEECH (as bug86_regress.rs), a counting and removing completeness callback. Snapshot (hits, gone) = (1, true).
// Kills: M24k (the gone-return in start_in_session_thread removed: its tail writes freed memory; ASan
// heap-use-after-free).
#[test]
fn rw19b_start_completeness_callback_removes_torrent() {
    let (fx, _g, saved) = rw19_start("rw19b-g24k");
    let tor = rw19b_s7_torrent(&fx, "rw19b-g24k", false);
    RW19B_G24K_HITS.store(0, Ordering::SeqCst);
    let (t, session) = (tor as usize, fx.session as usize);
    // SAFETY: the live session and torrent, on the session thread; every reborrow ends with its statement; after
    // tr_torrentStart the torrent is only looked up by id (it may be freed)
    let got = rw19_on_session(fx.session, move || unsafe {
        let (s, t) = (session as *mut tr_session, t as *mut tr_torrent);
        let id = (*t).id();
        (*t).completeness_ = TR_LEECH;
        tr_sessionSetCompletenessCallback(
            &mut *s,
            Some(rw19b_g24k_completeness),
            std::ptr::null_mut(),
        );
        crate::torrent::tr_torrentStart(t);
        tr_sessionSetCompletenessCallback(&mut *s, None, std::ptr::null_mut());
        (
            RW19B_G24K_HITS.load(Ordering::SeqCst),
            (*s).torrents_.get(id).is_null(),
        )
    });
    assert_eq!(got, Some((1, true)), "one callback, torrent gone");
    rw19_stop(fx, saved);
}

static RW19B_G24H_HITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn rw19b_g24h_completeness(
    _tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    RW19B_G24H_HITS.fetch_add(1, Ordering::SeqCst);
}

// G24h: with complete-verify on, a running torrent whose wanted set becomes complete is verified and the recheck stops
// there (upstream `tr_torrentVerify(this); return;`): the completeness callback does not run. Partial torrent (file a
// corrupt), started in the closure, then file a set unwanted. Snapshot (verify_state_ != None, hits) = (true, 0).
// Kills: M24h (the return after the verify removed; base `return None` in recheck_completeness_head_, S7a `break 'head
// None` in recheck_completeness_queued): the callback runs, (true, 1).
#[test]
fn rw19b_complete_verify_breaks_head() {
    let (fx, _g, saved) = rw19_start("rw19b-g24h");
    let tor = rw19b_s7_torrent(&fx, "rw19b-g24h", true);
    RW19B_G24H_HITS.store(0, Ordering::SeqCst);
    let (t, session) = (tor as usize, fx.session as usize);
    // SAFETY: the live session and torrent, on the session thread; every reborrow ends with its statement
    let got = rw19_on_session(fx.session, move || unsafe {
        let (s, t) = (session as *mut tr_session, t as *mut tr_torrent);
        crate::torrent::tr_torrentStart(t);
        let running = (*t).is_running();
        tr_sessionSetCompleteVerifyEnabled(&mut *s, true);
        tr_sessionSetCompletenessCallback(
            &mut *s,
            Some(rw19b_g24h_completeness),
            std::ptr::null_mut(),
        );
        crate::torrent::tr_torrentSetFileDLs(t, &[0], false);
        tr_sessionSetCompletenessCallback(&mut *s, None, std::ptr::null_mut());
        tr_sessionSetCompleteVerifyEnabled(&mut *s, false);
        (
            running,
            (*t).verify_state_ != crate::torrent::tr_torrent__VerifyState::None,
            RW19B_G24H_HITS.load(Ordering::SeqCst),
        )
    });
    assert_eq!(
        got,
        Some((true, true, 0)),
        "running, verify queued, no completeness callback"
    );
    rw19_stop(fx, saved);
}

// --- RW-19b S7b goldens (design RW-19b-S7-design.md r3 sec. 5: G24c, G24f, G24g). Appended (D-697: no line above
// changed). Same rules as the S7a goldens: one session-thread closure each (one `unsafe` block), snapshot returned,
// asserts on the test thread; own static counters; every session callback set in the closure is reset there; nothing
// is leaked (paths are owned by the closure, the ctor is freed, the session is closed by `rw19_stop`).

// G24c: tr_torrentSetDownloadDir of a new torrent whose data is not a seed (file a corrupt, and the new directory is
// empty) verifies inline on the session thread (upstream `tr_torrentVerify(this)` in set_download_dir): on return the
// torrent is queued for the verify. Snapshot `verify_state_ != None` = true.
// Kills: M24c base (the verify call in set_download_dir removed), M24d at S7b (`tr_torrentVerify(this)` queued): false.
#[test]
fn rw19b_set_download_dir_verifies_inline() {
    let (fx, _g, saved) = rw19_start("rw19b-g24c");
    let tor = rw19b_s7_torrent(&fx, "rw19b-g24c", true);
    let other = std::path::Path::new(&fx.dir).join("rw19b-g24c-other");
    std::fs::create_dir_all(&other).unwrap();
    let other_c = std::ffi::CString::new(other.to_string_lossy().as_bytes()).unwrap();
    let t = tor as usize;
    // SAFETY: t is the live torrent (owned by the session); the call and the read run on the session thread, and every
    // `(*t)` / `&mut *t` reborrow ends with its statement
    let got = rw19_on_session(fx.session, move || unsafe {
        let t = t as *mut tr_torrent;
        crate::torrent::tr_torrentSetDownloadDir(t, Some(other_c.as_c_str()));
        (*t).verify_state_ != crate::torrent::tr_torrent__VerifyState::None
    });
    assert_eq!(got, Some(true), "verify queued on return");
    rw19_stop(fx, saved);
}

static RW19B_G24F_HITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn rw19b_g24f_completeness(
    _tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    RW19B_G24F_HITS.fetch_add(1, Ordering::SeqCst);
}

// Sets the mtime of the files a and b in `dir` two hours back (older than a `date_added_` of one hour ago).
fn rw19b_age_files(dir: &std::path::Path) {
    let past = std::time::SystemTime::now() - Duration::from_secs(7200);
    for f in ["a", "b"] {
        std::fs::OpenOptions::new()
            .write(true)
            .open(dir.join(f))
            .unwrap()
            .set_modified(past)
            .unwrap();
    }
}

// G24f: the seed branch of set_download_dir for a new torrent (the data moved to a new directory, every file older than
// `date_added_`, as bug86_regress.rs's SetDownloadDir test): `set_has_all`, the recheck (its head writes `date_done_ =
// tr_time()` and the completeness callback runs), then `date_done_ = date_added_` ("Must be after
// recheck_completeness()"). `date_added_` is one hour back, so it differs from `tr_time()`; `completeness_` is forced to
// TR_LEECH so the recheck sees a change; the callback counts and does not remove. Snapshot (date_done_ == date_added_,
// hits) = (true, 1).
// Kills: M24f (the `date_done_` store moved above the recheck): the head overwrites it with tr_time(): (false, 1).
#[test]
fn rw19b_set_download_dir_date_done_after_recheck() {
    let (fx, _g, saved) = rw19_start("rw19b-g24f");
    let tor = rw19b_s7_torrent(&fx, "rw19b-g24f", false);
    let new_dir = std::path::Path::new(&fx.dir).join("rw19b-g24f-dl2");
    std::fs::create_dir_all(&new_dir).unwrap();
    std::fs::rename(
        std::path::Path::new(&fx.dir).join("rw19b-g24f"),
        new_dir.join("rw19b-g24f"),
    )
    .unwrap();
    rw19b_age_files(&new_dir.join("rw19b-g24f"));
    let new_dir_c = std::ffi::CString::new(new_dir.to_string_lossy().as_bytes()).unwrap();
    RW19B_G24F_HITS.store(0, Ordering::SeqCst);
    let (t, session) = (tor as usize, fx.session as usize);
    // SAFETY: the live session and torrent, on the session thread; every reborrow ends with its statement; the callback
    // does not remove the torrent
    let got = rw19_on_session(fx.session, move || unsafe {
        let (s, t) = (session as *mut tr_session, t as *mut tr_torrent);
        let added = crate::utils::tr_time() - 3600;
        (*t).date_added_ = added;
        (*t).completeness_ = TR_LEECH;
        tr_sessionSetCompletenessCallback(
            &mut *s,
            Some(rw19b_g24f_completeness),
            std::ptr::null_mut(),
        );
        crate::torrent::tr_torrentSetDownloadDir(t, Some(new_dir_c.as_c_str()));
        tr_sessionSetCompletenessCallback(&mut *s, None, std::ptr::null_mut());
        (
            (*t).date_done_ == added,
            RW19B_G24F_HITS.load(Ordering::SeqCst),
        )
    });
    assert_eq!(
        got,
        Some((true, 1)),
        "date_done_ = date_added_ after the recheck"
    );
    rw19_stop(fx, saved);
}

static RW19B_G24G_HITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn rw19b_g24g_completeness(
    _tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    RW19B_G24G_HITS.fetch_add(1, Ordering::SeqCst);
}

// G24g: the seed branch of on_metainfo_completed (a magnet torrent gets its metainfo from a file while its complete data
// is on disk and older than `date_added_`, as bug86_regress.rs's SetMetainfoFromFile test): the recheck's head writes
// `date_done_ = tr_time()`, then `date_done_ = date_added_`. A two-file torrent (zero data, mtimes two hours back) added
// as a magnet link of its info hash, paused; `date_added_` one hour back; counting (not removing) callback. Snapshot
// (date_done_ == date_added_, hits) = (true, 1).
// Kills: M24g (in on_metainfo_completed the `date_done_` store moved above the recheck): (false, 1).
#[test]
fn rw19b_metainfo_completed_date_done_after_recheck() {
    let (fx, _g, saved) = rw19_start("rw19b-g24g");
    let name = "rw19b-g24g";
    let zero_block_sha1: [u8; 20] = [
        0x89, 0x72, 0x56, 0xb6, 0x70, 0x9e, 0x1a, 0x4d, 0xa9, 0xda, 0xba, 0x92, 0xb6, 0xbd, 0xe3,
        0x9c, 0xcf, 0xcc, 0xd8, 0xc1,
    ];
    let data = std::path::Path::new(&fx.dir).join(name);
    std::fs::create_dir_all(&data).unwrap();
    for f in ["a", "b"] {
        std::fs::write(data.join(f), vec![0u8; 16384]).unwrap();
    }
    rw19b_age_files(&data);
    let mut benc: Vec<u8> = format!(
        "d4:infod5:filesld6:lengthi16384e4:pathl1:aeed6:lengthi16384e4:pathl1:beee4:name{}:{}12:piece lengthi16384e6:pieces40:",
        name.len(),
        name
    )
    .into_bytes();
    benc.extend_from_slice(&zero_block_sha1);
    benc.extend_from_slice(&zero_block_sha1);
    benc.extend_from_slice(b"ee");
    let file = std::path::Path::new(&fx.dir).join("rw19b-g24g-source.torrent");
    std::fs::write(&file, &benc).unwrap();
    let file_c = std::ffi::CString::new(file.to_string_lossy().as_bytes()).unwrap();
    let mut metainfo = crate::torrent_metainfo::tr_torrent_metainfo::new();
    assert!(metainfo.parse_benc(&benc, None), "metainfo rejected");
    let mut ctor = crate::torrent_ctor::tr_ctorNew(sess(&fx));
    assert!(
        ctor.set_metainfo_from_magnet_link(&metainfo.base.magnet(), None),
        "magnet rejected"
    );
    crate::torrent_ctor::tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
    let tor: *mut tr_torrent = crate::torrent::tr_torrentNew(Some(&mut ctor), None);
    crate::torrent_ctor::tr_ctorFree(ctor);
    assert!(!tor.is_null(), "magnet torrent not created");
    RW19B_G24G_HITS.store(0, Ordering::SeqCst);
    let (t, session) = (tor as usize, fx.session as usize);
    // SAFETY: the live session and torrent, on the session thread; every reborrow ends with its statement;
    // tr_torrentSetMetainfoFromFile gets the raw torrent with no reference live (its contract); the callback does not
    // remove the torrent
    let got = rw19_on_session(fx.session, move || unsafe {
        let (s, t) = (session as *mut tr_session, t as *mut tr_torrent);
        let added = crate::utils::tr_time() - 3600;
        (*t).date_added_ = added;
        tr_sessionSetCompletenessCallback(
            &mut *s,
            Some(rw19b_g24g_completeness),
            std::ptr::null_mut(),
        );
        let used = crate::torrent::tr_torrentSetMetainfoFromFile(t, &metainfo, file_c.as_c_str());
        tr_sessionSetCompletenessCallback(&mut *s, None, std::ptr::null_mut());
        (
            used,
            (*t).date_done_ == added,
            RW19B_G24G_HITS.load(Ordering::SeqCst),
        )
    });
    assert_eq!(
        got,
        Some((true, true, 1)),
        "metainfo used, date_done_ = date_added_ after the recheck"
    );
    rw19_stop(fx, saved);
}

// --- RW-19b S7c goldens (design RW-19b-S7-design.md r3 sec. 5: G36, G36b). Appended (D-697: no line above changed).
// Same rules as the S7a/S7b goldens: one session-thread closure each (one `unsafe` block), snapshot returned, asserts on
// the test thread; the removed torrent is only looked up by id afterwards (never handed to `torr()` or the teardown);
// paths are owned by the closure, the ctor is freed, the session is closed by `rw19_stop`.

// G36: tr_torrentRemove on the session thread removes inline (upstream `run_in_session_thread` runs the removal at once
// there): on return the torrent is no longer in the session table. Snapshot `torrents_.get(id).is_null()` = true.
// Kills: M36 (`run_for_torrent_with` in tr_torrentRemove -> `queue_session_thread`): false.
#[test]
fn rw19b_remove_on_session_thread_is_inline() {
    let (fx, _g, saved) = rw19_start("rw19b-g36");
    let tor = rw19b_s7_torrent(&fx, "rw19b-g36", false);
    let (t, session) = (tor as usize, fx.session as usize);
    // SAFETY: the live session and torrent, on the session thread; every reborrow ends with its statement; after
    // tr_torrentRemove the torrent is only looked up by id (it is freed)
    let got = rw19_on_session(fx.session, move || unsafe {
        let (s, t) = (session as *mut tr_session, t as *mut tr_torrent);
        let id = (*t).id();
        crate::torrent::tr_torrentRemove(t, false, None, std::ptr::null_mut());
        (*s).torrents_.get(id).is_null()
    });
    assert_eq!(got, Some(true), "removed on return");
    rw19_stop(fx, saved);
}

// G36b: tr_torrentRemove marks the torrent as deleting before the inline removal frees it, so the free removes its resume
// file (and does not save it again). The resume file is written in the closure first. Snapshot (resume file before,
// after, torrent gone) = (true, false, true).
// Kills: M36b (the `is_deleting_` store moved below `run_for_torrent_with`): the free keeps and re-saves the resume
// file, (true, true, true), and the late store writes freed memory (ASan heap-use-after-free).
#[test]
fn rw19b_remove_marks_deleting_before_inline_free() {
    let (fx, _g, saved) = rw19_start("rw19b-g36b");
    let tor = rw19b_s7_torrent(&fx, "rw19b-g36b", false);
    let (t, session) = (tor as usize, fx.session as usize);
    // SAFETY: the live session and torrent, on the session thread; every reborrow ends with its statement; after
    // tr_torrentRemove the torrent is only looked up by id (it is freed)
    let got = rw19_on_session(fx.session, move || unsafe {
        let (s, t) = (session as *mut tr_session, t as *mut tr_torrent);
        let id = (*t).id();
        (*t).set_dirty(true);
        (*t).save_resume_file();
        let resume = String::from_utf8_lossy(&(*t).resume_file()).into_owned();
        let before = std::path::Path::new(&resume).exists();
        crate::torrent::tr_torrentRemove(t, false, None, std::ptr::null_mut());
        (
            before,
            std::path::Path::new(&resume).exists(),
            (*s).torrents_.get(id).is_null(),
        )
    });
    assert_eq!(
        got,
        Some((true, false, true)),
        "resume file written, removed by the free, torrent gone"
    );
    rw19_stop(fx, saved);
}

// --- RW-19b S7d golden (design RW-19b-S7-design.md r3 sec. 5: G24e). Appended (D-697: no line above changed). Same rules
// as the S7a-S7c goldens: one session-thread closure (one `unsafe` block), snapshot returned, asserts on the test thread;
// the queue settings live in the test's own fixture session (closed by `rw19_stop`); the ctor is freed; the second
// torrent is removed in the closure (it is never handed to the teardown, and it is gone before any announce could run).

// G24e: with the download queue on and its one slot held by a started leech A, tr_torrentStart of a second leech B queues
// it (TR_STATUS_DOWNLOAD_WAIT, `date_started_` still 0), and tr_torrentStartNow(B) bypasses the full queue and starts it
// inline (`date_started_` set only in start_in_session_thread). B is the ubuntu asset metainfo (another info hash, no
// local data, paused). Snapshot (queued and not started after Start, started after StartNow) = (true, true).
// Kills: M24e (tr_torrentStartNow passes `bypass_queue = false`): (true, false).
#[test]
fn rw19b_start_now_bypasses_full_queue_inline() {
    let (fx, _g, saved) = rw19_start("rw19b-g24e");
    let a = rw19b_s7_torrent(&fx, "rw19b-g24e", true);
    let path = format!(
        "{}/ubuntu-20.04.4-desktop-amd64.iso.torrent",
        crate::shim::gtest::LIBTRANSMISSION_TEST_ASSETS_DIR
    );
    let mut ctor = crate::torrent_ctor::tr_ctorNew(sess(&fx));
    assert!(
        ctor.set_metainfo_from_file(path.as_bytes(), None),
        "asset metainfo rejected"
    );
    crate::torrent_ctor::tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
    let b: *mut tr_torrent = crate::torrent::tr_torrentNew(Some(&mut ctor), None);
    crate::torrent_ctor::tr_ctorFree(ctor);
    assert!(!b.is_null(), "second torrent not created");
    let (ta, tb, session) = (a as usize, b as usize, fx.session as usize);
    let stopped = rw19_poll(|| {
        rw19_on_session(session as *mut tr_session, move || {
            torr(tb as *const tr_torrent).activity() == TR_STATUS_STOPPED
        }) == Some(true)
    });
    assert!(stopped, "the second torrent did not settle stopped");
    // SAFETY: the live session and torrents, on the session thread; every reborrow ends with its statement; B is only
    // removed at the end and not touched after that
    let got = rw19_on_session(fx.session, move || unsafe {
        let (s, a, b) = (
            session as *mut tr_session,
            ta as *mut tr_torrent,
            tb as *mut tr_torrent,
        );
        tr_sessionSetQueueEnabled(&mut *s, TR_DOWN, true);
        tr_sessionSetQueueSize(&mut *s, TR_DOWN, 1);
        crate::torrent::tr_torrentStart(a);
        let a_downloading = (*a).activity() == TR_STATUS_DOWNLOAD;
        crate::torrent::tr_torrentStart(b);
        let queued = (*b).activity() == TR_STATUS_DOWNLOAD_WAIT && (*b).date_started_ == 0;
        crate::torrent::tr_torrentStartNow(b);
        let started = (*b).date_started_ != 0;
        crate::torrent::tr_torrentRemove(b, false, None, std::ptr::null_mut());
        (a_downloading, queued, started)
    });
    assert_eq!(
        got,
        Some((true, true, true)),
        "slot held by A; B queued by Start; started by StartNow"
    );
    rw19_stop(fx, saved);
}

// --- RW-19b S7e goldens (design RW-19b-S7-design.md r3 sec. 2.2, form E1, OWNER ruling D-19050 S7e). Appended (D-697: no
// line above changed). Same rules as the S7a-S7d goldens: one session-thread closure each (one `unsafe` block), snapshot
// returned, asserts on the test thread; own static counters; every session callback set in the closure is reset there and
// every observer tag is dropped there; a removed torrent is only looked up by id; the session is closed by `rw19_stop`.
// Torrent: `rw19b_s7_torrent(.., corrupt_a = true)` (TR_LEECH, stopped; file 0 holds the only bad piece, so unwanting it
// completes the wanted set and the recheck runs the completeness callback).

fn rw19b_s7e_count(
    hits: &'static std::sync::atomic::AtomicUsize,
) -> crate::observable::SimpleObservable__Observer<(
    *mut tr_torrent,
    *const crate::transmission::tr_file_index_t,
    crate::transmission::tr_file_index_t,
    bool,
)> {
    Box::new(move |_a| {
        hits.fetch_add(1, Ordering::SeqCst);
    })
}

static RW19B_G7EA_HITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static RW19B_G7EA_SIGS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn rw19b_g7ea_completeness(
    _tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    RW19B_G7EA_HITS.fetch_add(1, Ordering::SeqCst);
}

// G7e-a: tr_torrentSetFileDLs (not bootstrapping) sets the wanted flag, rechecks inline (the completeness callback runs
// once) and only queues files_wanted_changed_ (BUG-13: the caller drains). Snapshot (signals before the drain, wanted(0),
// hits, signals after `emit_pending_signals`) = (0, false, 1, 1).
// Kills: M7e-a (SetFileDLs passes `is_bootstrapping = true`): no recheck, (0, false, 0, 1); M7e-b (SetFileDLs drains
// itself): (1, false, 1, 1).
#[test]
fn rw19b_set_file_dls_rechecks_inline_and_queues() {
    let (fx, _g, saved) = rw19_start("rw19b-g7ea");
    let tor = rw19b_s7_torrent(&fx, "rw19b-g7ea", true);
    RW19B_G7EA_HITS.store(0, Ordering::SeqCst);
    RW19B_G7EA_SIGS.store(0, Ordering::SeqCst);
    let (t, session) = (tor as usize, fx.session as usize);
    // SAFETY: the live session and torrent, on the session thread; every reborrow ends with its statement
    let got = rw19_on_session(fx.session, move || unsafe {
        let (s, t) = (session as *mut tr_session, t as *mut tr_torrent);
        let tag = (*t)
            .files_wanted_changed_
            .observe(rw19b_s7e_count(&RW19B_G7EA_SIGS));
        tr_sessionSetCompletenessCallback(
            &mut *s,
            Some(rw19b_g7ea_completeness),
            std::ptr::null_mut(),
        );
        crate::torrent::tr_torrentSetFileDLs(t, &[0], false);
        let before = RW19B_G7EA_SIGS.load(Ordering::SeqCst);
        let wanted = (*t).file_is_wanted(0);
        tr_torrent::emit_pending_signals(t);
        tr_sessionSetCompletenessCallback(&mut *s, None, std::ptr::null_mut());
        drop(tag);
        (
            before,
            wanted,
            RW19B_G7EA_HITS.load(Ordering::SeqCst),
            RW19B_G7EA_SIGS.load(Ordering::SeqCst),
        )
    });
    assert_eq!(
        got,
        Some((0, false, 1, 1)),
        "queued, unwanted, one completeness callback, drained once"
    );
    rw19_stop(fx, saved);
}

static RW19B_G7EB_HITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static RW19B_G7EB_SIGS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn rw19b_g7eb_completeness(
    _tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    RW19B_G7EB_HITS.fetch_add(1, Ordering::SeqCst);
}

// G7e-b: init_files_wanted is the bootstrapping path (upstream `set_files_wanted(.., /*is_bootstrapping*/ true)`): it sets
// the flag and emits files_wanted_changed_ before it returns, and neither marks the torrent dirty nor rechecks. Snapshot
// (wanted(0), dirty, hits, signals) = (false, false, 0, 1).
// Kills: M7e-c (init passes `is_bootstrapping = false`): the recheck runs, (false, false, 1, 1); M7e-d (init's drain
// removed): (false, false, 0, 0).
#[test]
fn rw19b_init_files_wanted_bootstraps_and_emits() {
    let (fx, _g, saved) = rw19_start("rw19b-g7eb");
    let tor = rw19b_s7_torrent(&fx, "rw19b-g7eb", true);
    RW19B_G7EB_HITS.store(0, Ordering::SeqCst);
    RW19B_G7EB_SIGS.store(0, Ordering::SeqCst);
    let (t, session) = (tor as usize, fx.session as usize);
    // SAFETY: the live session and torrent, on the session thread; every reborrow ends with its statement
    let got = rw19_on_session(fx.session, move || unsafe {
        let (s, t) = (session as *mut tr_session, t as *mut tr_torrent);
        let tag = (*t)
            .files_wanted_changed_
            .observe(rw19b_s7e_count(&RW19B_G7EB_SIGS));
        tr_sessionSetCompletenessCallback(
            &mut *s,
            Some(rw19b_g7eb_completeness),
            std::ptr::null_mut(),
        );
        (*t).set_dirty(false);
        let files: [crate::transmission::tr_file_index_t; 1] = [0];
        (*t).init_files_wanted(files.as_ptr(), files.len(), false);
        tr_sessionSetCompletenessCallback(&mut *s, None, std::ptr::null_mut());
        drop(tag);
        (
            (*t).file_is_wanted(0),
            (*t).is_dirty(),
            RW19B_G7EB_HITS.load(Ordering::SeqCst),
            RW19B_G7EB_SIGS.load(Ordering::SeqCst),
        )
    });
    assert_eq!(
        got,
        Some((false, false, 0, 1)),
        "unwanted, not dirty, no recheck, emitted once"
    );
    rw19_stop(fx, saved);
}

static RW19B_G7EC_HITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static RW19B_G7EC_SIGS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn rw19b_g7ec_completeness(
    _tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    RW19B_G7EC_HITS.fetch_add(1, Ordering::SeqCst);
}

// G7e-c: set_files_wanted (upstream's public member; no production caller, DC-02 candidate) is the non-bootstrapping
// path that drains itself: it rechecks inline (one callback) and has emitted files_wanted_changed_ on return. Snapshot
// (wanted(0), hits, signals) = (false, 1, 1).
// Kills: M7e-e (its drain removed): (false, 1, 0); M7e-f (it passes `is_bootstrapping = true`): (false, 0, 1).
#[test]
fn rw19b_set_files_wanted_rechecks_and_drains() {
    let (fx, _g, saved) = rw19_start("rw19b-g7ec");
    let tor = rw19b_s7_torrent(&fx, "rw19b-g7ec", true);
    RW19B_G7EC_HITS.store(0, Ordering::SeqCst);
    RW19B_G7EC_SIGS.store(0, Ordering::SeqCst);
    let (t, session) = (tor as usize, fx.session as usize);
    // SAFETY: the live session and torrent, on the session thread; every reborrow ends with its statement
    let got = rw19_on_session(fx.session, move || unsafe {
        let (s, t) = (session as *mut tr_session, t as *mut tr_torrent);
        let tag = (*t)
            .files_wanted_changed_
            .observe(rw19b_s7e_count(&RW19B_G7EC_SIGS));
        tr_sessionSetCompletenessCallback(
            &mut *s,
            Some(rw19b_g7ec_completeness),
            std::ptr::null_mut(),
        );
        let files: [crate::transmission::tr_file_index_t; 1] = [0];
        tr_torrent::set_files_wanted(t, files.as_ptr(), files.len(), false);
        tr_sessionSetCompletenessCallback(&mut *s, None, std::ptr::null_mut());
        drop(tag);
        (
            (*t).file_is_wanted(0),
            RW19B_G7EC_HITS.load(Ordering::SeqCst),
            RW19B_G7EC_SIGS.load(Ordering::SeqCst),
        )
    });
    assert_eq!(
        got,
        Some((false, 1, 1)),
        "unwanted, one completeness callback, drained on return"
    );
    rw19_stop(fx, saved);
}

static RW19B_G7ED_HITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn rw19b_g7ed_completeness(
    tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    RW19B_G7ED_HITS.fetch_add(1, Ordering::SeqCst);
    // tr_torrentRemove runs inline on the session thread and frees the torrent before it returns
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { crate::torrent::tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
}

// G7e-d: set_files_wanted whose completeness callback removes (frees) the torrent: the BUG-86 gone check after the queued
// call skips the drain, and nothing reads the torrent afterwards (no observer: its tag would outlive the torrent).
// Snapshot (hits, gone) = (1, true).
// Kills: MB86e (the gone check in set_files_wanted removed: the drain reads the freed torrent; ASan heap-use-after-free).
#[test]
fn rw19b_set_files_wanted_callback_removes_torrent() {
    let (fx, _g, saved) = rw19_start("rw19b-g7ed");
    let tor = rw19b_s7_torrent(&fx, "rw19b-g7ed", true);
    RW19B_G7ED_HITS.store(0, Ordering::SeqCst);
    let (t, session) = (tor as usize, fx.session as usize);
    // SAFETY: the live session and torrent, on the session thread; every reborrow ends with its statement; after the call
    // the torrent is only looked up by id (it is freed)
    let got = rw19_on_session(fx.session, move || unsafe {
        let (s, t) = (session as *mut tr_session, t as *mut tr_torrent);
        let id = (*t).id();
        tr_sessionSetCompletenessCallback(
            &mut *s,
            Some(rw19b_g7ed_completeness),
            std::ptr::null_mut(),
        );
        let files: [crate::transmission::tr_file_index_t; 1] = [0];
        tr_torrent::set_files_wanted(t, files.as_ptr(), files.len(), false);
        tr_sessionSetCompletenessCallback(&mut *s, None, std::ptr::null_mut());
        (
            RW19B_G7ED_HITS.load(Ordering::SeqCst),
            (*s).torrents_.get(id).is_null(),
        )
    });
    assert_eq!(got, Some((1, true)), "one callback, torrent gone");
    rw19_stop(fx, saved);
}

static RW19B_G7EE_HITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static RW19B_G7EE_SIGS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn rw19b_g7ee_completeness(
    _tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    RW19B_G7EE_HITS.fetch_add(1, Ordering::SeqCst);
}

// G7e-e: rpc torrent-set files-unwanted (rpcimpl `set_file_dls` through `gated`) rechecks inline (one callback) and the
// gated wrapper drains the queued signal. Snapshot (success, wanted(0), hits, signals) = (true, false, 1, 1).
// Kills: M7e-g (set_file_dls passes `is_bootstrapping = true`): (true, false, 0, 1).
#[test]
fn rw19b_rpc_files_unwanted_rechecks_and_drains() {
    let (fx, _g, saved) = rw19_start("rw19b-g7ee");
    let tor = rw19b_s7_torrent(&fx, "rw19b-g7ee", true);
    RW19B_G7EE_HITS.store(0, Ordering::SeqCst);
    RW19B_G7EE_SIGS.store(0, Ordering::SeqCst);
    let (t, session) = (tor as usize, fx.session as usize);
    // SAFETY: the live session and torrent, on the session thread; every reborrow ends with its statement
    let got = rw19_on_session(fx.session, move || unsafe {
        let (s, t) = (session as *mut tr_session, t as *mut tr_torrent);
        let id = (*t).id();
        let tag = (*t)
            .files_wanted_changed_
            .observe(rw19b_s7e_count(&RW19B_G7EE_SIGS));
        tr_sessionSetCompletenessCallback(
            &mut *s,
            Some(rw19b_g7ee_completeness),
            std::ptr::null_mut(),
        );
        let resp = rw19_rpc(
            s,
            &format!(
                r#"{{"method":"torrent-set","arguments":{{"ids":[{id}],"files-unwanted":[0]}},"tag":19}}"#
            ),
        );
        tr_sessionSetCompletenessCallback(&mut *s, None, std::ptr::null_mut());
        drop(tag);
        (
            resp.contains(r#""result":"success""#),
            (*t).file_is_wanted(0),
            RW19B_G7EE_HITS.load(Ordering::SeqCst),
            RW19B_G7EE_SIGS.load(Ordering::SeqCst),
        )
    });
    assert_eq!(
        got,
        Some((true, false, 1, 1)),
        "success, unwanted, one completeness callback, drained once"
    );
    rw19_stop(fx, saved);
}

// HK-45 (OWNER ruling): G5c, the golden for the `move_from_old_path = true` store in set_location_in_session_thread
// (the TR_LOC_MOVING store inside `if move_from_old_path`). G5 and G5b pass false, and every call through
// set_location_by_id stores MOVING first on the caller's thread, so that store masks the one under test: the test calls
// set_location_in_session_thread directly (pub(crate)) on the session thread with the state at -1. The state is only
// MOVING between the store and the final DONE/ERROR store, so it is read where the move runs inline code: the move to a
// path below a regular file fails, and the error branch calls tr_torrentStop, whose `stopped_` observers run inline;
// one registered here records the state. Expected: the observer sees MOVING once, the call ends with TR_LOC_ERROR.
// Kills: X1 (the MOVING store in set_location_in_session_thread removed: the observer sees -1).
#[test]
fn rw19_g5c_set_location_move_from_old_path_true() {
    let (fx, _g, saved) = rw19_start("rw19-g5c");
    let tor = rw19b_s7_torrent(&fx, "rw19-g5c", false);
    let blocker = std::path::Path::new(&fx.dir).join("rw19-g5c-blocker");
    std::fs::write(&blocker, b"not a directory").unwrap();
    let target = blocker.join("moved");
    let p = Box::into_raw(rw19_state());
    // SAFETY: p is freed (Box::from_raw) only after rw19_stop below, when no thread can use the reference; a panic before that leaks it
    let state: &'static AtomicI32 = unsafe { &*p };
    let seen: Arc<Mutex<Vec<i32>>> = Arc::default();
    let rec = seen.clone();
    let (t, sp) = (tor as usize, fx.session as usize);
    let target_b = target.to_string_lossy().as_bytes().to_vec();
    // SAFETY: the live session and torrent, on the session thread; every `(*t)` reborrow ends with its statement; the
    // observer only reads the state and records it (no panic, L2), and is dropped before the closure returns
    let got = rw19_on_session(fx.session, move || unsafe {
        let (s, t) = (sp as *mut tr_session, t as *mut tr_torrent);
        let id = (*t).id();
        let tag = (*t)
            .stopped_
            .observe(Box::new(move |_: (tr_torrent_id_t,)| {
                if let Ok(mut v) = rec.lock() {
                    v.push(state.load(Ordering::SeqCst));
                }
            }));
        let before = state.load(Ordering::SeqCst);
        tr_torrent::set_location_in_session_thread(s, id, &target_b, true, Some(state));
        drop(tag);
        before
    });
    assert_eq!(got, Some(-1), "the state starts at -1");
    let snap = seen.lock().unwrap().clone();
    assert_eq!(
        snap,
        vec![TR_LOC_MOVING as i32],
        "MOVING stored (move_from_old_path = true) before the move and still set when the stop runs"
    );
    assert_eq!(
        state.load(Ordering::SeqCst),
        TR_LOC_ERROR as i32,
        "the move below a regular file fails"
    );
    rw19_stop(fx, saved);
    // SAFETY: p is from Box::into_raw above; nothing can reach it any more (callback unset or session closed)
    drop(unsafe { Box::from_raw(p) });
}
