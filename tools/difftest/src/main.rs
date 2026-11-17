//! Rust half of the parser differential test (U1). Prints one canonical record per input;
//! the C++ half (cpp/driver.cc) prints the same format. Keep the two in step.
//! Usage: difftest <benc|json|metainfo|magnet> <file>...

use libtransmission::error::tr_error;
use libtransmission::magnet_metainfo::tr_magnet_metainfo;
use libtransmission::quark::tr_quark_get_string_view;
use libtransmission::torrent_metainfo::tr_torrent_metainfo;
use libtransmission::tr_macros::tr_sha1_digest_t;
use libtransmission::variant::{tr_variant, tr_variant__Map, tr_variant__Vector, tr_variant_serde};
use std::fmt::Write as _;
use std::io::Write as _;

fn esc(b: &[u8]) -> String {
    let mut s = String::new();
    for &c in b {
        if c == b'\\' {
            s.push_str("\\\\");
        } else if (0x20..0x7f).contains(&c) {
            s.push(c as char);
        } else {
            let _ = write!(s, "\\x{c:02x}");
        }
    }
    s
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|c| format!("{c:02x}")).collect()
}

fn dump(v: &tr_variant, out: &mut String) {
    match v.index() {
        0 => out.push_str("none"),
        1 => out.push_str("null"),
        2 => out.push_str(if *v.get_if__2::<bool>().unwrap() {
            "b1"
        } else {
            "b0"
        }),
        3 => {
            let _ = write!(out, "i{}", v.get_if__2::<i64>().unwrap());
        }
        4 => {
            let _ = write!(out, "d{:016x}", v.get_if__2::<f64>().unwrap().to_bits());
        }
        5 | 6 => {
            let s: &[u8] = v.value_if__2::<&[u8]>().unwrap();
            let _ = write!(out, "s{}:{}", s.len(), hex(s));
        }
        7 => {
            out.push('[');
            for (i, c) in v
                .get_if__2::<tr_variant__Vector>()
                .unwrap()
                .iter()
                .enumerate()
            {
                if i > 0 {
                    out.push(',');
                }
                dump(c, out);
            }
            out.push(']');
        }
        _ => {
            let m = v.get_if__2::<tr_variant__Map>().unwrap();
            let mut e: Vec<(&[u8], &tr_variant)> = m
                .iter()
                .map(|(k, c)| (tr_quark_get_string_view(*k), c))
                .collect();
            e.sort_by(|a, b| a.0.cmp(b.0));
            out.push('{');
            for (i, (k, c)) in e.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}=", hex(k));
                dump(c, out);
            }
            out.push('}');
        }
    }
}

fn do_variant(json: bool, data: &[u8], o: &mut String) {
    let mk = || {
        if json {
            tr_variant_serde::json()
        } else {
            tr_variant_serde::benc()
        }
    };
    let mut serde = mk();
    let v = serde.parse(data);
    let end = (serde.end() as usize).wrapping_sub(data.as_ptr() as usize);
    let _ = writeln!(
        o,
        "END_OFFSET {}",
        if serde.end().is_null() {
            -1
        } else {
            end as i64
        }
    );
    match v {
        None => {
            let _ = writeln!(
                o,
                "STATUS ERR\nERRCODE {}\nERRMSG {}",
                serde.error_.code(),
                esc(serde.error_.message())
            );
        }
        Some(v) => {
            let mut d = String::new();
            dump(&v, &mut d);
            let _ = writeln!(o, "STATUS OK\nDUMP {d}");
            let _ = writeln!(o, "BENC {}", esc(&tr_variant_serde::benc().to_string(&v)));
            let _ = writeln!(o, "JSON {}", esc(&tr_variant_serde::json().to_string(&v)));
            let _ = writeln!(
                o,
                "JSONC {}",
                esc(&tr_variant_serde::json().compact().to_string(&v))
            );
            // inplace parse must give the same tree
            let mut ip = mk();
            let mut d2 = String::new();
            match ip.inplace().parse(data) {
                Some(v2) => dump(&v2, &mut d2),
                None => d2.push_str("ERR"),
            }
            let _ = writeln!(o, "INPLACE {}", if d == d2 { "same" } else { "DIFF" });
        }
    }
}

fn fnv(pieces: &[tr_sha1_digest_t]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in pieces {
        for &b in p {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

fn magnet_common(m: &tr_magnet_metainfo, o: &mut String) {
    let _ = writeln!(o, "NAME {}", esc(m.name()));
    let _ = writeln!(o, "HASH1 {}", hex(m.info_hash()));
    let _ = writeln!(o, "HASH1STR {}", esc(m.info_hash_string().sv()));
    let _ = writeln!(o, "HASH2STR {}", esc(m.info_hash2_string().sv()));
    for t in m.announce_list__2().iter() {
        let _ = writeln!(
            o,
            "TRACKER {} {} {}",
            t.tier,
            esc(t.announce.sv()),
            esc(t.scrape.sv())
        );
    }
    for i in 0..m.webseed_count() {
        let _ = writeln!(o, "WEBSEED {}", esc(m.webseed(i)));
    }
    let _ = writeln!(o, "MAGNET {}", esc(&m.magnet()));
}

fn do_magnet(data: &[u8], o: &mut String) {
    let mut m = tr_magnet_metainfo::new();
    let mut err = tr_error::new();
    if m.parseMagnet(data, Some(&mut err)) {
        o.push_str("STATUS OK\n");
        magnet_common(&m, o);
    } else {
        let _ = writeln!(
            o,
            "STATUS ERR\nERRCODE {}\nERRMSG {}",
            err.code(),
            esc(err.message())
        );
    }
}

fn do_metainfo(data: &[u8], o: &mut String) {
    let mut tm = tr_torrent_metainfo::new();
    let mut err = tr_error::new();
    if !tm.parse_benc(data, Some(&mut err)) {
        let _ = writeln!(
            o,
            "STATUS ERR\nERRCODE {}\nERRMSG {}",
            err.code(),
            esc(err.message())
        );
        return;
    }
    o.push_str("STATUS OK\n");
    magnet_common(&tm.base, o);
    let _ = writeln!(
        o,
        "V1 {} V2 {}",
        u8::from(tm.has_v1_metadata()),
        u8::from(tm.has_v2_metadata())
    );
    let _ = writeln!(
        o,
        "INFODICT {} {}",
        tm.info_dict_offset(),
        tm.info_dict_size()
    );
    let _ = writeln!(
        o,
        "PIECES size={} count={} total={} blocks={}",
        tm.piece_size(),
        tm.piece_count(),
        tm.total_size(),
        tm.block_count()
    );
    let n = tm.piece_count();
    let all: Vec<tr_sha1_digest_t> = if tm.has_v1_metadata() {
        (0..n).map(|i| *tm.piece_hash(i)).collect()
    } else {
        Vec::new()
    };
    let _ = writeln!(o, "PIECEHASHES {} {:016x}", all.len(), fnv(&all));
    let _ = writeln!(o, "FILES {}", tm.file_count());
    for i in 0..tm.file_count() {
        let _ = writeln!(o, "FILE {} {}", tm.file_size(i), esc(tm.file_subpath(i)));
    }
    let _ = writeln!(o, "COMMENT {}", esc(tm.comment()));
    let _ = writeln!(o, "CREATOR {}", esc(tm.creator()));
    let _ = writeln!(o, "SOURCE {}", esc(tm.source()));
    let _ = writeln!(o, "DATE {}", tm.date_created());
    let _ = writeln!(o, "PRIVATE {}", u8::from(tm.is_private()));
}

static PANIC_MSG: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Harness error: the record stream would be wrong, so stop with exit 2 (same as the C++ drivers).
fn die(msg: &str) -> ! {
    eprintln!("difftest: {msg}");
    std::process::exit(2)
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        if let Ok(mut m) = PANIC_MSG.lock() {
            *m = format!("{info}").replace('\n', " | ");
        }
    }));
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: difftest <benc|json|metainfo|magnet> <file>...");
        std::process::exit(2);
    }
    let mode = args[1].as_str();
    // libtransmission logs to stdout; keep records on a private copy of fd 1 and send the rest to stderr
    use std::os::fd::AsFd as _;
    let rec_fd = std::io::stdout()
        .as_fd()
        .try_clone_to_owned()
        .unwrap_or_else(|e| die(&format!("cannot duplicate stdout: {e}")));
    // SAFETY: plain fd call at start-up, before any other thread touches the descriptors.
    if unsafe { libc::dup2(2, 1) } == -1 {
        die("cannot redirect stdout to stderr");
    }
    let mut out = std::fs::File::from(rec_fd);
    for path in &args[2..] {
        let name = std::path::Path::new(path)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let _ = writeln!(out, "== {name}");
        let _ = out.flush();
        let data = std::fs::read(path).unwrap_or_else(|e| die(&format!("cannot read {path}: {e}")));
        let mut rec = String::new();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match mode {
            "benc" => do_variant(false, &data, &mut rec),
            "json" => do_variant(true, &data, &mut rec),
            "metainfo" => do_metainfo(&data, &mut rec),
            "magnet" => do_magnet(&data, &mut rec),
            _ => rec.push_str("STATUS BADMODE\n"),
        }));
        if r.is_err() {
            let msg = PANIC_MSG.lock().map(|m| m.clone()).unwrap_or_default();
            rec = format!("STATUS PANIC\nPANICMSG {}\n", esc(msg.as_bytes()));
        }
        let _ = out.write_all(rec.as_bytes());
        let _ = writeln!(out, "END");
        let _ = out.flush();
    }
}
