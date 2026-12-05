#![forbid(unsafe_code)]

use std::collections::VecDeque;

use bytes::{Bytes, BytesMut};
use tokio::sync::mpsc::error::TrySendError;
use tr_codec::CodecError;
use tr_codec::wire::MAX_LTEP_FRAME_LEN;
use tr_codec::wire::bt_msg::{BtMsg, encode};

use crate::peer::{PeerConnectionId, PeerIoCommand, PeerIoMailbox};

use super::delivery::{Delivery, check_piece_length, invalid};
use super::ltep_state::LtepFrame;
use super::queued::QueuedFrame;
pub use super::queued::{IntoPieceInput, PieceInput};
use super::{PeerWire, UploadCredit, WireOptions};

pub const MAX_QUEUED_FRAMES: usize = 64;
/// Per-peer cap on piece bytes across `Outbound` and in-flight transport writes.
/// Control frames are never charged, so a capped peer cannot block them.
pub const PEER_UPLOAD_CAP: usize = 256 * 1024;
const CONTROL_RESERVE: usize = 32;
const STALL_DROP_MS: u64 = 30_000;
const MAX_QUEUED_BYTES: usize = 2 * MAX_LTEP_FRAME_LEN;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueStatus {
    Queued,
    Backpressure,
    Suppressed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlushStatus {
    Sent,
    Empty,
    Backpressure,
    Closed,
}

/// Session-side FIFO. Piece bytes queued here and in the transport are charged to the shared ledger.
pub struct Outbound {
    peer: PeerConnectionId,
    queued: VecDeque<QueuedFrame>,
    bytes: usize,
    credited_bytes: usize,
    blocked_since: Option<u64>,
}

impl Outbound {
    pub fn new(peer: PeerConnectionId) -> Self {
        Self {
            peer,
            queued: VecDeque::new(),
            bytes: 0,
            credited_bytes: 0,
            blocked_since: None,
        }
    }

    /// True when the transport mailbox has refused frames for `STALL_DROP_MS`.
    pub fn stalled(&self, now_ms: u64) -> bool {
        self.blocked_since
            .is_some_and(|since| now_ms.saturating_sub(since) >= STALL_DROP_MS)
    }

    pub fn is_empty(&self) -> bool {
        self.queued.is_empty()
    }

    pub fn enqueue(
        &mut self,
        wire: &PeerWire,
        credit: &mut UploadCredit,
        options: WireOptions,
        msg: BtMsg<'_>,
    ) -> Result<QueueStatus, CodecError> {
        let delivery = match msg {
            BtMsg::DhtPort(0) => return Ok(QueueStatus::Suppressed),
            BtMsg::DhtPort(_) => Delivery::Dht,
            BtMsg::Ltep { .. } => return Err(invalid("use negotiated LTEP frames")),
            BtMsg::FextSuggest(_)
            | BtMsg::FextHaveAll
            | BtMsg::FextHaveNone
            | BtMsg::FextReject { .. }
            | BtMsg::FextAllowedFast(_) => Delivery::Fast,
            BtMsg::Choke => Delivery::Choke(true),
            BtMsg::Unchoke => Delivery::Choke(false),
            BtMsg::Interested => Delivery::Interested(true),
            BtMsg::NotInterested => Delivery::Interested(false),
            BtMsg::Piece {
                index,
                offset,
                block,
            } => {
                check_piece_length(block.len())?;
                if !self.has_room(13 + block.len()) || credit.available() < 13 + block.len() {
                    return Ok(QueueStatus::Backpressure);
                }
                return self.enqueue_piece_slice(credit, index, offset, block);
            }
            BtMsg::Bitfield(raw) if raw.len() > MAX_QUEUED_BYTES - 5 => {
                return Err(CodecError::TooLarge {
                    max: MAX_QUEUED_BYTES - 5,
                });
            }
            _ => Delivery::Normal,
        };
        if !delivery.allowed(wire, options) {
            return Ok(QueueStatus::Suppressed);
        }
        self.enqueue_control(credit, msg, delivery)
    }

    pub fn enqueue_extension(
        &mut self,
        wire: &PeerWire,
        credit: &mut UploadCredit,
        options: WireOptions,
        frame: &LtepFrame,
    ) -> Result<QueueStatus, CodecError> {
        let delivery = Delivery::Extension(frame.id, frame.kind);
        if !delivery.allowed(wire, options) {
            return Ok(QueueStatus::Suppressed);
        }
        self.enqueue_control(
            credit,
            BtMsg::Ltep {
                ext_id: frame.id,
                payload: &frame.payload,
            },
            delivery,
        )
    }

    /// Queue a Piece frame using a single `BytesMut` allocation.
    pub fn enqueue_piece(
        &mut self,
        credit: &mut UploadCredit,
        index: u32,
        offset: u32,
        block: &Bytes,
    ) -> Result<QueueStatus, CodecError> {
        self.enqueue_piece_slice(credit, index, offset, block)
    }

    pub fn enqueue_piece_frame(
        &mut self,
        credit: &mut UploadCredit,
        frame: Bytes,
    ) -> Result<QueueStatus, CodecError> {
        let len = frame
            .len()
            .checked_sub(13)
            .ok_or_else(|| invalid("short piece frame"))?;
        check_piece_length(len)?;
        Ok(self.push_frame(credit, frame, true, Delivery::Normal))
    }

    fn enqueue_piece_slice(
        &mut self,
        credit: &mut UploadCredit,
        index: u32,
        offset: u32,
        block: &[u8],
    ) -> Result<QueueStatus, CodecError> {
        check_piece_length(block.len())?;
        let mut buf = BytesMut::with_capacity(13 + block.len());
        buf.extend_from_slice(&((9 + block.len()) as u32).to_be_bytes());
        buf.push(7);
        buf.extend_from_slice(&index.to_be_bytes());
        buf.extend_from_slice(&offset.to_be_bytes());
        buf.extend_from_slice(block);
        Ok(self.push_frame(credit, buf.freeze(), true, Delivery::Normal))
    }

    pub fn enqueue_requests(
        &mut self,
        credit: &mut UploadCredit,
        reqs: &[crate::peer::BlockRequest],
    ) -> Result<QueueStatus, CodecError> {
        if reqs.is_empty() {
            return Ok(QueueStatus::Suppressed);
        }
        let mut data = Vec::with_capacity(reqs.len() * 17);
        for &r in reqs {
            encode(
                &BtMsg::Request {
                    index: r.piece,
                    offset: r.offset,
                    length: r.length,
                },
                &mut data,
            )?;
        }
        Ok(self.push_frame(credit, data.into(), false, Delivery::Normal))
    }

    pub fn flush_one(
        &mut self,
        wire: &mut PeerWire,
        credit: &mut UploadCredit,
        options: WireOptions,
        mailbox: &PeerIoMailbox,
        now_ms: u64,
    ) -> FlushStatus {
        while let Some(frame) = self.queued.front() {
            if !frame.delivery.allowed(wire, options) {
                if let Some(frame) = self.pop() {
                    credit.release(self.peer, frame.credit_len());
                }
                continue;
            }
            // Pieces and control frames are already encoded into a single `Bytes`.
            let mut permits = match mailbox.try_reserve_many(1) {
                Ok(permits) => permits,
                Err(TrySendError::Full(())) => {
                    self.blocked_since.get_or_insert(now_ms);
                    return FlushStatus::Backpressure;
                }
                Err(TrySendError::Closed(())) => return FlushStatus::Closed,
            };
            self.blocked_since = None;
            let Some(frame) = self.pop() else {
                return FlushStatus::Empty;
            };
            let credit_len = frame.credit_len();
            if let Some(permit) = permits.next() {
                permit.send(PeerIoCommand::Write {
                    data: frame.data,
                    upload_credit: credit_len,
                    is_piece: frame.is_piece,
                });
            }
            match frame.delivery {
                Delivery::Choke(choking) => wire.local_choking = choking,
                Delivery::Interested(interested) => wire.local_interested = interested,
                _ => {}
            }
            wire.last_sent_ms = wire.last_sent_ms.max(now_ms);
            return FlushStatus::Sent;
        }
        FlushStatus::Empty
    }

    pub fn discard_pending(&mut self, credit: &mut UploadCredit) {
        credit.release(self.peer, self.credited_bytes);
        self.queued.clear();
        self.bytes = 0;
        self.credited_bytes = 0;
    }

    fn enqueue_control(
        &mut self,
        credit: &mut UploadCredit,
        msg: BtMsg<'_>,
        delivery: Delivery,
    ) -> Result<QueueStatus, CodecError> {
        let mut data = Vec::new();
        encode(&msg, &mut data)?;
        Ok(self.push_frame(credit, data.into(), false, delivery))
    }

    fn push_frame(
        &mut self,
        credit: &mut UploadCredit,
        data: Bytes,
        is_piece: bool,
        delivery: Delivery,
    ) -> QueueStatus {
        self.push(
            credit,
            QueuedFrame {
                data,
                is_piece,
                delivery,
            },
        )
    }

    fn pop(&mut self) -> Option<QueuedFrame> {
        let frame = self.queued.pop_front()?;
        self.bytes -= frame.len();
        self.credited_bytes -= frame.credit_len();
        Some(frame)
    }

    fn has_room(&self, len: usize) -> bool {
        self.queued.len() < MAX_QUEUED_FRAMES && len <= MAX_QUEUED_BYTES - self.bytes
    }

    fn push(&mut self, credit: &mut UploadCredit, frame: QueuedFrame) -> QueueStatus {
        let charge = frame.credit_len();
        // Control frames keep a reserve of slots so full piece queues never starve them.
        let limit = MAX_QUEUED_FRAMES + if charge == 0 { CONTROL_RESERVE } else { 0 };
        if self.queued.len() >= limit
            || frame.len() > MAX_QUEUED_BYTES - self.bytes
            || (charge != 0 && !self.has_room(frame.len()))
            || charge > PEER_UPLOAD_CAP.saturating_sub(credit.peer_used(self.peer))
            || !credit.try_reserve(self.peer, charge)
        {
            return QueueStatus::Backpressure;
        }
        self.bytes += frame.len();
        self.credited_bytes += charge;
        self.queued.push_back(frame);
        QueueStatus::Queued
    }
}
