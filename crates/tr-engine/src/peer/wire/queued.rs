#![forbid(unsafe_code)]

use bytes::Bytes;

use super::delivery::Delivery;

pub enum PieceInput<'a> {
    Framed(Bytes),
    Payload(&'a Bytes),
}

impl PieceInput<'_> {
    pub fn as_bytes(&self) -> &Bytes {
        match self {
            Self::Framed(bytes) => bytes,
            Self::Payload(bytes) => bytes,
        }
    }

    pub fn into_bytes(self) -> Bytes {
        match self {
            Self::Framed(bytes) => bytes,
            Self::Payload(bytes) => bytes.clone(),
        }
    }
}

pub trait IntoPieceInput<'a> {
    fn into_piece_input(self) -> PieceInput<'a>;
}

impl IntoPieceInput<'static> for Bytes {
    fn into_piece_input(self) -> PieceInput<'static> {
        PieceInput::Framed(self)
    }
}

impl<'a> IntoPieceInput<'a> for &'a Bytes {
    fn into_piece_input(self) -> PieceInput<'a> {
        PieceInput::Payload(self)
    }
}

pub(super) struct QueuedFrame {
    pub(super) data: Bytes,
    pub(super) is_piece: bool,
    pub(super) delivery: Delivery,
}

impl QueuedFrame {
    pub(super) fn len(&self) -> usize {
        self.data.len()
    }

    /// Only piece payloads reserve from the shared ledger; control frames are exempt.
    pub(super) fn credit_len(&self) -> usize {
        if self.is_piece { self.data.len() } else { 0 }
    }
}
