//! Rust half of the replaced-library differential test (Phase 4 U9a). Reads one case per line and
//! prints "<line number>\t<record>"; the C++ half (cpp/driver_lib.cc) prints the same format.
//! Keep the two in step.
//! Usage: difftest-lib <mode> <casefile>
//! Modes: pct ratio values clients addr num range utf8 dh observable mime transports fpm dht, and `consts`
//! (no case file: prints the session.455 interval constants).

#![recursion_limit = "1024"]

use libtransmission::block_info::tr_block_info;
use libtransmission::clients::tr_clientForId_buf;
use libtransmission::file_piece_map::tr_file_piece_map;
use libtransmission::net::{tr_address, tr_socket_address};
use libtransmission::observable::SimpleObservable;
use libtransmission::peer_mse::DH;
use libtransmission::quark::TR_KEY_preferred_transports;
use libtransmission::session::tr_session__Settings;
use libtransmission::torrent_files::tr_torrent_files;
use libtransmission::utils::{
    tr_getRatio, tr_lib_init, tr_num_parse, tr_num_parse__2, tr_num_parse_range, tr_strpercent,
    tr_strratio, tr_strv_convert_utf8, tr_strv_replace_invalid, tr_truncd,
};
use libtransmission::values::{
    Memory, MemoryUnits, Speed, SpeedUnits, Storage, StorageUnits, Value__Number, Values__UnitsEnum,
};
use libtransmission::variant::{tr_variant, tr_variant__Map, tr_variant_serde};
use std::io::Write as _;

fn esc(b: &[u8]) -> String {
    let mut s = String::new();
    for &c in b {
        if c == b'\\' {
            s.push_str("\\\\");
        } else if (0x20..0x7f).contains(&c) {
            s.push(c as char);
        } else {
            s.push_str(&format!("\\x{c:02x}"));
        }
    }
    s
}

fn hex(b: &[u8]) -> String {
    if b.is_empty() {
        return "-".to_string();
    }
    b.iter().map(|c| format!("{c:02x}")).collect()
}

fn unhex(h: &str) -> Vec<u8> {
    if h == "-" {
        return Vec::new();
    }
    let b = h.as_bytes();
    if !b.len().is_multiple_of(2) {
        die(&format!("odd-length hex field: {h}"));
    }
    b.chunks(2)
        .map(
            |p| match (p[0] as char).to_digit(16).zip((p[1] as char).to_digit(16)) {
                Some((hi, lo)) => ((hi << 4) | lo) as u8,
                None => die(&format!("non-hex character in field: {h}")),
            },
        )
        .collect()
}

fn dbits(d: f64) -> String {
    format!("{:016x}", d.to_bits())
}

fn bitsd(h: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(h, 16).unwrap())
}

fn do_pct(a: &[&str]) -> String {
    let x = bitsd(a[0]);
    format!(
        "t0={} t1={} t2={} t3={} t8={} pct={} ratio={}",
        dbits(tr_truncd(x, 0)),
        dbits(tr_truncd(x, 1)),
        dbits(tr_truncd(x, 2)),
        dbits(tr_truncd(x, 3)),
        dbits(tr_truncd(x, 8)),
        esc(&tr_strpercent(x)),
        esc(&tr_strratio(x, b"None", b"Inf"))
    )
}

fn do_ratio(a: &[&str]) -> String {
    let num: u64 = a[0].parse().unwrap();
    let den: u64 = a[1].parse().unwrap();
    let r = tr_getRatio(num, den);
    format!("r={} s={}", dbits(r), esc(&tr_strratio(r, b"None", b"Inf")))
}

fn value_record<U: Values__UnitsEnum>(
    v: &libtransmission::values::Value<U>,
    unit_of: impl Fn(u8) -> U,
    buflen: usize,
) -> String {
    let mut buf = [0u8; 128];
    let s = v.to_string_into(&mut buf[..buflen]).to_vec();
    let mut ret = format!(
        "bq={} str={} full={} cnt=",
        v.base_quantity(),
        esc(&s),
        esc(&v.to_string__2())
    );
    for i in 0..5u8 {
        ret += &dbits(v.count(unit_of(i)));
        if i < 4 {
            ret.push(',');
        }
    }
    ret
}

fn values_all<N: Value__Number>(n: N, unit: u8, buflen: usize) -> String {
    let m = Memory::new__3(n, MemoryUnits::from_u8(unit));
    let s = Storage::new__3(n, StorageUnits::from_u8(unit));
    let p = Speed::new__3(n, SpeedUnits::from_u8(unit));
    format!(
        "mem{{{}}} sto{{{}}} spd{{{}}}",
        value_record(&m, MemoryUnits::from_u8, buflen),
        value_record(&s, StorageUnits::from_u8, buflen),
        value_record(&p, SpeedUnits::from_u8, buflen)
    )
}

fn do_values(a: &[&str]) -> String {
    let unit: u8 = a[2].parse().unwrap();
    let buflen: usize = a[3].parse().unwrap();
    match a[0] {
        "u" => {
            let q: u64 = a[1].parse().unwrap();
            let m = Memory::new__2(q, MemoryUnits::from_u8(unit));
            let s = Storage::new__2(q, StorageUnits::from_u8(unit));
            let p = Speed::new__2(q, SpeedUnits::from_u8(unit));
            format!(
                "mem{{{}}} sto{{{}}} spd{{{}}}",
                value_record(&m, MemoryUnits::from_u8, buflen),
                value_record(&s, StorageUnits::from_u8, buflen),
                value_record(&p, SpeedUnits::from_u8, buflen)
            )
        }
        "n" => values_all(a[1].parse::<i64>().unwrap(), unit, buflen),
        _ => values_all(bitsd(a[1]), unit, buflen),
    }
}

fn do_clients(a: &[&str]) -> String {
    let raw = unhex(a[0]);
    let mut id = [0u8; 20];
    let n = raw.len().min(20);
    id[..n].copy_from_slice(&raw[..n]);
    let buflen: usize = a[1].parse().unwrap();
    let mut buf = [0u8; 128];
    // The C API writes buflen bytes: clamp to size-1 (parity with driver_lib.cc), never past the buffer.
    let room = buflen.min(buf.len() - 1);
    tr_clientForId_buf(&mut buf[..room], id);
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    format!("name={}", esc(&buf[..end]))
}

fn do_addr(a: &[&str]) -> String {
    let raw = unhex(a[1]);
    match a[0] {
        "s" => {
            let addr = tr_address::from_string(&raw);
            let sa = tr_socket_address::from_string(&raw);
            format!(
                "addr={} sa={}",
                addr.map_or("none".to_string(), |x| esc(&x.display_name__2())),
                sa.map_or("none".to_string(), |x| esc(&x.display_name__2()))
            )
        }
        "c4" if raw.len() >= 6 => {
            let (sa, rest) = tr_socket_address::from_compact_ipv4(&raw).unwrap();
            format!(
                "sa={} used={}",
                esc(&sa.display_name__2()),
                raw.len() - rest.len()
            )
        }
        "c6" if raw.len() >= 18 => {
            let (sa, rest) = tr_socket_address::from_compact_ipv6(&raw).unwrap();
            format!(
                "sa={} used={}",
                esc(&sa.display_name__2()),
                raw.len() - rest.len()
            )
        }
        _ => "skip".to_string(),
    }
}

fn num_one<T: libtransmission::shim::CInt + std::fmt::Display>(
    name: &str,
    sv: &[u8],
    base: i32,
) -> String {
    let mut rem: &[u8] = &[];
    let v = tr_num_parse::<T>(sv, Some(&mut rem), base);
    match v {
        None => format!("{name}=none"),
        Some(v) => format!("{name}={v}@{}", sv.len() - rem.len()),
    }
}

fn do_num(a: &[&str]) -> String {
    let base: i32 = a[0].parse().unwrap();
    let raw = unhex(a[1]);
    let sv: &[u8] = &raw;
    let mut ret = [
        num_one::<i32>("i", sv, base),
        num_one::<i64>("l", sv, base),
        num_one::<i64>("ll", sv, base),
        num_one::<u32>("u", sv, base),
        num_one::<u64>("ul", sv, base),
        num_one::<u64>("ull", sv, base),
        num_one::<u16>("us", sv, base),
        num_one::<u8>("uc", sv, base),
        // C++ `char` is unsigned on aarch64 (the reference build) and prints through int
        num_one::<u8>("c", sv, base),
    ]
    .join(" ");
    let mut rem: &[u8] = &[];
    let d: Option<f64> = tr_num_parse__2::<f64>(sv, Some(&mut rem));
    ret += &format!(
        " f={}",
        d.map_or("none".to_string(), |d| format!(
            "{}@{}",
            dbits(d),
            sv.len() - rem.len()
        ))
    );
    let d2: Option<f64> = tr_num_parse__2::<f64>(sv, None);
    ret += &format!(" f2={}", d2.map_or("none".to_string(), dbits));
    ret
}

fn do_range(a: &[&str]) -> String {
    let raw = unhex(a[0]);
    let v = tr_num_parse_range(&raw, usize::MAX);
    let mut ret = format!("n={} [", v.len());
    for i in v {
        ret += &format!("{i},");
    }
    ret + "]"
}

fn do_utf8(a: &[&str]) -> String {
    let raw = unhex(a[0]);
    let mut ret = format!(
        "conv={} rep={}",
        hex(&tr_strv_convert_utf8(&raw)),
        hex(&tr_strv_replace_invalid(&raw, 0xFFFD))
    );
    for cp in [0x41u32, 0x7FF, 0xFFFD, 0x10FFFF, 0xD800, 0x110000] {
        ret += &format!(" r{cp}={}", hex(&tr_strv_replace_invalid(&raw, cp)));
    }
    ret
}

fn do_dh(a: &[&str]) -> String {
    let priv_ = unhex(a[0]);
    let peer = unhex(a[1]);
    let mut pk = [0u8; DH::PrivateKeySize];
    let n = priv_.len().min(pk.len());
    pk[..n].copy_from_slice(&priv_[..n]);
    let mut peer_key = [0u8; DH::KeySize];
    let n = peer.len().min(peer_key.len());
    peer_key[..n].copy_from_slice(&peer[..n]);
    let mut dh = DH::new(&pk);
    let public = dh.publicKey();
    dh.setPeerPublicKey(&peer_key);
    format!("pub={} secret={}", hex(&public), hex(dh.secret()))
}

fn do_observable(a: &[&str]) -> String {
    let mut obs = SimpleObservable::<(i32, Vec<u8>)>::new();
    let mut tags: Vec<Option<libtransmission::observable::ObserverTag>> = Vec::new();
    let log = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
    let mut counter = 0;
    for op in a {
        if *op == "o" {
            let idx = tags.len();
            let log = log.clone();
            tags.push(Some(obs.observe(Box::new(
                move |(v, s): (i32, Vec<u8>)| {
                    log.borrow_mut()
                        .push_str(&format!("{idx}:{v}{},", String::from_utf8_lossy(&s)));
                },
            ))));
        } else if *op == "e" {
            log.borrow_mut().push('|');
            counter += 1;
            obs.emit((counter, b"x".to_vec()));
        } else if let Some(n) = op.strip_prefix('r') {
            let idx: usize = n.parse().unwrap();
            if idx < tags.len() {
                tags[idx] = None;
            }
        }
    }
    tags.clear();
    let ret = log.borrow().clone();
    ret
}

fn do_mime(a: &[&str]) -> String {
    let mut files = tr_torrent_files::new();
    for tok in a {
        let (size, path) = tok.split_once(':').unwrap();
        files.add(&unhex(path), size.parse().unwrap());
    }
    format!("mime={}", esc(files.primary_mime_type()))
}

fn do_transports(a: &[&str]) -> String {
    tr_lib_init(); // registers the built-in converters (C++ does the same); without it every save is `[]`
    let raw = unhex(a[0]);
    let Some(parsed) = tr_variant_serde::json().parse(&raw) else {
        return "parse-error".to_string();
    };
    let mut map = tr_variant__Map::new__2(1);
    map.try_emplace(TR_KEY_preferred_transports, parsed);
    let mut settings = tr_session__Settings::new();
    settings.load(&tr_variant::new__2(map));
    let mut ret = "loaded=".to_string();
    for t in &settings.preferred_transports {
        ret += &format!("{},", t.0 as i32);
    }
    let saved = settings.save();
    let found = saved
        .iter()
        .find(|(k, _)| **k == TR_KEY_preferred_transports);
    ret += &format!(
        " saved={}",
        found.map_or("absent".to_string(), |(_, v)| esc(&tr_variant_serde::json(
        )
        .compact()
        .to_string(v)))
    );
    ret
}

fn do_fpm(a: &[&str]) -> String {
    let piece_size: u32 = a[0].parse().unwrap();
    let sizes: Vec<u64> = a[1..].iter().map(|x| x.parse().unwrap()).collect();
    let total: u64 = sizes.iter().sum();
    if total == 0 {
        return "skip".to_string();
    }
    let bi = tr_block_info::new__2(total, piece_size);
    let fpm = tr_file_piece_map::new__2(&bi, &sizes);
    let mut ret = format!("pieces={} files:", bi.piece_count());
    for i in 0..sizes.len() {
        let ps = fpm.piece_span_for_file(i);
        let bs = fpm.byte_span_for_file(i);
        ret += &format!(" {}-{}/{}-{}", ps.begin, ps.end, bs.begin, bs.end);
    }
    ret += " edge:";
    for p in 0..bi.piece_count() {
        let fs = fpm.file_span_for_piece(p);
        ret += &format!(
            "{}{}-{},",
            if fpm.is_edge_piece(p) { "E" } else { "." },
            fs.begin,
            fs.end
        );
    }
    ret += " off:";
    for off in [0, 1.min(total - 1), total / 2, total - 1] {
        let fo = fpm.file_offset(off);
        ret += &format!("{}+{},", fo.index, fo.offset);
    }
    ret
}

// --- dht: tr_dht.020, bootstrap file parsing seen through ping_node()

#[path = "../lib_dht.rs"]
mod dht;

fn do_dht(a: &[&str], lineno: usize) -> String {
    dht::run(&unhex(a[0]), lineno)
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
    if args.get(1).map(String::as_str) == Some("consts") {
        // session.455: the interval constants, in the format of cpp/consts_session.cc
        println!(
            "QueueInterval_ms={}\nSaveInterval_ms={}",
            libtransmission::session::QueueInterval.0,
            libtransmission::session::SaveInterval.0
        );
        return;
    }
    if args.len() < 3 {
        eprintln!("usage: difftest-lib <mode> <casefile>");
        std::process::exit(2);
    }
    let mode = args[1].as_str();
    // Rust's runtime re-opens a closed fd 1 as /dev/null before main, so a closed stdout would
    // silently drop every record (exit 0). Refuse that case (HK12-BUG-61 follow-up, A11-FU).
    if std::fs::read_link("/proc/self/fd/1").is_ok_and(|p| p == std::path::Path::new("/dev/null")) {
        die("stdout is /dev/null or was closed: records would be lost; redirect stdout to a file or pipe");
    }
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
    if mode == "dht" {
        <dyn libtransmission::session_thread::tr_session_thread>::tr_evthread_init();
    }
    let text = std::fs::read_to_string(&args[2])
        .unwrap_or_else(|e| die(&format!("cannot read {}: {e}", args[2])));
    for (i, line) in text.lines().enumerate() {
        let n = i + 1;
        let a: Vec<&str> = line.split_whitespace().collect();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match mode {
            "pct" => do_pct(&a),
            "ratio" => do_ratio(&a),
            "values" => do_values(&a),
            "clients" => do_clients(&a),
            "addr" => do_addr(&a),
            "num" => do_num(&a),
            "range" => do_range(&a),
            "utf8" => do_utf8(&a),
            "dh" => do_dh(&a),
            "observable" => do_observable(&a),
            "mime" => do_mime(&a),
            "transports" => do_transports(&a),
            "fpm" => do_fpm(&a),
            "dht" => do_dht(&a, n),
            _ => "BADMODE".to_string(),
        }));
        let rec = match r {
            Ok(s) => s,
            Err(_) => {
                let msg = PANIC_MSG.lock().map(|m| m.clone()).unwrap_or_default();
                format!("PANIC {}", esc(msg.as_bytes()))
            }
        };
        let _ = writeln!(out, "{n}\t{rec}");
        let _ = out.flush();
    }
}
