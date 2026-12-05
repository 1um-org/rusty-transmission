use core::ops::Range;
use std::collections::BTreeSet;

use super::{ResumeData, ResumeShape, SpeedLimitResume, fields as F};
use crate::bencode::{BencEvent, MAX_DEPTH_DEFAULT};
use crate::{CodecError, SocketAddr4, SocketAddr6, Style, bitfield::Bitfield};

mod stream;
use stream::{ProgressAcc, ResumeVisitor};

pub(super) enum ParsedPeer {
    V4(SocketAddr4),
    V6(SocketAddr6),
}

/// Decodes all recognized resume fields from bencoded `bytes`.
pub fn decode(bytes: &[u8], shape: Option<ResumeShape<'_>>) -> Result<ResumeData, CodecError> {
    decode_fields(bytes, shape, F::ALL)
}

/// Decodes the subset of resume fields selected by `fields_to_load` from bencoded `bytes`.
pub fn decode_fields(
    bytes: &[u8],
    shape: Option<ResumeShape<'_>>,
    mut fields_to_load: u64,
) -> Result<ResumeData, CodecError> {
    if (fields_to_load & F::PROGRESS) != 0 {
        fields_to_load |= F::DOWNLOAD_DIR | F::INCOMPLETE_DIR;
    }
    let mut visitor = ResumeVisitor::new(bytes, shape, fields_to_load);
    let consumed = crate::bencode::decode_stream(bytes, MAX_DEPTH_DEFAULT, &mut visitor)?;
    if consumed < bytes.len() {
        return Err(CodecError::TrailingBytes {
            count: bytes.len() - consumed,
        });
    }
    visitor.finish()
}

/// Encodes resume data as canonical Bencode in the requested compatibility `style`.
pub fn encode(d: &ResumeData, style: Style) -> Vec<u8> {
    let tr4 = style == Style::Tr4;
    let k = |tr5: &'static [u8], l4: &'static [u8]| if tr4 { l4 } else { tr5 };
    let est = 256
        + d.peers_v4.len() * 38
        + d.peers_v6.len() * 52
        + d.mtimes.len() * 12
        + d.pieces.as_ref().map_or(0, |b| b.size() / 8 + 16)
        + d.blocks.as_ref().map_or(0, |b| b.size() / 8 + 16);
    let mut out = Vec::with_capacity(est);
    out.push(b'd');
    kv_opt_i(
        &mut out,
        k(b"activity_date", b"activity-date"),
        d.activity_date,
    );
    kv_opt_i(&mut out, k(b"added_date", b"added-date"), d.added_date);
    kv_opt_i(
        &mut out,
        k(b"bandwidth_priority", b"bandwidth-priority"),
        d.bandwidth_priority.map(i64::from),
    );
    kv_opt_u(&mut out, b"corrupt", d.corrupt);
    kv_opt_s(&mut out, b"destination", d.download_dir.as_deref());
    kv_list(&mut out, b"dnd", &d.dnd, |o, &b| push_int(o, i64::from(b)));
    kv_opt_i(&mut out, k(b"done_date", b"done-date"), d.done_date);
    kv_opt_u(&mut out, b"downloaded", d.downloaded);
    kv_opt_u(
        &mut out,
        k(b"downloading_time_seconds", b"downloading-time-seconds"),
        d.seconds_downloading,
    );
    kv_list(&mut out, b"files", &d.filenames, |o, s| {
        push_bytes(o, s.as_bytes())
    });
    kv_opt_s(&mut out, b"group", d.group.as_deref());
    if let Some(x) = d.idle_limit {
        push_bytes(&mut out, k(b"idle_limit", b"idle-limit"));
        out.push(b'd');
        kv_opt_i(
            &mut out,
            k(b"idle_limit", b"idle-limit"),
            x.idle_limit.map(i64::from),
        );
        kv_opt_i(
            &mut out,
            k(b"idle_mode", b"idle-mode"),
            x.idle_mode.map(i64::from),
        );
        out.push(b'e');
    }
    kv_opt_s(
        &mut out,
        k(b"incomplete_dir", b"incomplete-dir"),
        d.incomplete_dir.as_deref(),
    );
    kv_list(&mut out, b"labels", &d.labels, |o, s| {
        push_bytes(o, s.as_bytes())
    });
    kv_opt_i(
        &mut out,
        k(b"max_peers", b"max-peers"),
        d.max_peers.map(i64::from),
    );
    kv_opt_s(&mut out, b"name", d.name.as_deref());
    kv_opt_i(&mut out, b"paused", d.paused.map(i64::from));
    kv_list(&mut out, b"peers2", &d.peers_v4, |o, p| {
        write_peer(o, &p.addr.ip, p.addr.port, p.flags, b"6:")
    });
    kv_list(
        &mut out,
        k(b"peers2_6", b"peers2-6"),
        &d.peers_v6,
        |o, p| write_peer(o, &p.addr.ip, p.addr.port, p.flags, b"18:"),
    );
    kv_list(&mut out, b"priority", &d.file_priorities, |o, &p| {
        push_int(o, i64::from(p))
    });
    if d.pieces.is_some() || d.blocks.is_some() || !d.mtimes.is_empty() {
        write_progress(&mut out, d);
    }
    if let Some(r) = d.ratio_limit {
        push_bytes(&mut out, k(b"ratio_limit", b"ratio-limit"));
        out.push(b'd');
        if let Some(x) = r.ratio_limit.filter(|x| x.is_finite()) {
            push_bytes(&mut out, k(b"ratio_limit", b"ratio-limit"));
            push_bytes(&mut out, format!("{x:.6}").as_bytes());
        }
        kv_opt_i(
            &mut out,
            k(b"ratio_mode", b"ratio-mode"),
            r.ratio_mode.map(i64::from),
        );
        out.push(b'e');
    }
    kv_opt_u(
        &mut out,
        k(b"seeding_time_seconds", b"seeding-time-seconds"),
        d.seconds_seeding,
    );
    kv_opt_i(
        &mut out,
        b"sequential_download",
        d.sequential_download.map(i64::from),
    );
    kv_opt_i(
        &mut out,
        b"sequential_download_from_piece",
        d.sequential_download_from_piece.map(i64::from),
    );
    if let Some(s) = d.speed_limit_down {
        write_speed(
            &mut out,
            k(b"speed_limit_down", b"speed-limit-down"),
            tr4,
            s,
        );
    }
    if let Some(s) = d.speed_limit_up {
        write_speed(&mut out, k(b"speed_limit_up", b"speed-limit-up"), tr4, s);
    }
    kv_opt_u(&mut out, b"uploaded", d.uploaded);
    out.push(b'e');
    out
}

fn push_u64(out: &mut Vec<u8>, mut n: u64) {
    if n == 0 {
        out.push(b'0');
        return;
    }
    let (mut buf, mut i) = ([0u8; 20], 20usize);
    while n > 0 {
        i -= 1;
        if let Some(slot) = buf.get_mut(i) {
            *slot = b'0' + (n % 10) as u8;
        }
        n /= 10;
    }
    if let Some(slice) = buf.get(i..) {
        out.extend_from_slice(slice);
    }
}
fn push_bytes(out: &mut Vec<u8>, b: &[u8]) {
    push_u64(out, b.len() as u64);
    out.push(b':');
    out.extend_from_slice(b);
}
fn push_int(out: &mut Vec<u8>, n: i64) {
    out.push(b'i');
    if n < 0 {
        out.push(b'-');
    }
    push_u64(out, n.unsigned_abs());
    out.push(b'e');
}
fn kv_opt_i(out: &mut Vec<u8>, key: &[u8], val: Option<i64>) {
    if let Some(v) = val {
        push_bytes(out, key);
        push_int(out, v);
    }
}
fn kv_opt_u(out: &mut Vec<u8>, key: &[u8], val: Option<u64>) {
    kv_opt_i(out, key, val.and_then(|x| i64::try_from(x).ok()));
}
fn kv_opt_s(out: &mut Vec<u8>, key: &[u8], val: Option<&str>) {
    if let Some(s) = val {
        push_bytes(out, key);
        push_bytes(out, s.as_bytes());
    }
}
fn kv_list<T>(out: &mut Vec<u8>, key: &[u8], xs: &[T], f: impl Fn(&mut Vec<u8>, &T)) {
    if !xs.is_empty() {
        push_bytes(out, key);
        out.push(b'l');
        for x in xs {
            f(out, x);
        }
        out.push(b'e');
    }
}
fn write_peer(out: &mut Vec<u8>, ip: &[u8], port: u16, flags: u8, len_pfx: &[u8]) {
    out.extend_from_slice(b"d5:flags");
    push_int(out, i64::from(flags));
    out.extend_from_slice(b"14:socket_address");
    out.extend_from_slice(len_pfx);
    out.extend_from_slice(ip);
    out.extend_from_slice(&port.to_be_bytes());
    out.push(b'e');
}
fn write_speed(out: &mut Vec<u8>, key: &[u8], tr4: bool, s: SpeedLimitResume) {
    push_bytes(out, key);
    out.push(b'd');
    kv_opt_u(
        out,
        if tr4 { b"speed-Bps" } else { b"speed_Bps" },
        s.speed_bps,
    );
    kv_opt_i(
        out,
        if tr4 {
            b"use-global-speed-limit"
        } else {
            b"use_global_speed_limit"
        },
        s.use_global_speed_limit.map(i64::from),
    );
    kv_opt_i(
        out,
        if tr4 {
            b"use-speed-limit"
        } else {
            b"use_speed_limit"
        },
        s.use_speed_limit.map(i64::from),
    );
    out.push(b'e');
}
fn write_bf(out: &mut Vec<u8>, bf: &Bitfield) {
    match (bf.has_none(), bf.has_all(), bf.is_empty()) {
        (true, _, _) | (_, false, true) => push_bytes(out, b"none"),
        (_, true, _) => push_bytes(out, b"all"),
        _ => push_bytes(out, &bf.raw()),
    }
}
fn write_progress(out: &mut Vec<u8>, d: &ResumeData) {
    push_bytes(out, b"progress");
    out.push(b'd');
    if let Some(bf) = d.blocks.as_ref() {
        push_bytes(out, b"blocks");
        write_bf(out, bf);
    }
    kv_list(out, b"mtimes", &d.mtimes, |o, &t| push_int(o, t));
    if let Some(bf) = d.pieces.as_ref() {
        push_bytes(out, b"pieces");
        write_bf(out, bf);
    }
    out.push(b'e');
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
    let mut seen = BTreeSet::new();
    if realign(v, sh, String::new()) && v.iter().all(|s| s.is_empty() || seen.insert(s.as_str())) {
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
    use super::{decode, encode};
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
        assert_eq!(
            back.pieces.as_ref().map(Bitfield::raw),
            d.pieces.as_ref().map(Bitfield::raw)
        );
        Ok(())
    }
}
