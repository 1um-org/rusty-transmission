#![forbid(unsafe_code)]

use bytes::Bytes;
use tr_codec::CodecError;
use tr_codec::wire::ltep::{CLIENT_REQQ_DEFAULT, LtepHandshake, UtMetadata, UtPex};
use tr_codec::wire::{LTEP_HANDSHAKE_ID, METADATA_REQ_Q, UT_METADATA_ID, UT_PEX_ID};

use super::inbound::InboundFrame;
use super::{PeerWire, WireEvent, WireOptions};

pub const CLIENT_REQUEST_LIMIT: usize = CLIENT_REQQ_DEFAULT as usize;

#[derive(Clone, Copy)]
pub(super) enum ExtensionKind {
    Handshake { private: bool, pex: bool },
    Metadata,
    PeerExchange,
}

/// Encoded LTEP payload tied to this connection's extension mapping and privacy policy.
pub struct LtepFrame {
    pub(super) id: u8,
    pub(super) payload: Vec<u8>,
    pub(super) kind: ExtensionKind,
}

impl ExtensionKind {
    pub(super) fn allowed(self, id: u8, wire: &PeerWire, options: WireOptions) -> bool {
        match self {
            Self::Handshake { private, pex } => {
                wire.remote_flags.ltep && wire.private == private && (!pex || options.pex_enabled)
            }
            Self::Metadata => {
                wire.allows_metadata() && wire.remote_extensions.ut_metadata == Some(id)
            }
            Self::PeerExchange => {
                options.pex_enabled
                    && wire.allows_pex()
                    && wire.remote_extensions.ut_pex == Some(id)
            }
        }
    }
}

impl PeerWire {
    pub fn extension_handshake(
        &self,
        handshake: &LtepHandshake,
        options: WireOptions,
    ) -> Result<Option<LtepFrame>, CodecError> {
        if !self.remote_flags.ltep {
            return Ok(None);
        }
        let mut handshake = handshake.clone();
        handshake.reqq.get_or_insert(CLIENT_REQQ_DEFAULT);
        let pex = options.pex_enabled && self.allows_pex();
        Ok(Some(LtepFrame {
            id: LTEP_HANDSHAKE_ID,
            payload: handshake.encode(self.allows_metadata(), pex)?,
            kind: ExtensionKind::Handshake {
                private: self.private,
                pex,
            },
        }))
    }

    pub fn encode_metadata(&self, msg: UtMetadata<'_>) -> Result<Option<LtepFrame>, CodecError> {
        let Some(id) = self
            .remote_extensions
            .ut_metadata
            .filter(|&id| id != 0 && self.allows_metadata())
        else {
            return Ok(None);
        };
        let mut payload = Vec::new();
        msg.encode(&mut payload)?;
        Ok(Some(LtepFrame {
            id,
            payload,
            kind: ExtensionKind::Metadata,
        }))
    }

    pub fn encode_pex(&self, msg: &UtPex, options: WireOptions) -> Option<LtepFrame> {
        let id = self
            .remote_extensions
            .ut_pex
            .filter(|&id| id != 0 && options.pex_enabled && self.allows_pex())?;
        Some(LtepFrame {
            id,
            payload: msg.encode(),
            kind: ExtensionKind::PeerExchange,
        })
    }

    pub fn pop_metadata_request(&mut self) -> Option<u32> {
        self.metadata_requests.pop_front()
    }

    pub(super) fn receive_ltep(
        &mut self,
        id: u8,
        mut payload: Bytes,
        options: WireOptions,
    ) -> Result<InboundFrame, CodecError> {
        if !self.remote_flags.ltep {
            return Ok(InboundFrame::Ignored);
        }
        let event = match id {
            LTEP_HANDSHAKE_ID => {
                WireEvent::ExtensionHandshake(self.apply_handshake(&payload, options)?)
            }
            UT_PEX_ID if self.allows_pex() && options.pex_enabled => {
                WireEvent::PeerExchange(UtPex::decode(&payload)?)
            }
            UT_METADATA_ID if self.allows_metadata() => match UtMetadata::decode(&payload)? {
                UtMetadata::Request { piece } => {
                    if self.metadata_requests.len() == METADATA_REQ_Q {
                        return Ok(InboundFrame::RejectMetadata(piece));
                    }
                    self.metadata_requests.push_back(piece);
                    WireEvent::MetadataRequest(piece)
                }
                UtMetadata::Reject { piece } => WireEvent::MetadataReject(piece),
                UtMetadata::Data {
                    piece,
                    total_size,
                    data,
                } => {
                    let prefix = payload.len() - data.len();
                    WireEvent::MetadataData {
                        piece,
                        total_size: total_size as u32,
                        bytes: payload.split_off(prefix),
                    }
                }
            },
            _ => return Ok(InboundFrame::Ignored),
        };
        Ok(InboundFrame::Event(event))
    }

    fn apply_handshake(
        &mut self,
        payload: &[u8],
        options: WireOptions,
    ) -> Result<LtepHandshake, CodecError> {
        let mut handshake = LtepHandshake::decode(payload)?;
        if let Some(limit) = handshake.reqq {
            self.remote_request_limit = limit as usize;
        }
        if let Some(port) = handshake.listen_port.filter(|&port| port != 0) {
            self.remote_listen_port = Some(port);
        }
        if self.allows_metadata() {
            if let Some(id) = handshake.extensions.ut_metadata {
                self.remote_extensions.ut_metadata = (id != 0).then_some(id);
            }
            if let Some(size) = handshake.metadata_size.and_then(|s| u32::try_from(s).ok()) {
                self.remote_metadata_size = Some(size);
            }
        } else {
            handshake.extensions.ut_metadata = None;
            handshake.metadata_size = None;
            self.remote_metadata_size = None;
        }
        if self.allows_pex() && options.pex_enabled {
            if let Some(id) = handshake.extensions.ut_pex {
                self.remote_extensions.ut_pex = (id != 0).then_some(id);
            }
        } else {
            handshake.extensions.ut_pex = None;
        }
        if let Some(supported) = handshake.extensions.ut_holepunch {
            self.remote_extensions.ut_holepunch = Some(supported);
        }
        Ok(handshake)
    }
}

#[cfg(test)]
mod tests {
    use tr_codec::wire::handshake_frame::BtHandshakeFlags;

    use super::*;

    #[test]
    fn stores_and_gates_remote_metadata_size() -> Result<(), CodecError> {
        let flags = BtHandshakeFlags {
            ltep: true,
            fext: false,
            dht: false,
        };
        let opts = WireOptions::default();
        let mut wire = PeerWire::new(false, flags, 0);
        assert_eq!(wire.remote_metadata_size(), None);
        let payload = Bytes::from_static(b"d1:md11:ut_metadatai2ee13:metadata_sizei4096ee");
        wire.receive_ltep(LTEP_HANDSHAKE_ID, payload.clone(), opts)?;
        assert_eq!(wire.remote_metadata_size(), Some(4096));
        wire.set_private(true);
        assert_eq!(wire.remote_metadata_size(), None);
        wire.receive_ltep(LTEP_HANDSHAKE_ID, payload, opts)?;
        assert_eq!(wire.remote_metadata_size(), None);
        Ok(())
    }
}
