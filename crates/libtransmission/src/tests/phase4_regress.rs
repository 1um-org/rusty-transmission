// Phase 4 regression tests (not translated from upstream; no line format, no ledger row).
// U9c: tests for fixes made in Phase 4 whose natural test file has no upstream counterpart.
use crate::bandwidth::*;
use crate::transmission::*;
use crate::utils::*;
use crate::values::*;
use crate::*;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

/// Raw pointer to a `tr_bandwidth` handed to another thread, as the daemon's periodic_update thread
/// reaches the session's top bandwidth object through `tr_session*` (upstream shares it unlocked).
struct SharedBandwidth(*mut tr_bandwidth);
// SAFETY: this mirrors upstream, where the session's top bandwidth is read from the daemon main thread
// while the session thread runs on it; the object outlives both threads (joined before drop).
unsafe impl Send for SharedBandwidth {}

// F-U5-1 (docs/phase4/U5b-fixes.md section 2, DEV bandwidth.006): `band_` was a RefCell, so the daemon
// main thread's `get_raw_speed` (which writes the rate cache) overlapping the session thread's
// `clamp` / `notify_bandwidth_consumed` / `allocate` panicked with "already (mutably) borrowed".
// One thread reads the speeds the way `tr_daemon::report_status` does while the other runs the
// session-thread operations on the same object for 2 seconds; neither may panic.
TEST!(Phase4Regress, bandwidth_cross_thread_raw_speed_read_does_not_panic, {
    let mut root = tr_bandwidth::new(None, false);
    let mut child = tr_bandwidth::new(Some(&mut *root), false);
    let mut leaf = tr_bandwidth::new(Some(&mut *child), false);
    for dir in [TR_UP, TR_DOWN] {
        let limit = tr_bandwidth__Speed::new__2(100, SpeedUnits::KByps);
        for b in [&mut *root, &mut *child, &mut *leaf] {
            b.set_desired_speed(dir, limit);
            b.set_limited(dir, true);
        }
    }

    let stop = Arc::new(AtomicBool::new(false));
    let reads = Arc::new(AtomicU64::new(0));
    let top = SharedBandwidth(&mut *root as *mut tr_bandwidth);
    let reader = {
        let stop = Arc::clone(&stop);
        let reads = Arc::clone(&reads);
        std::thread::spawn(move || {
            let top = top;
            while !stop.load(Ordering::Relaxed) {
                // SAFETY: the object outlives this thread (joined below before the objects drop).
                let b = unsafe { &*top.0 };
                let now = tr_time_msec();
                for dir in [TR_UP, TR_DOWN] {
                    let _ = b.get_raw_speed(now, dir);
                    let _ = b.get_piece_speed(now, dir);
                }
                reads.fetch_add(1, Ordering::Relaxed);
            }
        })
    };

    let root_ptr: *mut tr_bandwidth = &mut *root;
    let leaf_ptr: *mut tr_bandwidth = &mut *leaf;
    let start = std::time::Instant::now();
    let mut n = 0usize;
    while start.elapsed() < std::time::Duration::from_secs(2) {
        for dir in [TR_UP, TR_DOWN] {
            // SAFETY: both objects are alive until after the reader is joined.
            let (r, l) = unsafe { (&mut *root_ptr, &mut *leaf_ptr) };
            let clamped = l.clamp(dir, 16384);
            EXPECT_LE!(clamped, 16384usize);
            l.notify_bandwidth_consumed(dir, 1000 + (n % 5000), n % 2 == 0, tr_time_msec());
            r.allocate(500);
        }
        n += 1;
    }

    stop.store(true, Ordering::Relaxed);
    let joined = reader.join();
    EXPECT_TRUE!(joined.is_ok(); "the reader thread panicked (RefCell borrow conflict?)");
    EXPECT_GT!(n, 0usize);
    EXPECT_GT!(reads.load(Ordering::Relaxed), 0u64);
    drop(leaf);
    drop(child);
    drop(root);
});
