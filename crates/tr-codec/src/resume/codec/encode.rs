use crate::resume::{ResumeData, SpeedLimitResume};
use crate::{Style, bitfield::Bitfield};

/// Encodes resume data as canonical Bencode in the requested compatibility `style`.
pub fn encode(d: &ResumeData, style: Style) -> Vec<u8> {
    let tr4 = style == Style::Tr4;
    let k = |tr5: &'static [u8], l4: &'static [u8]| if tr4 { l4 } else { tr5 };
    let bf_est = |b: &Bitfield| {
        if b.has_none() || b.has_all() || b.is_empty() {
            16
        } else {
            b.size() / 8 + 16
        }
    };
    let est = 256
        + d.peers_v4.len() * 38
        + d.peers_v6.len() * 52
        + d.mtimes.len() * 12
        + d.pieces.as_ref().map_or(0, bf_est)
        + d.blocks.as_ref().map_or(0, bf_est);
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
    if d.queue_stalled == Some(true) {
        kv_opt_i(&mut out, b"queue_stalled", Some(1));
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
        _ => match bf.raw_slice() {
            Some(raw) => push_bytes(out, raw),
            None => push_bytes(out, &bf.raw()),
        },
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
