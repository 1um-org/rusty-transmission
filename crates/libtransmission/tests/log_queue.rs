// P6 U1 (review R2, U1-1): the log queue is process-wide state (and `torrents_test` counts queued messages), so this test
// lives in its own integration-test binary, i.e. its own process. One test only: it owns the queue.
// BUG-49 (C55): messages go in through `tr_logAddMessage_str` (a `&'static str` file) and come out as an owned `Vec`
// (`tr_logGetQueue_vec`, nothing to free); the raw list form is only exercised in the last phase, because its wrappers
// stay for tests/torrent_files_test.rs.
use libtransmission::log::*;

const MESSAGES: i64 = TrLogMaxQueueLength as i64 + 5;

#[test]
fn queue_keeps_order_is_capped_and_can_be_freed() {
    tr_logSetLevel(TR_LOG_ERROR);
    tr_logSetQueueEnabled(true);

    // Distinct lines, so the per-(file, line) repeat limit of tr_logAddMessage never applies.
    for i in 0..MESSAGES {
        tr_logAddMessage_str(
            "log_queue.rs",
            i,
            TR_LOG_ERROR,
            format!("m{i}").into_bytes(),
            b"name",
        );
    }

    let v = tr_logGetQueue_vec();
    // the 5 oldest messages were dropped; the rest are in logging order
    assert_eq!(v.len(), TrLogMaxQueueLength as usize);
    for (count, m) in v.iter().enumerate() {
        let expected_line = 5 + count as i64;
        assert_eq!(m.line, expected_line);
        assert_eq!(m.message, format!("m{expected_line}").into_bytes());
        assert_eq!(m.name, b"name");
        assert_eq!(m.file, b"log_queue.rs");
        assert_eq!(m.level, TR_LOG_ERROR);
        assert!(m.next.is_null());
    }

    // the queue was emptied by tr_logGetQueue_vec
    assert!(tr_logGetQueue_vec().is_empty());

    // a single message makes a one-element Vec
    tr_logAddMessage_str(
        "log_queue.rs",
        1_000_000,
        TR_LOG_ERROR,
        b"last".to_vec(),
        b"name",
    );
    let one = tr_logGetQueue_vec();
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].message, b"last");
    assert!(tr_logGetQueue_vec().is_empty());

    // the file form is a `&'static str`: the message keeps a valid file name
    for i in 0..3 {
        tr_logAddMessage_str(
            "vec_form.rs",
            2_000_000 + i,
            TR_LOG_ERROR,
            format!("v{i}").into_bytes(),
            b"n",
        );
    }
    let v = tr_logGetQueue_vec();
    assert_eq!(v.len(), 3);
    for (i, m) in v.iter().enumerate() {
        assert_eq!(m.line, 2_000_000 + i as i64);
        assert_eq!(m.file, b"vec_form.rs");
        assert_eq!(m.message, format!("v{i}").into_bytes());
        assert!(m.next.is_null());
    }
    assert!(tr_logGetQueue_vec().is_empty());
    // the raw-pointer file form interns the path: the message keeps a valid file name after the caller's buffer is gone
    let owned = std::ffi::CString::new("interned.rs").unwrap();
    // SAFETY: `owned` is a NUL-terminated CString, alive for the call (RS-18: the callee became `unsafe fn`)
    unsafe { tr_logAddMessage(owned.as_ptr(), 3_000_000, TR_LOG_ERROR, b"x".to_vec(), b"n") };
    drop(owned);
    let v = tr_logGetQueue_vec();
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].file, b"interned.rs");

    // the list form (kept for tests/torrent_files_test.rs) chains the same entries oldest first and frees them
    for i in 0..2 {
        tr_logAddMessage_str(
            "list_form.rs",
            3_000_001 + i,
            TR_LOG_ERROR,
            format!("l{i}").into_bytes(),
            b"n",
        );
    }
    let head = tr_logGetQueue();
    assert!(!head.is_null());
    // SAFETY: head is the non-null head of the list returned by tr_logGetQueue, freed below.
    let first = unsafe { &*head };
    assert_eq!(first.message, b"l0");
    assert!(!first.next.is_null());
    // SAFETY: first.next is the second node of the same list, still alive.
    let second = unsafe { &*first.next };
    assert_eq!(second.message, b"l1");
    assert!(second.next.is_null());
    // SAFETY: `head` is the list head returned by tr_logGetQueue, freed here once (RS-18: the callee became `unsafe fn`)
    unsafe { tr_logFreeQueue(head) };
    assert!(tr_logGetQueue().is_null());

    tr_logSetQueueEnabled(false);
}
