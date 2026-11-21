// RW-27 golden tests (not translated from upstream; no line format, no ledger row): they pin the observer order and the
// outcomes of the torrent object model (add / init / start / stop / verify / set_metainfo / queue) before and after the
// RW-27 rewrite. They pass unchanged on both sides.
use super::test_fixtures::*;
use crate::crypto_utils::*;
use crate::observable::ObserverTag;
use crate::session::*;
use crate::shim::gtest::*;
use crate::shim::{milliseconds, seconds};
use crate::torrent::*;
use crate::transmission::*;
use crate::*;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn on_session<T: Send + 'static>(
    session: *mut tr_session,
    f: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (tx, rx) = mpsc::channel::<T>();
    // SAFETY: session is the live session of the fixture; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let _ = tx.send(f());
            },
            (),
        )
    };
    rx.recv_timeout(Duration::from_secs(20))
        .expect("session thread did not run the closure")
}

type Lines = Arc<Mutex<Vec<String>>>;

fn rec(lines: &Lines, s: String) {
    lines.lock().unwrap().push(s);
}

// State of the torrent with `id` as an observer sees it (looked up through the session, as a real observer would).
fn snap(session: usize, id: tr_torrent_id_t) -> String {
    match tr_torrentFindFromId(session_ref(session as *mut tr_session), id) {
        None => "gone".to_string(),
        Some(t) => format!(
            "running={} stopping={} metainfo={} dirty={} done={} queued_dl={} queued_ul={}",
            t.is_running(),
            t.is_stopping(),
            t.has_metainfo(),
            t.is_dirty(),
            t.is_done(),
            t.is_queued(TR_DOWN),
            t.is_queued(TR_UP)
        ),
    }
}

const InfoDictBase64: &[u8] = concat!(
    "ZDU6ZmlsZXNsZDY6bGVuZ3RoaTEwNDg1NzZlNDpwYXRobDc6MTA0ODU3NmVlZDY6bGVuZ3RoaTQw",
    "OTZlNDpwYXRobDQ6NDA5NmVlZDY6bGVuZ3RoaTUxMmU0OnBhdGhsMzo1MTJlZWU0Om5hbWUyNDpm",
    "aWxlcy1maWxsZWQtd2l0aC16ZXJvZXMxMjpwaWVjZSBsZW5ndGhpMzI3NjhlNjpwaWVjZXM2NjA6",
    "UYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP",
    "1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj",
    "/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv17",
    "26aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGEx",
    "Uv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJ",
    "tGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GI",
    "QxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZC",
    "S1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8K",
    "T9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9um",
    "o/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9",
    "e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRh",
    "MVL9e9umo/8KT9ZCSzpX+QPk899JzAVbjTNoaVd8IP9dNzpwcml2YXRlaTBlZQ==",
)
.as_bytes();

fn sig_id(p: *mut tr_torrent) -> tr_torrent_id_t {
    torr(p).id()
}

// Attaches one probe per torrent signal; every line carries the torrent state the observer sees at that moment.
type Tags = std::rc::Rc<std::cell::RefCell<Vec<ObserverTag>>>;
fn watch_all(tor: *mut tr_torrent, session: *mut tr_session, lines: &Lines) -> Tags {
    let t = torr_mut(tor);
    let tags: Tags = Default::default();
    let mut v = Vec::new();
    macro_rules! by_id {
        ($sig:ident, $name:expr) => {{
            let x = lines.clone();
            v.push(t.$sig.observe(Box::new(move |a| {
                rec(
                    &x,
                    format!("{} id={} {}", $name, a.0, snap(session as usize, a.0)),
                )
            })));
        }};
    }
    macro_rules! by_ptr {
        ($sig:ident, $name:expr) => {{
            let x = lines.clone();
            v.push(t.$sig.observe(Box::new(move |a| {
                let id = sig_id(a.0);
                rec(
                    &x,
                    format!(
                        "{} id={} arg={} {}",
                        $name,
                        id,
                        a.1,
                        snap(session as usize, id)
                    ),
                )
            })));
        }};
    }
    by_id!(got_metainfo_, "got_metainfo");
    by_id!(started_, "started");
    by_id!(stopped_, "stopped");
    by_id!(swarm_is_all_upload_only_, "swarm_all_upload_only");
    {
        let x = lines.clone();
        let tg = tags.clone();
        v.push(t.doomed_.observe(Box::new(move |a| {
            rec(&x, format!("doomed id={}", a.0));
            // unsubscribe every probe (allowed from within emit) so the observables drop empty
            let old: Vec<ObserverTag> = tg.borrow_mut().drain(..).collect();
            drop(old);
        })));
    }
    by_ptr!(got_bad_piece_, "got_bad_piece");
    by_ptr!(piece_completed_, "piece_completed");
    by_ptr!(sequential_download_changed_, "sequential_changed");
    by_ptr!(
        sequential_download_from_piece_changed_,
        "sequential_from_piece_changed"
    );
    let x = lines.clone();
    v.push(t.done_.observe(Box::new(move |a| {
        rec(
            &x,
            format!(
                "done id={} recent={} {}",
                a.0,
                a.1,
                snap(session as usize, a.0)
            ),
        )
    })));
    tags.borrow_mut().extend(v);
    tags
}

// A paused magnet torrent with a hash that is not the zero torrent's.
fn other_magnet(this: &mut SessionTest, hash: &[u8], paused: bool) -> *mut tr_torrent {
    let mut ctor = tr_ctorNew(this.session());
    // SAFETY: ctor was just returned by tr_ctorNew() and is freed below
    unsafe { (*ctor).set_metainfo_from_magnet_link(hash, None) };
    tr_ctorSetPaused(&mut ctor, TR_FORCE, paused);
    let tor: *mut tr_torrent = tr_torrentNew(Some(&mut ctor), None);
    tr_ctorFree(ctor);
    assert!(!tor.is_null(), "magnet torrent not created");
    tor
}

fn dump(lines: &Lines) -> Vec<String> {
    let out = lines.lock().unwrap().clone();
    for l in &out {
        println!("GOLDEN {l}");
    }
    out
}

// magnet -> metainfo: got_metainfo is emitted once, after the metainfo is in place and before the torrent is dirtied
// (set_dirty follows the signal and session->onMetadataCompleted), and the torrent keeps its queue slot.
TEST_F!(SessionTest, rw27_magnet_to_metainfo_trace, |this| {
    let tor: *mut tr_torrent = this.zeroTorrentMagnetInit();
    let session = this.session_;
    let lines: Lines = Arc::new(Mutex::new(Vec::new()));
    let _tags = watch_all(tor, session, &lines);
    let id = torr(tor).id();
    let tor_addr = tor as usize;
    let before = on_session(session, {
        let sa = session as usize;
        move || snap(sa, id)
    });
    rec(&lines, format!("before {before}"));
    let benc = tr_base64_decode(InfoDictBase64);
    let size = benc.len();
    on_session(session, move || {
        let t = torr_mut(tor_addr as *mut tr_torrent);
        t.maybe_start_metadata_transfer(size as i64);
        t.set_metadata_piece_slice(0, &benc);
        rec_after(tor_addr);
    });
    let mut has = move || {
        on_session(session, move || {
            torr(tor_addr as *mut tr_torrent).has_metainfo()
        })
    };
    EXPECT_TRUE!(waitFor(&mut has, milliseconds::from(seconds(5))));
    let after = on_session(session, {
        let sa = session as usize;
        move || snap(sa, id)
    });
    rec(&lines, format!("after {after}"));
    let (name, files, wanted) = on_session(session, move || {
        let t = torr(tor_addr as *mut tr_torrent);
        (t.name().to_vec(), t.file_count(), t.piece_count())
    });
    rec(
        &lines,
        format!(
            "name={} files={} pieces={}",
            String::from_utf8_lossy(&name),
            files,
            wanted
        ),
    );
    let out = dump(&lines);
    EXPECT_EQ!(out, golden_magnet());
});
fn golden_magnet() -> Vec<String> {
    vec![
        "before running=false stopping=false metainfo=false dirty=true done=false queued_dl=false queued_ul=false".to_string(),
        "got_metainfo id=1 running=false stopping=false metainfo=true dirty=true done=false queued_dl=false queued_ul=false".to_string(),
        "after running=false stopping=false metainfo=true dirty=true done=false queued_dl=false queued_ul=false".to_string(),
        "name=files-filled-with-zeroes files=3 pieces=33".to_string(),
    ]
}

fn rec_after(_t: usize) {}

// What tr_torrent::init leaves behind, for a torrent with metainfo and for a magnet torrent, paused and started.
fn init_outcome(t: &mut tr_torrent) -> String {
    let store = t.store_file();
    let store_exists = std::path::Path::new(String::from_utf8_lossy(&store).as_ref()).exists();
    let has_error = t.error_.error_type() != TR_STAT_OK;
    format!(
        "queue_pos={} running={} start_when_stable={} completeness={:?} use_up={} use_down={} session_limits={} ratio_mode={:?} ratio={} idle_mode={:?} idle_min={} dl_dir_set={} cur_dir_set={} date_added_set={} dirty={} store_file_exists={} has_error={} metainfo={}",
        t.queue_position(),
        t.is_running(),
        t.start_when_stable_,
        t.completeness_,
        t.uses_speed_limit(TR_UP),
        t.uses_speed_limit(TR_DOWN),
        t.uses_session_limits(),
        t.seed_ratio_mode(),
        t.seed_ratio(),
        t.idle_limit_mode(),
        t.idle_limit_minutes(),
        !t.download_dir().empty(),
        !t.current_dir().empty(),
        t.date_added_ > 0,
        t.is_dirty(),
        store_exists,
        has_error,
        t.has_metainfo(),
    )
}

TEST_F!(SessionTest, rw27_init_outcomes, |this| {
    let session = this.session_;
    let lines: Lines = Arc::new(Mutex::new(Vec::new()));
    let partial: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Partial);
    let magnet: *mut tr_torrent =
        other_magnet(this, b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", true);
    for (label, p) in [("partial", partial as usize), ("magnet", magnet as usize)] {
        let l = on_session(session, move || {
            init_outcome(torr_mut(p as *mut tr_torrent))
        });
        rec(&lines, format!("{label} {l}"));
    }
    // a magnet torrent that is not paused starts at once (bypassing the queue, to fetch the metainfo from peers)
    let started: *mut tr_torrent =
        other_magnet(this, b"0123456789abcdef0123456789abcdef01234567", false);
    let p = started as usize;
    let mut running = move || on_session(session, move || torr(p as *mut tr_torrent).is_running());
    EXPECT_TRUE!(waitFor(&mut running, milliseconds::from(seconds(5))));
    let l = on_session(session, move || {
        init_outcome(torr_mut(p as *mut tr_torrent))
    });
    rec(&lines, format!("started {l}"));
    let out = dump(&lines);
    EXPECT_EQ!(out.len(), 3usize);
    EXPECT_EQ!(out, golden_init());
});
fn golden_init() -> Vec<String> {
    vec![
        "partial queue_pos=0 running=false start_when_stable=false completeness=tr_completeness(0) use_up=false use_down=false session_limits=true ratio_mode=tr_ratiolimit(0) ratio=2 idle_mode=tr_idlelimit(0) idle_min=30 dl_dir_set=true cur_dir_set=true date_added_set=true dirty=true store_file_exists=true has_error=false metainfo=true".to_string(),
        "magnet queue_pos=1 running=false start_when_stable=false completeness=tr_completeness(0) use_up=false use_down=false session_limits=true ratio_mode=tr_ratiolimit(0) ratio=2 idle_mode=tr_idlelimit(0) idle_min=30 dl_dir_set=true cur_dir_set=true date_added_set=true dirty=true store_file_exists=true has_error=false metainfo=false".to_string(),
        "started queue_pos=2 running=true start_when_stable=true completeness=tr_completeness(0) use_up=false use_down=false session_limits=true ratio_mode=tr_ratiolimit(0) ratio=2 idle_mode=tr_idlelimit(0) idle_min=30 dl_dir_set=true cur_dir_set=true date_added_set=true dirty=true store_file_exists=true has_error=false metainfo=false".to_string(),
    ]
}

// Queue positions through the public queue API (set_queue_position re-enters the session for every changed torrent).
TEST_F!(SessionTest, rw27_queue_positions, |this| {
    let session = this.session_;
    let a: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Partial);
    let b: *mut tr_torrent = other_magnet(this, b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", true);
    let (pa, pb) = (a as usize, b as usize);
    let lines: Lines = Arc::new(Mutex::new(Vec::new()));
    let l2 = lines.clone();
    let step = move |label: &'static str,
                     f: Box<dyn FnOnce(*mut tr_torrent, *mut tr_torrent) + Send>| {
        let l = l2.clone();
        on_session(session, move || {
            let (a, b) = (pa as *mut tr_torrent, pb as *mut tr_torrent);
            f(a, b);
            rec(
                &l,
                format!(
                    "{label}: a={} b={}",
                    torr(a).queue_position(),
                    torr(b).queue_position()
                ),
            );
        });
    };
    step("initial", Box::new(|_, _| {}));
    step(
        "set b 0",
        Box::new(|_, b| tr_torrentSetQueuePosition(torr_mut(b), 0)),
    );
    step(
        "set b 1",
        Box::new(|_, b| tr_torrentSetQueuePosition(torr_mut(b), 1)),
    );
    step(
        "set a 1",
        Box::new(|a, _| tr_torrentSetQueuePosition(torr_mut(a), 1)),
    );
    step("move top b", Box::new(|_, b| tr_torrentsQueueMoveTop(&[b])));
    step(
        "move bottom b",
        Box::new(|_, b| tr_torrentsQueueMoveBottom(&[b])),
    );
    step("move up b", Box::new(|_, b| tr_torrentsQueueMoveUp(&[b])));
    step(
        "move down b",
        Box::new(|_, b| tr_torrentsQueueMoveDown(&[b])),
    );
    step(
        "move top both",
        Box::new(|a, b| tr_torrentsQueueMoveTop(&[a, b])),
    );
    step(
        "set a 99",
        Box::new(|a, _| tr_torrentSetQueuePosition(torr_mut(a), 99)),
    );
    let out = dump(&lines);
    EXPECT_EQ!(out, golden_queue());
});
fn golden_queue() -> Vec<String> {
    vec![
        "initial: a=0 b=1".to_string(),
        "set b 0: a=1 b=0".to_string(),
        "set b 1: a=0 b=1".to_string(),
        "set a 1: a=1 b=0".to_string(),
        "move top b: a=1 b=0".to_string(),
        "move bottom b: a=0 b=1".to_string(),
        "move up b: a=1 b=0".to_string(),
        "move down b: a=0 b=1".to_string(),
        "move top both: a=0 b=1".to_string(),
        "set a 99: a=1 b=0".to_string(),
    ]
}

// start / stop / verify of a complete torrent: observer order and the state each observer sees.
TEST_F!(SessionTest, rw27_start_stop_verify_trace, |this| {
    let session = this.session_;
    let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    let lines: Lines = Arc::new(Mutex::new(Vec::new()));
    let _tags = watch_all(tor, session, &lines);
    let p = tor as usize;
    let id = torr(tor).id();
    // the verify-done callback of the fixture keeps working; ours is chained in front of it
    rec(&lines, "-- verify".to_string());
    this.blockingTorrentVerify(tor);
    on_session(session, || ());
    rec(
        &lines,
        format!(
            "verified {}",
            on_session(session, {
                let sa = session as usize;
                move || snap(sa, id)
            })
        ),
    );
    rec(&lines, "-- start".to_string());
    on_session(session, move || {
        // SAFETY: p is the live fixture torrent with no reference to it live (the fn's contract)
        unsafe { tr_torrentStart(p as *mut tr_torrent) }
    });
    on_session(session, || ());
    rec(
        &lines,
        format!(
            "started {}",
            on_session(session, {
                let sa = session as usize;
                move || snap(sa, id)
            })
        ),
    );
    rec(&lines, "-- stop".to_string());
    on_session(session, move || {
        // SAFETY: p is the live torrent; no reference to it is live across the call
        unsafe { tr_torrentStop(p as *mut tr_torrent) }
    });
    on_session(session, || ());
    rec(
        &lines,
        format!(
            "stopped {}",
            on_session(session, {
                let sa = session as usize;
                move || snap(sa, id)
            })
        ),
    );
    rec(&lines, "-- verify again, then start".to_string());
    this.blockingTorrentVerify(tor);
    on_session(session, move || {
        // SAFETY: p is the live fixture torrent with no reference to it live (the fn's contract)
        unsafe { tr_torrentStart(p as *mut tr_torrent) }
    });
    on_session(session, || ());
    rec(&lines, "-- remove".to_string());
    // SAFETY: p is the live torrent with no reference to it live (the fn's contract); nothing reads it afterwards
    on_session(session, move || unsafe {
        tr_torrentRemove(p as *mut tr_torrent, false, None, std::ptr::null_mut())
    });
    on_session(session, || ());
    let out = dump(&lines);
    EXPECT_EQ!(out, golden_trace());
});
fn golden_trace() -> Vec<String> {
    vec![
        "-- verify".to_string(),
        "verified running=false stopping=false metainfo=true dirty=false done=true queued_dl=false queued_ul=false".to_string(),
        "-- start".to_string(),
        "started id=1 running=true stopping=false metainfo=true dirty=true done=true queued_dl=false queued_ul=false".to_string(),
        "started running=true stopping=false metainfo=true dirty=true done=true queued_dl=false queued_ul=false".to_string(),
        "-- stop".to_string(),
        "stopped id=1 running=false stopping=false metainfo=true dirty=true done=true queued_dl=false queued_ul=false".to_string(),
        "stopped running=false stopping=false metainfo=true dirty=false done=true queued_dl=false queued_ul=false".to_string(),
        "-- verify again, then start".to_string(),
        "started id=1 running=true stopping=false metainfo=true dirty=true done=true queued_dl=false queued_ul=false".to_string(),
        "-- remove".to_string(),
        "stopped id=1 running=false stopping=false metainfo=true dirty=false done=true queued_dl=false queued_ul=false".to_string(),
        "doomed id=1".to_string(),
    ]
}

// The verify-done callback runs after recheck_completeness (so after `done`), once per verify, with the torrent live.
TEST_F!(SessionTest, rw27_verify_done_callback_order, |this| {
    let session = this.session_;
    let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    let lines: Lines = Arc::new(Mutex::new(Vec::new()));
    let _tags = watch_all(tor, session, &lines);
    let id = torr(tor).id();
    let p = tor as usize;
    let l = lines.clone();
    on_session(session, move || {
        let t = torr_mut(p as *mut tr_torrent);
        t.verify_done_callback_ = Some(Box::new(move |t: *mut tr_torrent| {
            rec(
                &l,
                format!(
                    "verify_done_callback id={} {}",
                    torr(t).id(),
                    snap(torr(t).session as usize, id)
                ),
            );
        }));
    });
    let mut cb_seen = {
        let l = lines.clone();
        move || {
            l.lock()
                .unwrap()
                .iter()
                .any(|s| s.starts_with("verify_done_callback"))
        }
    };
    // SAFETY: p is the live torrent; the closure runs on the session thread (tr_torrentVerify takes the raw pointer)
    on_session(session, move || unsafe {
        tr_torrentVerify(p as *mut tr_torrent)
    });
    EXPECT_TRUE!(waitFor(&mut cb_seen, milliseconds::from(seconds(10))));
    on_session(session, || ());
    let out = dump(&lines);
    EXPECT_EQ!(out, golden_verify_cb());
});
fn golden_verify_cb() -> Vec<String> {
    vec![
        "verify_done_callback id=1 running=false stopping=false metainfo=true dirty=false done=true queued_dl=false queued_ul=false".to_string(),
    ]
}

// A seeding torrent that reached its ratio limit is stopped soon and then stopped; the observers see the same order.
TEST_F!(SessionTest, rw27_seed_ratio_limit_trace, |this| {
    let session = this.session_;
    let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    let lines: Lines = Arc::new(Mutex::new(Vec::new()));
    let _tags = watch_all(tor, session, &lines);
    let p = tor as usize;
    let sa = session as usize;
    let id = torr(tor).id();
    on_session(session, move || {
        // SAFETY: p is the live fixture torrent with no reference to it live (the fn's contract)
        unsafe { tr_torrentStart(p as *mut tr_torrent) }
    });
    on_session(session, || ());
    on_session(session, move || {
        let t = torr_mut(p as *mut tr_torrent);
        tr_torrentSetRatioMode(t, TR_RATIOLIMIT_SINGLE);
        tr_torrentSetRatioLimit(t, 0.0);
    });
    rec(&lines, "-- limit".to_string());
    on_session(session, move || {
        // SAFETY: the live torrent, on the session thread, with no other reference to it live
        unsafe { tr_torrent::stop_if_seed_limit_reached(p as *mut tr_torrent) };
    });
    rec(
        &lines,
        format!("after_limit {}", on_session(session, move || snap(sa, id))),
    );
    let mut stopped = move || on_session(session, move || !torr(p as *mut tr_torrent).is_running());
    EXPECT_TRUE!(waitFor(&mut stopped, milliseconds::from(seconds(10))));
    rec(
        &lines,
        format!("end {}", on_session(session, move || snap(sa, id))),
    );
    let out = dump(&lines);
    EXPECT_EQ!(out, golden_seed());
});
fn golden_seed() -> Vec<String> {
    vec![
        "started id=1 running=true stopping=false metainfo=true dirty=true done=true queued_dl=false queued_ul=false".to_string(),
        "-- limit".to_string(),
        "after_limit running=true stopping=true metainfo=true dirty=true done=true queued_dl=false queued_ul=false".to_string(),
        "stopped id=1 running=false stopping=false metainfo=true dirty=true done=true queued_dl=false queued_ul=false".to_string(),
        "end running=false stopping=false metainfo=true dirty=false done=true queued_dl=false queued_ul=false".to_string(),
    ]
}

// The verify-done callback is put back after the call (a second verify fires it again); a callback installed by the
// callback itself during the call replaces it and wins.
TEST_F!(
    SessionTest,
    rw27_verify_done_callback_restored_or_replaced,
    |this| {
        let session = this.session_;
        let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        let p = tor as usize;
        let lines: Lines = Arc::new(Mutex::new(Vec::new()));
        let l = lines.clone();
        on_session(session, move || {
            torr_mut(p as *mut tr_torrent).verify_done_callback_ =
                Some(Box::new(move |_t: *mut tr_torrent| {
                    rec(&l, "first".to_string())
                }));
        });
        let count =
            |lines: &Lines, what: &str| lines.lock().unwrap().iter().filter(|s| *s == what).count();
        let verify_and_wait = |want: usize, what: &'static str| {
            // SAFETY: p is the live torrent; the closure runs on the session thread (tr_torrentVerify takes the raw pointer)
            on_session(session, move || unsafe {
                tr_torrentVerify(p as *mut tr_torrent)
            });
            let l = lines.clone();
            let mut seen = move || l.lock().unwrap().iter().filter(|s| *s == what).count() >= want;
            EXPECT_TRUE!(waitFor(&mut seen, milliseconds::from(seconds(10))));
            on_session(session, || ());
        };
        verify_and_wait(1, "first");
        verify_and_wait(2, "first");
        EXPECT_EQ!(count(&lines, "first"), 2usize);
        // a callback that installs a replacement during the call: the replacement wins and is kept
        let l = lines.clone();
        on_session(session, move || {
            let l2 = l.clone();
            torr_mut(p as *mut tr_torrent).verify_done_callback_ =
                Some(Box::new(move |t: *mut tr_torrent| {
                    rec(&l2, "swapper".to_string());
                    let l3 = l2.clone();
                    // SAFETY: t is the live torrent on the session thread; the callback was taken out of the field for the call
                    unsafe {
                        (*t).verify_done_callback_ = Some(Box::new(move |_t: *mut tr_torrent| {
                            rec(&l3, "replacement".to_string())
                        }));
                    }
                }));
        });
        verify_and_wait(1, "swapper");
        verify_and_wait(1, "replacement");
        verify_and_wait(2, "replacement");
        EXPECT_EQ!(count(&lines, "swapper"), 1usize);
        EXPECT_EQ!(count(&lines, "replacement"), 2usize);
        EXPECT_EQ!(count(&lines, "first"), 2usize);
    }
);

// rename_path_in_session_thread: the resulting file names and the callback status for a file, a directory and a miss.
TEST_F!(SessionTest, rw27_rename_path_outcomes, |this| {
    let session = this.session_;
    let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    let p = tor as usize;
    let lines: Lines = Arc::new(Mutex::new(Vec::new()));
    let rename = |old: &'static [u8], new: &'static [u8]| {
        let (tx, rx) = mpsc::channel::<String>();
        let cb: tr_torrent_rename_done_func = Some(Box::new(
            move |_t: *mut tr_torrent,
                  o: *const std::ffi::c_char,
                  n: *const std::ffi::c_char,
                  err: i32| {
                // SAFETY: the callback receives NUL-terminated strings that live for the call
                let (o, n) = unsafe {
                    (
                        std::ffi::CStr::from_ptr(o).to_string_lossy().into_owned(),
                        std::ffi::CStr::from_ptr(n).to_string_lossy().into_owned(),
                    )
                };
                let _ = tx.send(format!("cb old={o} new={n} err={err}"));
            },
        ));
        tr_torrentRenamePath(torr_mut(tor), old, new, cb);
        rx.recv_timeout(Duration::from_secs(10))
            .expect("rename callback")
    };
    let names = || {
        on_session(session, move || {
            let t = torr(p as *mut tr_torrent);
            let mut v: Vec<String> = (0..t.file_count())
                .map(|i| String::from_utf8_lossy(t.file_subpath(i)).into_owned())
                .collect();
            v.push(format!("name={}", String::from_utf8_lossy(t.name())));
            v.join(" | ")
        })
    };
    rec(&lines, format!("start: {}", names()));
    rec(
        &lines,
        rename(b"files-filled-with-zeroes/512", b"512-renamed"),
    );
    rec(&lines, format!("file: {}", names()));
    rec(&lines, rename(b"files-filled-with-zeroes", b"zeroes-dir"));
    rec(&lines, format!("dir: {}", names()));
    rec(&lines, rename(b"no-such-file", b"x"));
    rec(&lines, rename(b"zeroes-dir/512-renamed", b"a/b"));
    rec(&lines, format!("end: {}", names()));
    let out = dump(&lines);
    EXPECT_EQ!(out, golden_rename());
});
fn golden_rename() -> Vec<String> {
    vec![
        "start: files-filled-with-zeroes/1048576 | files-filled-with-zeroes/4096 | files-filled-with-zeroes/512 | name=files-filled-with-zeroes".to_string(),
        "cb old=files-filled-with-zeroes/512 new=512-renamed err=0".to_string(),
        "file: files-filled-with-zeroes/1048576 | files-filled-with-zeroes/4096 | files-filled-with-zeroes/512-renamed | name=files-filled-with-zeroes".to_string(),
        "cb old=files-filled-with-zeroes new=zeroes-dir err=0".to_string(),
        "dir: zeroes-dir/1048576 | zeroes-dir/4096 | zeroes-dir/512-renamed | name=zeroes-dir".to_string(),
        "cb old=no-such-file new=x err=22".to_string(),
        "cb old=zeroes-dir/512-renamed new=a/b err=22".to_string(),
        "end: zeroes-dir/1048576 | zeroes-dir/4096 | zeroes-dir/512-renamed | name=zeroes-dir".to_string(),
    ]
}

// A59 UNS-08: the pex list survives `to_variant__2` -> `from_variant` and the compact writer on a `Vec`
// (socket address and flags unchanged), which the peer-exchange paths rely on.
TEST!(PexRoundTrip, to_variant_from_variant_and_compact, {
    use crate::peer_mgr::*;
    let mk = |s: &[u8], flags: u8| {
        let mut p = tr_pex::new();
        p.socket_address = crate::net::tr_socket_address::from_string(s).unwrap();
        p.flags = flags;
        p
    };
    let pexes = [mk(b"8.8.1.1:51413", 0x01), mk(b"[2001:db8::1]:6881", 0x14)];
    let vec = tr_pex::to_variant__2(&pexes);
    let back = tr_pex::from_variant(&vec);
    ASSERT_EQ!(2usize, back.len());
    for (a, b) in pexes.iter().zip(back.iter()) {
        EXPECT_EQ!(a.socket_address, b.socket_address);
        EXPECT_EQ!(a.flags, b.flags);
    }
    let mut compact: Vec<u8> = Vec::new();
    tr_pex::to_compact__2(&mut compact, &pexes);
    EXPECT_EQ!(6usize + 18usize, compact.len());
    let mut one: Vec<u8> = Vec::new();
    pexes[0].to_compact(&mut one);
    EXPECT_EQ!(&compact[..6], &one[..]);
});

// A59 UNS-07: `sv_static()` is the same bytes as `sv()` (and is empty for an empty string).
TEST!(InternedStringStatic, sv_static_matches_sv, {
    let s = crate::interned_string::tr_interned_string::new__3(b"/downloads/a59");
    let st: &'static [u8] = {
        let s = s;
        s.sv_static()
    };
    EXPECT_EQ!(&b"/downloads/a59"[..], st);
    let e = crate::interned_string::tr_interned_string::new();
    EXPECT_TRUE!(e.sv_static().is_empty());
});
