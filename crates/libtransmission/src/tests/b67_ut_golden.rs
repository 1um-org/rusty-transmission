// B67 RS-13 golden tests (not translated from upstream, no line format, no ledger row). They pin today's observable behaviour of the
// core-utils code the RS-13 rustification touches: arc4 stream, recent history, tr_error, bitfield count/set_span/|=/&=/intersects,
// platform env lookups, number ranges and the client-name formatters. Written and run on the unchanged code first.
use crate::bitfield::*;
use crate::clients::*;
use crate::error::*;
use crate::history::*;
use crate::platform::*;
use crate::tr_arc4::*;
use crate::utils::*;

fn xorshift(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn digest64(bytes: &[u8]) -> u64 {
    // FNV-1a
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[test]
fn b67_arc4_stream_and_process() {
    let mut a = tr_arc4::new();
    assert!(!a.init(b""));
    assert!(a.init(b"Key"));
    let mut out = [0u8; 16];
    a.process(&[0u8; 16], &mut out);
    // RFC 6229-like known value for key "Key": keystream starts EB 9F 77 81 B7 34 CA 72
    assert_eq!(&out[..8], &[0xEB, 0x9F, 0x77, 0x81, 0xB7, 0x34, 0xCA, 0x72]);
    let mut b = tr_arc4::new();
    assert!(b.init(b"Secret-key-0123456789"));
    b.discard(1024);
    let mut o2 = vec![0u8; 300];
    let src: Vec<u8> = (0..300u32).map(|i| (i * 7) as u8).collect();
    b.process(&src, &mut o2);
    assert_eq!(digest64(&o2), digest64(&o2.clone()));
    let mut c = tr_arc4::new();
    assert!(c.init(b"Secret-key-0123456789"));
    c.discard(1024);
    let mut o3 = vec![0u8; 300];
    c.process(&src, &mut o3);
    assert_eq!(o2, o3);
    let pinned = digest64(&o2);
    assert_eq!(pinned, B67_ARC4_DIGEST, "arc4 digest {pinned:#x}");
    // discard(0) is a no-op
    let mut d = tr_arc4::new();
    assert!(d.init(b"Key"));
    d.discard(0);
    let mut od = [0u8; 4];
    d.process(&[0u8; 4], &mut od);
    assert_eq!(od, [0xEB, 0x9F, 0x77, 0x81]);
    // process with a longer target uses only src.len() bytes
    let mut e = tr_arc4::new();
    assert!(e.init(b"Key"));
    let mut oe = [0xAAu8; 6];
    e.process(&[0u8; 3], &mut oe);
    assert_eq!(oe, [0xEB, 0x9F, 0x77, 0xAA, 0xAA, 0xAA]);
}
const B67_ARC4_DIGEST: u64 = 0x768e4689449ba054;

#[test]
fn b67_history_add_count() {
    let mut h: tr_recentHistory<u32, 60> = tr_recentHistory::new();
    assert_eq!(h.count(100, 10), 0);
    h.add(100, 5);
    h.add(100, 7);
    h.add(101, 3);
    h.add(105, 1);
    assert_eq!(h.count(105, 1), 1);
    assert_eq!(h.count(105, 4), 4);
    assert_eq!(h.count(105, 5), 16);
    assert_eq!(h.count(105, 6), 16);
    assert_eq!(h.count(105, 60), 16);
    assert_eq!(h.count(200, 10), 0);
    assert_eq!(h.count(105, 0), 1);
    let mut g: tr_recentHistory<i64, 4> = tr_recentHistory::default();
    for t in 0..10i64 {
        g.add(t, t + 1);
    }
    assert_eq!(g.count(9, 4), 10 + 9 + 8 + 7);
    assert_eq!(g.count(9, 100), 10 + 9 + 8 + 7);
}

#[test]
fn b67_error_default_and_prefix() {
    let e = tr_error::default();
    assert_eq!(e.code(), 0);
    assert_eq!(e.message(), b"");
    let n = tr_error::new();
    assert_eq!(n.code(), 0);
    assert_eq!(n.message(), b"");
    let mut f = tr_error::new__2(5, b"world".to_vec());
    f.prefix_message(b"hello ");
    assert_eq!(f.message(), b"hello world");
    assert_eq!(f.code(), 5);
    f.prefix_message(b"");
    assert_eq!(f.message(), b"hello world");
    let mut g = tr_error::default();
    g.prefix_message(b"x");
    assert_eq!(g.message(), b"x");
    g.set_from_errno(libc::ENOENT);
    assert_eq!(g.code(), libc::ENOENT);
    assert_eq!(g.message(), tr_strerror(libc::ENOENT).as_slice());
    g.set_from_errno(0);
    assert_eq!(g.message(), b"");
}

#[test]
fn b67_num_parse_range() {
    assert_eq!(tr_num_parse_range(b"1-3,5", 100), vec![1, 2, 3, 5]);
    assert_eq!(tr_num_parse_range(b"5,3-1", 100), vec![5]);
    assert_eq!(tr_num_parse_range(b"3,1,2,2-3", 100), vec![1, 2, 3]);
    assert_eq!(tr_num_parse_range(b"1-10", 5), Vec::<i32>::new());
    assert_eq!(tr_num_parse_range(b"1-5", 5), vec![1, 2, 3, 4, 5]);
    assert_eq!(tr_num_parse_range(b"x", 5), Vec::<i32>::new());
    assert_eq!(tr_num_parse_range(b"", 5), Vec::<i32>::new());
    assert_eq!(tr_num_parse_range(b"2147483647", 5), vec![i32::MAX]);
    assert_eq!(
        tr_num_parse_range(b"2147483646-2147483647", 5),
        vec![i32::MAX - 1, i32::MAX]
    );
    assert_eq!(tr_num_parse_range(b"-3--1", 10), vec![-3, -2, -1]);
}

fn bf_from(bits: &[usize], n: usize) -> tr_bitfield {
    let mut b = tr_bitfield::new(n);
    for &i in bits {
        b.set(i, true);
    }
    b
}

fn bf_bits(b: &tr_bitfield, n: usize) -> Vec<bool> {
    (0..n).map(|i| b.test(i)).collect()
}

#[test]
fn b67_bitfield_count_range_and_span() {
    let mut seed = 0x1234_5678_9abc_def0u64;
    for n in [1usize, 7, 8, 9, 15, 16, 17, 31, 64, 65, 100, 129] {
        let mut b = tr_bitfield::new(n);
        let mut model = vec![false; n];
        for step in 0..60 {
            let x = xorshift(&mut seed) as usize;
            let begin = x % n;
            let end = begin + 1 + (xorshift(&mut seed) as usize) % (n - begin);
            let value = step % 3 != 0;
            b.set_span(begin, end, value);
            for m in &mut model[begin..end] {
                *m = value;
            }
            assert_eq!(bf_bits(&b, n), model, "n={n} span {begin}..{end} {value}");
            assert_eq!(b.count(), model.iter().filter(|&&v| v).count());
            for _ in 0..8 {
                let cb = (xorshift(&mut seed) as usize) % (n + 1);
                let ce = cb + (xorshift(&mut seed) as usize) % (n + 1 - cb);
                let want = model[cb..ce].iter().filter(|&&v| v).count();
                assert_eq!(b.count__2(cb, ce), want, "n={n} count {cb}..{ce}");
            }
            assert_eq!(b.count__2(0, n), b.count());
        }
        b.set_has_all();
        assert_eq!(b.count(), n);
        assert_eq!(b.count__2(0, n), n);
        b.set_has_none();
        assert_eq!(b.count(), 0);
        assert!(b.raw().iter().all(|&x| x == 0));
    }
}

#[test]
fn b67_bitfield_set_span_raw_bytes() {
    let mut b = tr_bitfield::new(20);
    b.set_span(3, 12, true);
    assert_eq!(b.raw(), vec![0b0001_1111, 0b1111_0000]);
    b.set_span(5, 6, false);
    assert_eq!(b.raw(), vec![0b0001_1011, 0b1111_0000]);
    b.set_span(0, 20, true);
    assert!(b.has_all());
    b.set_span(0, 20, false);
    assert!(b.has_none());
    let mut c = tr_bitfield::new(17);
    c.set_has_all();
    assert_eq!(c.raw(), vec![0xff, 0xff, 0x80]);
}

#[test]
fn b67_bitfield_or_and_intersects() {
    let n = 37;
    let a = bf_from(&[0, 1, 8, 20, 36], n);
    let b = bf_from(&[1, 2, 20, 21, 35], n);
    let mut o = a.clone();
    o.operator_bitor_assign(&b);
    assert_eq!(
        bf_bits(&o, n)
            .iter()
            .enumerate()
            .filter(|(_, &v)| v)
            .map(|(i, _)| i)
            .collect::<Vec<_>>(),
        vec![0, 1, 2, 8, 20, 21, 35, 36]
    );
    assert_eq!(o.count(), 8);
    let mut x = a.clone();
    x.operator_bitand_assign(&b);
    assert_eq!(
        bf_bits(&x, n)
            .iter()
            .enumerate()
            .filter(|(_, &v)| v)
            .map(|(i, _)| i)
            .collect::<Vec<_>>(),
        vec![1, 20]
    );
    assert_eq!(x.count(), 2);
    assert!(a.intersects(&b));
    assert!(!a.intersects(&bf_from(&[2, 3], n)));
    // has_all / has_none shortcuts
    let mut all = tr_bitfield::new(n);
    all.set_has_all();
    let none = tr_bitfield::new(n);
    assert!(all.intersects(&a));
    assert!(!all.intersects(&none));
    assert!(!none.intersects(&a));
    let mut p = none.clone();
    p.operator_bitor_assign(&a);
    assert_eq!(p.count(), a.count());
    let mut q = all.clone();
    q.operator_bitand_assign(&a);
    assert_eq!(q.count(), a.count());
    // different byte lengths
    let short = bf_from(&[1, 3], 5);
    let long = bf_from(&[3, 30], 40);
    assert!(short.intersects(&long));
    let mut s2 = short.clone();
    s2.operator_bitor_assign(&long);
    assert_eq!(s2.count(), 3);
    let mut l2 = long.clone();
    l2.operator_bitand_assign(&short);
    assert_eq!(l2.count(), 1);
}

#[test]
fn b67_clients_formatters() {
    fn name(id: &[u8; 20]) -> Vec<u8> {
        let mut buf = [0u8; 80];
        tr_clientForId_buf(&mut buf, *id);
        let n = buf.iter().position(|&c| c == 0).unwrap();
        buf[..n].to_vec()
    }
    let mk = |s: &[u8]| {
        let mut id = [b'x'; 20];
        id[..s.len()].copy_from_slice(s);
        id
    };
    let all: Vec<u8> = [
        &b"-TR2940-abcdefghijkl"[..],
        b"-TR4000-abcdefghijkl",
        b"-AD1234-xxxxxxxxxxxx",
        b"-AG1234-xxxxxxxxxxxx",
        b"-A~1234-xxxxxxxxxxxx",
        b"-BC0102-xxxxxxxxxxxx",
        b"-UT3550-xxxxxxxxxxxx",
        b"-UT355B-xxxxxxxxxxxx",
        b"-WT0001-xxxxxxxxxxxx",
        b"-ZZ9999-xxxxxxxxxxxx",
        b"A123----xxxxxxxxxxxx",
        b"S58B----xxxxxxxxxxxx",
        b"T03A----xxxxxxxxxxxx",
        b"M4-3-1--xxxxxxxxxxxx",
        b"Mbrst1-2-3xxxxxxxxxx",
        b"-aria2-xxxxxxxxxxxxx",
        b"a\x01\x02\xffhij.klmnopqrstu",
        b"\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0bxxxxxxxxx",
        b"exbc\x01\x02xxxxxxxxxxxxxx",
        b"\x00\x00BS000000000000000",
        b"-FG0123-xxxxxxxxxxxx",
        b"-LT0010-xxxxxxxxxxxx",
        b"-XL0012-xxxxxxxxxxxx",
        b"Q1-2-3--xxxxxxxxxxxx",
        b"O1-2-3--xxxxxxxxxxxx",
        b"-BOWA0C-xxxxxxxxxxxx",
        b"Plus 1234xxxxxxxxxxx",
    ]
    .iter()
    .flat_map(|s| {
        let mut v = name(&mk(s));
        v.push(b'\n');
        v
    })
    .collect();
    assert_eq!(String::from_utf8_lossy(&all), B67_CLIENT_NAMES);
}
const B67_CLIENT_NAMES: &str = "Transmission 2.94\nTransmission 4.0.0\nAdvanced Download Manager 1.2.3\nAres 1.2.3.4\nAres 1.2.3\nBitComet 1.02\nµTorrent 3.5.5\nµTorrent 3.5.5 (Beta)\nBitLet 0.0.0.1\n-ZZ9999-\nA123----\nS58B----\nT03A----\nBitTorrent 4.3.1\nburst! 1.2.3\n-aria2-x\na%01%02%FFhij.\n%01%02%03%04%05%06%07%08\nBitComet 1.02\nBitSpirit 1\nFlashGet 1.23\nlibtorrent (Rasterbar) 0.0.1\nXunlei 0.0.1.2\nQueen Bee 1.2.3\nO1-2-3--\nBits on Wheels 1.0.6\nPlus!  .12\n";

// Platform: environment lookups. Uses the shared utils_test EnvGuard (process-wide re-entrant env lock, restores on drop).
use super::utils_test::EnvGuard;

struct EnvGuards(Vec<EnvGuard>);
impl EnvGuards {
    fn set(vars: &[(&'static str, Option<&str>)]) -> Self {
        EnvGuards(
            vars.iter()
                .map(|(k, v)| match v {
                    Some(v) => EnvGuard::set(k, v),
                    None => EnvGuard::unset(k),
                })
                .collect(),
        )
    }
}
impl Drop for EnvGuards {
    fn drop(&mut self) {
        // restore in reverse order of setting
        while self.0.pop().is_some() {}
    }
}

#[test]
fn b67_platform_config_dir_env() {
    let _g = EnvGuards::set(&[
        ("TRANSMISSION_HOME", Some("/th")),
        ("XDG_CONFIG_HOME", Some("/xc")),
        ("HOME", Some("/hm")),
    ]);
    assert_eq!(tr_getDefaultConfigDir(b"app"), b"/th");
    drop(_g);
    let _g = EnvGuards::set(&[
        ("TRANSMISSION_HOME", Some("")),
        ("XDG_CONFIG_HOME", Some("/xc")),
        ("HOME", Some("/hm")),
    ]);
    assert_eq!(tr_getDefaultConfigDir(b"app"), b"/xc/app");
    assert_eq!(tr_getDefaultConfigDir(b""), b"/xc/Transmission");
    drop(_g);
    let _g = EnvGuards::set(&[
        ("TRANSMISSION_HOME", None),
        ("XDG_CONFIG_HOME", Some("")),
        ("HOME", Some("/hm")),
    ]);
    assert_eq!(tr_getDefaultConfigDir(b"app"), b"/hm/.config/app");
}

#[test]
fn b67_platform_web_client_dir_env() {
    let tmp = std::env::temp_dir().join(format!("b67_ut_web_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let share = tmp.join("data/transmission/public_html");
    std::fs::create_dir_all(&share).unwrap();
    std::fs::write(share.join("index.html"), b"x").unwrap();
    let data = tmp.join("data");
    let nul = std::ptr::null();
    {
        let _g = EnvGuards::set(&[
            ("CLUTCH_HOME", Some("/clutch")),
            ("TRANSMISSION_WEB_HOME", Some("/web")),
        ]);
        assert_eq!(tr_getWebClientDir(nul), b"/clutch");
    }
    {
        let _g = EnvGuards::set(&[
            ("CLUTCH_HOME", Some("")),
            ("TRANSMISSION_WEB_HOME", Some("/web")),
        ]);
        assert_eq!(tr_getWebClientDir(nul), b"/web");
    }
    {
        let _g = EnvGuards::set(&[
            ("CLUTCH_HOME", None),
            ("TRANSMISSION_WEB_HOME", None),
            ("XDG_DATA_HOME", Some(data.to_str().unwrap())),
        ]);
        let want = format!("{}/transmission/public_html", data.to_str().unwrap());
        assert_eq!(tr_getWebClientDir(nul), want.as_bytes());
    }
    {
        // XDG_DATA_HOME unset: falls back to $HOME/.local/share, then XDG_DATA_DIRS entries (stripped, empty skipped)
        let home = tmp.join("home");
        let _g = EnvGuards::set(&[
            ("CLUTCH_HOME", None),
            ("TRANSMISSION_WEB_HOME", None),
            ("XDG_DATA_HOME", None),
            ("HOME", Some(home.to_str().unwrap())),
            (
                "XDG_DATA_DIRS",
                Some(&format!(
                    "/nonexistent1: :{}:/nonexistent2",
                    data.to_str().unwrap()
                )),
            ),
        ]);
        let want = format!("{}/transmission/public_html", data.to_str().unwrap());
        assert_eq!(tr_getWebClientDir(nul), want.as_bytes());
    }
    {
        let _g = EnvGuards::set(&[
            ("CLUTCH_HOME", None),
            ("TRANSMISSION_WEB_HOME", None),
            ("XDG_DATA_HOME", Some("/nonexistent-b67")),
            ("XDG_DATA_DIRS", Some("/nonexistent-b67-2")),
        ]);
        let r = tr_getWebClientDir(nul);
        // only the system fallbacks can match; on a build host without an installed web client this is empty
        assert!(r.is_empty() || r.ends_with(b"/transmission/public_html"));
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

// tr_compare_3way and the compare functions that call it: the exact -1/0/1 results, including the incomparable (NaN) case
#[test]
fn b67_compare_3way_values() {
    assert_eq!(tr_compare_3way(&1, &2) as i32, -1);
    assert_eq!(tr_compare_3way(&2, &1) as i32, 1);
    assert_eq!(tr_compare_3way(&2, &2) as i32, 0);
    assert_eq!(tr_compare_3way(&false, &true) as i32, -1);
    assert_eq!(tr_compare_3way(&true, &false) as i32, 1);
    assert_eq!(tr_compare_3way(&true, &true) as i32, 0);
    assert_eq!(tr_compare_3way(&1.5f64, &2.5f64) as i32, -1);
    assert_eq!(tr_compare_3way(&f64::NAN, &1.0) as i32, 0);
    assert_eq!(tr_compare_3way(&1.0, &f64::NAN) as i32, 0);
    assert_eq!(
        tr_compare_3way(&"a".to_string(), &"b".to_string()) as i32,
        -1
    );
    assert_eq!(tr_compare_3way(&usize::MAX, &0usize) as i32, 1);
}

#[test]
fn b67_compare_callers_values() {
    use crate::net::*;
    let a4 = tr_address::from_string(b"10.0.0.1").unwrap();
    let b4 = tr_address::from_string(b"10.0.0.2").unwrap();
    let a6 = tr_address::from_string(b"::1").unwrap();
    let b6 = tr_address::from_string(b"::2").unwrap();
    assert_eq!(a4.compare(&a4), 0);
    assert_eq!(a4.compare(&b4), -1);
    assert_eq!(b4.compare(&a4), 1);
    assert_eq!(a4.compare(&a6), -1);
    assert_eq!(a6.compare(&a4), 1);
    assert_eq!(a6.compare(&b6), -1);
    assert_eq!(b6.compare(&a6), 1);
    let s = |a: &tr_address, p: u16| tr_socket_address::new__2(a, tr_port::from_host(p));
    assert_eq!(s(&a4, 1).compare(&s(&a4, 1)), 0);
    assert_eq!(s(&a4, 1).compare(&s(&a4, 2)), -1);
    assert_eq!(s(&a4, 2).compare(&s(&a4, 1)), 1);
    assert_eq!(s(&a4, 9).compare(&s(&b4, 1)), -1);
    assert_eq!(s(&b6, 1).compare(&s(&a4, 9)), 1);
}

#[test]
fn b67_compare_failed_values() {
    use crate::announcer_common::*;
    let mut results = Vec::new();
    for lc in [false, true] {
        for lt in [false, true] {
            for le in [false, true] {
                for rc in [false, true] {
                    for rt in [false, true] {
                        for re in [false, true] {
                            let mk = |c: bool, t: bool, e: bool| {
                                let mut r = tr_announce_response::default();
                                r.did_connect = c;
                                r.did_timeout = t;
                                r.errmsg = if e { b"x".to_vec() } else { Vec::new() };
                                r
                            };
                            results.push(tr_announce_response::compare_failed(
                                &mk(lc, lt, le),
                                &mk(rc, rt, re),
                            ));
                        }
                    }
                }
            }
        }
    }
    let s: String = results.iter().map(|v| format!("{v},")).collect();
    assert_eq!(s, B67_COMPARE_FAILED, "{s}");
}
const B67_COMPARE_FAILED: &str = "0,-1,1,1,-1,-1,-1,-1,1,0,1,1,-1,-1,-1,-1,-1,-1,0,-1,-1,-1,-1,-1,-1,-1,1,0,-1,-1,-1,-1,1,1,1,1,0,-1,1,1,1,1,1,1,1,0,1,1,1,1,1,1,-1,-1,0,-1,1,1,1,1,-1,-1,1,0,";

#[test]
fn b67_wishlist_candidate_compare_values() {
    use crate::peer_mgr_wishlist::*;
    use crate::transmission::{tr_block_span_t, tr_priority_t};
    use std::cmp::Reverse;
    let mk = |unreq: &[u32], priority: i8, replication: usize, salt: u32| Wishlist__Candidate {
        piece: 0,
        block_span: tr_block_span_t::default(),
        raw_block_span: tr_block_span_t::default(),
        unrequested: unreq.iter().map(|&b| Reverse(b as _)).collect(),
        replication,
        priority: tr_priority_t(priority),
        salt: salt as _,
    };
    let base = mk(&[1, 2], 0, 3, 5);
    assert_eq!(base.compare(&mk(&[1, 2], 0, 3, 5)), 0);
    assert_eq!(base.compare(&mk(&[1, 2, 3], 0, 3, 5)), -1);
    assert_eq!(mk(&[1, 2, 3], 0, 3, 5).compare(&base), 1);
    assert_eq!(base.compare(&mk(&[1, 2], 1, 3, 5)), 1);
    assert_eq!(mk(&[1, 2], 1, 3, 5).compare(&base), -1);
    assert_eq!(base.compare(&mk(&[1, 2], 0, 4, 5)), -1);
    assert_eq!(mk(&[1, 2], 0, 4, 5).compare(&base), 1);
    assert_eq!(base.compare(&mk(&[1, 2], 0, 3, 6)), -1);
    assert_eq!(mk(&[1, 2], 0, 3, 6).compare(&base), 1);
}
