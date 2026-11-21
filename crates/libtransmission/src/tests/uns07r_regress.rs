// UNS-07 rest (A88, D-9471) goldens, not translated from upstream (no line format, no ledger row). They pin what the
// `session_ref()` conversions in torrent.rs must keep: init-time session inheritance (speed limits, seed ratio, idle
// minutes with the BUG-12 clamp, sequential download, incomplete dir), `tr_torrent::stats` isStalled, an empty
// `set_bandwidth_group` re-parenting under the session top bandwidth, and `set_queue_position` marking the other
// torrents of the queue changed. Each test passes on the base and after the change.
use crate::log::*;
use crate::quark::*;
use crate::session::*;
use crate::torrent::tr_torrent;
use crate::transmission::*;
use crate::values::SpeedUnits;
use crate::variant::*;
use std::time::{Duration, Instant};

const WAIT: Duration = Duration::from_secs(30);

struct Fx {
    dir: String,
    session: *mut tr_session,
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn fresh_dir(label: &str) -> String {
    let d = std::env::temp_dir().join(format!("uns07r-{}-{}", label, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.to_str().unwrap().to_string()
}

// A session whose settings carry the values a new torrent inherits.
fn start(
    label: &str,
    edit: &dyn Fn(&mut tr_variant__Map, &str),
) -> (Fx, std::sync::MutexGuard<'static, ()>, tr_log_level) {
    let g = crate::shim::gtest::global_state_lock();
    let saved = tr_logGetLevel();
    let dir = fresh_dir(label);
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
        map.insert_or_assign(TR_KEY_peer_port, free_port() as i64);
        map.insert_or_assign(TR_KEY_download_dir, dir.as_bytes());
        map.insert_or_assign(TR_KEY_incomplete_dir, dir.as_bytes());
        edit(map, &dir);
    }
    let session = tr_sessionInit(dir.as_bytes(), false, &settings);
    (Fx { dir, session }, g, saved)
}

fn stop(fx: Fx, saved: tr_log_level) {
    // SAFETY: the session is live and closed once.
    unsafe { tr_sessionClose(fx.session, 5) };
    let _ = std::fs::remove_dir_all(&fx.dir);
    tr_logSetLevel(saved);
}

fn on_session<T: Send + 'static>(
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
    rx.recv_timeout(WAIT).ok()
}

fn poll(mut cond: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + WAIT;
    while Instant::now() < end {
        if cond() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    cond()
}

// A 64 KiB torrent of four zero pieces, no data on disk (the rw19 fixture).
fn torrent(fx: &Fx, name: &[u8], paused: bool) -> *mut tr_torrent {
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
    // SAFETY: fx.session is live until stop(); the test only reads it to make the ctor.
    let mut ctor = crate::torrent_ctor::tr_ctorNew(unsafe { &*fx.session });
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
    crate::torrent_ctor::tr_ctorSetPaused(&mut ctor, TR_FORCE, paused);
    let tor: *mut tr_torrent = crate::torrent::tr_torrentNew(Some(&mut ctor), None);
    crate::torrent_ctor::tr_ctorFree(ctor);
    assert!(!tor.is_null(), "torrent not created");
    tor
}

// A new torrent without resume data takes the session's speed limits, seed ratio, idle minutes (clamped to u16),
// sequential download and, when enabled, the incomplete dir.
#[test]
fn uns07r_new_torrent_inherits_session_defaults() {
    let (fx, _g, saved) = start("inherit", &|map, dir| {
        map.insert_or_assign(TR_KEY_speed_limit_up, 77i64);
        map.insert_or_assign(TR_KEY_speed_limit_down, 88i64);
        map.insert_or_assign(TR_KEY_ratio_limit, 2.5f64);
        map.insert_or_assign(TR_KEY_idle_seeding_limit, 70000i64);
        map.insert_or_assign(TR_KEY_sequential_download, true);
        map.insert_or_assign(TR_KEY_incomplete_dir_enabled, true);
        map.insert_or_assign(TR_KEY_incomplete_dir, format!("{dir}/inc").as_bytes());
    });
    let tor = torrent(&fx, b"uns07r-inherit", true) as usize;
    // SAFETY: tor is the live torrent; read on the session thread
    let got = on_session(fx.session, move || unsafe {
        let tor = &*(tor as *const tr_torrent);
        (
            tor.speed_limit(TR_UP).count(SpeedUnits::KByps),
            tor.speed_limit(TR_DOWN).count(SpeedUnits::KByps),
            tor.seed_ratio_mode() == TR_RATIOLIMIT_GLOBAL,
            tor.seed_ratio(),
            tor.idle_limit_mode() == TR_IDLELIMIT_GLOBAL,
            tor.idle_limit_minutes(),
            tor.is_sequential_download(),
            tor.incomplete_dir().sv().to_vec(),
        )
    });
    let got = got.expect("session thread did not answer");
    assert_eq!(got.0, 77.0, "up limit inherited");
    assert_eq!(got.1, 88.0, "down limit inherited");
    assert!(got.2, "seed ratio mode is global");
    assert_eq!(got.3, 2.5f32, "seed ratio inherited");
    assert!(got.4, "idle limit mode is global");
    assert_eq!(
        got.5,
        u16::MAX,
        "idle minutes above 65535 are clamped (BUG-12)"
    );
    assert!(got.6, "sequential download inherited");
    assert_eq!(
        got.7,
        format!("{}/inc", fx.dir).into_bytes(),
        "incomplete dir taken from the session"
    );
    stop(fx, saved);
}

// stats().isStalled follows the session's queue-stalled settings: a running torrent with no activity for longer
// than queue_stalled_minutes (0 here) is stalled; a paused one is not.
#[test]
fn uns07r_stats_is_stalled_follows_session_settings() {
    let (fx, _g, saved) = start("stalled", &|map, _| {
        map.insert_or_assign(TR_KEY_queue_stalled_enabled, true);
        map.insert_or_assign(TR_KEY_queue_stalled_minutes, 0i64);
    });
    let paused = torrent(&fx, b"uns07r-stalled-p", true) as usize;
    let running = torrent(&fx, b"uns07r-stalled-r", false) as usize;
    assert!(
        poll(|| on_session(fx.session, move || on_session_stats(running))
            .unwrap_or((0, false))
            .1),
        "the running idle torrent is stalled"
    );
    let (activity, is_stalled) =
        on_session(fx.session, move || on_session_stats(paused)).expect("no answer");
    assert_eq!(activity, TR_STATUS_STOPPED.0 as i64);
    assert!(!is_stalled, "a paused torrent is not stalled");
    stop(fx, saved);
}

fn on_session_stats(t: usize) -> (i64, bool) {
    // SAFETY: t is a live torrent, called on the session thread
    let st = unsafe { (*(t as *const tr_torrent)).stats() };
    (st.activity.0 as i64, st.isStalled)
}

// set_bandwidth_group("") parents the torrent under the session's top bandwidth.
#[test]
fn uns07r_empty_bandwidth_group_parents_under_session_top() {
    let (fx, _g, saved) = start("bwgroup", &|_, _| {});
    let tor = torrent(&fx, b"uns07r-bw", true) as usize;
    let session = fx.session as usize;
    // SAFETY: tor and session are live; run on the session thread
    let got = on_session(fx.session, move || unsafe {
        let tor = &mut *(tor as *mut tr_torrent);
        tor.set_bandwidth_group(b"");
        let session = &*(session as *const tr_session);
        (
            tor.bandwidth_group().sv().to_vec(),
            tor.bandwidth__2().has_parent(&session.top_bandwidth_),
        )
    });
    let (group, parented) = got.expect("session thread did not answer");
    assert!(group.is_empty(), "the group is cleared");
    assert!(
        parented,
        "the torrent bandwidth sits under the session top bandwidth"
    );
    stop(fx, saved);
}

// set_queue_position marks the torrents whose position changed as changed (the other one through the session table).
#[test]
fn uns07r_set_queue_position_marks_other_torrent_changed() {
    let (fx, _g, saved) = start("queue", &|_, _| {});
    let a = torrent(&fx, b"uns07r-qa", true) as usize;
    let b = torrent(&fx, b"uns07r-qb", true) as usize;
    let session = fx.session;
    let activity = move |t: usize| {
        // SAFETY: t is a live torrent, read on the session thread
        on_session(session, move || unsafe {
            (*(t as *const tr_torrent)).activity()
        })
    };
    // both new torrents are verified once on add: wait until that is over so nothing marks them changed later
    assert!(
        poll(|| {
            activity(a) == Some(TR_STATUS_STOPPED) && activity(b) == Some(TR_STATUS_STOPPED)
        }),
        "verify finished"
    );
    // the cached tr_time() lags the wall clock: poll (no fixed sleep) until the second torrent is quiet since `when`
    let mut when = 0;
    // SAFETY: a and b are live torrents; run on the session thread
    let quiet = poll(|| {
        when = crate::utils::tr_time() - 1;
        let w = when;
        // SAFETY: b is a live torrent; read on the session thread
        on_session(fx.session, move || unsafe {
            (*(b as *const tr_torrent)).has_changed_since(w)
        }) == Some(false)
    });
    assert!(quiet, "the second torrent is quiet before the move");
    // SAFETY: as above
    let after = on_session(fx.session, move || unsafe {
        let tor = &mut *(a as *mut tr_torrent);
        let pos = tor.queue_position();
        tor.set_queue_position(pos + 1);
        (
            (*(b as *const tr_torrent)).has_changed_since(when),
            tor.has_changed_since(when),
            tor.queue_position(),
        )
    });
    let (b_changed, a_changed, a_pos) = after.expect("session thread did not answer");
    assert!(
        b_changed,
        "the torrent that moved the other way is marked changed"
    );
    assert!(a_changed, "the moved torrent is marked changed");
    assert_eq!(a_pos, 1);
    stop(fx, saved);
}
