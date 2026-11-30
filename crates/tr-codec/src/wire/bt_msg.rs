//! BEP 3 / BEP 6 / BEP 10 BitTorrent peer-wire framing codec.

use super::{BtMsgId, MAX_LTEP_FRAME_LEN};
use crate::CodecError;

/// Standard BitTorrent piece block size (16 KiB).
pub const BLOCK_SIZE: usize = 16_384;

/// Decoded BitTorrent peer-wire message borrowing payload slices from the input buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BtMsg<'a> {
    KeepAlive,
    Choke,
    Unchoke,
    Interested,
    NotInterested,
    Have(u32),
    Bitfield(&'a [u8]),
    Request {
        index: u32,
        offset: u32,
        length: u32,
    },
    Piece {
        index: u32,
        offset: u32,
        block: &'a [u8],
    },
    Cancel {
        index: u32,
        offset: u32,
        length: u32,
    },
    DhtPort(u16),
    FextSuggest(u32),
    FextHaveAll,
    FextHaveNone,
    FextReject {
        index: u32,
        offset: u32,
        length: u32,
    },
    FextAllowedFast(u32),
    Ltep {
        ext_id: u8,
        payload: &'a [u8],
    },
}

/// Validates a peer-wire message frame length against its message ID and optional piece count.
pub fn validate_len(id: BtMsgId, len: u32, piece_count: Option<usize>) -> Result<(), CodecError> {
    match id {
        BtMsgId::Choke
        | BtMsgId::Unchoke
        | BtMsgId::Interested
        | BtMsgId::NotInterested
        | BtMsgId::FextHaveAll
        | BtMsgId::FextHaveNone => expect_len(id, len, 1),
        BtMsgId::Have | BtMsgId::FextSuggest | BtMsgId::FextAllowedFast => expect_len(id, len, 5),
        BtMsgId::Bitfield => match piece_count {
            Some(n) => {
                let exp = 1usize
                    .checked_add(n.div_ceil(8))
                    .and_then(|v| u32::try_from(v).ok())
                    .ok_or_else(|| inv("bitfield length overflow"))?;
                expect_len(id, len, exp)
            }
            None if len >= 1 => Ok(()),
            None => Err(inv("bitfield frame missing id")),
        },
        BtMsgId::Request | BtMsgId::Cancel | BtMsgId::FextReject => expect_len(id, len, 13),
        BtMsgId::Piece => check_range(len, 9, 9, BLOCK_SIZE, "piece frame too short"),
        BtMsgId::DhtPort => expect_len(id, len, 3),
        BtMsgId::Ltep => check_range(len, 2, 0, MAX_LTEP_FRAME_LEN, "ltep frame missing ext id"),
    }
}

/// Encodes a peer-wire message as `<4B BE len><1B id><payload>` (or `[0; 4]` for `KeepAlive`).
pub fn encode(msg: &BtMsg<'_>, out: &mut Vec<u8>) -> Result<(), CodecError> {
    match *msg {
        BtMsg::KeepAlive => out.extend_from_slice(&[0, 0, 0, 0]),
        BtMsg::Choke => write_msg(out, 1, BtMsgId::Choke, &[], &[]),
        BtMsg::Unchoke => write_msg(out, 1, BtMsgId::Unchoke, &[], &[]),
        BtMsg::Interested => write_msg(out, 1, BtMsgId::Interested, &[], &[]),
        BtMsg::NotInterested => write_msg(out, 1, BtMsgId::NotInterested, &[], &[]),
        BtMsg::Have(v) => write_msg(out, 5, BtMsgId::Have, &[v], &[]),
        BtMsg::Bitfield(bf) => {
            let len = frame_len(1, bf.len(), u32::MAX as usize, u32::MAX as usize)?;
            write_msg(out, len, BtMsgId::Bitfield, &[], bf);
        }
        BtMsg::Request {
            index,
            offset,
            length,
        } => write_msg(out, 13, BtMsgId::Request, &[index, offset, length], &[]),
        BtMsg::Piece {
            index,
            offset,
            block,
        } => {
            let len = frame_len(9, block.len(), 9 + BLOCK_SIZE, BLOCK_SIZE)?;
            write_msg(out, len, BtMsgId::Piece, &[index, offset], block);
        }
        BtMsg::Cancel {
            index,
            offset,
            length,
        } => write_msg(out, 13, BtMsgId::Cancel, &[index, offset, length], &[]),
        BtMsg::DhtPort(port) => write_msg(out, 3, BtMsgId::DhtPort, &[], &port.to_be_bytes()),
        BtMsg::FextSuggest(v) => write_msg(out, 5, BtMsgId::FextSuggest, &[v], &[]),
        BtMsg::FextHaveAll => write_msg(out, 1, BtMsgId::FextHaveAll, &[], &[]),
        BtMsg::FextHaveNone => write_msg(out, 1, BtMsgId::FextHaveNone, &[], &[]),
        BtMsg::FextReject {
            index,
            offset,
            length,
        } => write_msg(out, 13, BtMsgId::FextReject, &[index, offset, length], &[]),
        BtMsg::FextAllowedFast(v) => write_msg(out, 5, BtMsgId::FextAllowedFast, &[v], &[]),
        BtMsg::Ltep { ext_id, payload } => {
            let len = frame_len(2, payload.len(), MAX_LTEP_FRAME_LEN, MAX_LTEP_FRAME_LEN)?;
            write_msg(out, len, BtMsgId::Ltep, &[], &[ext_id]);
            out.extend_from_slice(payload);
        }
    }
    Ok(())
}

/// Decodes one peer-wire frame from `buf`, returning `Ok(None)` when incomplete.
pub fn decode_frame<'a>(
    buf: &'a [u8],
    piece_count: Option<usize>,
) -> Result<Option<(BtMsg<'a>, usize)>, CodecError> {
    let Ok((len, _)) = take_u32(buf) else {
        return Ok(None);
    };
    if len == 0 {
        return Ok(Some((BtMsg::KeepAlive, 4)));
    }
    let Some(&raw_id) = buf.get(4) else {
        return Ok(None);
    };
    let id = BtMsgId::try_from(raw_id)?;
    validate_len(id, len, piece_count)?;
    let total = usize::try_from(len)
        .ok()
        .and_then(|n| 4usize.checked_add(n))
        .ok_or_else(|| too_large(usize::MAX))?;
    let Some(body) = buf.get(5..total) else {
        return Ok(None);
    };
    Ok(Some((decode_body(id, body)?, total)))
}

fn inv(msg: impl Into<String>) -> CodecError {
    CodecError::Invalid(msg.into())
}

fn too_large(max: usize) -> CodecError {
    CodecError::TooLarge { max }
}

fn expect_len(id: BtMsgId, len: u32, expected: u32) -> Result<(), CodecError> {
    (len == expected)
        .then_some(())
        .ok_or_else(|| inv(format!("{id:?} frame len {len} != {expected}")))
}

fn check_range(len: u32, min: u32, sub: u32, max: usize, msg: &str) -> Result<(), CodecError> {
    if len < min {
        return Err(inv(msg));
    }
    match len.checked_sub(sub).and_then(|v| usize::try_from(v).ok()) {
        Some(v) if v <= max => Ok(()),
        _ => Err(too_large(max)),
    }
}

fn frame_len(hdr: usize, len: usize, max_len: usize, err_max: usize) -> Result<u32, CodecError> {
    hdr.checked_add(len)
        .filter(|&n| n <= max_len)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| too_large(err_max))
}

fn write_msg(out: &mut Vec<u8>, len: u32, id: BtMsgId, words: &[u32], tail: &[u8]) {
    out.extend_from_slice(&len.to_be_bytes());
    out.push(id as u8);
    for w in words {
        out.extend_from_slice(&w.to_be_bytes());
    }
    out.extend_from_slice(tail);
}

fn take_bytes<const N: usize>(buf: &[u8]) -> Result<([u8; N], &[u8]), CodecError> {
    buf.split_first_chunk::<N>()
        .map(|(&arr, rest)| (arr, rest))
        .ok_or(CodecError::Truncated("bt field"))
}

fn take_u32(buf: &[u8]) -> Result<(u32, &[u8]), CodecError> {
    let (arr, rest) = take_bytes::<4>(buf)?;
    Ok((u32::from_be_bytes(arr), rest))
}

fn decode_triple<'a>(id: BtMsgId, body: &'a [u8]) -> Result<BtMsg<'a>, CodecError> {
    let (index, rest) = take_u32(body)?;
    let (offset, rest) = take_u32(rest)?;
    let (length, _) = take_u32(rest)?;
    Ok(match id {
        BtMsgId::Request => BtMsg::Request {
            index,
            offset,
            length,
        },
        BtMsgId::Cancel => BtMsg::Cancel {
            index,
            offset,
            length,
        },
        _ => BtMsg::FextReject {
            index,
            offset,
            length,
        },
    })
}

fn decode_body<'a>(id: BtMsgId, body: &'a [u8]) -> Result<BtMsg<'a>, CodecError> {
    Ok(match id {
        BtMsgId::Choke => BtMsg::Choke,
        BtMsgId::Unchoke => BtMsg::Unchoke,
        BtMsgId::Interested => BtMsg::Interested,
        BtMsgId::NotInterested => BtMsg::NotInterested,
        BtMsgId::Have => BtMsg::Have(take_u32(body)?.0),
        BtMsgId::Bitfield => BtMsg::Bitfield(body),
        BtMsgId::Request | BtMsgId::Cancel | BtMsgId::FextReject => decode_triple(id, body)?,
        BtMsgId::Piece => {
            let (index, rest) = take_u32(body)?;
            let (offset, block) = take_u32(rest)?;
            BtMsg::Piece {
                index,
                offset,
                block,
            }
        }
        BtMsgId::DhtPort => BtMsg::DhtPort(u16::from_be_bytes(take_bytes::<2>(body)?.0)),
        BtMsgId::FextSuggest => BtMsg::FextSuggest(take_u32(body)?.0),
        BtMsgId::FextHaveAll => BtMsg::FextHaveAll,
        BtMsgId::FextHaveNone => BtMsg::FextHaveNone,
        BtMsgId::FextAllowedFast => BtMsg::FextAllowedFast(take_u32(body)?.0),
        BtMsgId::Ltep => {
            let ([ext_id], payload) = take_bytes::<1>(body)?;
            BtMsg::Ltep { ext_id, payload }
        }
    })
}
