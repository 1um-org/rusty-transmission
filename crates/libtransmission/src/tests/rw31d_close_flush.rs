// RW-31d phase 2 S5 review SF-1 (docs/audit/batches/C97/reviews/RW-31d-S5-review.md): session-level slow-reader close test for
// DV-3 (DEV rpc_conn.003): a large reply whose client starts reading only after tr_sessionClose has been called still arrives
// complete, because Drop for tr_rpc_server flushes pending replies (at most CLOSE_FLUSH_CAP = 1 s) before the server is freed.
// New code only; not translated from upstream; no line format, no ledger row.
use super::rw31d_common::*;
use std::io::{Read, Write};
use std::time::Duration;

/// A 3 MiB request target gives a 404 reply that echoes it (over 3 MiB, more than the socket buffers hold). The request is sent
/// and fully taken by the server, then tr_sessionClose runs while the client has read only the first 16 bytes; the client starts reading only
/// 300 ms after the close began. The whole reply, byte-exact in length, must still arrive.
#[test]
fn rw31d_close_flush_slow_reader_gets_the_full_reply_after_session_close() {
    let rpc = RpcSession::start(|_| {});
    let sid = rpc.session_id();
    let target = format!("/transmission/{}", "a".repeat(3 << 20));
    let raw = http11(
        "GET",
        &target,
        &[("X-Transmission-Session-Id", sid.as_str())],
        b"",
    );
    let mut s = connect(rpc.port);
    s.set_write_timeout(Some(Duration::from_secs(10))).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
    s.write_all(&raw).unwrap();
    // the reply has started (its first bytes are read), the rest stays unread: it is far larger than the socket buffers
    let mut head = [0u8; 16];
    s.read_exact(&mut head).expect("no reply started");
    assert!(
        head.starts_with(b"HTTP/1.1 404"),
        "{:?}",
        String::from_utf8_lossy(&head)
    );
    // the reader runs in its own thread so that tr_sessionClose can block this one; it reads nothing before the delay
    let reader = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        let mut out = head.to_vec();
        let _ = s.read_to_end(&mut out);
        out
    });
    rpc.close();
    let out = reader.join().unwrap();
    let r = one_response(&out);
    assert_eq!(
        r.status,
        404,
        "{:?}",
        String::from_utf8_lossy(&out[..out.len().min(300)])
    );
    assert_eq!(
        r.header("Content-Length")
            .and_then(|v| v.parse::<usize>().ok()),
        Some(r.body.len())
    );
    assert!(
        r.body.len() > 3 << 20,
        "the reply was {} bytes",
        r.body.len()
    );
}
