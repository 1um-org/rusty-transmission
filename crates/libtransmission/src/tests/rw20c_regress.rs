// RW-20 rest, phase 1 golden tests (B79; not translated from upstream, no line format, no ledger row). They pin the announce/scrape
// completion order and what the torrent sees, as the base code (a 1:1 port of upstream announcer.cc / announcer-udp.cc) produces it,
// before the raw receivers of announce/scrape/flushCloseMessages/upkeep/startShutdown/onAnnounceDone/onScrapeDone become safe:
// - order of the events of several completions, and of the events of one completion;
// - a UDP completion that arrives synchronously inside `upkeep` (the transport's timeout path) reaches the torrent before `upkeep`
//   returns, and a torrent callback may re-enter the announcer from there;
// - an announce never completes inside the `announce` call itself;
// - stop requests leave first in `upkeep` (flushCloseMessages before the walk), in the stop set's order, once;
// - completions after `resetTorrent` / `removeTorrent` find no tier (announce) or the new tier (scrape, by URL).
// - a multi-row scrape response updates and publishes row by row (the first torrent's event before the next row's update).
// No network except a local UDP socket that never answers (the UDP tracker of the timeout tests).
use super::test_fixtures::*;
use crate::announcer::*;
use crate::announcer_common::*;
use crate::interned_string::tr_interned_string;
use crate::net::tr_socket_address;
use crate::peer_mgr::tr_pex;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::transmission::*;
use crate::utils::tr_timeUpdate;
use crate::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn rw20c_ref<'a, T: ?Sized>(p: *mut T) -> &'a mut T {
    // SAFETY: every pointer passed is the live torrent, its announcer or session, exclusively used by the calling test
    unsafe { &mut *p }
}

fn rw20c_set_trackers(tor: *mut tr_torrent, list: &str) {
    let c = std::ffi::CString::new(list).unwrap();
    assert!(tr_torrentSetTrackerList(torr_mut(tor), Some(c.as_c_str())));
}

fn rw20c_impl(tor: *mut tr_torrent) -> *mut tr_announcer_impl {
    let root = rw20c_ref(torr(tor).session)
        .announcer_
        .as_deref_mut()
        .unwrap() as *mut dyn tr_announcer as *mut tr_announcer_root;
    rw20c_ref(root).inner_ptr()
}

fn rw20c_announcer(tor: *mut tr_torrent) -> &'static mut tr_torrent_announcer {
    let id = torr(tor).id();
    rw20c_ref(rw20c_impl(tor))
        .torrent_announcer(id)
        .expect("the torrent has an announcer")
}

thread_local! {
    // true while the test thread is inside tr_announcer_impl::upkeep
    static RW20C_IN_UPKEEP: Cell<bool> = const { Cell::new(false) };
}

// (event type, text, announce url, pex count, seeders, leechers, downloaders, delivered inside upkeep)
type Rw20cEvent = (
    u8,
    Vec<u8>,
    Vec<u8>,
    usize,
    Option<i64>,
    Option<i64>,
    Option<i64>,
    bool,
);
type Rw20cLog = Rc<RefCell<Vec<Rw20cEvent>>>;

// replaces the torrent's tracker callback by a recorder; `then` runs after each event is recorded (re-entry cases)
fn rw20c_record_then(
    tor: *mut tr_torrent,
    then: Box<dyn FnMut(&mut tr_torrent, &tr_tracker_event)>,
) -> Rw20cLog {
    let log: Rw20cLog = Default::default();
    let sink = log.clone();
    let mut then = then;
    rw20c_announcer(tor).callback = Some(Box::new(
        move |t: &mut tr_torrent, ev: &tr_tracker_event| {
            // SAFETY: the text points at the message that is live for the duration of the callback; it is only read
            let text = unsafe { &*ev.text }.to_vec();
            let inside = RW20C_IN_UPKEEP.with(|f| f.get());
            sink.borrow_mut().push((
                ev.r#type.0,
                text,
                ev.announce_url.sv().to_vec(),
                ev.pex.len(),
                ev.seeders,
                ev.leechers,
                ev.downloaders,
                inside,
            ));
            then(t, ev);
        },
    ));
    log
}

fn rw20c_record(tor: *mut tr_torrent) -> Rw20cLog {
    rw20c_record_then(
        tor,
        Box::new(|_t: &mut tr_torrent, _ev: &tr_tracker_event| {}),
    )
}

// one upkeep pass on the test thread (the caller holds the session lock)
fn rw20c_upkeep(tor: *mut tr_torrent) {
    RW20C_IN_UPKEEP.with(|f| f.set(true));
    // SAFETY: the impl is the live announcer of the session, and the caller holds the session lock
    unsafe { tr_announcer_impl::upkeep(rw20c_impl(tor)) };
    RW20C_IN_UPKEEP.with(|f| f.set(false));
}

// every tier idle: nothing to announce or scrape (scrapeAt 0 keeps the scrape pass out)
fn rw20c_quiet(tor: *mut tr_torrent) {
    for tier in rw20c_announcer(tor).tiers.iter_mut() {
        tier.announce_events.clear();
        tier.isAnnouncing = false;
        tier.isScraping = false;
        tier.announceAt = 0;
        tier.scrapeAt = 0;
    }
}

fn rw20c_response(tor: *mut tr_torrent) -> tr_announce_response {
    let mut response = tr_announce_response::new();
    response.info_hash = *torr(tor).info_hash();
    response.did_connect = true;
    response
}

fn rw20c_announce_done(
    tor: *mut tr_torrent,
    tier_id: usize,
    event: tr_announce_event,
    running: bool,
    response: &tr_announce_response,
) {
    // SAFETY: the impl is the live announcer of the session
    unsafe {
        tr_announcer_impl::onAnnounceDone(rw20c_impl(tor), tier_id, event, running, response)
    };
}

fn rw20c_scrape_done(tor: *mut tr_torrent, response: &tr_scrape_response) {
    // SAFETY: the impl is the live announcer of the session
    unsafe { tr_announcer_impl::onScrapeDone(rw20c_impl(tor), response) };
}

fn rw20c_scrape_response(
    tor: *mut tr_torrent,
    scrape_url: tr_interned_string,
    seeders: i64,
) -> tr_scrape_response {
    let mut response = tr_scrape_response::new();
    response.did_connect = true;
    response.row_count = 1;
    response.scrape_url = scrape_url;
    response.rows[0].info_hash = *torr(tor).info_hash();
    response.rows[0].seeders = Some(seeders);
    response.rows[0].leechers = Some(seeders + 1);
    response.rows[0].downloads = Some(seeders + 2);
    response.rows[0].downloaders = Some(seeders + 3);
    response
}

// a local UDP "tracker" that never answers; the session's UDP announcer connects to it and times out
fn rw20c_silent_udp() -> (std::net::UdpSocket, u16) {
    let sock = std::net::UdpSocket::bind("127.0.0.1:0").expect("bind a local udp socket");
    sock.set_nonblocking(true).unwrap();
    let port = sock.local_addr().unwrap().port();
    (sock, port)
}

// upkeep until the silent tracker got the connect request (the IPv4 lookup finished and the connection attempt started)
fn rw20c_wait_connect(tor: *mut tr_torrent, sock: &std::net::UdpSocket) -> bool {
    let mut buf = [0u8; 2048];
    for _ in 0..300 {
        rw20c_upkeep(tor);
        if let Ok((n, _)) = sock.recv_from(&mut buf) {
            // a UDP tracker connect request is 16 bytes: protocol id, action 0 (connect), transaction id
            return n == 16 && buf[8..12] == [0, 0, 0, 0];
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    false
}

// moves tr_time() past the UDP connection and request timeouts and runs upkeep until `done` holds; the session thread's
// one-second clock may set the time back between the update and the upkeep, so the pair is retried
fn rw20c_upkeep_after_timeouts(tor: *mut tr_torrent, done: &dyn Fn() -> bool) -> bool {
    let mut ok = false;
    for _ in 0..100 {
        tr_timeUpdate(crate::shim::time_now() + 100);
        rw20c_upkeep(tor);
        if done() {
            ok = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    tr_timeUpdate(crate::shim::time_now());
    ok
}

fn rw20c_remove(tor: *mut tr_torrent) {
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
}

// completions are delivered in the order they arrive, each with its events in upstream order, and each completion's events
// all reach the torrent before the next completion starts
TEST_F!(
    SessionTest,
    rw20c_completion_order_across_responses,
    |this| {
        // HK-49: stamps times; take turns with the clock-moving tests
        let _global = global_state_lock();
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        rw20c_set_trackers(
            tor,
            "http://rw20c-o1.example/announce\n\nhttp://rw20c-o2.example/announce",
        );
        let session = torr(tor).session;
        let lock = session_ref(session).session_lock();
        rw20c_quiet(tor);
        let log = rw20c_record(tor);
        let (id0, id1) = (
            rw20c_announcer(tor).tiers[0].id,
            rw20c_announcer(tor).tiers[1].id,
        );
        let scrape_url0 = rw20c_announcer(tor).tiers[0].trackers[0]
            .scrape_info
            .expect("http tracker has a scrape url");
        // 1: tier 1 announce, success with a warning, counts and one peer
        let mut r1 = rw20c_response(tor);
        r1.warning = b"w1".to_vec();
        r1.seeders = Some(1);
        r1.leechers = Some(2);
        r1.pex.push(tr_pex {
            socket_address: tr_socket_address::new(),
            flags: 0,
        });
        rw20c_announce_done(tor, id1, TR_ANNOUNCE_EVENT_NONE, true, &r1);
        // 2: tier 0 scrape
        rw20c_scrape_done(tor, &rw20c_scrape_response(tor, scrape_url0, 30));
        // 3: tier 0 announce, tracker error (two trackers in the list: no Error event)
        let mut r3 = rw20c_response(tor);
        r3.errmsg = b"e0".to_vec();
        rw20c_announce_done(tor, id0, TR_ANNOUNCE_EVENT_NONE, true, &r3);
        // 4: tier 0 announce, success with counts only
        let mut r4 = rw20c_response(tor);
        r4.seeders = Some(9);
        r4.leechers = Some(8);
        rw20c_announce_done(tor, id0, TR_ANNOUNCE_EVENT_NONE, true, &r4);
        {
            let l = log.borrow();
            // Peers and Counts events carry no announce url (upstream publishPeersPex / publishPeerCounts do not set it)
            let got: Vec<(
                u8,
                Vec<u8>,
                Vec<u8>,
                usize,
                Option<i64>,
                Option<i64>,
                Option<i64>,
            )> = l
                .iter()
                .map(|e| (e.0, e.1.clone(), e.2.clone(), e.3, e.4, e.5, e.6))
                .collect();
            let o1 = b"http://rw20c-o1.example/announce".to_vec();
            let o2 = b"http://rw20c-o2.example/announce".to_vec();
            EXPECT_EQ!(
                vec![
                    (
                        tr_tracker_event__Type::ErrorClear.0,
                        Vec::new(),
                        o2.clone(),
                        0usize,
                        None,
                        None,
                        None
                    ),
                    (
                        tr_tracker_event__Type::Warning.0,
                        b"w1".to_vec(),
                        o2.clone(),
                        0usize,
                        None,
                        None,
                        None
                    ),
                    (
                        tr_tracker_event__Type::Peers.0,
                        Vec::new(),
                        Vec::new(),
                        1usize,
                        None,
                        None,
                        None
                    ),
                    (
                        tr_tracker_event__Type::Counts.0,
                        Vec::new(),
                        Vec::new(),
                        0usize,
                        Some(1),
                        Some(2),
                        None
                    ),
                    (
                        tr_tracker_event__Type::Counts.0,
                        Vec::new(),
                        Vec::new(),
                        0usize,
                        Some(30),
                        Some(31),
                        Some(33)
                    ),
                    (
                        tr_tracker_event__Type::ErrorClear.0,
                        Vec::new(),
                        o1.clone(),
                        0usize,
                        None,
                        None,
                        None
                    ),
                    (
                        tr_tracker_event__Type::Counts.0,
                        Vec::new(),
                        Vec::new(),
                        0usize,
                        Some(9),
                        Some(8),
                        None
                    ),
                ],
                got
            );
            EXPECT_TRUE!(l.iter().all(|e| !e.7));
        }
        drop(lock);
        rw20c_remove(tor);
    }
);

// a UDP announce does not complete inside the `announce` call: the request is queued on the UDP tracker and the torrent sees
// nothing until a later upkeep; when the connection and the request time out, the completion runs synchronously inside
// `upkeep` (announcer_udp_.upkeep, the last step), and a torrent callback that re-enters the announcer from there (a manual
// announce) works and does not change the event order (the tier queue it leaves is the base order; see the queue check below)
TEST_F!(
    SessionTest,
    rw20c_udp_timeout_completes_inside_upkeep,
    |this| {
        // HK-49: this test moves the process clock; take turns with every other clock-moving test
        let _global = global_state_lock();
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        let (sock, port) = rw20c_silent_udp();
        let url = format!("udp://127.0.0.1:{}/announce", port);
        rw20c_set_trackers(tor, &url);
        let session = torr(tor).session;
        let lock = session_ref(session).session_lock();
        rw20c_quiet(tor);
        let reentered = Rc::new(Cell::new(0u32));
        let re = reentered.clone();
        let log = rw20c_record_then(
            tor,
            Box::new(move |t: &mut tr_torrent, ev: &tr_tracker_event| {
                if ev.r#type == tr_tracker_event__Type::Error {
                    re.set(re.get() + 1);
                    tr_announcerManualAnnounce(t);
                }
            }),
        );
        {
            let tier = &mut rw20c_announcer(tor).tiers[0];
            tier.announceAt = 1;
            tier.announce_events.push_back(TR_ANNOUNCE_EVENT_STARTED);
        }
        rw20c_upkeep(tor);
        // sent to the transport, not completed
        EXPECT_TRUE!(rw20c_announcer(tor).tiers[0].isAnnouncing);
        EXPECT_TRUE!(rw20c_announcer(tor).tiers[0].announce_events.is_empty());
        EXPECT_TRUE!(log.borrow().is_empty());
        // the UDP announcer is only read
        EXPECT_FALSE!(session_ref(session)
            .announcer_udp_
            .as_ref()
            .unwrap()
            .is_idle());
        ASSERT_TRUE!(rw20c_wait_connect(tor, &sock));
        EXPECT_TRUE!(log.borrow().is_empty());
        // HK-49: still announcing before the +100 s jump
        EXPECT_TRUE!(rw20c_announcer(tor).tiers[0].isAnnouncing);
        let l2 = log.clone();
        ASSERT_TRUE!(rw20c_upkeep_after_timeouts(tor, &move || !l2
            .borrow()
            .is_empty()));
        {
            let l = log.borrow();
            // one completion: the best failed response (the IPv4 connection failure: connected, not timed out, with a message);
            // a single-tracker list publishes it as an Error event, delivered inside upkeep
            EXPECT_EQ!(1, l.len());
            EXPECT_EQ!(tr_tracker_event__Type::Error.0, l[0].0);
            EXPECT_EQ!(b"IPv4 connection failed".to_vec(), l[0].1);
            EXPECT_EQ!(url.as_bytes().to_vec(), l[0].2);
            EXPECT_TRUE!(l[0].7);
        }
        EXPECT_EQ!(1, reentered.get());
        {
            let tier = &rw20c_announcer(tor).tiers[0];
            EXPECT_FALSE!(tier.isAnnouncing);
            EXPECT_FALSE!(tier.lastAnnounceSucceeded);
            EXPECT_FALSE!(tier.lastAnnounceTimedOut);
            EXPECT_EQ!(b"IPv4 connection failed".to_vec(), tier.last_announce_str);
            EXPECT_EQ!(1, tier.trackers[0].consecutive_failures);
            // the order of the base code, not of upstream (DEV announcer.660: the events reach the torrent after the tier update):
            // the error path queues the failed STARTED again, then the manual announce from the callback (re-entry inside upkeep)
            // appends NONE. Upstream publishes the Error before on_announce_error (A:1063-1072), so there the callback's NONE is
            // queued first and the STARTED push then drops it (A:845-848), leaving [STARTED]
            // (review B79-R1 finding 6; the real torrent callback never re-enters the announcer)
            EXPECT_EQ!(
                vec![TR_ANNOUNCE_EVENT_STARTED, TR_ANNOUNCE_EVENT_NONE],
                tier.announce_events.iter().copied().collect::<Vec<_>>()
            );
        }
        // the UDP announcer is only read
        EXPECT_TRUE!(session_ref(session)
            .announcer_udp_
            .as_ref()
            .unwrap()
            .is_idle());
        rw20c_quiet(tor);
        drop(lock);
        rw20c_remove(tor);
    }
);

// a UDP scrape completes the same way (inside upkeep, after the timeouts); a failed scrape publishes no event
TEST_F!(
    SessionTest,
    rw20c_udp_scrape_timeout_inside_upkeep,
    |this| {
        // HK-49: this test moves the process clock; take turns with every other clock-moving test
        let _global = global_state_lock();
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        let (sock, port) = rw20c_silent_udp();
        let url = format!("udp://127.0.0.1:{}/announce", port);
        rw20c_set_trackers(tor, &url);
        let session = torr(tor).session;
        let lock = session_ref(session).session_lock();
        rw20c_quiet(tor);
        let log = rw20c_record(tor);
        rw20c_announcer(tor).tiers[0].scrapeAt = 1;
        rw20c_upkeep(tor);
        EXPECT_TRUE!(rw20c_announcer(tor).tiers[0].isScraping);
        // the UDP announcer is only read
        EXPECT_FALSE!(session_ref(session)
            .announcer_udp_
            .as_ref()
            .unwrap()
            .is_idle());
        ASSERT_TRUE!(rw20c_wait_connect(tor, &sock));
        // HK-49: still scraping before the +100 s jump
        EXPECT_TRUE!(rw20c_announcer(tor).tiers[0].isScraping);
        let done = move || !rw20c_announcer(tor).tiers[0].isScraping;
        ASSERT_TRUE!(rw20c_upkeep_after_timeouts(tor, &done));
        EXPECT_TRUE!(log.borrow().is_empty());
        {
            let tier = &rw20c_announcer(tor).tiers[0];
            EXPECT_FALSE!(tier.lastScrapeSucceeded);
            EXPECT_FALSE!(tier.lastScrapeTimedOut);
            EXPECT_EQ!(b"IPv4 connection failed".to_vec(), tier.last_scrape_str);
            EXPECT_EQ!(1, tier.trackers[0].consecutive_failures);
        }
        // the UDP announcer is only read
        EXPECT_TRUE!(session_ref(session)
            .announcer_udp_
            .as_ref()
            .unwrap()
            .is_idle());
        rw20c_quiet(tor);
        drop(lock);
        rw20c_remove(tor);
    }
);

// upkeep sends the queued stops first (flushCloseMessages), in the stop set's order, each once, then the announces of the walk
TEST_F!(
    SessionTest,
    rw20c_upkeep_flushes_stops_before_walk,
    |this| {
        // HK-49: runs upkeep; take turns with the clock-moving tests
        let _global = global_state_lock();
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        rw20c_set_trackers(
            tor,
            "http://rw20c-s1.example/announce\n\nhttp://rw20c-s2.example/announce",
        );
        let session = torr(tor).session;
        let lock = session_ref(session).session_lock();
        rw20c_quiet(tor);
        // both tiers announced successfully while running, with different byte counts (tier 1 has more)
        let (id0, id1) = (
            rw20c_announcer(tor).tiers[0].id,
            rw20c_announcer(tor).tiers[1].id,
        );
        rw20c_announce_done(tor, id0, TR_ANNOUNCE_EVENT_NONE, true, &rw20c_response(tor));
        rw20c_announce_done(tor, id1, TR_ANNOUNCE_EVENT_NONE, true, &rw20c_response(tor));
        rw20c_quiet(tor);
        rw20c_announcer(tor).tiers[0].byteCounts[TR_ANN_UP as usize] = 10;
        rw20c_announcer(tor).tiers[1].byteCounts[TR_ANN_UP as usize] = 20;
        let sink = announce_test_sink::install();
        rw20c_ref(rw20c_impl(tor)).removeTorrent(torr(tor));
        EXPECT_TRUE!(sink.borrow().is_empty());
        rw20c_ref(rw20c_impl(tor)).addTorrent(torr(tor), None);
        {
            let tier = &mut rw20c_announcer(tor).tiers[0];
            tier.announce_events.clear();
            tier.isAnnouncing = false;
            tier.isScraping = false;
            tier.scrapeAt = 0;
            tier.announceAt = 1;
            tier.announce_events.push_back(TR_ANNOUNCE_EVENT_STARTED);
        }
        rw20c_announcer(tor).tiers[1].announce_events.clear();
        rw20c_announcer(tor).tiers[1].scrapeAt = 0;
        rw20c_upkeep(tor);
        // the stop set is ordered by StopsCompare: transferred volume ascending first (tier 0: 10 bytes, tier 1: 20), as upstream's std::set
        EXPECT_EQ!(
            vec![
                (
                    b"http://rw20c-s1.example/announce".to_vec(),
                    TR_ANNOUNCE_EVENT_STOPPED
                ),
                (
                    b"http://rw20c-s2.example/announce".to_vec(),
                    TR_ANNOUNCE_EVENT_STOPPED
                ),
                (
                    b"http://rw20c-s1.example/announce".to_vec(),
                    TR_ANNOUNCE_EVENT_STARTED
                ),
            ],
            *sink.borrow()
        );
        // flushed once: the next upkeep sends nothing more
        rw20c_quiet(tor);
        rw20c_upkeep(tor);
        EXPECT_EQ!(3, sink.borrow().len());
        announce_test_sink::uninstall();
        rw20c_quiet(tor);
        drop(lock);
        rw20c_remove(tor);
    }
);

// resetTorrent between a request and its completion: the announce completion finds no tier (the tier ids are new) and changes
// nothing; a scrape completion is matched by URL and reaches the new tier
TEST_F!(
    SessionTest,
    rw20c_reset_between_request_and_completion,
    |this| {
        // HK-49: runs upkeep; take turns with the clock-moving tests
        let _global = global_state_lock();
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        rw20c_set_trackers(tor, "http://rw20c-r.example/announce");
        let session = torr(tor).session;
        let lock = session_ref(session).session_lock();
        rw20c_quiet(tor);
        {
            let tier = &mut rw20c_announcer(tor).tiers[0];
            tier.announceAt = 1;
            tier.scrapeAt = 1;
            tier.announce_events.push_back(TR_ANNOUNCE_EVENT_STARTED);
        }
        let sink = announce_test_sink::install();
        let scrape_sink = announce_test_sink::install_scrape();
        rw20c_upkeep(tor);
        announce_test_sink::uninstall();
        announce_test_sink::uninstall_scrape();
        EXPECT_EQ!(1, sink.borrow().len());
        EXPECT_EQ!(1, scrape_sink.borrow().len());
        let old_id = rw20c_announcer(tor).tiers[0].id;
        let scrape_url = rw20c_announcer(tor).tiers[0].trackers[0]
            .scrape_info
            .expect("http tracker has a scrape url");
        rw20c_ref(rw20c_impl(tor)).resetTorrent(torr(tor));
        let new_id = rw20c_announcer(tor).tiers[0].id;
        EXPECT_NE!(old_id, new_id);
        // the reset keeps the callback; record on it
        let log = rw20c_record(tor);
        let (was_announcing, was_scraping) = (
            rw20c_announcer(tor).tiers[0].isAnnouncing,
            rw20c_announcer(tor).tiers[0].isScraping,
        );
        let mut response = rw20c_response(tor);
        response.seeders = Some(5);
        response.pex.push(tr_pex {
            socket_address: tr_socket_address::new(),
            flags: 0,
        });
        rw20c_announce_done(tor, old_id, TR_ANNOUNCE_EVENT_STARTED, true, &response);
        EXPECT_TRUE!(log.borrow().is_empty());
        {
            let tier = &rw20c_announcer(tor).tiers[0];
            EXPECT_EQ!(was_announcing, tier.isAnnouncing);
            EXPECT_FALSE!(tier.lastAnnounceSucceeded);
            EXPECT_EQ!(0, tier.lastAnnounceTime);
        }
        rw20c_scrape_done(tor, &rw20c_scrape_response(tor, scrape_url, 40));
        EXPECT_EQ!(
            vec![(
                tr_tracker_event__Type::Counts.0,
                Some(40),
                Some(41),
                Some(43)
            )],
            log.borrow()
                .iter()
                .map(|e| (e.0, e.4, e.5, e.6))
                .collect::<Vec<_>>()
        );
        {
            let tier = &rw20c_announcer(tor).tiers[0];
            EXPECT_TRUE!(was_scraping || !tier.isScraping);
            EXPECT_FALSE!(tier.isScraping);
            EXPECT_TRUE!(tier.lastScrapeSucceeded);
            EXPECT_EQ!(Some(40), tier.trackers[0].seeder_count());
        }
        rw20c_quiet(tor);
        drop(lock);
        rw20c_remove(tor);
    }
);

// completions for a torrent whose announcer state was removed (removeTorrent before the response) are dropped without events
TEST_F!(
    SessionTest,
    rw20c_completion_after_remove_is_dropped,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        rw20c_set_trackers(tor, "http://rw20c-d.example/announce");
        let session = torr(tor).session;
        let lock = session_ref(session).session_lock();
        rw20c_quiet(tor);
        let log = rw20c_record(tor);
        let old_id = rw20c_announcer(tor).tiers[0].id;
        let scrape_url = rw20c_announcer(tor).tiers[0].trackers[0]
            .scrape_info
            .expect("http tracker has a scrape url");
        rw20c_ref(rw20c_impl(tor)).removeTorrent(torr(tor));
        let id = torr(tor).id();
        EXPECT_TRUE!(rw20c_ref(rw20c_impl(tor)).torrent_announcer(id).is_none());
        let mut response = rw20c_response(tor);
        response.seeders = Some(5);
        rw20c_announce_done(tor, old_id, TR_ANNOUNCE_EVENT_NONE, true, &response);
        rw20c_scrape_done(tor, &rw20c_scrape_response(tor, scrape_url, 50));
        EXPECT_TRUE!(log.borrow().is_empty());
        EXPECT_TRUE!(rw20c_ref(rw20c_impl(tor)).torrent_announcer(id).is_none());
        rw20c_ref(rw20c_impl(tor)).addTorrent(torr(tor), None);
        rw20c_quiet(tor);
        drop(lock);
        rw20c_remove(tor);
    }
);

// a second torrent (paused, no files on disk needed) with its own info hash, for the multi-row scrape below
fn rw20c_second_torrent(this: &mut SessionTest) -> *mut tr_torrent {
    let mut benc: Vec<u8> =
        b"d4:infod6:lengthi16384e4:name9:rw20c-two12:piece lengthi16384e6:pieces20:".to_vec();
    benc.extend_from_slice(&[0x5au8; 20]);
    benc.extend_from_slice(b"ee");
    let mut ctor = tr_ctorNew(this.session());
    let mut error = crate::error::tr_error::new();
    assert!(
        tr_ctorSetMetainfo(
            &mut ctor,
            benc.as_ptr() as *const std::ffi::c_char,
            benc.len(),
            Some(&mut error)
        ),
        "metainfo rejected"
    );
    tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
    let tor: *mut tr_torrent = tr_torrentNew(Some(&mut ctor), None);
    tr_ctorFree(ctor);
    assert!(!tor.is_null(), "torrent not created");
    tor
}

// review B79-R1 finding 7a: a scrape response with one row per torrent updates and publishes row by row (upstream
// onScrapeDone, A:1318-1405): the first torrent's Counts event reaches its callback before the second row updates the second
// torrent's tier, so that tier is still scraping when the first callback runs; the second torrent then gets its own event
TEST_F!(
    SessionTest,
    rw20c_scrape_rows_interleave_update_and_publish,
    |this| {
        let tor_a = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor_a.is_null());
        let tor_b = rw20c_second_torrent(this);
        EXPECT_NE!(torr(tor_a).info_hash(), torr(tor_b).info_hash());
        rw20c_set_trackers(tor_a, "http://rw20c-m.example/announce");
        rw20c_set_trackers(tor_b, "http://rw20c-m.example/announce");
        let session = torr(tor_a).session;
        let lock = session_ref(session).session_lock();
        rw20c_quiet(tor_a);
        rw20c_quiet(tor_b);
        let scrape_url = rw20c_announcer(tor_a).tiers[0].trackers[0]
            .scrape_info
            .expect("http tracker has a scrape url");
        EXPECT_EQ!(
            Some(scrape_url),
            rw20c_announcer(tor_b).tiers[0].trackers[0].scrape_info
        );
        // both tiers are in the one multiscrape request
        rw20c_announcer(tor_a).tiers[0].isScraping = true;
        rw20c_announcer(tor_b).tiers[0].isScraping = true;
        let b_scraping_seen = Rc::new(RefCell::new(Vec::<bool>::new()));
        let seen = b_scraping_seen.clone();
        let log_a = rw20c_record_then(
            tor_a,
            Box::new(move |_t: &mut tr_torrent, _ev: &tr_tracker_event| {
                seen.borrow_mut()
                    .push(rw20c_announcer(tor_b).tiers[0].isScraping);
            }),
        );
        let log_b = rw20c_record(tor_b);
        let mut response = rw20c_scrape_response(tor_a, scrape_url, 60);
        response.row_count = 2;
        response.rows[1].info_hash = *torr(tor_b).info_hash();
        response.rows[1].seeders = Some(70);
        response.rows[1].leechers = Some(71);
        response.rows[1].downloads = Some(72);
        response.rows[1].downloaders = Some(73);
        rw20c_scrape_done(tor_a, &response);
        // the first row's event ran while the second torrent's tier was not yet updated
        EXPECT_EQ!(vec![true], *b_scraping_seen.borrow());
        EXPECT_EQ!(
            vec![(
                tr_tracker_event__Type::Counts.0,
                Some(60),
                Some(61),
                Some(63)
            )],
            log_a
                .borrow()
                .iter()
                .map(|e| (e.0, e.4, e.5, e.6))
                .collect::<Vec<_>>()
        );
        EXPECT_EQ!(
            vec![(
                tr_tracker_event__Type::Counts.0,
                Some(70),
                Some(71),
                Some(73)
            )],
            log_b
                .borrow()
                .iter()
                .map(|e| (e.0, e.4, e.5, e.6))
                .collect::<Vec<_>>()
        );
        EXPECT_FALSE!(rw20c_announcer(tor_a).tiers[0].isScraping);
        EXPECT_FALSE!(rw20c_announcer(tor_b).tiers[0].isScraping);
        EXPECT_TRUE!(rw20c_announcer(tor_b).tiers[0].lastScrapeSucceeded);
        rw20c_quiet(tor_a);
        rw20c_quiet(tor_b);
        drop(lock);
        rw20c_remove(tor_b);
        rw20c_remove(tor_a);
    }
);

// post-change (B79 RW-20 code phase): a completion through the transport closures' entry, queued while the gate is busy
fn rw20c_announce_gated(
    tor: *mut tr_torrent,
    gate: &CompletionGate,
    tier_id: usize,
    response: &tr_announce_response,
) {
    // SAFETY: the impl is the live announcer of the session and owns `gate`; no reference to it is live here
    unsafe {
        tr_announcer_impl::onAnnounceDone_gated(
            rw20c_impl(tor),
            gate,
            tier_id,
            TR_ANNOUNCE_EVENT_NONE,
            false,
            response,
        )
    };
}

fn rw20c_drain(tor: *mut tr_torrent, gate: &CompletionGate) {
    // SAFETY: the impl is the live announcer of the session and owns `gate`; no reference to it is live here
    unsafe { tr_announcer_impl::drain(rw20c_impl(tor), gate) };
}

// review B79-R1 findings 4 and 7b (post-change): completions that arrive while an announcer scope is live are queued and run
// in arrival order when the outermost scope ends; a completion queued from a torrent callback waits until the completion being
// delivered has delivered all its events, and an announcer entry called from that callback does not drain in the middle of it
TEST_F!(SessionTest, rw20c_gate_fifo_and_outermost_drain, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    rw20c_set_trackers(tor, "http://rw20c-g.example/announce");
    let session = torr(tor).session;
    let lock = session_ref(session).session_lock();
    rw20c_quiet(tor);
    let gate = rw20c_ref(rw20c_impl(tor)).completion_gate();
    let tier_id = rw20c_announcer(tor).tiers[0].id;
    let scrape_url = rw20c_announcer(tor).tiers[0].trackers[0]
        .scrape_info
        .expect("http tracker has a scrape url");
    // X: success with a warning (ErrorClear, Warning, Counts); W: success (ErrorClear, Counts); Y: tracker error (Error)
    let mut rx = rw20c_response(tor);
    rx.warning = b"x".to_vec();
    rx.seeders = Some(1);
    let mut rw = rw20c_response(tor);
    rw.seeders = Some(7);
    let mut ry = rw20c_response(tor);
    ry.errmsg = b"y".to_vec();
    let mut empty_scrape = rw20c_scrape_response(tor, scrape_url, 0);
    empty_scrape.row_count = 0;
    let first = Rc::new(Cell::new(true));
    let queued_in_callback = Rc::new(Cell::new(0usize));
    let (f, q, g) = (first.clone(), queued_in_callback.clone(), gate.clone());
    let log = rw20c_record_then(
        tor,
        Box::new(move |_t: &mut tr_torrent, _ev: &tr_tracker_event| {
            if f.replace(false) {
                // the gate is busy while a completion is delivered: Y is queued behind W
                rw20c_announce_gated(tor, &g, tier_id, &ry);
                q.set(g.queued());
                // a nested outermost entry leaves its own scope at depth > 0: it must not drain W or Y here
                rw20c_scrape_done(tor, &empty_scrape);
            }
        }),
    );
    {
        let _busy = gate.enter();
        rw20c_announce_gated(tor, &gate, tier_id, &rx);
        rw20c_announce_gated(tor, &gate, tier_id, &rw);
        EXPECT_EQ!(2, gate.queued());
        EXPECT_TRUE!(log.borrow().is_empty());
    }
    EXPECT_FALSE!(gate.is_busy());
    rw20c_drain(tor, &gate);
    EXPECT_EQ!(2, queued_in_callback.get());
    EXPECT_EQ!(0, gate.queued());
    EXPECT_FALSE!(gate.is_busy());
    EXPECT_EQ!(
        vec![
            (tr_tracker_event__Type::ErrorClear.0, Vec::new(), None),
            (tr_tracker_event__Type::Warning.0, b"x".to_vec(), None),
            (tr_tracker_event__Type::Counts.0, Vec::new(), Some(1)),
            (tr_tracker_event__Type::ErrorClear.0, Vec::new(), None),
            (tr_tracker_event__Type::Counts.0, Vec::new(), Some(7)),
            (tr_tracker_event__Type::Error.0, b"y".to_vec(), None),
        ],
        log.borrow()
            .iter()
            .map(|e| (e.0, e.1.clone(), e.4))
            .collect::<Vec<_>>()
    );
    EXPECT_EQ!(
        b"y".to_vec(),
        rw20c_announcer(tor).tiers[0].last_announce_str
    );
    rw20c_quiet(tor);
    drop(lock);
    rw20c_remove(tor);
});

// review B79-R1 findings 2 and 7c (post-change): a torrent callback that removes its own torrent's announcer state on the first of
// two events gets no further event (the entry is looked up again before each event); the callback that is running is not freed
// under itself (ASan run in the container)
TEST_F!(
    SessionTest,
    rw20c_callback_removes_own_torrent_stops_delivery,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        rw20c_set_trackers(tor, "http://rw20c-x.example/announce");
        let session = torr(tor).session;
        let lock = session_ref(session).session_lock();
        rw20c_quiet(tor);
        let id = torr(tor).id();
        let tier_id = rw20c_announcer(tor).tiers[0].id;
        let removed = Rc::new(Cell::new(0u32));
        let r = removed.clone();
        let log = rw20c_record_then(
            tor,
            Box::new(move |t: &mut tr_torrent, _ev: &tr_tracker_event| {
                if r.get() == 0 {
                    r.set(1);
                    rw20c_ref(t.session)
                        .announcer_
                        .as_deref_mut()
                        .unwrap()
                        .removeTorrent(t);
                }
            }),
        );
        // success with counts: ErrorClear, then Counts (not running on success: removeTorrent queues no stop)
        let mut response = rw20c_response(tor);
        response.seeders = Some(3);
        rw20c_announce_done(tor, tier_id, TR_ANNOUNCE_EVENT_NONE, false, &response);
        EXPECT_EQ!(1, removed.get());
        EXPECT_EQ!(
            vec![tr_tracker_event__Type::ErrorClear.0],
            log.borrow().iter().map(|e| e.0).collect::<Vec<_>>()
        );
        EXPECT_TRUE!(rw20c_ref(rw20c_impl(tor)).torrent_announcer(id).is_none());
        rw20c_ref(rw20c_impl(tor)).addTorrent(torr(tor), None);
        rw20c_quiet(tor);
        drop(lock);
        rw20c_remove(tor);
    }
);
