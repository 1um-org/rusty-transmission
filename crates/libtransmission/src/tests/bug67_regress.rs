// BUG-67 regression tests (not translated from upstream; no line format, no ledger row).
// A parent dropped before its children must orphan them: the children's parent link is cleared and their later
// drop touches no freed memory. B31 made the tree Arc/Weak, so this holds without a Drop for the parent handle.
use crate::bandwidth::*;
use crate::transmission::*;
use crate::*;

TEST!(Bug67Regress, parent_dropped_before_child_orphans_child, {
    let parent = tr_bandwidth::new(None, false);
    let child = tr_bandwidth::new_shared(Some(&*parent), false);
    EXPECT_TRUE!(child.is_parented());
    EXPECT_TRUE!(child.has_parent(&parent));
    EXPECT_EQ!(parent.child_count(), 1usize);
    drop(parent);
    EXPECT_FALSE!(child.is_parented());
    // the orphan still works as a root
    EXPECT_EQ!(child.clamp(TR_UP, 10), 10usize);
    child.notify_bandwidth_consumed(TR_UP, 10, false, 5);
    drop(child);
});

TEST!(
    Bug67Regress,
    grandchildren_and_siblings_survive_root_drop,
    {
        let root = tr_bandwidth::new(None, false);
        let a = tr_bandwidth::new_shared(Some(&*root), false);
        let b = tr_bandwidth::new_shared(Some(&*root), false);
        let a1 = tr_bandwidth::new_shared(Some(&*a), false);
        let a2 = tr_bandwidth::new_shared(Some(&*a), false);
        EXPECT_EQ!(root.child_count(), 2usize);
        EXPECT_EQ!(a.child_count(), 2usize);
        drop(root);
        EXPECT_FALSE!(a.is_parented());
        EXPECT_FALSE!(b.is_parented());
        // the subtree under `a` is intact
        EXPECT_TRUE!(a1.has_parent(&a));
        EXPECT_TRUE!(a2.has_parent(&a));
        EXPECT_EQ!(a.child_count(), 2usize);
        // drop the middle node before its children, then the children in mixed order
        drop(a);
        EXPECT_FALSE!(a1.is_parented());
        EXPECT_FALSE!(a2.is_parented());
        drop(a2);
        drop(b);
        drop(a1);
    }
);

TEST!(
    Bug67Regress,
    orphan_can_be_reparented_and_dropped_in_any_order,
    {
        let old_parent = tr_bandwidth::new(None, false);
        let new_parent = tr_bandwidth::new(None, false);
        let child = tr_bandwidth::new_shared(Some(&*old_parent), false);
        drop(old_parent);
        EXPECT_FALSE!(child.is_parented());
        child.set_parent_shared(Some(&*new_parent));
        EXPECT_TRUE!(child.has_parent(&new_parent));
        EXPECT_EQ!(new_parent.child_count(), 1usize);
        // the child is dropped first this time: the new parent forgets it
        drop(child);
        EXPECT_EQ!(new_parent.child_count(), 0usize);
        // and once more with the new parent dropped first
        let child2 = tr_bandwidth::new_shared(Some(&*new_parent), false);
        drop(new_parent);
        EXPECT_FALSE!(child2.is_parented());
        drop(child2);
    }
);
