use super::{
    IdleLimitResume, RatioLimitResume, ResumeData, ResumePeer4, ResumePeer6, ResumeShape,
    SpeedLimitResume, fields as F,
};
use crate::bencode::{BencValue as V, MAX_DEPTH_DEFAULT};
use crate::{CodecError, SocketAddr4, SocketAddr6, Style, bitfield::Bitfield};
use std::collections::{BTreeMap, BTreeSet};

type Dict = BTreeMap<Vec<u8>, V>;
type Res<T> = Result<T, CodecError>;
macro_rules! dict {
    ($($k:expr => $v:expr);* $(;)?) => {{
        let mut d = Dict::new();
        $(if let Some(val) = $v { d.insert($k.to_vec(), val); })*
        V::Dict(d)
    }};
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
    let mut root = crate::bencode::decode(bytes, MAX_DEPTH_DEFAULT)?;
    crate::compat::convert_benc_incoming(&mut root, Style::Tr5);
    let V::Dict(map) = root else {
        return Err(CodecError::Invalid("resume root must be a dict".into()));
    };
    if (fields_to_load & F::PROGRESS) != 0 {
        fields_to_load |= F::DOWNLOAD_DIR | F::INCOMPLETE_DIR;
    }
    let mut r = ResumeData::default();
    let (u, i, b) = (as_u::<u64>, V::as_int, as_bool);
    let ne_s = |s: &str| (!s.is_empty()).then(|| s.to_owned());
    let ne = |v: &V| v.as_str().and_then(ne_s);
    let nm = |v: &V| v.as_str().map(str::trim_ascii).and_then(ne_s);
    let prio = |v: &V| as_u::<i8>(v).filter(|&p| (-1..=1).contains(&p));
    let gf = |f, k| ((fields_to_load & f) != 0).then(|| g(&map, k)).flatten();
    macro_rules! get {
        ($($f:ident, $k:expr, $p:expr => $d:expr);* $(;)?) => {
            $(if let Some(v) = gf(F::$f, $k).and_then($p) {
                $d = Some(v); r.fields_loaded |= F::$f;
            })*
        };
        (@al $($f:ident, $k:expr, $p:expr, $def:expr => $d:expr);* $(;)?) => {
            $(if let Some(es) = al(gf(F::$f, $k), shape) {
                $d = es.into_iter().map(|e| e.and_then($p).unwrap_or($def)).collect();
                r.fields_loaded |= F::$f;
            })*
        };
    }
    get! {
        CORRUPT, b"corrupt", u => r.corrupt; DOWNLOADED, b"downloaded", u => r.downloaded;
        UPLOADED, b"uploaded", u => r.uploaded; DONE_DATE, b"done_date", i => r.done_date;
        ADDED_DATE, b"added_date", i => r.added_date; NAME, b"name", nm => r.name;
        MAX_PEERS, b"max_peers", as_u => r.max_peers; RUN, b"paused", b => r.paused;
        ACTIVITY_DATE, b"activity_date", i => r.activity_date; GROUP, b"group", ne => r.group;
        DOWNLOAD_DIR, b"destination", ne => r.download_dir;
        INCOMPLETE_DIR, b"incomplete_dir", ne => r.incomplete_dir;
        TIME_SEEDING, b"seeding_time_seconds", u => r.seconds_seeding;
        TIME_DOWNLOADING, b"downloading_time_seconds", u => r.seconds_downloading;
        SEQUENTIAL_DOWNLOAD, b"sequential_download", b => r.sequential_download;
        BANDWIDTH_PRIORITY, b"bandwidth_priority", prio => r.bandwidth_priority;
        SEQUENTIAL_DOWNLOAD_FROM_PIECE, b"sequential_download_from_piece", as_u
            => r.sequential_download_from_piece
    }
    get!(@al
        FILE_PRIORITIES, b"priority", prio, 0 => r.file_priorities;
        DND, b"dnd", b, false => r.dnd
    );
    if let Some(xs) = gf(F::LABELS, b"labels").and_then(V::as_list) {
        r.labels = xs.iter().filter_map(ne).collect();
        r.fields_loaded |= F::LABELS;
    }
    if let Some(es) = al(gf(F::FILENAMES, b"files"), shape) {
        let to_s = |e: Option<&V>| e.and_then(ne).unwrap_or_default();
        let names: Vec<String> = es.into_iter().map(to_s).collect();
        let mut seen = BTreeSet::new();
        if names
            .iter()
            .all(|s| s.is_empty() || seen.insert(s.as_str()))
        {
            (r.filenames, r.fields_loaded) = (names, r.fields_loaded | F::FILENAMES);
        }
    }
    let pb = u16::from_be_bytes;
    for key in [b"peers2".as_slice(), b"peers2_6".as_slice()] {
        if let Some(xs) = gf(F::PEERS, key).and_then(V::as_list) {
            r.fields_loaded |= F::PEERS;
            for d in xs.iter().take(200).filter_map(V::as_dict) {
                if let Some(sa) = g(d, b"socket_address").and_then(V::as_bytes) {
                    let flags = g(d, b"flags").and_then(as_u::<u8>).unwrap_or(0);
                    if let &[a, b, c, e, p0, p1] = sa {
                        let (ip, port) = ([a, b, c, e], pb([p0, p1]));
                        let addr = SocketAddr4 { ip, port };
                        r.peers_v4.push(ResumePeer4 { addr, flags });
                    } else if let Some((&ip, &[p0, p1])) = sa.split_first_chunk::<16>() {
                        let port = pb([p0, p1]);
                        let addr = SocketAddr6 { ip, port };
                        r.peers_v6.push(ResumePeer6 { addr, flags });
                    }
                }
            }
        }
    }
    if let Some(p) = gf(F::PROGRESS, b"progress").and_then(V::as_dict) {
        decode_progress(p, shape, &mut r)?;
    }
    let md = |d, k| g(d, k).and_then(as_u::<u8>).filter(|&m| m <= 2);
    let s_f = |x: &V| x.as_str()?.trim().parse().ok();
    let as_f = |v: &V| v.as_int().map(|n| n as f64).or_else(|| s_f(v));
    let kb = |d| g(d, b"speed").and_then(as_u::<u64>)?.checked_mul(1000);
    let sl = |d| SpeedLimitResume {
        speed_bps: g(d, b"speed_Bps").and_then(as_u).or_else(|| kb(d)),
        use_speed_limit: g(d, b"use_speed_limit").and_then(as_bool),
        use_global_speed_limit: g(d, b"use_global_speed_limit").and_then(as_bool),
    };
    let mut ld = |f, k| {
        let d = gf(f, k).and_then(V::as_dict)?;
        r.fields_loaded |= f;
        Some(d)
    };
    r.speed_limit_up = ld(F::SPEEDLIMIT, b"speed_limit_up").map(sl);
    r.speed_limit_down = ld(F::SPEEDLIMIT, b"speed_limit_down").map(sl);
    r.ratio_limit = ld(F::RATIOLIMIT, b"ratio_limit").map(|d| RatioLimitResume {
        ratio_limit: g(d, b"ratio_limit")
            .and_then(as_f)
            .filter(|x| x.is_finite()),
        ratio_mode: md(d, b"ratio_mode"),
    });
    r.idle_limit = ld(F::IDLELIMIT, b"idle_limit").map(|d| IdleLimitResume {
        idle_limit: g(d, b"idle_limit").and_then(as_u),
        idle_mode: md(d, b"idle_mode"),
    });
    Ok(r)
}

/// Encodes resume data as canonical Bencode in the requested compatibility `style`.
pub fn encode(d: &ResumeData, style: Style) -> Vec<u8> {
    let vu = |v: Option<u64>| v.and_then(|x| i64::try_from(x).ok()).map(V::Int);
    let bv = |s: &String| V::Bytes(s.as_bytes().to_vec());
    let vs = |v: &Option<String>| v.as_ref().map(bv);
    let fmt6 = |x: f64| V::Bytes(format!("{x:.6}").into_bytes());
    let sl = |x: SpeedLimitResume| {
        dict! {
            b"speed_Bps" => vu(x.speed_bps); b"use_speed_limit" => vi(x.use_speed_limit);
            b"use_global_speed_limit" => vi(x.use_global_speed_limit)
        }
    };
    let ep = |ip: &[u8], port: u16, fl: u8| {
        let sa = [ip, &port.to_be_bytes()].concat();
        dict! { b"flags" => vi(Some(fl)); b"socket_address" => Some(V::Bytes(sa)) }
    };
    let has_p = d.pieces.is_some() || d.blocks.is_some() || !d.mtimes.is_empty();
    let mut val = dict! {
        b"downloaded" => vu(d.downloaded); b"uploaded" => vu(d.uploaded);
        b"corrupt" => vu(d.corrupt); b"group" => vs(&d.group); b"done_date" => vi(d.done_date);
        b"activity_date" => vi(d.activity_date); b"max_peers" => vi(d.max_peers);
        b"added_date" => vi(d.added_date); b"speed_limit_down" => d.speed_limit_down.map(sl);
        b"bandwidth_priority" => vi(d.bandwidth_priority); b"files" => vlist(&d.filenames, bv);
        b"downloading_time_seconds" => vu(d.seconds_downloading); b"paused" => vi(d.paused);
        b"seeding_time_seconds" => vu(d.seconds_seeding);
        b"sequential_download" => vi(d.sequential_download);
        b"sequential_download_from_piece" => vi(d.sequential_download_from_piece);
        b"dnd" => vlist(&d.dnd, |&b| V::Int(b.into())); b"destination" => vs(&d.download_dir);
        b"incomplete_dir" => vs(&d.incomplete_dir); b"labels" => vlist(&d.labels, bv);
        b"speed_limit_up" => d.speed_limit_up.map(sl);
        b"priority" => vlist(&d.file_priorities, |&p| V::Int(p.into())); b"name" => vs(&d.name);
        b"peers2" => vlist(&d.peers_v4, |p| ep(&p.addr.ip, p.addr.port, p.flags));
        b"peers2_6" => vlist(&d.peers_v6, |p| ep(&p.addr.ip, p.addr.port, p.flags));
        b"progress" => has_p.then(|| dict! {
            b"mtimes" => vlist(&d.mtimes, |&t| V::Int(t));
            b"pieces" => d.pieces.as_ref().map(b2b); b"blocks" => d.blocks.as_ref().map(b2b)
        });
        b"ratio_limit" => d.ratio_limit.map(|r| dict! {
            b"ratio_limit" => r.ratio_limit.filter(|x| x.is_finite()).map(fmt6);
            b"ratio_mode" => vi(r.ratio_mode)
        });
        b"idle_limit" => d.idle_limit.map(|x| dict! {
            b"idle_limit" => vi(x.idle_limit); b"idle_mode" => vi(x.idle_mode)
        })
    };
    crate::compat::convert_benc_outgoing(&mut val, style);
    crate::bencode::encode(&val)
}
fn g<'a>(d: &'a Dict, k: &[u8]) -> Option<&'a V> {
    d.get(k)
}
fn vi<T: Into<i64>>(v: Option<T>) -> Option<V> {
    v.map(|x| V::Int(x.into()))
}
fn vlist<T>(xs: &[T], f: impl Fn(&T) -> V) -> Option<V> {
    (!xs.is_empty()).then(|| V::List(xs.iter().map(f).collect()))
}
fn as_u<T: TryFrom<i64>>(v: &V) -> Option<T> {
    v.as_int().and_then(|n| T::try_from(n).ok())
}
fn as_bool(v: &V) -> Option<bool> {
    match (v.as_int(), v.as_bytes()) {
        (Some(0), _) | (_, Some(b"false")) => Some(false),
        (Some(1), _) | (_, Some(b"true")) => Some(true),
        _ => None,
    }
}
fn is_skip_empty(s: ResumeShape<'_>, n_list: usize) -> bool {
    let n_empty = s.file_sizes.iter().filter(|&&sz| sz == 0).count();
    n_list != s.file_sizes.len() && n_list.checked_add(n_empty) == Some(s.file_sizes.len())
}
fn al<'a>(v: Option<&'a V>, sh: Option<ResumeShape<'_>>) -> Option<Vec<Option<&'a V>>> {
    let list = v.and_then(V::as_list)?;
    let Some(s) = sh else {
        return Some(list.iter().map(Some).collect());
    };
    let skip = is_skip_empty(s, list.len());
    let mut it = list.iter();
    (skip || list.len() == s.file_sizes.len()).then(|| {
        let pick = |&z: &u64| (!skip || z != 0).then(|| it.next()).flatten();
        s.file_sizes.iter().map(pick).collect()
    })
}
fn raw_to_bf(n: Option<usize>, v: Option<&V>, kw: bool) -> Res<Option<Bitfield>> {
    let Some(raw) = v.and_then(V::as_bytes) else {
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
fn b2b(bf: &Bitfield) -> V {
    let b = match (bf.has_none(), bf.has_all(), bf.is_empty()) {
        (true, _, _) | (_, false, true) => b"none".to_vec(),
        (_, true, _) => b"all".to_vec(),
        _ => bf.raw(),
    };
    V::Bytes(b)
}
fn tc_item(val: &V, cap: usize) -> Res<i64> {
    let Some(ll) = val.as_list() else {
        return Ok(val.as_int().unwrap_or(0));
    };
    let base = ll.first().and_then(V::as_int).unwrap_or(0);
    let err = || CodecError::Invalid("time_checked overflow".into());
    let (mut t, mut any) = (i64::MAX, false);
    for off in ll.iter().skip(1).take(cap).map(|v| v.as_int().unwrap_or(0)) {
        any = true;
        if off == 0 {
            return Ok(0);
        }
        t = t.min(base.checked_add(off).ok_or_else(err)?);
        if t <= 0 {
            return Ok(t);
        }
    }
    Ok(if any { t } else { 0 })
}
fn decode_progress(p: &Dict, sh: Option<ResumeShape<'_>>, r: &mut ResumeData) -> Res<()> {
    let mut mt: Vec<_> = g(p, b"mtimes")
        .and_then(V::as_list)
        .map_or_else(Vec::new, |l| l.iter().map_while(V::as_int).collect());
    let pc = sh.map(|s| s.piece_count as usize);
    if let Some(list) = g(p, b"time_checked").and_then(V::as_list) {
        let cap = sh.map_or(list.len(), |s| s.file_sizes.len());
        for item in list.iter().take(cap) {
            mt.push(tc_item(item, pc.unwrap_or(usize::MAX))?);
        }
    }
    if let Some(s) = sh {
        if is_skip_empty(s, mt.len()) {
            let mut it = mt.into_iter();
            let nxt = |&z: &u64| (z != 0).then(|| it.next()).flatten().unwrap_or(0);
            mt = s.file_sizes.iter().map(nxt).collect();
        }
        mt.resize(s.file_sizes.len(), 0);
    }
    r.mtimes = mt;
    r.pieces = raw_to_bf(pc, g(p, b"pieces"), true)?;
    let (bc, blk) = (sh.map(|s| s.block_count as usize), g(p, b"blocks"));
    let bv = blk.or_else(|| g(p, b"bitfield"));
    r.blocks = raw_to_bf(bc, bv, blk.is_some())?;
    r.fields_loaded |= F::PROGRESS;
    Ok(())
}
