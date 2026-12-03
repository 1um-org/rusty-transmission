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
