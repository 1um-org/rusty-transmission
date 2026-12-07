use miniz_oxide::deflate::compress_to_vec;
use miniz_oxide::inflate::TINFLStatus;
use miniz_oxide::inflate::core::{DecompressorOxide, decompress, inflate_flags};

use crate::{BoundedBody, CodecError};

pub const MAX_HTTP_BODY: usize = BoundedBody::MAX_HTTP_BODY;
pub const MAX_BLOCKLIST_BODY: usize = BoundedBody::MAX_BLOCKLIST_BODY;

const fn crc32_nibble_entry(mut c: u32) -> u32 {
    let mut i = 0;
    while i < 4 {
        c = if (c & 1) != 0 {
            (c >> 1) ^ 0xEDB8_8320
        } else {
            c >> 1
        };
        i += 1;
    }
    c
}

const CRC32_NIBBLE: [u32; 16] = [
    crc32_nibble_entry(0),
    crc32_nibble_entry(1),
    crc32_nibble_entry(2),
    crc32_nibble_entry(3),
    crc32_nibble_entry(4),
    crc32_nibble_entry(5),
    crc32_nibble_entry(6),
    crc32_nibble_entry(7),
    crc32_nibble_entry(8),
    crc32_nibble_entry(9),
    crc32_nibble_entry(10),
    crc32_nibble_entry(11),
    crc32_nibble_entry(12),
    crc32_nibble_entry(13),
    crc32_nibble_entry(14),
    crc32_nibble_entry(15),
];

fn inv(msg: &'static str) -> CodecError {
    CodecError::Invalid(msg.into())
}

pub fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        if let Some(&entry) = CRC32_NIBBLE.get(((crc ^ u32::from(b)) & 0x0F) as usize) {
            crc = (crc >> 4) ^ entry;
        }
        if let Some(&entry) = CRC32_NIBBLE.get(((crc ^ u32::from(b >> 4)) & 0x0F) as usize) {
            crc = (crc >> 4) ^ entry;
        }
    }
    !crc
}

pub fn encode_level(input: &[u8], level: u8) -> Vec<u8> {
    const HEADER: [u8; 10] = [0x1F, 0x8B, 0x08, 0x00, 0, 0, 0, 0, 0x00, 0xFF];
    let compressed = compress_to_vec(input, level);
    let mut out = Vec::with_capacity(HEADER.len() + compressed.len() + 8);
    out.extend_from_slice(&HEADER);
    out.extend_from_slice(&compressed);
    out.extend_from_slice(&crc32_ieee(input).to_le_bytes());
    out.extend_from_slice(&(input.len() as u32).to_le_bytes());
    out
}

pub fn encode(input: &[u8]) -> Vec<u8> {
    encode_level(input, 6)
}

fn skip_cstr(body: &[u8], pos: usize) -> Result<usize, CodecError> {
    let rest = body
        .get(pos..)
        .ok_or_else(|| inv("truncated gzip header"))?;
    let nul = rest
        .iter()
        .position(|&b| b == 0)
        .ok_or_else(|| inv("unterminated gzip header"))?;
    Ok(pos + nul + 1)
}

fn header_end(body: &[u8]) -> Result<usize, CodecError> {
    let &[id1, id2, cm, flg, ..] = body.get(..10).ok_or_else(|| inv("truncated gzip header"))?
    else {
        return Err(inv("truncated gzip header"));
    };
    if id1 != 0x1F || id2 != 0x8B || cm != 8 || (flg & 0xE0) != 0 {
        return Err(inv("invalid gzip header"));
    }
    let mut pos = 10usize;
    if (flg & 0x04) != 0 {
        let xlen_end = pos.saturating_add(2);
        let &[lo, hi] = body
            .get(pos..xlen_end)
            .ok_or_else(|| inv("truncated gzip FEXTRA"))?
        else {
            return Err(inv("truncated gzip FEXTRA"));
        };
        let xlen = usize::from(u16::from_le_bytes([lo, hi]));
        pos = xlen_end
            .checked_add(xlen)
            .filter(|&p| p <= body.len())
            .ok_or_else(|| inv("truncated gzip FEXTRA"))?;
    }
    if (flg & 0x08) != 0 {
        pos = skip_cstr(body, pos)?;
    }
    if (flg & 0x10) != 0 {
        pos = skip_cstr(body, pos)?;
    }
    if (flg & 0x02) != 0 {
        pos = pos
            .checked_add(2)
            .filter(|&p| p <= body.len())
            .ok_or_else(|| inv("truncated gzip FHCRC"))?;
    }
    Ok(pos)
}

fn decode_member(
    input: &[u8],
    decomp: &mut DecompressorOxide,
    out: &mut Vec<u8>,
    max_bytes: usize,
) -> Result<usize, CodecError> {
    if input.len() < 18 {
        return Err(inv("truncated gzip stream"));
    }
    let end_before_footer = input.len() - 8;
    let body = input
        .get(..end_before_footer)
        .ok_or_else(|| inv("truncated gzip stream"))?;
    let pos = header_end(body)?;
    let deflate_slice = input
        .get(pos..end_before_footer)
        .ok_or_else(|| inv("truncated gzip deflate"))?;

    decomp.init();
    let base = out.len();
    let rem_cap = max_bytes.saturating_sub(base);
    let init_extra = if rem_cap == 0 {
        0
    } else {
        deflate_slice.len().saturating_mul(2).max(64).min(rem_cap)
    };
    out.resize(base.saturating_add(init_extra), 0);

    let (mut in_pos, mut local_out) = (0usize, 0usize);
    loop {
        let in_slice = deflate_slice.get(in_pos..).unwrap_or(&[]);
        let out_slice = out.get_mut(base..).unwrap_or(&mut []);
        let (status, in_consumed, out_consumed) = decompress(
            decomp,
            in_slice,
            out_slice,
            local_out,
            inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
        );
        in_pos = in_pos.saturating_add(in_consumed);
        local_out = local_out.saturating_add(out_consumed);
        match status {
            TINFLStatus::Done => {
                out.truncate(base.saturating_add(local_out));
                break;
            }
            TINFLStatus::HasMoreOutput => {
                let cur_extra = out.len().saturating_sub(base);
                if cur_extra >= rem_cap {
                    return Err(CodecError::TooLarge { max: max_bytes });
                }
                let next_extra = cur_extra.saturating_mul(2).max(64).min(rem_cap);
                out.resize(base.saturating_add(next_extra), 0);
            }
            _ => return Err(inv("invalid gzip deflate stream")),
        }
    }

    let footer_start = pos.saturating_add(in_pos);
    let footer_end = footer_start
        .checked_add(8)
        .ok_or_else(|| inv("truncated gzip footer"))?;
    let &[c0, c1, c2, c3, s0, s1, s2, s3] = input
        .get(footer_start..footer_end)
        .ok_or_else(|| inv("truncated gzip footer"))?
    else {
        return Err(inv("truncated gzip footer"));
    };
    let member_out = out.get(base..).unwrap_or(&[]);
    let footer_crc32 = u32::from_le_bytes([c0, c1, c2, c3]);
    let footer_isize = u32::from_le_bytes([s0, s1, s2, s3]);
    if crc32_ieee(member_out) != footer_crc32 || (member_out.len() as u32) != footer_isize {
        return Err(inv("gzip footer mismatch"));
    }
    Ok(footer_end)
}

pub fn decode_capped(input: &[u8], max_bytes: usize) -> Result<Vec<u8>, CodecError> {
    let mut decomp = Box::<DecompressorOxide>::default();
    let mut out = Vec::new();
    let mut offset = 0usize;
    loop {
        let slice = input.get(offset..).unwrap_or(&[]);
        let consumed = decode_member(slice, &mut decomp, &mut out, max_bytes)?;
        offset = offset.saturating_add(consumed);
        match input.get(offset..) {
            Some([0x1F, 0x8B, ..]) => continue,
            _ => break,
        }
    }
    Ok(out)
}

pub fn decode_http(input: &[u8]) -> Result<BoundedBody, CodecError> {
    BoundedBody::http(decode_capped(input, MAX_HTTP_BODY)?)
}

pub fn decode_blocklist(input: &[u8]) -> Result<BoundedBody, CodecError> {
    BoundedBody::blocklist(decode_capped(input, MAX_BLOCKLIST_BODY)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_roundtrip_flags_and_bounds() {
        assert_eq!(crc32_ieee(b""), 0);
        assert_eq!(crc32_ieee(b"123456789"), 0xCBF4_3926);
        let payload = b"hello transmission gzip world".repeat(16);
        let gz = encode(&payload);
        assert_eq!(
            gz.get(..10),
            Some([0x1F, 0x8B, 0x08, 0, 0, 0, 0, 0, 0, 0xFF].as_slice())
        );
        assert_eq!(
            decode_capped(&gz, payload.len()).as_deref(),
            Ok(payload.as_slice())
        );
        assert_eq!(
            decode_capped(&gz, payload.len() - 1),
            Err(CodecError::TooLarge {
                max: payload.len() - 1
            })
        );
        assert_eq!(decode_capped(&gz, 0), Err(CodecError::TooLarge { max: 0 }));
        assert_eq!(
            decode_capped(&encode(b""), 0).as_deref(),
            Ok(b"".as_slice())
        );

        let small = encode(b"abc");
        let custom_level = encode_level(b"abc", 1);
        assert_eq!(
            decode_capped(&custom_level, 16).as_deref(),
            Ok(b"abc".as_slice())
        );
        let mut custom = vec![
            0x1F, 0x8B, 0x08, 0x1E, 0, 0, 0, 0, 0, 0xFF, 2, 0, 0xAA, 0xBB,
        ];
        custom.extend_from_slice(b"name.txt\0comment\0\x12\x34");
        custom.extend_from_slice(small.get(10..).unwrap_or(&[]));
        custom.extend_from_slice(b"trailing-bytes");
        assert_eq!(decode_capped(&custom, 16).as_deref(), Ok(b"abc".as_slice()));
        assert_eq!(decode_capped(&[], 16), Err(inv("truncated gzip stream")));
        assert_eq!(
            decode_capped(b"not-gzip-at-all-18", 16),
            Err(inv("invalid gzip header"))
        );
    }
}
