//! Iterative streaming and DOM Bencode decoder.

use core::ops::Range;

use super::BencValue;
use crate::CodecError;
use builder::ValueBuilder;
use scalar::{parse_bytes, parse_int};

#[cfg(test)]
mod budget_tests;
mod builder;
mod scalar;

/// Node budget for local `.torrent` files (and the compat default).
pub const MAX_NODES_LOCAL: usize = 2_000_000;
/// Node budget for network payloads (tracker/DHT/peer messages).
pub const MAX_NODES_NETWORK: usize = 65_536;

const MAX_STR_LEN: usize = 128 * 1024 * 1024;

/// Streaming events emitted by [`decode_stream`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BencEvent<'a> {
    Int(i64),
    Bytes(&'a [u8]),
    /// Span covers `[pos..pos + 1]`.
    StartList,
    /// Span covers `[container_start..pos + 1]`.
    EndList,
    /// Span covers `[pos..pos + 1]`.
    StartDict,
    DictKey(&'a [u8]),
    /// Span covers `[container_start..pos + 1]`.
    EndDict,
}

/// Visitor receiving events and byte spans from [`decode_stream`].
pub trait BencVisitor {
    fn on_event(&mut self, event: BencEvent<'_>, span: Range<usize>) -> Result<(), CodecError>;
}

#[derive(Clone, Copy)]
enum ContainerKind {
    List,
    Dict { expect_key: bool },
}

#[derive(Clone, Copy)]
struct ContainerFrame {
    kind: ContainerKind,
    start: usize,
}

fn byte_at(bytes: &[u8], pos: usize, msg: &'static str) -> Result<u8, CodecError> {
    bytes
        .get(pos)
        .copied()
        .ok_or(CodecError::UnexpectedEof(msg))
}

fn bencode_err(msg: &str) -> CodecError {
    CodecError::Bencode(msg.to_owned())
}

/// Decodes a single Bencode value using an iterative stack machine.
///
/// `StartList`/`StartDict` emit `[pos..pos + 1]`; `EndList`/`EndDict` emit
/// `[container_start..pos + 1]` so callers can slice raw container bytes
/// (e.g. a metainfo `info` dict) directly from `bytes`. Returns bytes consumed.
pub fn decode_stream(
    bytes: &[u8],
    max_depth: usize,
    visitor: &mut dyn BencVisitor,
) -> Result<usize, CodecError> {
    decode_stream_budget(bytes, max_depth, MAX_NODES_LOCAL, visitor)
}

/// Like [`decode_stream`] but fails once more than `max_nodes` nodes are seen.
pub fn decode_stream_budget(
    bytes: &[u8],
    max_depth: usize,
    max_nodes: usize,
    visitor: &mut dyn BencVisitor,
) -> Result<usize, CodecError> {
    let mut nodes = 0usize;
    let mut pos = 0;
    let mut stack: Vec<ContainerFrame> = Vec::new();
    loop {
        let b = byte_at(bytes, pos, "unexpected end of bencode")?;
        if b == b'e' {
            let Some(frame) = stack.pop() else {
                return Err(bencode_err("unexpected bencode token"));
            };
            let ev = match frame.kind {
                ContainerKind::List => BencEvent::EndList,
                ContainerKind::Dict { expect_key: true } => BencEvent::EndDict,
                ContainerKind::Dict { expect_key: false } => {
                    return Err(bencode_err("missing dict value"));
                }
            };
            pos += 1;
            visitor.on_event(ev, frame.start..pos)?;
            if stack.is_empty() {
                break;
            }
            continue;
        }
        if let Some(ContainerFrame {
            kind: ContainerKind::Dict { expect_key },
            ..
        }) = stack.last_mut()
        {
            if *expect_key {
                if !b.is_ascii_digit() {
                    return Err(bencode_err("dict key must be byte string"));
                }
                count_node(&mut nodes, max_nodes)?;
                let (key, next_pos) = parse_bytes(bytes, pos)?;
                visitor.on_event(BencEvent::DictKey(key), pos..next_pos)?;
                *expect_key = false;
                pos = next_pos;
                continue;
            }
            *expect_key = true;
        }
        if matches!(b, b'i' | b'l' | b'd' | b'0'..=b'9') {
            count_node(&mut nodes, max_nodes)?;
        }
        match b {
            b'i' | b'0'..=b'9' => {
                let next_pos = if b == b'i' {
                    let (n, end) = parse_int(bytes, pos)?;
                    visitor.on_event(BencEvent::Int(n), pos..end)?;
                    end
                } else {
                    let (s, end) = parse_bytes(bytes, pos)?;
                    visitor.on_event(BencEvent::Bytes(s), pos..end)?;
                    end
                };
                pos = next_pos;
                if stack.is_empty() {
                    break;
                }
            }
            b'l' | b'd' => {
                if stack.len() >= max_depth {
                    return Err(CodecError::TooDeep { max: max_depth });
                }
                let start = pos;
                pos += 1;
                let (ev, kind) = if b == b'l' {
                    (BencEvent::StartList, ContainerKind::List)
                } else {
                    (
                        BencEvent::StartDict,
                        ContainerKind::Dict { expect_key: true },
                    )
                };
                visitor.on_event(ev, start..pos)?;
                stack.push(ContainerFrame { kind, start });
            }
            _ => return Err(bencode_err("unexpected bencode token")),
        }
    }
    Ok(pos)
}

fn count_node(nodes: &mut usize, max: usize) -> Result<(), CodecError> {
    *nodes += 1;
    if *nodes > max {
        return Err(CodecError::TooLarge { max });
    }
    Ok(())
}

/// Decodes a single Bencode prefix value (duplicate dict keys: last-wins).
pub fn decode_prefix(bytes: &[u8], max_depth: usize) -> Result<(BencValue, usize), CodecError> {
    decode_prefix_budget(bytes, max_depth, MAX_NODES_LOCAL)
}

/// [`decode_prefix`] with an explicit node budget.
pub fn decode_prefix_budget(
    bytes: &[u8],
    max_depth: usize,
    max_nodes: usize,
) -> Result<(BencValue, usize), CodecError> {
    let mut builder = ValueBuilder::new();
    let consumed = decode_stream_budget(bytes, max_depth, max_nodes, &mut builder)?;
    let val = builder
        .root
        .ok_or_else(|| bencode_err("missing bencode root value"))?;
    Ok((val, consumed))
}

/// Decodes a complete Bencode payload, rejecting any trailing bytes.
pub fn decode(bytes: &[u8], max_depth: usize) -> Result<BencValue, CodecError> {
    decode_budget(bytes, max_depth, MAX_NODES_LOCAL)
}

/// [`decode`] with an explicit node budget.
pub fn decode_budget(
    bytes: &[u8],
    max_depth: usize,
    max_nodes: usize,
) -> Result<BencValue, CodecError> {
    let (val, consumed) = decode_prefix_budget(bytes, max_depth, max_nodes)?;
    if consumed < bytes.len() {
        return Err(CodecError::TrailingBytes {
            count: bytes.len() - consumed,
        });
    }
    Ok(val)
}
