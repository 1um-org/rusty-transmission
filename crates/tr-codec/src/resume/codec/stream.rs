//! Single-buffer resume encoder: bitfields are written straight into the output.

use std::borrow::Cow;

use crate::bencode::{BencValue as V, encode_into};
use crate::bitfield::Bitfield;

/// Progress section pieces that are written directly rather than via the DOM.
pub(super) struct Progress<'a> {
    pub(super) mtimes: &'a [i64],
    pub(super) pieces: Option<&'a Bitfield>,
    pub(super) blocks: Option<&'a Bitfield>,
}

fn push_len_prefixed(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(bytes.len().to_string().as_bytes());
    out.push(b':');
    out.extend_from_slice(bytes);
}

fn bf_bytes(bf: &Bitfield) -> Cow<'static, [u8]> {
    match (bf.has_none(), bf.has_all(), bf.is_empty()) {
        (true, _, _) | (_, false, true) => Cow::Borrowed(b"none"),
        (_, true, _) => Cow::Borrowed(b"all"),
        _ => Cow::Owned(bf.raw()),
    }
}

fn write_progress(out: &mut Vec<u8>, p: &Progress<'_>) {
    out.push(b'd');
    if let Some(bf) = p.blocks {
        push_len_prefixed(out, b"blocks");
        push_len_prefixed(out, &bf_bytes(bf));
    }
    if !p.mtimes.is_empty() {
        push_len_prefixed(out, b"mtimes");
        let list = V::List(p.mtimes.iter().map(|&t| V::Int(t)).collect());
        encode_into(&list, out);
    }
    if let Some(bf) = p.pieces {
        push_len_prefixed(out, b"pieces");
        push_len_prefixed(out, &bf_bytes(bf));
    }
    out.push(b'e');
}

/// Encodes top-level `val` (a dict without `progress`) and splices `progress` in key order.
pub(super) fn encode_with_progress(val: &V, progress: Option<Progress<'_>>) -> Vec<u8> {
    let V::Dict(map) = val else {
        return crate::bencode::encode(val);
    };
    let mut out = Vec::new();
    out.push(b'd');
    let mut pending = progress;
    for (k, v) in map {
        if k.as_slice() > b"progress".as_slice()
            && let Some(p) = pending.take()
        {
            push_len_prefixed(&mut out, b"progress");
            write_progress(&mut out, &p);
        }
        push_len_prefixed(&mut out, k);
        encode_into(v, &mut out);
    }
    if let Some(p) = pending {
        push_len_prefixed(&mut out, b"progress");
        write_progress(&mut out, &p);
    }
    out.push(b'e');
    out
}

#[cfg(test)]
mod tests {
    use super::super::{decode, encode};
    use crate::{Style, bitfield::Bitfield};

    /// 10 TiB of 16 KiB pieces.
    const TEN_TIB_PIECES: usize = 10 * 1024 * 1024 * 1024 * 1024 / (16 * 1024);

    #[test]
    fn roundtrips_ten_tib_bitfield() -> Result<(), Box<dyn std::error::Error>> {
        let mut bf = Bitfield::new(TEN_TIB_PIECES);
        bf.set(0, true);
        bf.set(TEN_TIB_PIECES - 1, true);
        let d = crate::resume::ResumeData {
            pieces: Some(bf),
            ..Default::default()
        };
        let bytes = encode(&d, Style::Tr5);
        let back = decode(&bytes, None)?;
        let raw_in = d.pieces.as_ref().map(Bitfield::raw);
        assert_eq!(back.pieces.as_ref().map(Bitfield::raw), raw_in);
        Ok(())
    }
}
