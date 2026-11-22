// RW-19c golden tests (B101; not translated from upstream, no line format, no ledger row). They pin the behaviour that the
// per-call mediator context, the announcer's const reads, `fetch(&self)`, the owned web and LPD mediators must keep. Every API
// runs on a thread its contract allows.
use super::announcer_test::{bug23_announcer, rw20_impl};
use super::test_fixtures::*;
use crate::announcer::*;
use crate::announcer_common::*;
use crate::log::*;
use crate::net::*;
use crate::quark::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::torrent_ctor::*;
use crate::tr_lpd::{tr_lpd__Mediator, tr_lpd__Mediator__TorrentInfo};
use crate::transmission::*;
use crate::variant::*;
use crate::web::*;
use crate::*;
use std::cell::{Cell, RefCell};
use std::io::{Read, Write};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;
use std::time::Duration;

const M1: &[u8] = b"magnet:?xt=urn:btih:1111111111111111111111111111111111111111";
const M2: &[u8] = b"magnet:?xt=urn:btih:2222222222222222222222222222222222222222";

// H1: run `f` on the session thread and return its result (copy of rw15a_regress.rs on_session).
fn rw19c_on_s<T: Send + 'static>(s: *mut tr_session, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel::<T>();
    let sp = s as usize;
    // SAFETY: s is the live session of the test; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            sp as *mut tr_session,
            move || {
                let _ = tx.send(f());
            },
            (),
        )
    };
    rx.recv_timeout(Duration::from_secs(30))
        .expect("session thread did not run the closure")
}

// H2: fresh-dir fixture (copied from rw18_regress.rs, not imported).
fn rw19c_free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn rw19c_fresh_dir(label: &str) -> String {
    let d = std::env::temp_dir().join(format!("rw19c-{}-{}", label, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.to_str().unwrap().to_string()
}

fn rw19c_settings(dir: &str, port: u16) -> tr_variant {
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

fn rw19c_init(dir: &str, extra: &dyn Fn(&mut tr_variant__Map)) -> *mut tr_session {
    let mut settings = rw19c_settings(dir, rw19c_free_port());
    extra(settings.get_if::<tr_variant__Map>().unwrap());
    tr_sessionInit(dir.as_bytes(), false, &settings)
}

// tr_sessionClose asserts `!am_in_session_thread`: runs on the test thread.
fn rw19c_close(s: *mut tr_session) {
    // SAFETY: s is the live session of the test, closed once, from the test thread (the body's contract).
    unsafe { tr_sessionClose(s, 5) };
}

// A magnet torrent created on the session thread (zeroTorrentMagnetInit's form).
fn rw19c_magnet(s: *mut tr_session, magnet: &[u8]) -> *mut tr_torrent {
    // SAFETY: s is the live session, used here on the session thread.
    let mut ctor = tr_ctorNew(unsafe { &*s });
    ctor.set_metainfo_from_magnet_link(magnet, None);
    tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
    let t = tr_torrentNew(Some(&mut ctor), None);
    tr_ctorFree(ctor);
    t
}

// Queue-file reader (G1): reads `<dir>/queue.json`.
struct Rw19cDirMediator(Vec<u8>);
impl crate::torrent_queue::tr_torrent_queue__Mediator for Rw19cDirMediator {
    fn config_dir(&self) -> Vec<u8> {
        self.0.clone()
    }
    fn store_filename(&self, _id: tr_torrent_id_t) -> Vec<u8> {
        Vec::new()
    }
}

fn rw19c_read_queue(dir: &str) -> Vec<Vec<u8>> {
    crate::torrent_queue::tr_torrent_queue::new()
        .from_file(&Rw19cDirMediator(dir.as_bytes().to_vec()))
}

fn rw19c_set_trackers(tor: usize, list: &str) -> bool {
    let c = std::ffi::CString::new(list).unwrap();
    tr_torrentSetTrackerList(
        // SAFETY: tor is the live torrent of the test; the code runs on the session thread.
        unsafe { &mut *(tor as *mut tr_torrent) },
        Some(c.as_c_str()),
    )
}

fn rw19c_tr_ptr(s: &SessionTest) -> *mut tr_session {
    s.session() as *const tr_session as *mut tr_session
}

// G1: the queue file lists the store filenames in queue order; written by the save timer and at close.
#[test]
fn rw19c_queue_file_lists_store_filenames_in_queue_order() {
    let _g = crate::shim::gtest::global_state_lock();
    let saved = tr_logGetLevel();
    let dir = rw19c_fresh_dir("g1");
    let s = rw19c_init(&dir, &|_| {});
    let sp = s as usize;
    let (t1, t2, n1, n2) = rw19c_on_s(s, move || {
        let s = sp as *mut tr_session;
        let t1 = rw19c_magnet(s, M1);
        let t2 = rw19c_magnet(s, M2);
        // SAFETY: t1/t2 are the live torrents just created on the session thread.
        let (n1, n2) = unsafe {
            tr_torrentSetQueuePosition(&mut *t2, 0);
            ((*t1).store_filename(), (*t2).store_filename())
        };
        // SAFETY: s is the live session; the save timer's body runs on the session thread here.
        unsafe { tr_session::on_save_timer(s) };
        (t1 as usize, t2 as usize, n1, n2)
    });
    let q1 = rw19c_read_queue(&dir);
    rw19c_on_s(s, move || {
        // SAFETY: t1 is a live torrent, used on the session thread.
        unsafe { tr_torrentSetQueuePosition(&mut *(t1 as *mut tr_torrent), 0) };
    });
    let _ = t2;
    rw19c_close(s);
    let q2 = rw19c_read_queue(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    tr_logSetLevel(saved);
    assert!(
        !n1.is_empty() && !n2.is_empty() && n1 != n2,
        "store filenames: {n1:?} {n2:?}"
    );
    assert_eq!(
        q1,
        vec![n2.clone(), n1.clone()],
        "written by the save timer"
    );
    assert_eq!(q2, vec![n1, n2], "written at close");
}

// G2: the queue order of queue.json wins over the directory order on load.
#[test]
fn rw19c_queue_order_restored_on_load() {
    let _g = crate::shim::gtest::global_state_lock();
    let saved = tr_logGetLevel();
    let dir = rw19c_fresh_dir("g2");
    let s = rw19c_init(&dir, &|_| {});
    let sp = s as usize;
    rw19c_on_s(s, move || {
        let s = sp as *mut tr_session;
        let _t1 = rw19c_magnet(s, M1);
        let t2 = rw19c_magnet(s, M2);
        // SAFETY: t2 is the live torrent just created on the session thread.
        unsafe { tr_torrentSetQueuePosition(&mut *t2, 0) };
    });
    rw19c_close(s);
    let s = rw19c_init(&dir, &|_| {});
    let sp = s as usize;
    let (n, found) = rw19c_on_s(s, move || {
        let s = sp as *mut tr_session;
        // SAFETY: s is the live session, used on the session thread.
        let mut ctor = tr_ctorNew(unsafe { &*s });
        tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
        // SAFETY: s is the live session on its thread (the contract); the ctor is live for the call.
        let n = unsafe { tr_sessionLoadTorrents(s, &mut *ctor) };
        tr_ctorFree(ctor);
        let mut found = Vec::new();
        for h in [&[b'1'; 40][..], &[b'2'; 40][..]] {
            let d = crate::crypto_utils::tr_sha1_from_string(h).unwrap();
            // SAFETY: s is the live session, used on its thread; the torrent is null-checked before use.
            let t = unsafe { (*s).torrents__2().get__2(&d) };
            found.push(if t.is_null() {
                (false, usize::MAX)
            } else {
                // SAFETY: t is non-null here and live.
                (true, unsafe { (*t).queue_position() })
            });
        }
        (n, found)
    });
    rw19c_close(s);
    let _ = std::fs::remove_dir_all(&dir);
    tr_logSetLevel(saved);
    assert_eq!(n, 2);
    assert_eq!(
        found,
        vec![(true, 1), (true, 0)],
        "queue.json order wins over the directory order"
    );
}

// G3: an announce response's external ip sets the global address; a private one is refused.
TEST_F!(
    SessionTest,
    rw19c_announce_external_ip_sets_global_address,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        let s = rw19c_tr_ptr(this);
        let (sp, tp) = (s as usize, tor as usize);
        let (ok, a, b) = rw19c_on_s(s, move || {
            let (s, tor) = (sp as *mut tr_session, tp as *mut tr_torrent);
            let ok = rw19c_set_trackers(tp, "http://rw19c-c.example/announce");
            let tier_id = bug23_announcer(tor).tiers[0].id;
            let mut resp = tr_announce_response::new();
            // SAFETY: tor is the live torrent of the test.
            resp.info_hash = unsafe { *(*tor).info_hash() };
            resp.did_connect = true;
            resp.external_ip = tr_address::from_string(b"8.8.8.8");
            // SAFETY: the impl is the live announcer; no reference to it is live; on the session thread (the contract).
            unsafe {
                tr_announcer_impl::onAnnounceDone(
                    rw20_impl(tor),
                    tier_id,
                    TR_ANNOUNCE_EVENT_NONE,
                    false,
                    &resp,
                )
            };
            // SAFETY: s is the live session, used on its thread.
            let a = unsafe { (*s).global_address(TR_AF_INET) }.map(|x| x.display_name__2());
            resp.external_ip = tr_address::from_string(b"192.168.133.133");
            // SAFETY: as above.
            unsafe {
                tr_announcer_impl::onAnnounceDone(
                    rw20_impl(tor),
                    tier_id,
                    TR_ANNOUNCE_EVENT_NONE,
                    false,
                    &resp,
                )
            };
            // SAFETY: as above.
            let b = unsafe { (*s).global_address(TR_AF_INET) }.map(|x| x.display_name__2());
            (ok, a, b)
        });
        ASSERT_TRUE!(ok);
        EXPECT_EQ!(Some(b"8.8.8.8".to_vec()), a);
        EXPECT_EQ!(Some(b"8.8.8.8".to_vec()), b);
    }
);

// G4: onAnnounceDone finds the torrent by hash (tier, deliver); an unknown hash does nothing.
TEST_F!(
    SessionTest,
    rw19c_announce_done_finds_torrent_by_hash,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        let s = rw19c_tr_ptr(this);
        let (sp, tp) = (s as usize, tor as usize);
        let (ok, events) = rw19c_on_s(s, move || {
            let _ = sp;
            let tor = tp as *mut tr_torrent;
            let ok = rw19c_set_trackers(tp, "http://rw19c-d.example/announce");
            let tier_id = bug23_announcer(tor).tiers[0].id;
            let rec = Rc::new(RefCell::new(Vec::<u8>::new()));
            let rec2 = rec.clone();
            bug23_announcer(tor).callback = Some(Box::new(
                move |_t: &mut tr_torrent, ev: &tr_tracker_event| {
                    rec2.borrow_mut().push(ev.r#type.0)
                },
            ));
            let mk = || {
                let mut resp = tr_announce_response::new();
                // SAFETY: tor is the live torrent of the test.
                resp.info_hash = unsafe { *(*tor).info_hash() };
                resp.did_connect = true;
                resp
            };
            let mut r1 = mk();
            r1.seeders = Some(3);
            let mut r2 = mk();
            r2.errmsg = b"rw19c-err".to_vec();
            r2.interval = 60;
            let mut r3 = mk();
            r3.info_hash = [0x5a; 20];
            for r in [&r1, &r2, &r3] {
                // SAFETY: the impl is the live announcer; no reference to it is live; on the session thread (the contract).
                unsafe {
                    tr_announcer_impl::onAnnounceDone(
                        rw20_impl(tor),
                        tier_id,
                        TR_ANNOUNCE_EVENT_NONE,
                        false,
                        r,
                    )
                };
            }
            let events = rec.borrow().clone();
            (ok, events)
        });
        ASSERT_TRUE!(ok);
        EXPECT_EQ!(
            vec![
                tr_tracker_event__Type::ErrorClear.0,
                tr_tracker_event__Type::Counts.0,
                tr_tracker_event__Type::Error.0
            ],
            events
        );
    }
);

// G5: a scrape response's rows are matched by info hash; an unknown row is skipped.
TEST_F!(SessionTest, rw19c_scrape_rows_matched_by_hash, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let s = rw19c_tr_ptr(this);
    let tp = tor as usize;
    let (ok, counts) = rw19c_on_s(s, move || {
        let tor = tp as *mut tr_torrent;
        let ok = rw19c_set_trackers(tp, "http://rw19c-e.example/announce");
        let scrape_url = bug23_announcer(tor).tiers[0].trackers[0]
            .scrape_info
            .expect("http tracker has a scrape url");
        let mut resp = tr_scrape_response::new();
        resp.did_connect = true;
        resp.scrape_url = scrape_url;
        resp.row_count = 2;
        resp.rows[0].info_hash = [0x5a; 20];
        resp.rows[0].seeders = Some(1);
        // SAFETY: tor is the live torrent of the test.
        resp.rows[1].info_hash = unsafe { *(*tor).info_hash() };
        resp.rows[1].seeders = Some(9);
        resp.rows[1].leechers = Some(4);
        // SAFETY: the impl is the live announcer; no reference to it is live; on the session thread (the contract).
        unsafe { tr_announcer_impl::onScrapeDone(rw20_impl(tor), &resp) };
        // SAFETY: tor is the live torrent of the test.
        let v = tr_announcerTracker(unsafe { &*tor }, 0);
        (ok, (v.seederCount, v.leecherCount))
    });
    ASSERT_TRUE!(ok);
    EXPECT_EQ!((Some(9), Some(4)), counts);
});

// G6: upkeep scrapes a tier whose scrape is due (and announces none).
TEST_F!(SessionTest, rw19c_upkeep_scrapes_due_tier, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let s = rw19c_tr_ptr(this);
    let tp = tor as usize;
    let (ok, announces, scrapes) = rw19c_on_s(s, move || {
        let tor = tp as *mut tr_torrent;
        let ok = rw19c_set_trackers(tp, "http://rw19c-f.example/announce");
        for tier in bug23_announcer(tor).tiers.iter_mut() {
            tier.announce_events.clear();
            tier.isAnnouncing = false;
            tier.isScraping = false;
            tier.announceAt = 0;
            tier.scrapeAt = 1;
        }
        let a = announce_test_sink::install();
        let sc = announce_test_sink::install_scrape();
        // SAFETY: the impl is the live announcer; no reference to it is live; on the session thread (the contract).
        unsafe { tr_announcer_impl::upkeep(rw20_impl(tor)) };
        announce_test_sink::uninstall();
        announce_test_sink::uninstall_scrape();
        let scrapes: Vec<(Vec<u8>, usize)> = sc
            .borrow()
            .iter()
            .map(|(u, h)| (u.clone(), h.len()))
            .collect();
        let announces = a.borrow().len();
        for tier in bug23_announcer(tor).tiers.iter_mut() {
            tier.isScraping = false;
            tier.scrapeAt = 0;
        }
        (ok, announces, scrapes)
    });
    ASSERT_TRUE!(ok);
    EXPECT_EQ!(0usize, announces);
    EXPECT_EQ!(
        vec![(b"http://rw19c-f.example/scrape".to_vec(), 1usize)],
        scrapes
    );
});

type Rw19cFetchLog = Arc<Mutex<Vec<(&'static str, i64, bool, bool)>>>;

// G7: a fetch of an unparsable URL completes inline on the session thread; a nested fetch from the done function nests.
TEST_F!(
    SessionTest,
    rw19c_fetch_bad_url_completes_inline_on_session_thread,
    |this| {
        let s = rw19c_tr_ptr(this);
        let sp = s as usize;
        let log = rw19c_on_s(s, move || {
            let log: Rw19cFetchLog = Arc::new(Mutex::new(Vec::new()));
            let sid = std::thread::current().id();
            let (l_outer, l_inner) = (log.clone(), log.clone());
            let outer = move |r: &tr_web__FetchResponse| {
                l_outer.lock().unwrap().push((
                    "outer-start",
                    r.status,
                    r.did_connect,
                    std::thread::current().id() == sid,
                ));
                let l2 = l_inner.clone();
                let inner = tr_web__FetchOptions::with_closure(
                    b"not a url",
                    move |r: &tr_web__FetchResponse| {
                        l2.lock().unwrap().push((
                            "inner",
                            r.status,
                            r.did_connect,
                            std::thread::current().id() == sid,
                        ));
                    },
                    crate::shim::time::seconds(30),
                );
                // SAFETY: on the session thread, inside the done function that the session runs; the session is live.
                unsafe { tr_sessionFetch(sp as *mut tr_session, inner) };
                l_inner.lock().unwrap().push((
                    "outer-end",
                    r.status,
                    r.did_connect,
                    std::thread::current().id() == sid,
                ));
            };
            // SAFETY: s is the live session on its thread (the contract).
            unsafe {
                tr_sessionFetch(
                    sp as *mut tr_session,
                    tr_web__FetchOptions::with_closure(
                        b"not a url",
                        outer,
                        crate::shim::time::seconds(30),
                    ),
                )
            };
            let v = log.lock().unwrap().clone();
            v
        });
        let labels: Vec<&str> = log.iter().map(|e| e.0).collect();
        EXPECT_EQ!(vec!["outer-start", "inner", "outer-end"], labels);
        for e in &log {
            EXPECT_EQ!(0i64, e.1);
            EXPECT_FALSE!(e.2);
            EXPECT_TRUE!(e.3);
        }
    }
);

// G8: the done function of a real fetch runs on the session thread, though libcurl completes it on the curl thread.
TEST_F!(
    SessionTest,
    rw19c_fetch_curl_thread_done_runs_on_session_thread,
    |this| {
        let s = rw19c_tr_ptr(this);
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut conn, _) = listener.accept().unwrap();
            conn.set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap();
            let mut buf = Vec::new();
            let mut chunk = [0u8; 512];
            while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                match conn.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => buf.extend_from_slice(&chunk[..n]),
                }
            }
            let _ = conn.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nrw19c",
            );
        });
        let (tx, rx) = std::sync::mpsc::channel::<(ThreadId, i64, Vec<u8>)>();
        let sp = s as usize;
        let url = format!("http://127.0.0.1:{port}/rw19c");
        let sid = rw19c_on_s(s, move || {
            let id = std::thread::current().id();
            let done = move |r: &tr_web__FetchResponse| {
                let _ = tx.send((std::thread::current().id(), r.status, r.body.clone()));
            };
            // SAFETY: s is the live session on its thread (the contract).
            unsafe {
                tr_sessionFetch(
                    sp as *mut tr_session,
                    tr_web__FetchOptions::with_closure(
                        url.as_bytes(),
                        done,
                        crate::shim::time::seconds(30),
                    ),
                )
            };
            id
        });
        let got = rx
            .recv_timeout(Duration::from_secs(30))
            .expect("the fetch did not complete");
        server.join().unwrap();
        EXPECT_EQ!(sid, got.0);
        EXPECT_EQ!(200i64, got.1);
        EXPECT_EQ!(b"rw19c".to_vec(), got.2);
    }
);

// G9: the web object reads user agent, cookie file and proxy url from the session's mediator.
#[test]
fn rw19c_web_reads_user_agent_cookie_and_proxy() {
    assert!(
        std::env::var_os("no_proxy").is_none() && std::env::var_os("NO_PROXY").is_none(),
        "no_proxy/NO_PROXY must be unset: libcurl would bypass the explicit proxy"
    );
    let _g = crate::shim::gtest::global_state_lock();
    let saved = tr_logGetLevel();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let lport = listener.local_addr().unwrap().port();
    listener.set_nonblocking(true).unwrap();
    let heads: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (heads2, stop2) = (heads.clone(), stop.clone());
    let server = std::thread::spawn(move || {
        let mut workers = Vec::new();
        while !stop2.load(std::sync::atomic::Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut conn, _)) => {
                    let heads3 = heads2.clone();
                    workers.push(std::thread::spawn(move || {
                        conn.set_nonblocking(false).unwrap();
                        conn.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                        let mut buf = Vec::new();
                        let mut chunk = [0u8; 512];
                        while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                            match conn.read(&mut chunk) {
                                Ok(0) | Err(_) => break,
                                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                            }
                        }
                        heads3.lock().unwrap().push(String::from_utf8_lossy(&buf).to_string());
                        let _ = conn.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\nrw19c-body");
                    }));
                }
                Err(_) => std::thread::sleep(Duration::from_millis(10)),
            }
        }
        for w in workers {
            let _ = w.join();
        }
    });
    let dir = rw19c_fresh_dir("g9");
    std::fs::write(
        format!("{dir}/cookies.txt"),
        "rw19c.invalid\tFALSE\t/\tFALSE\t4102444800\trw19c\tcookieval\n",
    )
    .unwrap();
    let s = rw19c_init(&dir, &|m| {
        m.insert_or_assign(
            TR_KEY_proxy_url,
            format!("http://127.0.0.1:{lport}").as_bytes(),
        );
    });
    let (tx, rx) = std::sync::mpsc::channel::<(i64, Vec<u8>)>();
    let sp = s as usize;
    rw19c_on_s(s, move || {
        let done = move |r: &tr_web__FetchResponse| {
            let _ = tx.send((r.status, r.body.clone()));
        };
        // SAFETY: s is the live session on its thread (the contract).
        unsafe {
            tr_sessionFetch(
                sp as *mut tr_session,
                tr_web__FetchOptions::with_closure(
                    b"http://rw19c.invalid/x",
                    done,
                    crate::shim::time::seconds(30),
                ),
            )
        };
    });
    let got = rx.recv_timeout(Duration::from_secs(30));
    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    rw19c_close(s);
    server.join().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    tr_logSetLevel(saved);
    let got = got.expect("the fetch did not complete");
    assert_eq!((200i64, b"rw19c-body".to_vec()), got);
    let heads = heads.lock().unwrap().clone();
    let ours: Vec<&String> = heads
        .iter()
        .filter(|h| h.lines().next() == Some("GET http://rw19c.invalid/x HTTP/1.1"))
        .collect();
    assert_eq!(1, ours.len(), "heads: {heads:?}");
    let head = ours[0];
    let header = |name: &str| -> Vec<String> {
        head.lines()
            .skip(1)
            .filter_map(|l| l.split_once(':'))
            .filter(|(k, _)| k.trim().eq_ignore_ascii_case(name))
            .map(|(_, v)| v.trim().to_string())
            .collect()
    };
    assert!(
        header("user-agent")
            .iter()
            .any(|v| v == "Transmission/4.1.4"),
        "head: {head}"
    );
    assert!(
        header("cookie")
            .iter()
            .any(|v| v.contains("rw19c=cookieval")),
        "head: {head}"
    );
}

static RW19C_ALT_UD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn rw19c_alt_cb(s: *mut tr_session, active: bool, by_user: bool, ud: *mut std::ffi::c_void) {
    // SAFETY: called by the session on its thread with the live session and the `ud` the test registered (a leaked Mutex).
    unsafe {
        let top_limited = (*s).top_bandwidth_.is_limited(TR_UP);
        (*(ud as *const Mutex<Vec<(bool, bool, bool)>>))
            .lock()
            .unwrap()
            .push((active, by_user, top_limited));
    }
}

// G10: the alt-speed callback runs inline on the session thread, after the bandwidth update.
TEST_F!(
    SessionTest,
    rw19c_alt_speed_callback_sees_alt_limit,
    |this| {
        let s = rw19c_tr_ptr(this);
        let sp = s as usize;
        let rec: &'static Mutex<Vec<(bool, bool, bool)>> = Box::leak(Box::default());
        RW19C_ALT_UD.store(
            rec as *const _ as usize,
            std::sync::atomic::Ordering::SeqCst,
        );
        let (pre, snap) = rw19c_on_s(s, move || {
            let s = sp as *mut tr_session;
            let rec = RW19C_ALT_UD.load(std::sync::atomic::Ordering::SeqCst)
                as *const Mutex<Vec<(bool, bool, bool)>>;
            // SAFETY: s is the live session on its thread; rec is the leaked Mutex; the alt-speed entries' contract holds (session thread).
            unsafe {
                tr_sessionLimitSpeed(&mut *s, TR_UP, false);
                tr_sessionSetAltSpeed_KBps(&mut *s, TR_UP, 77);
                let pre = (*s).top_bandwidth_.is_limited(TR_UP);
                tr_sessionSetAltSpeedFunc(
                    &mut *s,
                    Some(rw19c_alt_cb),
                    rec as *mut std::ffi::c_void,
                );
                tr_sessionUseAltSpeed(s, true);
                let snap = (*rec).lock().unwrap().clone();
                tr_sessionSetAltSpeedFunc(&mut *s, None, std::ptr::null_mut());
                tr_sessionUseAltSpeed(s, false);
                (pre, snap)
            }
        });
        EXPECT_FALSE!(pre);
        EXPECT_EQ!(vec![(true, true, true)], snap);
    }
);

// G11: the session side of the LPD mediator (stage guarded: none; pins the kept pointer's behaviour).
TEST_F!(SessionTest, rw19c_lpd_mediator_session_side, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let s = rw19c_tr_ptr(this);
    let (sp, tp) = (s as usize, tor as usize);
    let (allows, after, listed, found, unknown) = rw19c_on_s(s, move || {
        let (s, tor) = (sp as *mut tr_session, tp as *mut tr_torrent);
        // SAFETY: s and tor are live and used on the session thread.
        unsafe {
            let allows = (*s).allowsLPD() && (*tor).allows_lpd();
            let hs = (*tor).info_hash_string().sv().to_vec();
            let mut m = tr_session__LpdMediator::new(s);
            m.setNextAnnounceTime(&hs, 1234);
            let after = (*tor).lpdAnnounceAt;
            let listed = m
                .torrents()
                .iter()
                .find(|i| i.info_hash_str[..] == hs[..])
                .map(|i| i.announce_after);
            let addr = tr_address::from_string(b"10.0.0.5").unwrap();
            let found = m.onPeerFound(&hs, addr, tr_port::from_host(51413));
            let unknown = m.onPeerFound(&[b'0'; 40], addr, tr_port::from_host(51413));
            (allows, after, listed, found, unknown)
        }
    });
    EXPECT_TRUE!(allows);
    EXPECT_EQ!(1234i64, after);
    EXPECT_EQ!(Some(1234i64), listed);
    EXPECT_TRUE!(found);
    EXPECT_FALSE!(unknown);
});

struct Rw19cLpdMed {
    s: usize,
    drops: Rc<Cell<usize>>,
}
impl Drop for Rw19cLpdMed {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}
impl tr_lpd__Mediator for Rw19cLpdMed {
    fn bind_address(&self, r#type: tr_address_type) -> tr_address {
        tr_address::any(r#type)
    }
    fn port(&self) -> tr_port {
        tr_port::from_host(51413)
    }
    fn allowsLPD(&self) -> bool {
        false
    }
    fn torrents(&self) -> Vec<tr_lpd__Mediator__TorrentInfo> {
        Vec::new()
    }
    fn timerMaker(&self) -> &dyn crate::timer::TimerMaker {
        // SAFETY: the fixture's session is live and the mock is used on its thread.
        unsafe { (*(self.s as *mut tr_session)).timerMaker() }
    }
    fn setNextAnnounceTime(&mut self, _info_hash_str: &[u8], _announce_at: i64) {}
    fn onPeerFound(&mut self, _info_hash_str: &[u8], _address: tr_address, _port: tr_port) -> bool {
        false
    }
}

// G12: the LPD object drops its mediator exactly once, when the object is dropped.
TEST_F!(SessionTest, rw19c_lpd_drops_its_mediator_once, |this| {
    let s = rw19c_tr_ptr(this);
    let sp = s as usize;
    let (some, before, after) = rw19c_on_s(s, move || {
        let s = sp as *mut tr_session;
        let drops = Rc::new(Cell::new(0usize));
        // SAFETY: s is the live session, used on its thread.
        let base = unsafe { (*s).event_base() };
        let lpd = <dyn crate::tr_lpd::tr_lpd>::create(
            Box::new(Rw19cLpdMed {
                s: sp,
                drops: drops.clone(),
            }),
            base,
        );
        let some = lpd.is_some();
        let before = drops.get();
        drop(lpd);
        (some, before, drops.get())
    });
    EXPECT_EQ!((true, 0usize, 1usize), (some, before, after));
});
