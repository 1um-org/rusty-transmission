// Regression test for BUG-65 (flaky SessionTest_cacheTrimErrorGoesToOwningTorrent).
// Not a direct translation of an upstream test file.
//
// The block cache is session-thread-only, as upstream (peer_msgs / webseed write on the session thread).
// A failed tr_ioWrite queues tr_torrentStop to the session thread, whose stop_now flushes/discards the
// torrent's cached blocks. cacheTrimErrorGoesToOwningTorrent drives the cache from the test thread, so
// that stop_now raced with the test thread's own trim (two threads on one Vec: index out of bounds at
// cache.rs write_contiguous). Here the same scenario runs ON the session thread, where run() executes
// stop_now inline (re-entrantly, inside tr_ioWrite): deterministic, as in production.

use crate::*;
use crate::cache::*;
use crate::inout::*;
use crate::session::tr_session;
use crate::torrent::tr_torrent;
use crate::torrents::tr_torrents;
use crate::block_info::*;
use crate::transmission::*;
use super::test_fixtures::*;
use crate::shim::gtest::*;

TEST_F!(SessionTest, cacheTrimErrorOnSessionThreadIsDeterministic, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null());
    let session = this.session_;
    // SAFETY: session and tor are live for the whole test and only used on the session thread while the test thread waits
    let ptrs = unsafe { crate::shim::AssertSend::new((session, tor)) };
    let (tx, rx) = std::sync::mpsc::channel::<(i32, i32, i32, usize)>();
    // SAFETY: session is live for the whole test; the closure runs once on the session thread and the
    // test thread blocks on rx until it is done, so nothing else touches the session or cache meanwhile.
    unsafe {
        tr_session::run_in_session_thread(session, move || {
            let (session, tor) = ptrs.into_inner();
            // SAFETY: both pointers are live (owned by the fixture); only this thread uses them now.
            let tor: &mut tr_torrent = unsafe { &mut *tor };
            // SAFETY: as above; the cache is owned by the live session.
            let cache: &mut Cache = unsafe { (*session).cache.as_deref_mut().unwrap() };
            // SAFETY: as above; the registry is a different field of the live session.
            let torrents: &tr_torrents = unsafe { &(*session).torrents_ };
            let bs = tr_block_info::BlockSize as usize;
            let tor_id = tor.id();
            let _ = cache.set_limit(torrents, crate::values::Memory::new__2(32, crate::values::MemoryUnits::KBytes));
            let dir = String::from_utf8(tor.current_dir().sv().to_vec()).unwrap();
            for f in 0..tor.file_count() {
                tr_session::close_torrent_file(session, tor.id(), f as tr_file_index_t);
            }
            let sub = std::path::Path::new(&dir).join("files-filled-with-zeroes");
            std::fs::remove_dir_all(&sub).unwrap();
            std::fs::write(&sub, b"x").unwrap();
            let e0 = cache.write_block_in(torrents, tor_id, 0, Some(Box::new(vec![7u8; bs])));
            let e1 = cache.write_block_in(torrents, tor_id, 1, Some(Box::new(vec![8u8; bs])));
            // a write for another torrent trims the span; the error must not reach that writer
            let e2 = tr_session::cache_write_block(session, 9999, 0, Some(Box::new(vec![1u8; bs])));
            let _ = tx.send((e0, e1, e2, 0));
        }, ());
    }
    let (e0, e1, e2, _) = rx.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
    assert_eq!(0, e0);
    assert_eq!(0, e1);
    assert_eq!(0, e2);
    // SAFETY: tor is live; the session thread is idle again.
    assert_eq!(TR_STAT_LOCAL_ERROR, unsafe { &mut *tor }.error().error_type());
});

// ---- RW-19b S8 goldens (A98; docs/audit/batches/A98/RW-19b-S8-design.md sec. 5, review F4/F9) ----
// Each scenario runs on the session thread (where a failed write's stop runs inline, as in production); the closures
// hold raw pointers only, never assert or unwrap, and send a snapshot that the test thread asserts. The torrent's top
// directory is replaced by a regular file, so every open fails (ENOTDIR, also as root).

use crate::log::*;
use crate::session::SessionPtr;

type S8Ptrs = (SessionPtr, SessionPtr<tr_torrent>);

/// What a scenario shows: return code, local error set, cached blocks, and this torrent's log lines ("open" = the
/// failed open, "Pausing" = the stop, other lines with the torrent id written as "A").
#[derive(Debug, PartialEq)]
struct S8Snap {
    rc: i32,
    local: bool,
    len: usize,
    logs: Vec<String>,
}

fn s8_logs(expected: &[&str]) -> Vec<String> {
    expected.iter().map(|s| s.to_string()).collect()
}

const S8_OWN: [&str; 5] = ["open", "Pausing", "open", "Failed to flush torrent A; its unwritten data is lost", "Discarding unflushed cached blocks of torrent A"];

/// Runs `f` once on the session thread and returns its value (the test thread waits).
fn s8_on<R: Send + 'static>(p: S8Ptrs, f: impl FnOnce(*mut tr_session, *mut tr_torrent) -> R + Send + 'static) -> R {
    let (tx, rx) = std::sync::mpsc::channel();
    // SAFETY: the session is live for the whole test; the test thread waits on rx, so the closure is the only user of the session and the torrent meanwhile
    unsafe { tr_session::run_in_session_thread(p.0.get(), move || { let _ = tx.send(f(p.0.get(), p.1.get())); }, ()) };
    rx.recv_timeout(std::time::Duration::from_secs(30)).unwrap()
}

/// A complete zero torrent; `body` runs on the test thread with the log queue on at level info (restored after).
fn s8_case<R>(this: &mut SessionTest, body: impl FnOnce(S8Ptrs) -> R) -> R {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null());
    let p = (SessionPtr::new(this.session_), SessionPtr::new(tor));
    let g = crate::shim::gtest::global_state_lock();
    let saved = tr_logGetLevel();
    tr_logSetLevel(TR_LOG_INFO);
    tr_logSetQueueEnabled(true);
    let r = body(p);
    tr_logSetQueueEnabled(false);
    let _ = tr_logGetQueue_vec();
    tr_logSetLevel(saved);
    drop(g);
    r
}

/// Session thread: caches `blocks` of the torrent (zeroes, its own bytes) with the limit `limit_kb` if given, then,
/// if `broken`, closes its fds and replaces its top directory by a regular file; clears the log queue. Returns the dir
/// and the torrent id.
fn s8_setup(s: *mut tr_session, tor: *mut tr_torrent, blocks: &[tr_block_index_t], limit_kb: Option<u64>, broken: bool) -> (String, tr_torrent_id_t) {
    let bs = tr_block_info::BlockSize as usize;
    // SAFETY: the live session and torrent, on the session thread; each borrow ends with its statement
    unsafe {
        let id = (*tor).id();
        if let Some(kb) = limit_kb {
            let _ = (*s).cache.as_deref_mut().map(|c| c.set_limit(&(*s).torrents_, crate::values::Memory::new__2(kb, crate::values::MemoryUnits::KBytes)));
        }
        for &b in blocks {
            let _ = (*s).cache.as_deref_mut().map(|c| c.write_block_in(&(*s).torrents_, id, b, Some(Box::new(vec![0u8; bs]))));
        }
        let dir = String::from_utf8_lossy((*tor).current_dir().sv()).into_owned();
        if broken {
            (*s).open_files_.close_torrent(id);
            let top = std::path::Path::new(&dir).join("files-filled-with-zeroes");
            let _ = std::fs::remove_dir_all(&top);
            let _ = std::fs::write(&top, b"x");
        }
        let _ = tr_logGetQueue_vec();
        (dir, id)
    }
}

/// Session thread: a cache write of a zero block, through the entry that runs the error step.
fn s8_write(s: *mut tr_session, id: tr_torrent_id_t, block: tr_block_index_t) -> i32 {
    let bs = tr_block_info::BlockSize as usize;
    tr_session::cache_write_block(s, id, block, Some(Box::new(vec![0u8; bs])))
}

/// Session thread: the snapshot (drains the log queue).
fn s8_snap(s: *mut tr_session, tor: *mut tr_torrent, dir: &str, rc: i32) -> S8Snap {
    // SAFETY: the live session and torrent, on the session thread; each borrow ends with its statement
    let (id, local, len) = unsafe {
        let id = (*tor).id();
        let local = (*tor).error().error_type() == TR_STAT_LOCAL_ERROR;
        (id, local, (*s).cache.as_deref().map_or(usize::MAX, |c| c.len()))
    };
    let own = format!("torrent {id}");
    let logs = tr_logGetQueue_vec()
        .into_iter()
        .filter_map(|m| {
            let msg = String::from_utf8_lossy(&m.message).into_owned();
            if msg.contains(dir) {
                Some("open".to_string())
            } else if msg == "Pausing torrent" {
                Some("Pausing".to_string())
            } else if msg.ends_with(&own) || msg.contains(&format!("{own};")) || msg.contains(&format!("{own} ")) {
                Some(msg.replace(&own, "torrent A"))
            } else {
                None
            }
        })
        .collect();
    S8Snap { rc, local, len, logs }
}

/// Session thread: restores the torrent's top directory (the fixture's teardown removes the sandbox either way).
fn s8_restore(dir: &str) {
    let top = std::path::Path::new(dir).join("files-filled-with-zeroes");
    let _ = std::fs::remove_file(&top);
}

// G27a: a trim that flushes the writer's own span fails: error step (local error, stop: nested close-flush fails,
// "Failed to flush", discard), the errno goes to the writer.
TEST_F!(SessionTest, cacheS8OwnTrimErrorStopsOwner, |this| {
    let got = s8_case(this, |p| s8_on(p, |s, tor| {
        let (dir, id) = s8_setup(s, tor, &[0, 1], Some(32), true);
        let rc = s8_write(s, id, 2);
        let snap = s8_snap(s, tor, &dir, rc);
        s8_restore(&dir);
        snap
    }));
    assert_eq!(got, S8Snap { rc: libc::ENOTDIR, local: true, len: 0, logs: s8_logs(&S8_OWN) });
});

// G27b: the write of another torrent (9999) trims A's span, which fails: A's error step first (as upstream), then the
// cache.009 steps (log, discard, the trim goes on); the writer gets 0.
TEST_F!(SessionTest, cacheS8OtherTorrentTrimErrorOrder, |this| {
    let got = s8_case(this, |p| s8_on(p, |s, tor| {
        let (dir, _) = s8_setup(s, tor, &[0, 1], Some(32), true);
        let rc = s8_write(s, 9999, 0);
        let snap = s8_snap(s, tor, &dir, rc);
        // hygiene (review F9): the orphan's block goes now, not at session close
        // SAFETY: the live session, on the session thread; the Cache borrow ends with the statement
        unsafe { if let Some(c) = (*s).cache.as_deref_mut() { c.discard_torrent(9999) } };
        s8_restore(&dir);
        snap
    }));
    let mut logs = S8_OWN.to_vec();
    logs.extend(["Cache write error 20 for torrent A", "Discarding unflushed cached blocks of torrent A"]);
    assert_eq!(got, S8Snap { rc: 0, local: true, len: 1, logs: s8_logs(&logs) });
});

// G28: tr_ioWrite on the session thread: a failed write sets the local error and stops the torrent inline.
TEST_F!(SessionTest, cacheS8IoWriteErrorStopsInline, |this| {
    let got = s8_case(this, |p| s8_on(p, |s, tor| {
        let (dir, _) = s8_setup(s, tor, &[], None, true);
        let bs = tr_block_info::BlockSize as usize;
        // SAFETY: the live torrent, on the session thread; nothing else references it during the call
        let rc = unsafe {
            let loc = (*tor).block_loc(0);
            tr_ioWrite(tor, &loc, &vec![0u8; bs])
        };
        let snap = s8_snap(s, tor, &dir, rc);
        s8_restore(&dir);
        snap
    }));
    assert_eq!(got, S8Snap { rc: libc::ENOTDIR, local: true, len: 0, logs: s8_logs(&["open", "Pausing"]) });
});

// GCL: lowering the cache limit (RPC cache-size-mb) trims; the failed flush runs the owner's error step.
TEST_F!(SessionTest, cacheS8SetCacheLimitErrorStopsOwner, |this| {
    let got = s8_case(this, |p| s8_on(p, |s, tor| {
        let (dir, _) = s8_setup(s, tor, &[0, 1], None, true);
        // SAFETY: the live session, on the session thread; the shared reference of the get ends with its call, and no
        // reference to the session is live across the set calls
        let snap = unsafe {
            let old = crate::session::tr_sessionGetCacheLimit_MB(&*s);
            crate::session::tr_sessionSetCacheLimit_MB(s, 0);
            let snap = s8_snap(s, tor, &dir, 0);
            // hygiene (review F9): the old limit back
            crate::session::tr_sessionSetCacheLimit_MB(s, old);
            snap
        };
        s8_restore(&dir);
        snap
    }));
    assert_eq!(got, S8Snap { rc: 0, local: true, len: 0, logs: s8_logs(&S8_OWN) });
});

// G25v: a verify read of a piece never flushes: block 1 stays cached and nothing is written (S2-e closed by trace).
TEST_F!(SessionTest, cacheS8VerifyReadNeverFlushes, |this| {
    let got = s8_case(this, |p| s8_on(p, |s, tor| {
        let _ = s8_setup(s, tor, &[1], None, false).0;
        // SAFETY: the live session and torrent, on the session thread; each borrow ends with its statement
        unsafe {
            let w0 = (*s).cache.as_deref().map_or(usize::MAX, |c| c.stats().disk_writes);
            let ok = tr_ioTestPiece(&*tor, 0);
            let w1 = (*s).cache.as_deref().map_or(usize::MAX, |c| c.stats().disk_writes);
            let len = (*s).cache.as_deref().map_or(usize::MAX, |c| c.len());
            (ok, len, w1.wrapping_sub(w0))
        }
    }));
    assert_eq!(got, (true, 1, 0), "verify ok, block 1 still cached, no disk write");
});

// B-RF, BUG-93 (review F4 recipe): an upload read crossing a cached block flushes it (port-only, cache.006); the flush
// fails. On the base the error step ran inline under the peer's pulse: the stop removed all peers of the swarm, which
// dropped the last strong reference to the pulsing peer, and add_next_block went on with the freed object (container
// ASan: heap-use-after-free). Fixed form: the read returns EIO, the peer stays alive and is still in the swarm after the
// pulse, and the queued error step stops the torrent in the next session-thread task.
TEST_F!(SessionTest, bug93_upload_read_flush_error_no_uaf, |this| {
    use crate::peer_msgs::tr_peerMsgs__virtual;
    use std::os::unix::io::IntoRawFd;
    let (ours, fd) = peer_socket_pair();
    let (first, second) = s8_case(this, |p| {
        let first = s8_on(p, move |s, tor| {
            let (dir, _) = s8_setup(s, tor, &[0], None, true);
            let bs = tr_block_info::BlockSize;
            // SAFETY: the live session and torrent, on the session thread; the peer pointers come from the swarm and are
            // used before anything can remove them (the pulse is the last use); each borrow ends with its statement
            let (n_before, n_after, local) = unsafe {
                let addr = crate::net::tr_socket_address::from_string(b"127.0.0.1:51413").unwrap_or_default();
                let info = std::rc::Rc::new(std::cell::RefCell::new(crate::peer_mgr::tr_peer_info::new__2(addr.address().clone(), 0, TR_PEER_FROM_INCOMING, Box::new(|| crate::net::tr_port::from_host(51413)))));
                let socket = crate::peer_socket::tr_peer_socket::new__2(&*s, &addr, fd.into_raw_fd() as _);
                let io = crate::peer_io::tr_peerIo::new_incoming(s, Some(&(*s).top_bandwidth_), socket);
                (*io.get()).set_supports_fext(true);
                crate::peer_mgr::test_create_bit_torrent_peer(&*tor, io, info, [0u8; 20]);
                let swarm = (*tor).swarm_ptr();
                let peers = (*swarm).test_peer_ptrs();
                let n_before = peers.len();
                if let Some(&peer) = peers.last() {
                    let imp = (*peer).as_msgs_impl();
                    (*imp).test_push_peer_request(crate::peer_msgs::peer_request { index: 0, offset: bs - 8, length: 16 });
                    // review F1: a second crossing request, served in the same pulse after the reject: no I/O (one "open")
                    (*imp).test_push_peer_request(crate::peer_msgs::peer_request { index: 0, offset: bs - 8, length: 16 });
                    crate::peer_msgs::tr_peerMsgsImpl::pulse(imp);
                }
                let n_after = (*swarm).test_peer_ptrs().len();
                (n_before, n_after, (*tor).error().error_type() == TR_STAT_LOCAL_ERROR)
            };
            let snap = s8_snap(s, tor, &dir, 0);
            (n_before, n_after, local, snap.logs, dir)
        });
        let dir = first.4.clone();
        let second = s8_on(p, move |s, tor| {
            // SAFETY: the live torrent and its swarm, on the session thread; each borrow ends with its statement
            let n = unsafe { (*(*tor).swarm_ptr()).test_peer_ptrs().len() };
            let snap = s8_snap(s, tor, &dir, 0);
            s8_restore(&dir);
            (n, snap.local, snap.len, snap.logs)
        });
        (first, second)
    });
    drop(ours);
    assert_eq!((first.0, first.1, first.2, first.3), (1, 1, false, s8_logs(&["open"])), "after the pulse: the peer is alive and in the swarm, no error step yet");
    assert_eq!(second, (0, true, 0, s8_logs(&S8_OWN[1..])), "next task: the queued error step stopped the torrent");
});

// G26r (RW-19b S8a, R2): a read whose flush fails answers EIO with nothing else done; the error step runs in the next
// session-thread task (local error, stop: nested close-flush, discard).
TEST_F!(SessionTest, cacheS8ReadFlushErrorQueuesStop, |this| {
    let (first, second) = s8_case(this, |p| {
        let first = s8_on(p, |s, tor| {
            let (dir, _) = s8_setup(s, tor, &[0], None, true);
            let bs = tr_block_info::BlockSize as u64;
            let mut buf = [0u8; 16];
            // SAFETY: the live torrent, on the session thread; the shared reference is the read's own
            let rc = unsafe {
                let loc = (*tor).byte_loc(bs - 8);
                tr_session::cache_read(s, &*tor, &loc, &mut buf)
            };
            (s8_snap(s, tor, &dir, rc), dir)
        });
        let dir = first.1.clone();
        let second = s8_on(p, move |s, tor| {
            let snap = s8_snap(s, tor, &dir, 0);
            s8_restore(&dir);
            snap
        });
        (first.0, second)
    });
    assert_eq!(first, S8Snap { rc: libc::EIO, local: false, len: 1, logs: s8_logs(&["open"]) }, "the read: EIO, no error step yet");
    assert_eq!(second, S8Snap { rc: 0, local: true, len: 0, logs: s8_logs(&S8_OWN[1..]) }, "next task: the queued error step");
});

// G26g (RW-19b S8a review F1, D-10406): once a read's failed flush has queued the stop, no further read or write of
// that torrent runs before the stop, in the same task too: a second crossing read and a cache hit answer EIO with no
// I/O (one "open"), and a block write is not cached but runs the error step inline (the stop's own close-flush does its
// I/O); the queued step then finds the local error and does nothing. Without the guard: a second "open", the hit read
// answers 0, the block is cached and the stop waits for the next task.
TEST_F!(SessionTest, cacheS8PendingStopHoldsBackIo, |this| {
    let (first, second) = s8_case(this, |p| {
        let first = s8_on(p, |s, tor| {
            let (dir, id) = s8_setup(s, tor, &[0], None, true);
            let bs = tr_block_info::BlockSize as u64;
            let mut buf = [0u8; 16];
            // SAFETY: the live torrent, on the session thread; each shared reference is its read's own (no read stops the
            // torrent inline: the error step is queued)
            let (rc1, rc2, rc3) = unsafe {
                let (cross, hit) = ((*tor).byte_loc(bs - 8), (*tor).byte_loc(0));
                let rc1 = tr_session::cache_read(s, &*tor, &cross, &mut buf);
                let rc2 = tr_session::cache_read(s, &*tor, &cross, &mut buf);
                (rc1, rc2, tr_session::cache_read(s, &*tor, &hit, &mut buf))
            };
            let reads = s8_snap(s, tor, &dir, rc1);
            let rc4 = s8_write(s, id, 1);
            ((rc2, rc3), reads, s8_snap(s, tor, &dir, rc4), dir)
        });
        let dir = first.3.clone();
        let second = s8_on(p, move |s, tor| {
            let snap = s8_snap(s, tor, &dir, 0);
            s8_restore(&dir);
            snap
        });
        ((first.0, first.1, first.2), second)
    });
    assert_eq!(first.0, (libc::EIO, libc::EIO), "second crossing read and cache hit: EIO, held back");
    assert_eq!(first.1, S8Snap { rc: libc::EIO, local: false, len: 1, logs: s8_logs(&["open"]) }, "the reads: one I/O only");
    assert_eq!(first.2, S8Snap { rc: libc::ENOTDIR, local: true, len: 0, logs: s8_logs(&S8_OWN[1..]) }, "the write: error step inline, nothing cached");
    assert_eq!(second, S8Snap { rc: 0, local: true, len: 0, logs: vec![] }, "next task: the queued step finds the local error");
});

/// Test thread: `progress.mtimes[file]` of the resume file `filename`, if present.
fn s8_resume_mtime(filename: &[u8], file: usize) -> Option<i64> {
    use crate::variant::*;
    let v = tr_variant_serde::benc().parse_file(filename)?;
    let prog = v.get_if__2::<tr_variant__Map>()?.find_if__2::<tr_variant__Map>(crate::quark::TR_KEY_progress)?;
    prog.find_if__2::<tr_variant__Vector>(crate::quark::TR_KEY_mtimes)?.get(file)?.value_if__2::<i64>()
}

// G27f (RW-19b S8b): a file completes while its cached block cannot be written: the close-flush fails and stops the
// torrent inline (the stop saves the resume file), and only then is the file's mtime taken (upstream order: close,
// mtime, rename). The resume file therefore still holds the old mtime.
TEST_F!(SessionTest, cacheS8FileCompletedErrorStopsBeforeMtime, |this| {
    let (local, filename, mtime_changed) = s8_case(this, |p| s8_on(p, |s, tor| {
        let (dir, _) = s8_setup(s, tor, &[0], None, true);
        // SAFETY: the live torrent, on the session thread; each borrow ends with its statement
        let (id, filename) = unsafe {
            (&mut (*tor).file_mtimes_)[0] = 1;
            (*tor).set_dirty(true);
            ((*tor).id(), (*tor).resume_file())
        };
        tr_torrent::on_file_completed(s, id, 0);
        let snap = s8_snap(s, tor, &dir, 0);
        // SAFETY: as above
        let mtime_changed = unsafe { (&(*tor).file_mtimes_)[0] } != 1;
        s8_restore(&dir);
        (snap.local, filename, mtime_changed)
    }));
    assert_eq!((local, s8_resume_mtime(&filename, 0), mtime_changed), (true, Some(1), true), "stopped (resume saved) before the mtime store");
});

// G27s (RW-19b S8c): turning sequential mode on flushes first; the flush fails and stops the torrent inline (the stop
// saves the resume file), and only then is the flag stored (upstream order: flush, flag, signal, dirty). The resume file
// therefore still says "not sequential".
TEST_F!(SessionTest, cacheS8SequentialErrorStopsBeforeFlag, |this| {
    let (local, filename, flag) = s8_case(this, |p| s8_on(p, |s, tor| {
        let (dir, _) = s8_setup(s, tor, &[0], None, true);
        // SAFETY: the live torrent, on the session thread; each borrow ends with its statement
        let filename = unsafe {
            (*tor).set_dirty(true);
            let filename = (*tor).resume_file();
            tr_torrent::set_sequential_download_queued(tor, true);
            filename
        };
        tr_torrent::emit_pending_signals(tor);
        let snap = s8_snap(s, tor, &dir, 0);
        // SAFETY: as above
        let flag = unsafe { (*tor).is_sequential_download() };
        s8_restore(&dir);
        (snap.local, filename, flag)
    }));
    let resume = tr_variant_resume_bool(&filename, crate::quark::TR_KEY_sequential_download);
    assert_eq!((local, resume, flag), (true, Some(false), true), "stopped (resume saved) before the flag store");
});

/// Test thread: a top-level bool of the resume file `filename`, if present (benc stores it as an integer).
fn tr_variant_resume_bool(filename: &[u8], key: crate::quark::tr_quark) -> Option<bool> {
    use crate::variant::*;
    tr_variant_serde::benc().parse_file(filename)?.get_if__2::<tr_variant__Map>()?.find_if__2::<i64>(key).map(|v| *v != 0)
}

// G27d (RW-19b S8c, D1/D2): the init-time drain of init_files_wanted (every tr_torrentNew) runs under the caller's
// `&mut tr_torrent`, so the swarm's FilesWantedChanged observer must not reach the torrent through its own pointer while
// the swarm has no wishlist (here: a complete torrent). The swarm's torrent pointer is nulled for the call: a read
// through it is a null dereference (on the base: `tor_of` in wishlist_notify, debug null check, abort; run in the Linux
// container only). Fixed: nothing reads it, the signal is emitted once and the file is wanted again.
// A D1 regression aborts the test process (non-unwinding panic), so a host run would end in SIGABRT: mutation runs of
// this test stay in the Linux container (RW-19b S8b/S8c review F5).
TEST_F!(SessionTest, s8InitDrainReadsNoTorrentWithoutWishlist, |this| {
    let got = s8_case(this, |p| s8_on(p, |_s, tor| {
        // SAFETY: the live torrent and its swarm, on the session thread; each borrow ends with its statement, and the
        // swarm's pointer is restored before anything else runs
        unsafe {
            let swarm = (*tor).swarm_ptr();
            let (old, has_wishlist) = (*swarm).test_swap_tor(std::ptr::null_mut());
            let files: [tr_file_index_t; 1] = [0];
            (*tor).init_files_wanted(files.as_ptr(), files.len(), false);
            (*tor).init_files_wanted(files.as_ptr(), files.len(), true);
            let _ = (*swarm).test_swap_tor(old);
            (has_wishlist, (*tor).file_is_wanted(0), (*tor).pending_signals_.len())
        }
    }));
    assert_eq!(got, (false, true, 0), "no wishlist, file wanted again, queue drained");
});

// G27r (RW-19b S8b/S8c review F1, D-10407): torrentSet `sequential_download: true` through the RPC. The flush fails and
// stops the torrent inline (the stop reborrows the session table's pointer); torrentSet then stores the flag, drains the
// queue and applies the later `upload_limited` through its own `tor`. With the fix `tor` is the table pointer itself
// (find_live_torrent), so it stays valid across the stop; before, it was a `&mut` reborrow's pointer, invalidated by the
// stop's reborrow (Stacked/Tree Borrows). The stop frees nothing, so no runtime check (deterministic or ASan) sees the
// difference and Miri cannot run the session (C libraries, threads, sockets): this test pins the path and its upstream
// order (flush and stop before the flag store; the later setter still applied; success).
TEST_F!(SessionTest, cacheS8RpcSequentialErrorStopsInline, |this| {
    let got = s8_case(this, |p| s8_on(p, |s, tor| {
        let (dir, id) = s8_setup(s, tor, &[0], None, true);
        // SAFETY: the live torrent, on the session thread; each borrow ends with its statement
        let (filename, up_before) = unsafe {
            (*tor).set_dirty(true);
            ((*tor).resume_file(), (*tor).uses_speed_limit(TR_UP))
        };
        let req = format!(r#"{{"jsonrpc":"2.0","method":"torrent_set","params":{{"ids":[{id}],"sequential_download":true,"upload_limited":true}},"id":1}}"#);
        let out: std::sync::Arc<std::sync::Mutex<Vec<u8>>> = Default::default();
        let out2 = out.clone();
        // SAFETY: `s` is the live session of this test (moved unsafe: the callee became `unsafe fn`, RS-18)
        unsafe { crate::rpcimpl::tr_rpc_request_exec__2(
            s,
            req.as_bytes(),
            Some(Box::new(move |_s: *mut tr_session, resp: crate::variant::tr_variant| {
                let mut serde_tmp = crate::variant::tr_variant_serde::json();
                let text = serde_tmp.inplace().to_string(&resp);
                if let Ok(mut g) = out2.lock() {
                    *g = text;
                }
            })),
        ) };
        let text = out.lock().map(|g| String::from_utf8_lossy(&g).into_owned()).unwrap_or_default();
        let snap = s8_snap(s, tor, &dir, 0);
        // SAFETY: as above
        let (flag, up_after, queued) = unsafe { ((*tor).is_sequential_download(), (*tor).uses_speed_limit(TR_UP), (*tor).pending_signals_.len()) };
        s8_restore(&dir);
        let ok = text.contains("\"result\"") && !text.contains("\"error\"");
        (ok, snap.local, filename, flag, up_before, up_after, queued, text)
    }));
    let (ok, local, filename, flag, up_before, up_after, queued, text) = got;
    let resume = tr_variant_resume_bool(&filename, crate::quark::TR_KEY_sequential_download);
    assert_eq!(
        (ok, local, resume, flag, up_before, up_after, queued),
        (true, true, Some(false), true, false, true, 0),
        "stopped (resume saved) before the flag store, later setter applied, queue drained, success: {text}"
    );
});
