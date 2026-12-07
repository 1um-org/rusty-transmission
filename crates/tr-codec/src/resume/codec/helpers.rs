use core::ops::Range;

use super::state::ProgressAcc;
use crate::bencode::BencEvent;
use crate::resume::{ResumeData, ResumeShape, fields as F};
use crate::{CodecError, SocketAddr4, SocketAddr6, bitfield::Bitfield};

pub(super) enum ParsedPeer {
    V4(SocketAddr4),
    V6(SocketAddr6),
}

pub(super) fn put_opt<T>(slot: &mut Option<T>, loaded: &mut u64, flag: u64, val: Option<T>) {
    *slot = val;
    if slot.is_some() {
        *loaded |= flag;
    } else {
        *loaded &= !flag;
    }
}
pub(super) fn as_i64(ev: &BencEvent<'_>) -> Option<i64> {
    if let BencEvent::Int(n) = *ev {
        Some(n)
    } else {
        None
    }
}
pub(super) fn as_u<T: TryFrom<i64>>(ev: &BencEvent<'_>) -> Option<T> {
    as_i64(ev).and_then(|n| T::try_from(n).ok())
}
pub(super) fn as_prio(ev: &BencEvent<'_>) -> Option<i8> {
    as_u::<i8>(ev).filter(|&p| (-1..=1).contains(&p))
}
pub(super) fn as_bool(ev: &BencEvent<'_>) -> Option<bool> {
    match *ev {
        BencEvent::Int(0) | BencEvent::Bytes(b"false") => Some(false),
        BencEvent::Int(1) | BencEvent::Bytes(b"true") => Some(true),
        _ => None,
    }
}
pub(super) fn as_ne_str(ev: &BencEvent<'_>) -> Option<String> {
    let BencEvent::Bytes(b) = *ev else {
        return None;
    };
    core::str::from_utf8(b)
        .ok()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}
pub(super) fn as_ne_trimmed(ev: &BencEvent<'_>) -> Option<String> {
    let BencEvent::Bytes(b) = *ev else {
        return None;
    };
    core::str::from_utf8(b)
        .ok()
        .map(str::trim_ascii)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}
pub(super) fn as_f64(ev: &BencEvent<'_>) -> Option<f64> {
    let v = match *ev {
        BencEvent::Int(n) => Some(n as f64),
        BencEvent::Bytes(b) => core::str::from_utf8(b).ok()?.trim().parse().ok(),
        _ => None,
    };
    v.filter(|x| x.is_finite())
}
pub(super) fn bytes_range(ev: &BencEvent<'_>, span: Range<usize>) -> Option<Range<usize>> {
    if let BencEvent::Bytes(b) = *ev {
        Some(span.end.saturating_sub(b.len())..span.end)
    } else {
        None
    }
}
pub(super) fn parse_peer_addr(sa: &[u8]) -> Option<ParsedPeer> {
    if let &[a, b, c, e, p0, p1] = sa {
        Some(ParsedPeer::V4(SocketAddr4 {
            ip: [a, b, c, e],
            port: u16::from_be_bytes([p0, p1]),
        }))
    } else if let Some((&ip, &[p0, p1])) = sa.split_first_chunk::<16>() {
        Some(ParsedPeer::V6(SocketAddr6 {
            ip,
            port: u16::from_be_bytes([p0, p1]),
        }))
    } else {
        None
    }
}
fn is_skip_empty(s: ResumeShape<'_>, n_list: usize) -> bool {
    let n_empty = s.file_sizes.iter().filter(|&&sz| sz == 0).count();
    n_list != s.file_sizes.len() && n_list.checked_add(n_empty) == Some(s.file_sizes.len())
}
fn realign<T: Clone>(vec: &mut Vec<T>, shape: Option<ResumeShape<'_>>, def: T) -> bool {
    let Some(s) = shape else {
        return true;
    };
    if vec.len() == s.file_sizes.len() {
        return true;
    }
    if !is_skip_empty(s, vec.len()) {
        return false;
    }
    let mut it = core::mem::take(vec).into_iter();
    *vec = s
        .file_sizes
        .iter()
        .map(|&z| {
            (z != 0)
                .then(|| it.next())
                .flatten()
                .unwrap_or_else(|| def.clone())
        })
        .collect();
    true
}
pub(super) fn end_list<T: Clone>(
    v: &mut Vec<T>,
    sh: Option<ResumeShape<'_>>,
    def: T,
    ld: &mut u64,
    flag: u64,
) {
    if realign(v, sh, def) {
        *ld |= flag;
    } else {
        v.clear();
    }
}
pub(super) fn end_files_list(v: &mut Vec<String>, sh: Option<ResumeShape<'_>>, ld: &mut u64) {
    let valid = realign(v, sh, String::new())
        && v.iter().all(|s| {
            s.is_empty()
                || (!s.contains('\0')
                    && s.len() <= crate::metainfo::MAX_PATH_BYTES
                    && crate::metainfo::is_subpath_sanitized(s, true))
        })
        && crate::metainfo::ensure_unique_str_paths(
            v.iter().filter(|s| !s.is_empty()).map(String::as_str),
        )
        .is_ok();
    if valid {
        *ld |= F::FILENAMES;
    } else {
        v.clear();
    }
}
fn raw_to_bf(
    n: Option<usize>,
    raw: Option<&[u8]>,
    kw: bool,
) -> Result<Option<Bitfield>, CodecError> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let mut bf = Bitfield::new(n.unwrap_or(0));
    match (kw, raw) {
        (true, b"" | b"none") => bf.set_has_none(),
        (true, b"all") => bf.set_has_all(),
        _ => {
            bf = Bitfield::new(n.unwrap_or_else(|| raw.len().saturating_mul(8)));
            bf.set_raw(raw)?;
        }
    }
    Ok(Some(bf))
}
pub(super) fn finish_progress(
    input: &[u8],
    prog: ProgressAcc,
    sh: Option<ResumeShape<'_>>,
    r: &mut ResumeData,
) -> Result<(), CodecError> {
    if prog.tc_overflow {
        return Err(CodecError::Invalid("time_checked overflow".into()));
    }
    let mut mt = prog.mtimes;
    mt.extend(prog.time_checked);
    if let Some(s) = sh {
        if is_skip_empty(s, mt.len()) {
            let mut it = mt.into_iter();
            mt = s
                .file_sizes
                .iter()
                .map(|&z| (z != 0).then(|| it.next()).flatten().unwrap_or(0))
                .collect();
        }
        mt.resize(s.file_sizes.len(), 0);
    }
    r.mtimes = mt;
    r.pieces = raw_to_bf(
        sh.map(|s| s.piece_count as usize),
        prog.pieces.flatten().and_then(|rg| input.get(rg)),
        true,
    )?;
    let (has_blk, blk_bytes) = match prog.blocks {
        Some(opt) => (true, opt.and_then(|rg| input.get(rg))),
        None => (false, prog.bitfield.flatten().and_then(|rg| input.get(rg))),
    };
    r.blocks = raw_to_bf(sh.map(|s| s.block_count as usize), blk_bytes, has_blk)?;
    r.fields_loaded |= F::PROGRESS;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(file_sizes: &[u64]) -> ResumeShape<'_> {
        ResumeShape {
            file_sizes,
            piece_count: 1,
            block_count: 1,
        }
    }

    #[test]
    fn end_files_list_rejects_aliases_case_dups_prefixes_and_escapes() {
        let cases: &[(&[&str], &[u64])] = &[
            (&["a//b", "a/c"], &[1, 1]),
            (&["Foo.txt", "foo.txt"], &[1, 1]),
            (&["a", "a/b"], &[1, 1]),
            (&["a/b", "A"], &[1, 1]),
            (&["/abs/path", "ok"], &[1, 1]),
            (&["trail/", "ok"], &[1, 1]),
            (&["../escape", "ok"], &[1, 1]),
            (&["a/./b", "ok"], &[1, 1]),
            (&["a\0b", "ok"], &[1, 1]),
        ];
        for &(names, sizes) in cases {
            let mut v: Vec<String> = names.iter().map(|&s| s.to_owned()).collect();
            let mut ld = 0u64;
            end_files_list(&mut v, Some(shape(sizes)), &mut ld);
            assert!(v.is_empty() && ld == 0, "should reject {names:?}");
        }

        let mut ok = vec!["root/renamed".into(), String::new(), "root/other".into()];
        let mut ld = 0u64;
        end_files_list(&mut ok, Some(shape(&[1, 0, 1, 1])), &mut ld);
        assert_eq!(ok, ["root/renamed", "", "", "root/other"]);
        assert_eq!(ld, F::FILENAMES);
    }
}
