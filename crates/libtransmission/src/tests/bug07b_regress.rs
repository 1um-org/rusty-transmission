// BUG-07 (rest) regression tests (not translated from upstream; no line format, no ledger row).
// SHIM-B18 / UB-bandwidth (rest of BUG-07): Weak parent links, handle moves.
use crate::bandwidth::*;
use crate::transmission::*;
use crate::utils::*;
use crate::values::*;
use crate::*;

// SHIM-B18 / UB-bandwidth (rest of BUG-07): a child that outlives its parent used to keep a raw `parent_` pointer to the
// freed node (the next `clamp` or `notify_bandwidth_consumed` read freed memory). With `Weak` links the child is
// simply unparented once the parent is gone.
TEST!(
    Bug07bRegress,
    child_outliving_its_parent_is_unparented_not_dangling,
    {
        let child;
        {
            let mut parent = tr_bandwidth::new(None, true);
            child = tr_bandwidth::new(Some(&mut *parent), false);
            EXPECT_TRUE!(child.is_parented());
            let limit = tr_bandwidth__Speed::new__2(1, SpeedUnits::Byps);
            parent.set_desired_speed(TR_DOWN, limit);
            parent.set_limited(TR_DOWN, true);
            parent.allocate(1000);
            EXPECT_EQ!(child.clamp(TR_DOWN, 5000), 1usize);
        }
        EXPECT_FALSE!(child.is_parented());
        // no parent walk reaches freed memory, and the parent's cap no longer applies
        EXPECT_EQ!(child.clamp(TR_DOWN, 5000), 5000usize);
        child.notify_bandwidth_consumed(TR_DOWN, 10, false, 5);
    }
);

// A parent moved by value (as `tr_torrent` / `tr_session` do with their `*tr_bandwidth::new(..)` field) keeps its
// children: the node does not live at the address of the handle.
TEST!(Bug07bRegress, moving_the_parent_handle_keeps_the_links, {
    let mut parent = tr_bandwidth::new(None, true);
    let child = tr_bandwidth::new(Some(&mut *parent), false);
    let limit = tr_bandwidth__Speed::new__2(1, SpeedUnits::Byps);
    parent.set_desired_speed(TR_UP, limit);
    parent.set_limited(TR_UP, true);
    parent.allocate(1000);
    let moved: Vec<tr_bandwidth> = vec![*parent];
    EXPECT_TRUE!(child.is_parented());
    EXPECT_EQ!(child.clamp(TR_UP, 5000), 1usize);
    drop(moved);
    EXPECT_FALSE!(child.is_parented());
});
