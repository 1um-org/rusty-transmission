//! BitTorrent peer-wire, MSE/PE, LTEP, BEP 15 UDP tracker, and DHT KRPC codecs.
//!
//! `MAX_LTEP_FRAME_LEN` (1 MiB) bounds the BT frame length of an `Ltep` message
//! (1B BT ID + 1B LTEP ext ID + payload). `MAX_METADATA_SIZE` (32 MiB) bounds
//! BEP 9 `metadata_size` / `total_size`.

pub mod bt_msg;
pub mod handshake_frame;
pub mod krpc;
mod krpc_decode;
pub mod ltep;
pub mod pex;
pub mod tracker_dht;

#[cfg(test)]
mod tracker_dht_tests;
#[cfg(test)]
mod wire_tests;

use crate::CodecError;

pub const MAX_LTEP_FRAME_LEN: usize = 1_048_576;
pub const MAX_METADATA_SIZE: usize = 33_554_432;
pub const METADATA_PIECE_SIZE: usize = 16_384;
pub const METADATA_REQ_Q: usize = 64;

pub const BT_HANDSHAKE_LEN: usize = 68;
pub const BT_INCOMING_HANDSHAKE_LEN: usize = 48;
pub const BT_PROTOCOL_HEADER: [u8; 20] = *b"\x13BitTorrent protocol";
pub const BT_FLAG_LTEP: usize = 43;
pub const BT_FLAG_FEXT: usize = 61;
pub const BT_FLAG_DHT: usize = 63;

pub const MSE_MAX_PAD_LEN: usize = 512;
pub const MSE_MAX_IA_LEN: usize = 4096;
pub const CRYPTO_PROVIDE_PLAINTEXT: u32 = 0x01;
pub const CRYPTO_PROVIDE_RC4: u32 = 0x02;

pub const LTEP_HANDSHAKE_ID: u8 = 0;
pub const UT_PEX_ID: u8 = 1;
pub const UT_METADATA_ID: u8 = 3;

/// Standard, Fast Extension (BEP-6), and LTEP (BEP-10) peer-wire message IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BtMsgId {
    Choke = 0,
    Unchoke = 1,
    Interested = 2,
    NotInterested = 3,
    Have = 4,
    Bitfield = 5,
    Request = 6,
    Piece = 7,
    Cancel = 8,
    DhtPort = 9,
    FextSuggest = 13,
    FextHaveAll = 14,
    FextHaveNone = 15,
    FextReject = 16,
    FextAllowedFast = 17,
    Ltep = 20,
}

impl TryFrom<u8> for BtMsgId {
    type Error = CodecError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Choke),
            1 => Ok(Self::Unchoke),
            2 => Ok(Self::Interested),
            3 => Ok(Self::NotInterested),
            4 => Ok(Self::Have),
            5 => Ok(Self::Bitfield),
            6 => Ok(Self::Request),
            7 => Ok(Self::Piece),
            8 => Ok(Self::Cancel),
            9 => Ok(Self::DhtPort),
            13 => Ok(Self::FextSuggest),
            14 => Ok(Self::FextHaveAll),
            15 => Ok(Self::FextHaveNone),
            16 => Ok(Self::FextReject),
            17 => Ok(Self::FextAllowedFast),
            20 => Ok(Self::Ltep),
            _ => Err(CodecError::Invalid(format!(
                "unknown bt message id: {value}"
            ))),
        }
    }
}

/// BEP-9 `ut_metadata` extension message types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MetadataMsgType {
    Request = 0,
    Data = 1,
    Reject = 2,
}

impl TryFrom<u8> for MetadataMsgType {
    type Error = CodecError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Request),
            1 => Ok(Self::Data),
            2 => Ok(Self::Reject),
            _ => Err(CodecError::Invalid(format!(
                "unknown metadata msg type: {value}"
            ))),
        }
    }
}
