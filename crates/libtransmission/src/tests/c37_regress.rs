// C37 regression tests (not translated from upstream; no line format, no ledger row): BUG-11c (torrent signals are
// emitted after the torrent borrow ended: mutating methods queue them, the caller drains the queue).
use super::test_fixtures::*;
use crate::observable::ObserverTag;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::transmission::*;
use crate::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

// Runs `f` on the session thread and returns its result; the caller must not be the session thread.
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

// Scripted add -> verify -> complete -> priority/wanted/sequential changes -> start -> stop -> remove run that prints
// one line per torrent signal: `TRACE <signal> id=<id> <args>`. The output is diffed before and after BUG-11c.
TEST_F!(SessionTest, c37_signal_order_trace, |this| {
    let lines: Lines = Arc::new(Mutex::new(Vec::new()));
    let tags: Rc<RefCell<Vec<ObserverTag>>> = Rc::new(RefCell::new(Vec::new()));
    let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Partial);
    let session = this.session_;
    {
        let (l, t) = (lines.clone(), &tags);
        {
            let mut v = t.borrow_mut();
            let tor = torr_mut(tor);
            let x = l.clone();
            v.push(tor.done_.observe(Box::new(move |a| {
                rec(&x, format!("TRACE done id={} recent_change={}", a.0, a.1))
            })));
            let x = l.clone();
            v.push(tor.got_bad_piece_.observe(Box::new(move |a| {
                rec(
                    &x,
                    format!("TRACE got_bad_piece id={} piece={}", sig_id(a.0), a.1),
                )
            })));
            let x = l.clone();
            v.push(tor.piece_completed_.observe(Box::new(move |a| {
                rec(
                    &x,
                    format!("TRACE piece_completed id={} piece={}", sig_id(a.0), a.1),
                )
            })));
            let x = l.clone();
            let tg = t.clone();
            v.push(tor.doomed_.observe(Box::new(move |a| {
                rec(&x, format!("TRACE doomed id={}", a.0));
                // unsubscribe every probe (allowed from within emit) so the observables drop empty
                let old: Vec<ObserverTag> = tg.borrow_mut().drain(..).collect();
                drop(old);
            })));
            let x = l.clone();
            v.push(tor.got_metainfo_.observe(Box::new(move |a| {
                rec(&x, format!("TRACE got_metainfo id={}", a.0))
            })));
            let x = l.clone();
            v.push(tor.started_.observe(Box::new(move |a| {
                rec(&x, format!("TRACE started id={}", a.0))
            })));
            let x = l.clone();
            v.push(tor.stopped_.observe(Box::new(move |a| {
                rec(&x, format!("TRACE stopped id={}", a.0))
            })));
            let x = l.clone();
            v.push(tor.swarm_is_all_upload_only_.observe(Box::new(move |a| {
                rec(&x, format!("TRACE swarm_is_all_upload_only id={}", a.0))
            })));
            let x = l.clone();
            v.push(tor.files_wanted_changed_.observe(Box::new(move |a| {
                rec(
                    &x,
                    format!(
                        "TRACE files_wanted_changed id={} files={:?} wanted={}",
                        sig_id(a.0),
                        c_slice(a.1, a.2),
                        a.3
                    ),
                )
            })));
            let x = l.clone();
            v.push(tor.priority_changed_.observe(Box::new(move |a| {
                rec(
                    &x,
                    format!(
                        "TRACE priority_changed id={} files={:?} priority={:?}",
                        sig_id(a.0),
                        c_slice(a.1, a.2),
                        a.3
                    ),
                )
            })));
            let x = l.clone();
            v.push(tor.sequential_download_changed_.observe(Box::new(move |a| {
                rec(
                    &x,
                    format!(
                        "TRACE sequential_download_changed id={} on={}",
                        sig_id(a.0),
                        a.1
                    ),
                )
            })));
            let x = l.clone();
            v.push(
                tor.sequential_download_from_piece_changed_
                    .observe(Box::new(move |a| {
                        rec(
                            &x,
                            format!(
                                "TRACE sequential_from_piece_changed id={} piece={}",
                                sig_id(a.0),
                                a.1
                            ),
                        )
                    })),
            );
        }
    }
    rec(&lines, "TRACE -- verify".to_string());
    this.blockingTorrentVerify(tor);
    on_session(session, || ());

    let tor_addr = tor as usize;
    let session_addr = session as usize;
    let steps = |f: Box<dyn FnOnce(*mut tr_torrent) + Send>| {
        on_session(session, move || f(tor_addr as *mut tr_torrent));
    };
    let session = this.session_;
    // piece 0 is the missing piece: first a wrong copy (bad piece), then the right data (piece and torrent complete)
    for (label, fill) in [("bad", 7u8), ("good", 0u8)] {
        rec(&lines, format!("TRACE -- blocks {label}"));
        let span = torr(tor).block_span_for_piece(0);
        for block in span.begin..span.end {
            steps(Box::new(move |t| {
                let session = session_addr as *mut tr_session;
                let buf = Some(Box::new(vec![
                    fill;
                    crate::block_info::tr_block_info::BlockSize
                        as usize
                ]));
                // the live session of the fixture; this runs on the session thread
                tr_session::cache_write_block(session, torr(t).id(), block, buf);
                tr_torrent::on_block_received(session, torr(t).id(), block);
            }));
        }
        // SAFETY: t is the live torrent the step is given; no reference to it is live across the call
        steps(Box::new(|t| unsafe { tr_torrent::do_idle_work(t) }));
    }
    rec(&lines, "TRACE -- changes".to_string());
    steps(Box::new(|t| {
        // BUG-13: the call only queues; drain once the `&mut` is gone (BUG-11c order).
        tr_torrentSetFilePriorities(torr_mut(t), &[0 as tr_file_index_t, 2], TR_PRI_HIGH);
        tr_torrent::emit_pending_signals(t);
    }));
    steps(Box::new(|t| {
        // SAFETY: t is the live torrent the step is given; no reference to it is live across the call
        unsafe { tr_torrentSetFileDLs(t, &[1 as tr_file_index_t], false) };
        tr_torrent::emit_pending_signals(t);
    }));
    steps(Box::new(|t| {
        // SAFETY: t is the live torrent the step is given; no reference to it is live across the call
        unsafe { tr_torrentSetFileDLs(t, &[1 as tr_file_index_t], true) };
        tr_torrent::emit_pending_signals(t);
    }));
    steps(Box::new(|t| {
        // SAFETY: t is the live torrent the step is given; no reference to it is live across the call
        unsafe { tr_torrent::set_sequential_download_queued(t, true) };
        tr_torrent::emit_pending_signals(t);
    }));
    steps(Box::new(|t| {
        torr_mut(t).set_sequential_download_from_piece_queued(1);
        tr_torrent::emit_pending_signals(t);
    }));
    rec(&lines, "TRACE -- start".to_string());
    // SAFETY: t is the live torrent the step is given; no reference to it is live across the call
    steps(Box::new(|t| unsafe { tr_torrentStart(t) }));
    on_session(session, || ());
    rec(&lines, "TRACE -- stop".to_string());
    // SAFETY: t is the live torrent the step is given; no reference to it is live across the call
    steps(Box::new(|t| unsafe { tr_torrentStop(t) }));
    on_session(session, || ());
    rec(&lines, "TRACE -- remove".to_string());
    // SAFETY: t is the live torrent the step is given; no reference to it is live across the call
    steps(Box::new(|t| unsafe {
        tr_torrentRemove(t, false, None, std::ptr::null_mut())
    }));
    on_session(session, || ());
    let out = lines.lock().unwrap().clone();
    for l in &out {
        println!("{l}");
    }
    EXPECT_LT!(5usize, out.len());
    EXPECT_TRUE!(out.iter().any(|l| l.starts_with("TRACE doomed")));
});

fn c_slice(p: *const tr_file_index_t, n: tr_file_index_t) -> Vec<tr_file_index_t> {
    // SAFETY: the signal passes a pointer to n indices that stays valid for the emit
    unsafe { std::slice::from_raw_parts(p, n as usize) }.to_vec()
}

// The torrent id of a signal's first argument.
fn sig_id(p: *mut tr_torrent) -> tr_torrent_id_t {
    torr(p).id()
}

// BUG-11c GR: files_wanted_changed_ must be emitted after set_files_wanted returned, i.e. with no live `&mut` into the
// torrent: the observer sees the finished mutation (dirty flag set), and the torrent is reachable by id in the session.
TEST_F!(
    SessionTest,
    c37_files_wanted_signal_after_mutation,
    |this| {
        let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        let session = this.session_;
        let seen: Arc<Mutex<Vec<(bool, bool)>>> = Arc::new(Mutex::new(Vec::new()));
        let seen2 = seen.clone();
        let id = tr_torrentId(torr(tor));
        let tag = torr_mut(tor)
            .files_wanted_changed_
            .observe(Box::new(move |a| {
                let by_id: *mut tr_torrent = tr_torrentFindFromId(session_ref(session), id)
                    .map_or(std::ptr::null_mut(), |t| t as *const tr_torrent as *mut tr_torrent);

                let dirty = torr(by_id).is_dirty();
                seen2
                    .lock()
                    .unwrap()
                    .push((dirty, std::ptr::eq(by_id, sig_ptr(a.0))));
            }));
        let tor_addr = tor as usize;
        on_session(session, move || {
            let t = tor_addr as *mut tr_torrent;
            torr_mut(t).set_dirty(false);
            // SAFETY: t is the live fixture torrent on the session thread; no reference to it is live across the call
            unsafe { tr_torrentSetFileDLs(t, &[0 as tr_file_index_t], false) };
            tr_torrent::emit_pending_signals(t);
        });
        let v = seen.lock().unwrap().clone();
        drop(tag);
        EXPECT_EQ!(1usize, v.len());
        EXPECT_TRUE!(v[0].0; "observer saw the torrent before set_files_wanted finished (dirty flag not yet set)");
        EXPECT_TRUE!(v[0].1);
    }
);

fn sig_ptr(p: *mut tr_torrent) -> *mut tr_torrent {
    p
}
