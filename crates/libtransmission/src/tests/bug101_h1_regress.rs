// BUG-101 H1 (cell A106; not translated from upstream; no line format, no ledger row). Design: docs/audit/batches/A106/
// BUG-103-106-joint-design.md sec. 6 row 1, note BUG-101-H1-note.md.
// tr_sessionInit used to call bandwidthGroupRead on the constructing thread, after the session thread was spawned, the
// timers armed and the RPC start posted (a byte race on bandwidth_groups_ with the session thread). It now runs on the
// session thread, under the session lock, before initImpl's head.
// The hook (session::bwgroup_hooks, test builds only) records, at bandwidthGroupRead's entry, whether the caller is the
// session's loop thread and whether it holds the session lock. SessionTest's SetUp runs tr_sessionInit, so the record of
// this session is there when the test body starts. Fails on the base (record: constructing thread, no lock) because the
// call sits on the constructing thread there.
use super::test_fixtures::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::TEST_F;

TEST_F!(
    SessionTest,
    bug101_h1_bandwidth_group_read_runs_on_the_session_thread_under_the_lock,
    |this| {
        let recs = bwgroup_hooks::take(this.session_ as usize);
        assert_eq!(
            recs.len(),
            1,
            "bandwidthGroupRead must run exactly once for this session"
        );
        assert_ne!(
            recs[0].thread,
            std::thread::current().id(),
            "bandwidthGroupRead ran on the constructing thread"
        );
        assert!(
            recs[0].on_session_thread,
            "bandwidthGroupRead did not run on the session thread"
        );
        assert!(
            recs[0].lock_held,
            "bandwidthGroupRead ran without the session lock"
        );
    }
);
