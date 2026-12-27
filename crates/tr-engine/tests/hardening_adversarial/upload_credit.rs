use bytes::Bytes;
use tr_codec::wire::bt_msg::BtMsg;
use tr_engine::peer::PeerConnectionId;
use tr_engine::peer::wire::outbound::{MAX_QUEUED_FRAMES, Outbound, PEER_UPLOAD_CAP, QueueStatus};
use tr_engine::peer::wire::{PeerWire, UPLOAD_CREDIT_LIMIT, UploadCredit, WireOptions};

use super::TestResult;

const BLOCK: usize = 16_384;
const STALLED: u64 = 12;

fn saturate(
    queue: &mut Outbound,
    credit: &mut UploadCredit,
) -> Result<usize, Box<dyn std::error::Error>> {
    let block = Bytes::from(vec![7u8; BLOCK]);
    let mut queued = 0;
    while queue.enqueue_piece(credit, 0, 0, &block)? == QueueStatus::Queued {
        queued += 1;
        if queued > MAX_QUEUED_FRAMES * 2 {
            return Err("queue never applied backpressure".into());
        }
    }
    Ok(queued)
}

#[test]
fn twelve_stalled_peers_hit_per_peer_cap_and_control_frames_still_flow() -> TestResult {
    let mut credit = UploadCredit::default();
    let wire = PeerWire::new(false, Default::default(), 0);
    let mut queues: Vec<_> = (0..STALLED)
        .map(|id| Outbound::new(PeerConnectionId(id)))
        .collect();
    for (id, queue) in (0..STALLED).zip(queues.iter_mut()) {
        saturate(queue, &mut credit)?;
        let used = credit.peer_used(PeerConnectionId(id));
        assert!(used <= PEER_UPLOAD_CAP && used + BLOCK + 13 > PEER_UPLOAD_CAP);
    }
    assert!(credit.used() <= UPLOAD_CREDIT_LIMIT);
    for queue in &mut queues {
        // Piece traffic is refused, but credit-exempt control frames are accepted.
        let block = Bytes::from(vec![1u8; BLOCK]);
        assert_eq!(
            queue.enqueue_piece(&mut credit, 1, 0, &block)?,
            QueueStatus::Backpressure
        );
        let before = credit.used();
        for msg in [
            BtMsg::Choke,
            BtMsg::Unchoke,
            BtMsg::Have(3),
            BtMsg::KeepAlive,
        ] {
            let status = queue.enqueue(&wire, &mut credit, WireOptions::default(), msg)?;
            assert_eq!(status, QueueStatus::Queued, "{msg:?}");
        }
        assert_eq!(credit.used(), before, "control frames must not be charged");
    }
    // A thirteenth peer is not starved by the twelve stalled ones.
    let mut healthy = Outbound::new(PeerConnectionId(99));
    let block = Bytes::from(vec![2u8; BLOCK]);
    assert_eq!(
        healthy.enqueue_piece(&mut credit, 0, 0, &block)?,
        QueueStatus::Queued
    );
    healthy.discard_pending(&mut credit);
    for queue in &mut queues {
        queue.discard_pending(&mut credit);
    }
    assert_eq!(credit.used(), 0);
    Ok(())
}

#[test]
fn exhausted_global_cap_never_blocks_control_frames() -> TestResult {
    let mut credit = UploadCredit::default();
    let wire = PeerWire::new(false, Default::default(), 0);
    let peers = UPLOAD_CREDIT_LIMIT / (PEER_UPLOAD_CAP - BLOCK) + 8;
    let mut queues: Vec<_> = (0..peers)
        .map(|id| Outbound::new(PeerConnectionId(id as u64)))
        .collect();
    for queue in &mut queues {
        saturate(queue, &mut credit)?;
    }
    assert!(credit.available() < PEER_UPLOAD_CAP);
    assert!(credit.used() <= UPLOAD_CREDIT_LIMIT);
    for queue in &mut queues {
        for msg in [
            BtMsg::Choke,
            BtMsg::Unchoke,
            BtMsg::Have(1),
            BtMsg::KeepAlive,
        ] {
            let status = queue.enqueue(&wire, &mut credit, WireOptions::default(), msg)?;
            assert_eq!(status, QueueStatus::Queued, "{msg:?}");
        }
    }
    for queue in &mut queues {
        queue.discard_pending(&mut credit);
    }
    assert_eq!(credit.used(), 0);
    Ok(())
}
