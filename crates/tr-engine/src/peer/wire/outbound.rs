#![forbid(unsafe_code)]

use std::collections::VecDeque;

use bytes::Bytes;
use tokio::sync::mpsc::error::TrySendError;
use tr_codec::CodecError;
use tr_codec::wire::MAX_LTEP_FRAME_LEN;
use tr_codec::wire::bt_msg::{BLOCK_SIZE, BtMsg, encode};

use crate::peer::{PeerConnectionId, PeerIoCommand, PeerIoMailbox};

use super::ltep_state::{ExtensionKind, LtepFrame};
use super::{PeerWire, UploadCredit, WireOptions};

pub const MAX_QUEUED_FRAMES: usize = 64;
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

#[derive(Clone, Copy)]
enum Delivery {
    Normal,
    Choke(bool),
    Interested(bool),
    Dht,
    Fast,
    Extension(u8, ExtensionKind),
}

impl Delivery {
    fn allowed(self, wire: &PeerWire, options: WireOptions) -> bool {
        match self {
            Self::Dht => wire.allows_dht(options.dht_enabled),
            Self::Fast => wire.remote_flags.fext,
            Self::Extension(id, kind) => kind.allowed(id, wire, options),
            _ => true,
        }
    }
}

struct QueuedFrame {
    header: Bytes,
    piece: Bytes,
    delivery: Delivery,
}

impl QueuedFrame {
    fn len(&self) -> usize {
        self.header.len() + self.piece.len()
    }
}

/// Session-side FIFO. The shared ledger accounts for wire bytes queued here and in the transport.
pub struct Outbound {
    peer: PeerConnectionId,
    queued: VecDeque<QueuedFrame>,
    bytes: usize,
}

impl Outbound {
    pub fn new(peer: PeerConnectionId) -> Self {
        Self {
            peer,
            queued: VecDeque::new(),
            bytes: 0,
        }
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
                return self.enqueue_piece(credit, index, offset, &Bytes::copy_from_slice(block));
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

    /// Queue the protocol header and the existing payload separately, as a single FIFO frame.
    pub fn enqueue_piece(
        &mut self,
        credit: &mut UploadCredit,
        index: u32,
        offset: u32,
        block: &Bytes,
    ) -> Result<QueueStatus, CodecError> {
        check_piece_length(block.len())?;
        let mut header = Vec::with_capacity(13);
        header.extend_from_slice(&((9 + block.len()) as u32).to_be_bytes());
        header.push(7);
        header.extend_from_slice(&index.to_be_bytes());
        header.extend_from_slice(&offset.to_be_bytes());
        Ok(self.push_frame(credit, header, block.clone(), Delivery::Normal))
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
        Ok(self.push_frame(credit, data, Bytes::new(), Delivery::Normal))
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
                    credit.release(self.peer, frame.len());
                }
                continue;
            }
            let permits = match mailbox.try_reserve_many(1 + usize::from(!frame.piece.is_empty())) {
                Ok(permits) => permits,
                Err(TrySendError::Full(())) => return FlushStatus::Backpressure,
                Err(TrySendError::Closed(())) => return FlushStatus::Closed,
            };
            let Some(frame) = self.pop() else {
                return FlushStatus::Empty;
            };
            let header = PeerIoCommand::Write {
                upload_credit: frame.header.len(),
                data: frame.header,
                is_piece: false,
            };
            let piece = (!frame.piece.is_empty()).then(|| PeerIoCommand::Write {
                upload_credit: frame.piece.len(),
                data: frame.piece,
                is_piece: true,
            });
            for (permit, message) in permits.zip(std::iter::once(header).chain(piece)) {
                permit.send(message);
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
        credit.release(self.peer, self.bytes);
        self.queued.clear();
        self.bytes = 0;
    }

    fn enqueue_control(
        &mut self,
        credit: &mut UploadCredit,
        msg: BtMsg<'_>,
        delivery: Delivery,
    ) -> Result<QueueStatus, CodecError> {
        let mut data = Vec::new();
        encode(&msg, &mut data)?;
        Ok(self.push_frame(credit, data, Bytes::new(), delivery))
    }

    fn push_frame(
        &mut self,
        credit: &mut UploadCredit,
        header: Vec<u8>,
        piece: Bytes,
        delivery: Delivery,
    ) -> QueueStatus {
        let frame = QueuedFrame {
            header: header.into(),
            piece,
            delivery,
        };
        self.push(credit, frame)
    }

    fn pop(&mut self) -> Option<QueuedFrame> {
        let frame = self.queued.pop_front()?;
        self.bytes -= frame.len();
        Some(frame)
    }

    fn has_room(&self, len: usize) -> bool {
        self.queued.len() < MAX_QUEUED_FRAMES && len <= MAX_QUEUED_BYTES - self.bytes
    }

    fn push(&mut self, credit: &mut UploadCredit, frame: QueuedFrame) -> QueueStatus {
        if !self.has_room(frame.len()) || !credit.try_reserve(self.peer, frame.len()) {
            return QueueStatus::Backpressure;
        }
        self.bytes += frame.len();
        self.queued.push_back(frame);
        QueueStatus::Queued
    }
}

fn check_piece_length(len: usize) -> Result<(), CodecError> {
    match len {
        0 => Err(invalid("empty piece")),
        1..=BLOCK_SIZE => Ok(()),
        _ => Err(CodecError::TooLarge { max: BLOCK_SIZE }),
    }
}

fn invalid(message: &str) -> CodecError {
    CodecError::Invalid(message.into())
}
