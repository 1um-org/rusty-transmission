// BUG-07 regression tests (not translated from upstream; no line format, no ledger row).
// UB-bandwidth-001 (window cutoff), UB-bandwidth-002 (cycle check over the whole chain), SHIM-B18 (shared `&self` use).
use crate::bandwidth::*;
use crate::transmission::*;
use crate::utils::*;
use crate::values::*;
use crate::*;

// UB-bandwidth-001: with `now` smaller than the 2000 ms window the cutoff wrapped to a huge value and the
// speed read as 0 although bytes had just been recorded.
TEST!(
    Bug07Regress,
    speed_window_with_small_now_counts_recent_bytes,
    {
        let b = tr_bandwidth::new(None, false);
        b.notify_bandwidth_consumed(TR_DOWN, 4000, false, 1000);
        let speed = b.get_raw_speed(1000, TR_DOWN);
        // 4000 bytes over the 2000 ms window
        EXPECT_EQ!(speed.base_quantity(), 2000u64);
    }
);

// UB-bandwidth-002: the cycle check only looked one level up. Linking a node under its grandchild must be
// refused (the node stays unparented), so the parent walks in `clamp` and `notify_bandwidth_consumed` end.
TEST!(
    Bug07Regress,
    set_parent_refuses_a_cycle_deeper_than_one_level,
    {
        // locals drop in reverse order: `d` is declared first so it outlives `c`, which is moved under it below
        let mut d = tr_bandwidth::new(None, false);
        let mut a = tr_bandwidth::new(None, false);
        let mut b = tr_bandwidth::new(Some(&mut *a), false);
        let mut c = tr_bandwidth::new(Some(&mut *b), false);
        EXPECT_FALSE!(a.is_parented());
        a.set_parent(Some(&mut *c));
        EXPECT_FALSE!(a.is_parented());
        // the walks terminate
        EXPECT_EQ!(c.clamp(TR_UP, 10), 10usize);
        c.notify_bandwidth_consumed(TR_UP, 10, false, 5);
        // a legal move still works
        c.set_parent(Some(&mut *d));
        EXPECT_TRUE!(c.is_parented());
    }
);

/// Shared reference to a node handed to a scoped thread. `tr_bandwidth` holds raw links and a weak peer-io, so the
/// compiler cannot prove it `Sync`; every mutable field is behind `band_: Mutex`, and the scope joins before the drop.
struct Shared<'a>(&'a tr_bandwidth);
// SAFETY: see the type doc: shared use only goes through `&self` methods whose state is behind the node's Mutex, and the scope joins both threads before the nodes drop.
unsafe impl Send for Shared<'_> {}
// SAFETY: as above.
unsafe impl Sync for Shared<'_> {}
impl Shared<'_> {
    // a method call captures the whole wrapper in a closure (edition 2021 would capture only the field)
    fn get(&self) -> &tr_bandwidth {
        self.0
    }
}

// SHIM-B18: the tree is used from two threads through shared references only (`clamp`,
// `notify_bandwidth_consumed`, `allocate` and the speed getters take `&self`); scoped threads join before drop.
TEST!(
    Bug07Regress,
    tree_is_usable_through_shared_refs_on_scoped_threads,
    {
        let mut root = tr_bandwidth::new(None, false);
        let mut leaf = tr_bandwidth::new(Some(&mut *root), false);
        for dir in [TR_UP, TR_DOWN] {
            let limit = tr_bandwidth__Speed::new__2(100, SpeedUnits::KByps);
            root.set_desired_speed(dir, limit);
            root.set_limited(dir, true);
            leaf.set_desired_speed(dir, limit);
            leaf.set_limited(dir, true);
        }
        let (root_ref, leaf_ref) = (Shared(&root), Shared(&leaf));
        let (root_ref, leaf_ref) = (&root_ref, &leaf_ref);
        std::thread::scope(|s| {
            s.spawn(|| {
                for _ in 0..2000 {
                    let now = tr_time_msec();
                    for dir in [TR_UP, TR_DOWN] {
                        let _ = root_ref.get().get_raw_speed(now, dir);
                    }
                }
            });
            s.spawn(|| {
                for n in 0..2000usize {
                    leaf_ref.get().notify_bandwidth_consumed(
                        TR_UP,
                        100 + n % 50,
                        n % 2 == 0,
                        tr_time_msec(),
                    );
                    root_ref.get().allocate(100);
                    let _ = leaf_ref.get().clamp(TR_UP, 4096);
                }
            });
        });
    }
);
