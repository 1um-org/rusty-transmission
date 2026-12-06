use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};
use tr_codec::json::Value;
use tr_codec::wire::bt_msg::{BtMsg, decode_frame};
use tr_codec::wire::ltep::UtMetadata;
use tr_codec::wire::{METADATA_PIECE_SIZE, UT_METADATA_ID};

use super::magnet::{META_PCT, MetaHarness as Harness, SHORT};
use super::{TestResult, live_send as send, live_wait_u64 as wait_u};

async fn next_meta_req(s: &mut TcpStream, buf: &mut Vec<u8>) -> TestResult<u32> {
    loop {
        if let Some((msg, used)) = decode_frame(buf, None)? {
            let piece = match msg {
                BtMsg::Ltep { ext_id, payload } if ext_id == UT_METADATA_ID => {
                    match UtMetadata::decode(payload)? {
                        UtMetadata::Request { piece } => Some(piece),
                        _ => None,
                    }
                }
                _ => None,
            };
            buf.drain(..used);
            if let Some(p) = piece {
                return Ok(p);
            }
            continue;
        }
        let mut tmp = [0u8; 4096];
        let n = s.read(&mut tmp).await?;
        if n == 0 {
            return Err("unexpected eof".into());
        }
        buf.extend_from_slice(tmp.get(..n).ok_or("short read")?);
    }
}

async fn send_meta(s: &mut TcpStream, piece: u32, total_size: usize, data: &[u8]) -> TestResult {
    let mut payload = Vec::new();
    UtMetadata::Data {
        piece,
        total_size,
        data,
    }
    .encode(&mut payload)?;
    let msg = BtMsg::Ltep {
        ext_id: UT_METADATA_ID,
        payload: &payload,
    };
    send(s, &[msg]).await
}

async fn wait_closed(s: &mut TcpStream) -> TestResult {
    let mut tmp = [0u8; 1024];
    timeout(SHORT, async {
        loop {
            if matches!(s.read(&mut tmp).await, Ok(0) | Err(_)) {
                return TestResult::Ok(());
            }
        }
    })
    .await?
}

async fn advance_mono(dur: Duration) {
    tokio::time::pause();
    tokio::time::advance(dur).await;
    tokio::time::resume();
}

#[tokio::test(flavor = "current_thread")]
async fn wrong_size_hostile_peer_evicted_and_reseeded_from_honest_peer() -> TestResult {
    let m = Harness::start("honest.bin").await?;
    let (mut bad, mut bbuf) = m.dial("127.0.0.1", 1, 2 * METADATA_PIECE_SIZE).await?;
    assert_eq!(
        timeout(SHORT, next_meta_req(&mut bad, &mut bbuf)).await??,
        0
    );

    let (mut ok, mut obuf) = m.dial("::1", 2, m.valid.len()).await?;
    wait_u(&m.h, m.id, "peers_connected", 2).await?;
    assert!(
        timeout(
            Duration::from_millis(1_200),
            next_meta_req(&mut ok, &mut obuf)
        )
        .await
        .is_err(),
        "honest peer with different size must not receive bogus-size requests on a 1v1 tie"
    );

    // Wall-clock jump must NOT prematurely evict metadata (monotonic clock only).
    m.manual.advance(Duration::from_secs(3_600));
    assert!(
        timeout(
            Duration::from_millis(1_200),
            next_meta_req(&mut ok, &mut obuf)
        )
        .await
        .is_err(),
        "wall-clock jump must not trigger monotonic metadata stall eviction"
    );

    advance_mono(Duration::from_secs(31)).await;
    let (_, req) = tokio::try_join!(wait_closed(&mut bad), async {
        timeout(SHORT, next_meta_req(&mut ok, &mut obuf)).await?
    })?;
    assert_eq!(req, 0);
    send_meta(&mut ok, 0, m.valid.len(), &m.valid).await?;
    m.assert_done("honest.bin").await?;
    drop((bad, ok));
    m.close_ok().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn four_bad_copy_hash_mismatches_strike_peers_without_disabling_magnet() -> TestResult {
    let m = Harness::start("resilient.bin").await?;
    let bad = vec![0xEE; m.valid.len() + 17];
    for (host, tag) in [
        ("127.0.0.1", 10u8),
        ("127.0.0.1", 11),
        ("127.0.0.1", 12),
        ("::1", 20),
    ] {
        if tag == 20 {
            assert!(
                timeout(SHORT, m.dial("127.0.0.1", 19, bad.len()))
                    .await?
                    .is_err(),
                "127.0.0.1 must be strike-banned after 3 sole-IP bad-copy hash mismatches"
            );
        }
        let (mut p, mut buf) = m.dial(host, tag, bad.len()).await?;
        assert_eq!(timeout(SHORT, next_meta_req(&mut p, &mut buf)).await??, 0);
        send_meta(&mut p, 0, bad.len(), &bad).await?;
        wait_closed(&mut p).await?;
    }
    let row = m
        .wait_row(&["error", META_PCT, "peers_connected"], |r| {
            r.get("peers_connected").and_then(Value::as_u64) == Some(0)
        })
        .await?;
    assert_eq!(row.get("error").and_then(Value::as_u64), Some(0));
    assert_eq!(row.get(META_PCT).and_then(Value::as_f64), Some(0.0));

    let (mut ok, mut obuf) = m.dial("::1", 21, m.valid.len()).await?;
    assert_eq!(timeout(SHORT, next_meta_req(&mut ok, &mut obuf)).await??, 0);
    send_meta(&mut ok, 0, m.valid.len(), &m.valid).await?;
    m.assert_done("resilient.bin").await?;
    drop(ok);
    m.close_ok().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn stalled_partial_metadata_monotonic_zero_peer_guard_and_no_strike() -> TestResult {
    let m = Harness::start("partial.bin").await?;
    let (sz, piece0) = (2 * METADATA_PIECE_SIZE, vec![0xAB; METADATA_PIECE_SIZE]);
    let (mut p, mut buf) = m.dial("127.0.0.1", 30, sz).await?;
    assert_eq!(timeout(SHORT, next_meta_req(&mut p, &mut buf)).await??, 0);
    send_meta(&mut p, 0, sz, &piece0).await?;
    m.wait_pct(0.5).await?;

    // With 0 connected peers advertising any metadata size, 31s monotonic must NOT evict.
    drop(p);
    wait_u(&m.h, m.id, "peers_connected", 0).await?;
    advance_mono(Duration::from_secs(31)).await;
    sleep(Duration::from_millis(1_200)).await;
    assert_eq!(
        m.wait_row(&[META_PCT], |_| true)
            .await?
            .get(META_PCT)
            .and_then(Value::as_f64),
        Some(0.5)
    );

    // Reconnect with matching size: already past 30s -> evicted & disconnected (0 strikes).
    let (mut s0, _) = m.dial("127.0.0.1", 31, sz).await?;
    wait_closed(&mut s0).await?;
    m.wait_pct(0.0).await?;

    // Fresh partial stalls 3x on 127.0.0.1 -> disconnected each time, NEVER strike-banned.
    for tag in [32u8, 33, 34] {
        let (mut s, mut sbuf) = m.dial("127.0.0.1", tag, sz).await?;
        assert_eq!(timeout(SHORT, next_meta_req(&mut s, &mut sbuf)).await??, 0);
        send_meta(&mut s, 0, sz, &piece0).await?;
        m.wait_pct(0.5).await?;
        advance_mono(Duration::from_secs(15)).await;
        send_meta(&mut s, 0, sz, &piece0).await?;
        advance_mono(Duration::from_secs(16)).await;
        wait_closed(&mut s).await?;
        m.wait_pct(0.0).await?;
    }
    let (mut ok, mut obuf) = m.dial("127.0.0.1", 35, m.valid.len()).await?;
    assert_eq!(timeout(SHORT, next_meta_req(&mut ok, &mut obuf)).await??, 0);
    send_meta(&mut ok, 0, m.valid.len(), &m.valid).await?;
    m.assert_done("partial.bin").await?;
    drop(ok);
    m.close_ok().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn b1_hash_valid_over_cap_magnet_stops_cleanly_with_zero_peer_strikes() -> TestResult {
    let mut over_cap = b"d6:lengthi1e4:name7:big.bin12:piece lengthi536870912e6:pieces20:".to_vec();
    over_cap.extend_from_slice(&[9; 20]);
    over_cap.push(b'e');
    let m = Harness::start_with_info(over_cap.clone()).await?;
    let mut good = b"d6:lengthi1e4:name6:ok.bin12:piece lengthi16384e6:pieces20:".to_vec();
    good.extend_from_slice(&[8; 20]);
    good.push(b'e');
    let (good_id, good_hash) = m.add_extra(&good).await?;

    let (mut p, mut buf) = m.dial("127.0.0.1", 40, over_cap.len()).await?;
    assert_eq!(timeout(SHORT, next_meta_req(&mut p, &mut buf)).await??, 0);
    send_meta(&mut p, 0, over_cap.len(), &over_cap).await?;
    wait_closed(&mut p).await?;
    let failed = m
        .wait_row(&["error", "status", META_PCT], |r| {
            r.get("error").and_then(Value::as_u64) == Some(3)
                && r.get("status").and_then(Value::as_u64) == Some(0)
        })
        .await?;
    assert_eq!(failed.get(META_PCT).and_then(Value::as_f64), Some(0.0));

    // Exact 0-strike proof: 2 sole-IP mismatches stay < 3 ban threshold, so 3rd dial succeeds.
    let bad = vec![0xEE; good.len() + 7];
    for tag in [41u8, 42] {
        let (mut s, mut sbuf) = m.dial_hash("127.0.0.1", tag, good_hash, bad.len()).await?;
        assert_eq!(timeout(SHORT, next_meta_req(&mut s, &mut sbuf)).await??, 0);
        send_meta(&mut s, 0, bad.len(), &bad).await?;
        wait_closed(&mut s).await?;
    }
    let (mut ok, mut obuf) = m.dial_hash("127.0.0.1", 43, good_hash, good.len()).await?;
    assert_eq!(timeout(SHORT, next_meta_req(&mut ok, &mut obuf)).await??, 0);
    send_meta(&mut ok, 0, good.len(), &good).await?;
    m.assert_done_id(good_id, "ok.bin").await?;
    drop(ok);
    m.close_ok().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn s1_multi_ip_hash_mismatch_rotates_without_striking_peers() -> TestResult {
    let m = Harness::start("multi.bin").await?;
    let (sz, chunk) = (2 * METADATA_PIECE_SIZE, vec![0xCD; METADATA_PIECE_SIZE]);
    for round in 0..3u8 {
        let (mut p1, mut b1) = m.dial("127.0.0.1", 50 + round, sz).await?;
        let r0 = timeout(SHORT, next_meta_req(&mut p1, &mut b1)).await??;
        send_meta(&mut p1, r0, sz, &chunk).await?;
        m.wait_pct(0.5).await?;
        m.manual.advance(Duration::from_secs(4));
        let (mut p2, mut b2) = m.dial("::1", 60 + round, sz).await?;
        let r1 = timeout(SHORT, next_meta_req(&mut p2, &mut b2)).await??;
        send_meta(&mut p2, r1, sz, &chunk).await?;
        tokio::try_join!(wait_closed(&mut p1), wait_closed(&mut p2))?;
        wait_u(&m.h, m.id, "peers_connected", 0).await?;
    }
    // Neither IP may be banned after 3 ambiguous multi-IP mismatches.
    let (mut ok, mut obuf) = m.dial("127.0.0.1", 70, m.valid.len()).await?;
    assert_eq!(timeout(SHORT, next_meta_req(&mut ok, &mut obuf)).await??, 0);
    send_meta(&mut ok, 0, m.valid.len(), &m.valid).await?;
    m.assert_done("multi.bin").await?;
    drop(ok);
    m.close_ok().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn s3_zero_percent_entry_swaps_to_strict_majority_size_on_1s_tick() -> TestResult {
    let m = Harness::start("majority.bin").await?;
    let (mut bad, mut bbuf) = m.dial("127.0.0.1", 80, 2 * METADATA_PIECE_SIZE).await?;
    assert_eq!(
        timeout(SHORT, next_meta_req(&mut bad, &mut bbuf)).await??,
        0
    );
    // Drop bad peer leaving a 0%-progress bogus-size download active.
    drop(bad);
    wait_u(&m.h, m.id, "peers_connected", 0).await?;

    // Honest peer is now 1/1 (strict majority) with a different size -> swaps on next 1s tick.
    let (mut ok, mut obuf) = m.dial("::1", 81, m.valid.len()).await?;
    assert_eq!(timeout(SHORT, next_meta_req(&mut ok, &mut obuf)).await??, 0);
    send_meta(&mut ok, 0, m.valid.len(), &m.valid).await?;
    m.assert_done("majority.bin").await?;
    drop(ok);
    m.close_ok().await;
    Ok(())
}
