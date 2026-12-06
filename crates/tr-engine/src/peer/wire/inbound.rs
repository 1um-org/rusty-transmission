#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use bytes::{Buf, Bytes, BytesMut};
use tr_codec::bitfield::Bitfield;
use tr_codec::wire::MAX_LTEP_FRAME_LEN;
use tr_codec::wire::bt_msg::{BtMsg, decode_frame};
use tr_codec::{CodecError, Port};

use super::ltep_state::CLIENT_REQUEST_LIMIT;
use super::{BlockRequest, PeerWire, WireEvent, WireOptions};

#[derive(Debug, PartialEq, Eq)]
pub enum InboundFrame {
    Incomplete,
    Ignored,
    Event(WireEvent),
    RejectMetadata(u32),
}

/// The caller supplies the connection's input buffer. Receiving a frame consumes only that frame.
pub struct Inbound {
    piece_count: Option<usize>,
    availability: Bitfield,
    early_haves: BTreeSet<usize>,
    remote_upload_only: bool,
}

impl Inbound {
    pub fn new(piece_count: Option<usize>) -> Self {
        Self {
            piece_count,
            availability: Bitfield::new(piece_count.unwrap_or_default()),
            early_haves: BTreeSet::new(),
            remote_upload_only: false,
        }
    }

    /// True when the peer announced `upload_only` via LTEP or holds every piece.
    pub fn is_upload_only(&self) -> bool {
        self.remote_upload_only || (self.availability.size() > 0 && self.availability.has_all())
    }

    pub fn availability(&self) -> &Bitfield {
        &self.availability
    }

    /// Apply the metainfo's true geometry to availability reported before the magnet resolved.
    pub fn set_piece_count(&mut self, count: usize) -> Result<(), CodecError> {
        let mut availability = Bitfield::new(count);
        if self.availability.size() != 0 {
            availability.set_raw(&self.availability.raw())?;
        } else if self.availability.has_all() {
            availability.set_has_all();
        } else if self.availability.has_none() {
            availability.set_has_none();
        }
        for piece in &self.early_haves {
            availability.set(*piece, true);
        }
        self.piece_count = Some(count);
        self.availability = availability;
        self.early_haves.clear();
        Ok(())
    }

    pub fn receive(
        &mut self,
        w: &mut PeerWire,
        i: &mut BytesMut,
        o: WireOptions,
        ms: u64,
    ) -> Result<InboundFrame, CodecError> {
        self.receive_buf(w, i, o, ms)
    }

    pub fn receive_bytes(
        &mut self,
        w: &mut PeerWire,
        i: &mut Bytes,
        o: WireOptions,
        ms: u64,
    ) -> Result<InboundFrame, CodecError> {
        self.receive_buf(w, i, o, ms)
    }

    fn receive_buf<B: FrameBuf>(
        &mut self,
        wire: &mut PeerWire,
        input: &mut B,
        options: WireOptions,
        now_ms: u64,
    ) -> Result<InboundFrame, CodecError> {
        let raw = input.as_ref();
        if let Some((prefix, _)) = raw.split_first_chunk::<4>() {
            let length = u32::from_be_bytes(*prefix) as usize;
            let limit = self.piece_count.map_or(MAX_LTEP_FRAME_LEN, |count| {
                MAX_LTEP_FRAME_LEN.max(count.div_ceil(8) + 1)
            });
            if length > limit {
                return Err(CodecError::TooLarge { max: limit });
            }
        }
        let Some((msg, consumed)) = decode_frame(raw, self.piece_count)? else {
            return Ok(InboundFrame::Incomplete);
        };
        if !wire.remote_flags.fext
            && matches!(
                msg,
                BtMsg::FextSuggest(_)
                    | BtMsg::FextHaveAll
                    | BtMsg::FextHaveNone
                    | BtMsg::FextReject { .. }
                    | BtMsg::FextAllowedFast(_)
            )
        {
            return Err(invalid("Fast Extension was not negotiated"));
        }
        let result = match msg {
            BtMsg::Bitfield(bits) => {
                let count = self.piece_count.unwrap_or(bits.len() * 8);
                let mut availability = Bitfield::new(count);
                availability.set_raw(bits)?;
                self.availability = availability;
                self.early_haves.clear();
                InboundFrame::Event(WireEvent::Bitfield(input.take_tail(consumed, 5)))
            }
            BtMsg::Piece { index, offset, .. } => InboundFrame::Event(WireEvent::Piece {
                piece: index,
                offset,
                bytes: input.take_tail(consumed, 13),
            }),
            BtMsg::Ltep { ext_id, .. } => {
                wire.receive_ltep(ext_id, input.take_tail(consumed, 6), options)?
            }
            msg => {
                let event = self.apply(wire, msg, options)?;
                input.skip(consumed);
                event.map_or(InboundFrame::Ignored, InboundFrame::Event)
            }
        };
        if let InboundFrame::Event(WireEvent::ExtensionHandshake(hs)) = &result {
            self.remote_upload_only = hs.upload_only == Some(true);
        }
        wire.last_received_ms = wire.last_received_ms.max(now_ms);
        Ok(result)
    }

    fn apply(
        &mut self,
        wire: &mut PeerWire,
        msg: BtMsg<'_>,
        options: WireOptions,
    ) -> Result<Option<WireEvent>, CodecError> {
        let event = match msg {
            BtMsg::KeepAlive => WireEvent::KeepAlive,
            BtMsg::Choke | BtMsg::Unchoke => {
                wire.remote_choking = matches!(msg, BtMsg::Choke);
                WireEvent::Choke(wire.remote_choking)
            }
            BtMsg::Interested | BtMsg::NotInterested => {
                wire.remote_interested = matches!(msg, BtMsg::Interested);
                WireEvent::Interested(wire.remote_interested)
            }
            BtMsg::Have(piece) => {
                let index = piece as usize;
                if self.piece_count.is_some_and(|count| index >= count) {
                    return Err(invalid("have piece is outside the torrent"));
                }
                self.availability.set(index, true);
                if self.piece_count.is_none() && self.early_haves.len() < CLIENT_REQUEST_LIMIT {
                    self.early_haves.insert(index);
                }
                WireEvent::Have(piece)
            }
            BtMsg::FextHaveAll | BtMsg::FextHaveNone => {
                if self.piece_count.is_none() {
                    self.availability = Bitfield::default();
                }
                self.early_haves.clear();
                if matches!(msg, BtMsg::FextHaveAll) {
                    self.availability.set_has_all();
                    WireEvent::HaveAll
                } else {
                    self.availability.set_has_none();
                    WireEvent::HaveNone
                }
            }
            BtMsg::FextSuggest(piece) => WireEvent::Suggest(piece),
            BtMsg::FextAllowedFast(piece) => WireEvent::AllowedFast(piece),
            BtMsg::Request {
                index,
                offset,
                length,
            } => WireEvent::Request(req(index, offset, length)),
            BtMsg::Cancel {
                index,
                offset,
                length,
            } => WireEvent::Cancel(req(index, offset, length)),
            BtMsg::FextReject {
                index,
                offset,
                length,
            } => WireEvent::Reject(req(index, offset, length)),
            BtMsg::DhtPort(port) => {
                return Ok(if wire.allows_dht(options.dht_enabled) {
                    Port::new(port).ok().map(WireEvent::DhtPort)
                } else {
                    None
                });
            }
            BtMsg::Bitfield(_) | BtMsg::Piece { .. } | BtMsg::Ltep { .. } => {
                return Err(invalid("unhandled peer payload"));
            }
        };
        Ok(Some(event))
    }
}

trait FrameBuf: AsRef<[u8]> {
    fn take_tail(&mut self, consumed: usize, prefix: usize) -> Bytes;
    fn skip(&mut self, consumed: usize);
}

impl FrameBuf for BytesMut {
    fn take_tail(&mut self, consumed: usize, prefix: usize) -> Bytes {
        let mut frame = self.split_to(consumed);
        frame.advance(prefix);
        frame.freeze()
    }
    fn skip(&mut self, consumed: usize) {
        self.advance(consumed);
    }
}

impl FrameBuf for Bytes {
    fn take_tail(&mut self, consumed: usize, prefix: usize) -> Bytes {
        let mut frame = self.split_to(consumed);
        frame.advance(prefix);
        frame
    }
    fn skip(&mut self, consumed: usize) {
        self.advance(consumed);
    }
}

fn req(piece: u32, offset: u32, length: u32) -> BlockRequest {
    BlockRequest {
        piece,
        offset,
        length,
    }
}

fn invalid(message: &str) -> CodecError {
    CodecError::Invalid(message.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upload_only_from_have_all_and_flag() {
        let mut inbound = Inbound::new(Some(8));
        assert!(!inbound.is_upload_only());
        inbound.availability.set_has_all();
        assert!(inbound.is_upload_only());
        let mut flagged = Inbound::new(None);
        assert!(!flagged.is_upload_only());
        flagged.remote_upload_only = true;
        assert!(flagged.is_upload_only());
    }

    #[test]
    fn upload_only_via_ltep_handshake_receive() -> Result<(), CodecError> {
        let flags = tr_codec::wire::handshake_frame::BtHandshakeFlags {
            ltep: true,
            ..Default::default()
        };
        let (mut wire, mut inbound) = (PeerWire::new(false, flags, 0), Inbound::new(None));
        let payload = b"d1:md11:ut_metadatai9ee11:upload_onlyi1ee";
        let mut input = BytesMut::new();
        input.extend_from_slice(&((payload.len() + 2) as u32).to_be_bytes());
        input.extend_from_slice(&[20, 0]);
        input.extend_from_slice(payload);
        let frame = inbound.receive(&mut wire, &mut input, WireOptions::default(), 5)?;
        assert!(matches!(
            frame,
            InboundFrame::Event(WireEvent::ExtensionHandshake(ref hs)) if hs.upload_only == Some(true)
        ));
        assert!(inbound.is_upload_only());
        Ok(())
    }
}
