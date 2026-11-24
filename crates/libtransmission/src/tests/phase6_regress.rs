// Phase 6 regression tests (not translated from upstream; no line format, no ledger row).
// U-B: UB-rpc-400, UB-rpc-401, UB-rpc-402 (docs/phase6/ub.md). Each test fails on the pre-fix code.
use super::test_fixtures::*;
use crate::session_alt_speeds::*;
use crate::shim::gtest::*;
use crate::transmission::*;
use super::session_alt_speeds_test::*;
use crate::quark::*;
use crate::rpcimpl::*;
use crate::session::tr_session;
use crate::variant::*;
use crate::*;
use std::sync::mpsc;
use std::time::Duration;

struct P6Mediator {
    now: i64,
}
impl tr_session_alt_speeds__Mediator for P6Mediator {
    fn is_active_changed(&self, _is_active: bool, _reason: tr_session_alt_speeds__Mediator__ChangeReason) {}
    fn time(&mut self) -> i64 {
        self.now
    }
}

// UB-rpc-400: `alt-speed-time-end` = -1 reaches the schedule as size_t 2^64-1 and `update_minutes` looped
// until the end of the range. Run in a thread with a deadline: before the fix the call never returns.
#[test]
fn p6_alt_speed_time_end_out_of_range_does_not_hang() {
    for (begin, end) in [(540usize, usize::MAX), (usize::MAX, 1020usize), (usize::MAX, usize::MAX), (540, 1440)] {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mediator = P6Mediator { now: 666 };
            let mut alt_speeds = tr_session_alt_speeds::new(Box::new(mediator));
            alt_speeds.set_start_minute(begin);
            alt_speeds.set_end_minute(end);
            let _ = tx.send((alt_speeds.start_minute(), alt_speeds.end_minute()));
        });
        let got = rx.recv_timeout(Duration::from_secs(10));
        assert!(got.is_ok(), "update_minutes did not return for begin={begin} end={end}");
        // the stored values are untouched, only the schedule is clamped
        assert_eq!(got.unwrap(), (begin, end));
    }
}

type P6RpcRegress = SessionTest;

// UB-rpc-401: an empty JSON-RPC batch `[]` never invoked the callback, so the HTTP request hung.
TEST_F!(P6RpcRegress, empty_batch_calls_back_once_with_invalid_request, |this| {
    let mut serde_tmp = tr_variant_serde::json();
    let serde = serde_tmp.inplace();
    let mut request = serde.parse(b"[]").unwrap();
    let calls: std::sync::Arc<std::sync::Mutex<Vec<tr_variant>>> = Default::default();
    let calls_c = calls.clone();
    // SAFETY: `this.session_` is the live session of the fixture (moved unsafe: the callee became `unsafe fn`, RS-18)
    unsafe {
        tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_s: *mut tr_session, resp: tr_variant| {
            calls_c.lock().unwrap().push(resp);
        })))
    };
    let mut calls = calls.lock().unwrap();
    ASSERT_EQ!(1usize, calls.len());
    let map = calls[0].get_if::<tr_variant__Map>();
    ASSERT_TRUE!(map.is_some());
    let error = map.unwrap().find_if::<tr_variant__Map>(TR_KEY_error);
    ASSERT_TRUE!(error.is_some());
    let code = error.unwrap().find_if::<i64>(TR_KEY_code);
    ASSERT_TRUE!(code.is_some());
    EXPECT_EQ!(-32600i64, *code.unwrap());
});

// UB-rpc-402: a non-finite double was written as nothing (`"k":,`), which is not JSON.
#[test]
fn p6_json_non_finite_double_is_valid_json() {
    for v in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        let key = tr_quark_new(b"seed_ratio_limit");
        let key2 = tr_quark_new(b"after");
        let mut top = tr_variant::make_map(2);
        let mut map = top.get_if::<tr_variant__Map>();
        map.as_mut().unwrap().try_emplace(key, v);
        map.as_mut().unwrap().try_emplace(key2, 1.5f64);
        let mut serde_tmp = tr_variant_serde::json();
        let serde = serde_tmp.inplace();
        let out = serde.to_string(&top);
        let text = String::from_utf8(out.clone()).unwrap();
        let mut serde2_tmp = tr_variant_serde::json();
        let serde2 = serde2_tmp.inplace();
        let parsed = serde2.parse(&out);
        assert!(parsed.is_some(), "invalid JSON for {v}: {text}");
        assert!(text.contains("\"seed_ratio_limit\": null"), "unexpected JSON for {v}: {text}");
        // finite doubles are unchanged
        assert!(text.contains("1.5"), "{text}");
    }
}

// UB-rpc-400 (clamp ceiling): 1440 is not a hang input and keeps its upstream schedule. begin 540 / end 1440 marks
// minutes 540..1439 of every enabled day, so 23:59 on a Sunday is inside the window. A clamp to 1439 drops that minute.
#[test]
fn p6_alt_speed_time_end_1440_keeps_last_minute_of_day() {
    let sunday_2359 = SessionAltSpeedsTest::midnightSundayMorning() + 23 * 3600 + 59 * 60;
    let mediator = P6Mediator { now: sunday_2359 };
    let mut alt_speeds = tr_session_alt_speeds::new(Box::new(mediator));
    alt_speeds.set_scheduler_enabled(true);
    alt_speeds.set_weekdays(TR_SCHED_ALL);
    alt_speeds.set_start_minute(540);
    alt_speeds.set_end_minute(1440);
    assert!(alt_speeds.is_active());
}
