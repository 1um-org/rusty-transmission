//! Rust half of the peer-wire differential test (U9b). Prints one canonical record per input;
//! the C++ half (cpp/driver_peer.cc) prints the same format. Keep the two in step.
//! Usage: difftest-peer <compact|bitfield|clientid|mse|announce|scrape|msgs|handshake> <file>...

#![recursion_limit = "4096"]

use libtransmission::announcer_common::{tr_announce_response, tr_scrape_response};
use libtransmission::announcer_http::{
    tr_announcerParseHttpAnnounceResponse, tr_announcerParseHttpScrapeResponse,
};
use libtransmission::bitfield::tr_bitfield;
use libtransmission::clients::tr_clientForId;
use libtransmission::net::{tr_address, tr_port, tr_socket_address};
use libtransmission::peer_mgr::tr_pex;
use libtransmission::peer_mse::{Filter, DH};
use libtransmission::tr_macros::tr_sha1_digest_t;
use libtransmission::transmission::{tr_peer_from, TR_PEER_FROM_N_TYPES};
use std::fmt::Write as _;
use std::io::Write as _;

#[path = "difftest_peer/session_modes.rs"]
mod session_modes;

pub fn esc(b: &[u8]) -> String {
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

/// hex of `b`, or length and FNV-1a if it is longer than 2048 bytes (a peer can make a bitfield 512 MiB long)
pub fn hexcap(b: &[u8]) -> String {
    if b.len() <= 2048 {
        return hex(b);
    }
    let mut h: u64 = 14695981039346656037;
    for &c in b {
        h = (h ^ u64::from(c)).wrapping_mul(1099511628211);
    }
    format!("big:{}:{:016x}", b.len(), h)
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|c| format!("{c:02x}")).collect()
}

fn opt(v: Option<i64>) -> String {
    v.map_or_else(|| "-".to_string(), |x| x.to_string())
}

fn addr_str(a: &tr_address) -> String {
    if a.is_valid__2() {
        esc(&a.display_name__2())
    } else {
        "invalid".to_string()
    }
}

fn dump_socket_address(
    rec: &mut String,
    sa: &tr_socket_address,
    flags: u8,
    prev: Option<&tr_socket_address>,
) {
    let a = sa.address();
    let mut mapped = "-".to_string();
    if a.is_ipv6() {
        if let Some(m) = a.from_ipv4_mapped() {
            mapped = addr_str(&m);
        }
    }
    let mut vfp = String::new();
    for from in 0..TR_PEER_FROM_N_TYPES.0 {
        vfp.push(if sa.is_valid_for_peers(tr_peer_from(from)) {
            '1'
        } else {
            '0'
        });
    }
    let mut buf = [0u8; 40];
    let begin = buf.as_mut_ptr();
    // SAFETY: buf holds 40 bytes, more than the 18 that a compact socket address needs.
    let end = unsafe { sa.to_compact__2(begin) };
    // SAFETY: end points into buf, at or after begin.
    let n = unsafe { end.offset_from(begin) } as usize;
    let cmp = prev.map_or(0, |p| sa.compare(p));
    let _ = writeln!(
        rec,
        "PEX {} type={} port={} valid={} gu={} any={} flags={} vfp={} mapped={} cmp={} compact={}",
        esc(&sa.display_name__2()),
        a.r#type.0,
        sa.port().host(),
        i32::from(sa.is_valid()),
        i32::from(a.is_global_unicast()),
        i32::from(a.is_any()),
        flags,
        vfp,
        mapped,
        cmp.signum(),
        hex(&buf[..n])
    );
}

fn dump_pex_vec(rec: &mut String, v: &[tr_pex]) {
    let _ = writeln!(rec, "N {}", v.len());
    for (i, p) in v.iter().enumerate() {
        dump_socket_address(
            rec,
            &p.socket_address,
            p.flags,
            if i > 0 {
                Some(&v[i - 1].socket_address)
            } else {
                None
            },
        );
    }
}

fn do_compact(d: &[u8], rec: &mut String) {
    if d.len() < 3 {
        rec.push_str("STATUS SHORT\n");
        return;
    }
    let flags = d[0];
    let v6 = flags & 1 != 0;
    let with_f = flags & 2 != 0;
    let want = (usize::from(d[1]) << 8) | usize::from(d[2]);
    let clen = want.min(d.len() - 3);
    let compact = &d[3..3 + clen];
    let fbytes = &d[3 + clen..];
    rec.push_str("STATUS OK\n");
    let _ = writeln!(
        rec,
        "FAM {} CLEN {} FLEN {} WITHF {}",
        if v6 { 6 } else { 4 },
        compact.len(),
        fbytes.len(),
        i32::from(with_f)
    );
    let fptr = if with_f {
        fbytes.as_ptr()
    } else {
        std::ptr::null()
    };
    let cptr = compact.as_ptr() as *const std::ffi::c_void;
    let pex = if v6 {
        tr_pex::from_compact_ipv6(cptr, compact.len(), fptr, fbytes.len())
    } else {
        tr_pex::from_compact_ipv4(cptr, compact.len(), fptr, fbytes.len())
    };
    dump_pex_vec(rec, &pex);
    if v6 && compact.len() >= 16 {
        let (a, p) = tr_address::from_compact_ipv6(compact.as_ptr());
        // SAFETY: p was derived from compact.as_ptr() by from_compact_ipv6.
        let adv = unsafe { p.offset_from(compact.as_ptr()) };
        let _ = writeln!(rec, "ADDR6 {} adv={}", addr_str(&a), adv);
    }
    if !v6 && compact.len() >= 4 {
        let (a, p) = tr_address::from_compact_ipv4(compact.as_ptr());
        // SAFETY: p was derived from compact.as_ptr() by from_compact_ipv4.
        let adv = unsafe { p.offset_from(compact.as_ptr()) };
        let _ = writeln!(rec, "ADDR4 {} adv={}", addr_str(&a), adv);
    }
    if compact.len() >= 2 {
        let (port, p) = tr_port::from_compact(compact.as_ptr());
        // SAFETY: p was derived from compact.as_ptr() by from_compact.
        let adv = unsafe { p.offset_from(compact.as_ptr()) };
        let _ = writeln!(rec, "PORT {} adv={}", port.host(), adv);
    }
}

struct Reader<'a> {
    d: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn eof(&self) -> bool {
        self.pos >= self.d.len()
    }
    fn u8(&mut self) -> u8 {
        if self.pos < self.d.len() {
            self.pos += 1;
            self.d[self.pos - 1]
        } else {
            0
        }
    }
    fn u16(&mut self) -> u16 {
        let hi = self.u8();
        (u16::from(hi) << 8) | u16::from(self.u8())
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        let mut ret = Vec::new();
        let mut i = 0;
        while i < n && !self.eof() {
            ret.push(self.u8());
            i += 1;
        }
        ret
    }
}

fn dump_bf(rec: &mut String, tag: &str, bf: &tr_bitfield) {
    let n = bf.size();
    let raw = bf.raw();
    let _ = write!(
        rec,
        "{} size={} count={} all={} none={} valid={} empty={} pct={:08x} raw={}",
        tag,
        n,
        bf.count(),
        i32::from(bf.has_all()),
        i32::from(bf.has_none()),
        i32::from(bf.is_valid()),
        i32::from(bf.empty()),
        bf.percent().to_bits(),
        hexcap(&raw)
    );
    let mut tests = String::new();
    for i in [0, 1, 7, 8, n / 2, n.saturating_sub(1), n, n + 1, n + 9] {
        tests.push(if bf.test(i) { '1' } else { '0' });
    }
    let _ = write!(rec, " tests={tests}");
    if n > 1 {
        let _ = write!(
            rec,
            " c={},{},{}",
            bf.count__2(0, n),
            bf.count__2(n / 2, n),
            bf.count__2(0, n / 2 + 1)
        );
    }
    rec.push('\n');
}

fn do_bitfield(d: &[u8], rec: &mut String) {
    let mut r = Reader { d, pos: 0 };
    let n = usize::from(r.u16());
    let mut bf = tr_bitfield::new(n);
    rec.push_str("STATUS OK\n");
    dump_bf(rec, "INIT", &bf);
    let mut step = 0;
    while !r.eof() && step < 64 {
        step += 1;
        let op = r.u8() % 11;
        match op {
            0 => {
                let i = usize::from(r.u16()) % (n + 16);
                bf.set(i, true);
                let _ = writeln!(rec, "OP set {i}");
            }
            1 => {
                let i = usize::from(r.u16()) % (n + 16);
                bf.unset(i);
                let _ = writeln!(rec, "OP unset {i}");
            }
            2 | 3 => {
                let mut b = usize::from(r.u16()) % (n + 9);
                let mut e = usize::from(r.u16()) % (n + 9);
                if b > e {
                    std::mem::swap(&mut b, &mut e);
                }
                bf.set_span(b, e, op == 2);
                let _ = writeln!(rec, "OP span {} {} {}", b, e, i32::from(op == 2));
            }
            4 => {
                bf.set_has_all();
                rec.push_str("OP has_all\n");
            }
            5 => {
                bf.set_has_none();
                rec.push_str("OP has_none\n");
            }
            6 => {
                let len = usize::from(r.u8()) % 40;
                let raw = r.bytes(len);
                bf.set_raw(raw.as_ptr(), raw.len());
                let _ = writeln!(rec, "OP raw {}", raw.len());
            }
            7 => {
                let len = usize::from(r.u8()) % 40;
                let raw = r.bytes(len);
                let bools: Vec<bool> = raw.iter().map(|c| c & 1 != 0).collect();
                bf.set_from_bools(bools.as_ptr(), bools.len());
                let _ = writeln!(rec, "OP bools {}", bools.len());
            }
            _ => {
                let mut other = tr_bitfield::new(n);
                let sub = r.u8() % 4;
                if sub == 0 {
                    other.set_has_all();
                } else if sub == 1 {
                    other.set_has_none();
                } else {
                    let len = usize::from(r.u8()) % 40;
                    let raw = r.bytes(len);
                    other.set_raw(raw.as_ptr(), raw.len());
                }
                if op == 8 {
                    bf.operator_bitor_assign(&other);
                    rec.push_str("OP or\n");
                } else if op == 9 {
                    bf.operator_bitand_assign(&other);
                    rec.push_str("OP and\n");
                } else {
                    let _ = writeln!(rec, "OP intersects {}", i32::from(bf.intersects(&other)));
                }
                dump_bf(rec, "OTHER", &other);
            }
        }
        dump_bf(rec, "ST", &bf);
    }
}

fn do_clientid(d: &[u8], rec: &mut String) {
    let mut id = [0u8; 20];
    for (i, c) in id.iter_mut().enumerate() {
        if i < d.len() {
            *c = d[i];
        }
    }
    let mut buf = [0u8; 128];
    tr_clientForId(buf.as_mut_ptr() as *mut std::ffi::c_char, buf.len(), id);
    rec.push_str("STATUS OK\n");
    let cstr = |b: &[u8]| esc(&b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())]);
    let _ = writeln!(rec, "NAME {}", cstr(&buf));
    let mut small = [0u8; 9];
    tr_clientForId(small.as_mut_ptr() as *mut std::ffi::c_char, small.len(), id);
    let _ = writeln!(rec, "SMALL {}", cstr(&small));
}

fn do_mse(d_in: &[u8], rec: &mut String) {
    let mut d = d_in.to_vec();
    if d.len() < 136 {
        d.resize(136, 0);
    }
    let mut privk = [0u8; 20];
    privk.copy_from_slice(&d[..20]);
    let mut peer = [0u8; 96];
    peer.copy_from_slice(&d[20..116]);
    let mut ih: tr_sha1_digest_t = [0u8; 20];
    ih.copy_from_slice(&d[116..136]);
    let data = &d[136..];
    rec.push_str("STATUS OK\n");
    let mut dh = DH::new(&privk);
    let publ = dh.publicKey();
    let _ = writeln!(rec, "PUB {}", hex(&publ));
    dh.setPeerPublicKey(&peer);
    let _ = writeln!(rec, "SECRET {}", hex(dh.secret()));
    for incoming in 0..2 {
        let mut f = Filter::new();
        f.encrypt_init(incoming != 0, &dh, &ih);
        f.decrypt_init(incoming != 0, &dh, &ih);
        let mut enc = vec![0u8; data.len()];
        let mut dec = vec![0u8; data.len()];
        f.encrypt(data.as_ptr(), data.len(), enc.as_mut_ptr());
        f.decrypt(data.as_ptr(), data.len(), dec.as_mut_ptr());
        let mut enc2 = vec![0u8; data.len()];
        f.encrypt(data.as_ptr(), data.len(), enc2.as_mut_ptr());
        let _ = writeln!(
            rec,
            "ENC{incoming} {}\nDEC{incoming} {}\nENC{incoming}2 {}",
            hex(&enc),
            hex(&dec),
            hex(&enc2)
        );
    }
}

fn do_announce(d: &[u8], rec: &mut String) {
    let mut resp = tr_announce_response::new();
    resp.info_hash = libtransmission::crypto_utils::tr_sha1::digest((b"announce-test".as_slice(),));
    tr_announcerParseHttpAnnounceResponse(&mut resp, d, b"log");
    rec.push_str("STATUS OK\n");
    let _ = writeln!(
        rec,
        "CONNECT {} TIMEOUT {} INTERVAL {} MININT {} SEEDERS {} LEECHERS {} DOWNLOADS {}",
        i32::from(resp.did_connect),
        i32::from(resp.did_timeout),
        resp.interval,
        resp.min_interval,
        opt(resp.seeders),
        opt(resp.leechers),
        opt(resp.downloads)
    );
    let _ = writeln!(
        rec,
        "ERR {}\nWARN {}\nTID {}",
        esc(&resp.errmsg),
        esc(&resp.warning),
        esc(&resp.tracker_id)
    );
    let _ = writeln!(
        rec,
        "EXTIP {}",
        resp.external_ip
            .as_ref()
            .map_or_else(|| "-".to_string(), addr_str)
    );
    rec.push_str("V4\n");
    dump_pex_vec(rec, &resp.pex);
    rec.push_str("V6\n");
    dump_pex_vec(rec, &resp.pex6);
}

fn do_scrape(d: &[u8], rec: &mut String) {
    use libtransmission::crypto_utils::tr_sha1;
    let mut resp = tr_scrape_response::new();
    resp.row_count = 3;
    resp.rows[0].info_hash = tr_sha1::digest((b"a".as_slice(),));
    resp.rows[1].info_hash = tr_sha1::digest((b"b".as_slice(),));
    resp.rows[2].info_hash = tr_sha1::digest((b"c".as_slice(),));
    tr_announcerParseHttpScrapeResponse(&mut resp, d, b"log");
    rec.push_str("STATUS OK\n");
    let _ = writeln!(
        rec,
        "CONNECT {} TIMEOUT {} ROWS {} MININT {} ERR {}",
        i32::from(resp.did_connect),
        i32::from(resp.did_timeout),
        resp.row_count,
        resp.min_request_interval,
        esc(&resp.errmsg)
    );
    for (i, r) in resp.rows.iter().take(5).enumerate() {
        let _ = writeln!(
            rec,
            "ROW {} seeders={} leechers={} downloads={} downloaders={}",
            i,
            opt(r.seeders),
            opt(r.leechers),
            opt(r.downloads),
            opt(r.downloaders)
        );
    }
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
        eprintln!(
            "usage: difftest-peer <compact|bitfield|clientid|mse|announce|scrape|msgs|handshake> <file>..."
        );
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
    *session_modes::REC_FILE
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = out.try_clone().ok();
    let session_mode = mode == "msgs" || mode == "handshake";
    let mut sess = if session_mode {
        Some(session_modes::Session::setup())
    } else {
        None
    };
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
            "compact" => do_compact(&data, &mut rec),
            "bitfield" => do_bitfield(&data, &mut rec),
            "clientid" => do_clientid(&data, &mut rec),
            "mse" => do_mse(&data, &mut rec),
            "announce" => do_announce(&data, &mut rec),
            "scrape" => do_scrape(&data, &mut rec),
            "msgs" => session_modes::do_msgs(sess.as_mut().unwrap(), &data, &mut rec),
            "handshake" => session_modes::do_handshake(sess.as_mut().unwrap(), &data, &mut rec),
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
    if let Some(s) = sess {
        s.teardown();
    }
}
