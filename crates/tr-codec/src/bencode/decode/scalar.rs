use super::{MAX_STR_LEN, bencode_err, byte_at};
use crate::CodecError;

pub(super) fn parse_int(bytes: &[u8], start: usize) -> Result<(i64, usize), CodecError> {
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

pub(super) fn parse_bytes(bytes: &[u8], start: usize) -> Result<(&[u8], usize), CodecError> {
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
