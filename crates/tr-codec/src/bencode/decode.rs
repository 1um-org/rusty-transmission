//! Iterative streaming and DOM Bencode decoder.

use core::ops::Range;
use std::collections::BTreeMap;

use super::BencValue;
use crate::CodecError;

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
                let (key, next_pos) = parse_bytes(bytes, pos)?;
                visitor.on_event(BencEvent::DictKey(key), pos..next_pos)?;
                *expect_key = false;
                pos = next_pos;
                continue;
            }
            *expect_key = true;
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

/// Decodes a single Bencode prefix value (duplicate dict keys: last-wins).
pub fn decode_prefix(bytes: &[u8], max_depth: usize) -> Result<(BencValue, usize), CodecError> {
    let mut builder = ValueBuilder {
        stack: Vec::new(),
        root: None,
    };
    let consumed = decode_stream(bytes, max_depth, &mut builder)?;
    let val = builder
        .root
        .ok_or_else(|| bencode_err("missing bencode root value"))?;
    Ok((val, consumed))
}

/// Decodes a complete Bencode payload, rejecting any trailing bytes.
pub fn decode(bytes: &[u8], max_depth: usize) -> Result<BencValue, CodecError> {
    let (val, consumed) = decode_prefix(bytes, max_depth)?;
    if consumed < bytes.len() {
        return Err(CodecError::TrailingBytes {
            count: bytes.len() - consumed,
        });
    }
    Ok(val)
}

fn parse_int(bytes: &[u8], start: usize) -> Result<(i64, usize), CodecError> {
    let mut pos = start + 1;
    let neg = byte_at(bytes, pos, "unterminated integer")? == b'-';
    if neg {
        pos += 1;
    }
    let first = byte_at(bytes, pos, "unterminated integer")?;
    if !first.is_ascii_digit() {
        return Err(bencode_err("invalid integer"));
    }
    if first == b'0' {
        pos += 1;
        if byte_at(bytes, pos, "unterminated integer")? != b'e' {
            return Err(bencode_err("leading zero in integer"));
        }
        return if neg {
            Err(bencode_err("negative zero integer"))
        } else {
            Ok((0, pos + 1))
        };
    }
    let mut acc: i64 = 0;
    loop {
        let b = byte_at(bytes, pos, "unterminated integer")?;
        if b == b'e' {
            return Ok((acc, pos + 1));
        }
        if !b.is_ascii_digit() {
            return Err(bencode_err("invalid integer digit"));
        }
        let d = i64::from(b - b'0');
        acc = acc
            .checked_mul(10)
            .and_then(|v| {
                if neg {
                    v.checked_sub(d)
                } else {
                    v.checked_add(d)
                }
            })
            .ok_or_else(|| bencode_err("integer overflow"))?;
        pos += 1;
    }
}

fn parse_bytes(bytes: &[u8], start: usize) -> Result<(&[u8], usize), CodecError> {
    let mut pos = start;
    let mut acc: usize = 0;
    loop {
        let b = byte_at(bytes, pos, "unterminated byte string length")?;
        if b == b':' {
            pos += 1;
            break;
        }
        if !b.is_ascii_digit() {
            return Err(bencode_err("invalid byte string length"));
        }
        if pos == start + 1 && acc == 0 {
            return Err(bencode_err("leading zero in byte string length"));
        }
        acc = acc
            .checked_mul(10)
            .and_then(|v| v.checked_add(usize::from(b - b'0')))
            .ok_or(CodecError::TooLarge { max: MAX_STR_LEN })?;
        if acc > MAX_STR_LEN {
            return Err(CodecError::TooLarge { max: MAX_STR_LEN });
        }
        pos += 1;
    }
    let end = pos
        .checked_add(acc)
        .ok_or(CodecError::TooLarge { max: MAX_STR_LEN })?;
    let slice = bytes
        .get(pos..end)
        .ok_or(CodecError::UnexpectedEof("truncated byte string"))?;
    Ok((slice, end))
}

enum BuildFrame {
    List(Vec<BencValue>),
    Dict(BTreeMap<Vec<u8>, BencValue>, Option<Vec<u8>>),
}

struct ValueBuilder {
    stack: Vec<BuildFrame>,
    root: Option<BencValue>,
}

impl ValueBuilder {
    fn push_value(&mut self, val: BencValue) -> Result<(), CodecError> {
        match self.stack.last_mut() {
            Some(BuildFrame::List(items)) => items.push(val),
            Some(BuildFrame::Dict(map, key)) => {
                let k = key.take().ok_or_else(|| bencode_err("missing dict key"))?;
                map.insert(k, val);
            }
            None => self.root = Some(val),
        }
        Ok(())
    }
}

impl BencVisitor for ValueBuilder {
    fn on_event(&mut self, event: BencEvent<'_>, _span: Range<usize>) -> Result<(), CodecError> {
        match event {
            BencEvent::Int(n) => self.push_value(BencValue::Int(n)),
            BencEvent::Bytes(b) => self.push_value(BencValue::Bytes(b.to_vec())),
            BencEvent::StartList => {
                self.stack.push(BuildFrame::List(Vec::new()));
                Ok(())
            }
            BencEvent::EndList => match self.stack.pop() {
                Some(BuildFrame::List(items)) => self.push_value(BencValue::List(items)),
                _ => Err(bencode_err("unexpected end of list")),
            },
            BencEvent::StartDict => {
                self.stack.push(BuildFrame::Dict(BTreeMap::new(), None));
                Ok(())
            }
            BencEvent::DictKey(k) => match self.stack.last_mut() {
                Some(BuildFrame::Dict(_, key)) => {
                    *key = Some(k.to_vec());
                    Ok(())
                }
                _ => Err(bencode_err("unexpected dict key")),
            },
            BencEvent::EndDict => match self.stack.pop() {
                Some(BuildFrame::Dict(map, None)) => self.push_value(BencValue::Dict(map)),
                _ => Err(bencode_err("unexpected end of dict")),
            },
        }
    }
}
