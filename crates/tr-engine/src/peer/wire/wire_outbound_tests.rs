#![forbid(unsafe_code)]

use std::io;

use bytes::Bytes;

use crate::peer::wire::outbound::{
    FlushStatus, MAX_QUEUED_FRAMES, Outbound, PEER_UPLOAD_CAP, QueueStatus,
};
use crate::peer::wire::{
    UPLOAD_CREDIT_LIMIT, UploadCredit, peer_io_channels, peer_io_event_channel,
};
use crate::peer::{PeerConnectionId, PeerIoCommand};

use super::{OPTIONS, TestResult, peer};

#[test]
fn shared_upload_credit_limits_all_peers_and_flush_keeps_zero_copy_payloads() -> TestResult {
    let mut credit = UploadCredit::default();
    let mut wire = peer(false);
    let block = Bytes::from(vec![2; 16_384]);
    let header_size = 13;
    let full_frame_size = header_size + block.len();
    // Per-peer slack means more than `limit / cap` peers are needed to drain the ledger.
    let slots = 2 * UPLOAD_CREDIT_LIMIT.div_ceil(PEER_UPLOAD_CAP);
    let mut queues: Vec<_> = (0..slots)
        .map(|id| Outbound::new(PeerConnectionId(id as u64)))
        .collect();
    for (id, queue) in queues.iter_mut().enumerate() {
        for _ in 0..MAX_QUEUED_FRAMES {
            let payload_len = credit
                .available()
                .saturating_sub(header_size)
                .min(block.len());
            if payload_len == 0 {
                break;
            }
            let payload = block.slice(..payload_len);
            if queue.enqueue_piece(&mut credit, 0, 0, &payload)? != QueueStatus::Queued {
                break;
            }
        }
        assert!(credit.peer_used(PeerConnectionId(id as u64)) <= PEER_UPLOAD_CAP);
    }
    assert!(credit.available() < full_frame_size);
    let mut waiter = Outbound::new(PeerConnectionId(1000));
    assert_eq!(
        waiter.enqueue_piece(&mut credit, 0, 0, &block)?,
        QueueStatus::Backpressure
    );
    let (events, _) = peer_io_event_channel();
    let (mailbox, mut task) = peer_io_channels(events);
    let queue = queues
        .first_mut()
        .ok_or_else(|| io::Error::other("missing first queue"))?;
    for _ in 0..mailbox.max_capacity() {
        mailbox
            .try_send(PeerIoCommand::ReadAllowance(1))
            .map_err(|_| io::Error::other("mailbox closed"))?;
    }
    assert_eq!(
        queue.flush_one(&mut wire, &mut credit, OPTIONS, &mailbox, 20),
        FlushStatus::Backpressure
    );
    assert!(matches!(
        task.commands.try_recv()?,
        PeerIoCommand::ReadAllowance(1)
    ));
    assert_eq!(
        queue.flush_one(&mut wire, &mut credit, OPTIONS, &mailbox, 21),
        FlushStatus::Sent
    );
    assert_eq!(wire.last_sent_ms, 21);
    for _ in 1..mailbox.max_capacity() {
        assert!(matches!(
            task.commands.try_recv()?,
            PeerIoCommand::ReadAllowance(1)
        ));
    }
    let PeerIoCommand::Write {
        data,
        upload_credit,
        ..
    } = task.commands.try_recv()?
    else {
        return Err(io::Error::other("missing queued piece").into());
    };
    assert_eq!(data.len(), full_frame_size);
    assert_eq!(upload_credit, full_frame_size);
    assert!(task.commands.try_recv().is_err());
    assert!(credit.release(PeerConnectionId(0), upload_credit));
    assert_eq!(
        waiter.enqueue_piece(&mut credit, 0, 0, &block)?,
        QueueStatus::Queued
    );
    for queue in &mut queues {
        queue.discard_pending(&mut credit);
    }
    waiter.discard_pending(&mut credit);
    assert_eq!(credit.used(), 0);
    Ok(())
}
