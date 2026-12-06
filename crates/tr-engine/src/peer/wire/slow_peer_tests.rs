#![forbid(unsafe_code)]

use bytes::Bytes;
use tr_codec::wire::bt_msg::BtMsg;

use super::outbound::{MAX_QUEUED_FRAMES, Outbound, PEER_UPLOAD_CAP, QueueStatus};
use super::{PeerWire, UploadCredit, WireOptions};
use crate::peer::PeerConnectionId;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn twelve_slow_peers_at_cap_do_not_block_control_frames_or_credit() -> TestResult {
    let mut credit = UploadCredit::default();
    let wire = PeerWire::new(false, Default::default(), 0);
    let block = Bytes::from(vec![1; 16_384]);
    let mut queues: Vec<_> = (0..12)
        .map(|id| Outbound::new(PeerConnectionId(id)))
        .collect();
    for (id, queue) in queues.iter_mut().enumerate() {
        while queue.enqueue_piece(&mut credit, 0, 0, &block)? == QueueStatus::Queued {}
        assert!(credit.peer_used(PeerConnectionId(id as u64)) <= PEER_UPLOAD_CAP);
    }
    // Peer 0 stopped at its own cap, not at the global limit.
    assert!(credit.peer_used(PeerConnectionId(0)) > PEER_UPLOAD_CAP - 17_000);
    let mut thirteenth = Outbound::new(PeerConnectionId(12));
    assert_eq!(
        thirteenth.enqueue_piece(&mut credit, 0, 0, &block)?,
        QueueStatus::Queued
    );
    thirteenth.discard_pending(&mut credit);
    for queue in &mut queues {
        let status = queue.enqueue(
            &wire,
            &mut credit,
            WireOptions::default(),
            BtMsg::Interested,
        )?;
        assert_eq!(status, QueueStatus::Queued);
    }
    let before = credit.used();
    const { assert!(MAX_QUEUED_FRAMES > 0) };
    for queue in &mut queues {
        queue.discard_pending(&mut credit);
    }
    assert_eq!(credit.used(), 0);
    assert!(before > 0);
    Ok(())
}

#[test]
fn framed_ready_len_coalesces_splits_oversized_and_resyncs() {
    use crate::peer::io::{READ_CHUNK, framed_ready_len};
    let mut rem = 0;
    let mut buf = Vec::new();
    // Keepalive (4B) + Unchoke (5B) + partial Have (only 6 of 9 bytes)
    buf.extend_from_slice(&0u32.to_be_bytes());
    buf.extend_from_slice(&1u32.to_be_bytes());
    buf.push(1);
    buf.extend_from_slice(&5u32.to_be_bytes());
    buf.extend_from_slice(&[4, 0]);
    assert_eq!(
        framed_ready_len(buf.get(..3).unwrap_or_default(), 65_536, &mut rem),
        0
    );
    assert_eq!(framed_ready_len(&buf, 65_536, &mut rem), 9);
    assert_eq!(rem, 0);
    assert_eq!(
        framed_ready_len(buf.get(9..).unwrap_or_default(), 65_536, &mut rem),
        0
    );
    // Oversized frame (> READ_CHUNK) streams in chunks and re-syncs cleanly for the next frame.
    let big_len = READ_CHUNK + 100;
    let mut big = Vec::with_capacity(4 + big_len + 5);
    big.extend_from_slice(&(big_len as u32).to_be_bytes());
    big.resize(4 + big_len, 0xaa);
    big.extend_from_slice(&1u32.to_be_bytes());
    big.push(1);
    let first = framed_ready_len(big.get(..READ_CHUNK).unwrap_or_default(), 65_536, &mut rem);
    assert_eq!(first, READ_CHUNK);
    assert_eq!(rem, 4 + big_len - READ_CHUNK);
    let rest = framed_ready_len(big.get(READ_CHUNK..).unwrap_or_default(), 65_536, &mut rem);
    assert_eq!(rest, big.len() - READ_CHUNK);
    assert_eq!(rem, 0);
    // Rate-limited allowance (< frame len) streams and re-syncs cleanly.
    let mut piece = Vec::with_capacity(13 + 16_384);
    piece.extend_from_slice(&(9 + 16_384u32).to_be_bytes());
    piece.resize(13 + 16_384, 7);
    piece.extend_from_slice(&0u32.to_be_bytes());
    let mut off = 0;
    while off < piece.len() {
        let take = framed_ready_len(piece.get(off..).unwrap_or_default(), 1_000, &mut rem);
        assert!(take > 0);
        off += take;
    }
    assert_eq!(rem, 0);
    // Malformed u32::MAX flushes immediately for decoder rejection.
    assert_eq!(
        framed_ready_len(&u32::MAX.to_be_bytes(), 65_536, &mut rem),
        4
    );
}

#[test]
fn inbound_receive_bytes_zero_copy_piece_parity() -> TestResult {
    use super::WireEvent;
    use super::inbound::{Inbound, InboundFrame};
    use bytes::BytesMut;
    let mut raw = Vec::new();
    raw.extend_from_slice(&(9 + 16u32).to_be_bytes());
    raw.push(7);
    raw.extend_from_slice(&3u32.to_be_bytes());
    raw.extend_from_slice(&16_384u32.to_be_bytes());
    raw.extend_from_slice(&[0x5au8; 16]);
    raw.extend_from_slice(&1u32.to_be_bytes());
    raw.push(1);
    let (mut w1, mut i1) = (
        PeerWire::new(false, Default::default(), 0),
        Inbound::new(Some(8)),
    );
    let (mut w2, mut i2) = (
        PeerWire::new(false, Default::default(), 0),
        Inbound::new(Some(8)),
    );
    let mut b_bytes = Bytes::from(raw.clone());
    let mut b_mut = BytesMut::from(raw.as_slice());
    let f1 = i1.receive_bytes(&mut w1, &mut b_bytes, WireOptions::default(), 10)?;
    let f2 = i2.receive(&mut w2, &mut b_mut, WireOptions::default(), 10)?;
    assert_eq!(f1, f2);
    assert!(matches!(
        f1,
        InboundFrame::Event(WireEvent::Piece {
            piece: 3,
            offset: 16_384,
            ..
        })
    ));
    let u1 = i1.receive_bytes(&mut w1, &mut b_bytes, WireOptions::default(), 11)?;
    let u2 = i2.receive(&mut w2, &mut b_mut, WireOptions::default(), 11)?;
    assert_eq!(u1, u2);
    assert!(b_bytes.is_empty() && b_mut.is_empty());
    Ok(())
}
