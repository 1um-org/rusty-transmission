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
                (*sp.get()).setSettings(&*vp.get(), true);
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
