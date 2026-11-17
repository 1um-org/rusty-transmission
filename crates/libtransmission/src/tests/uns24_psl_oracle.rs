// UNS-24 tests (not translated from upstream; no line format, no ledger row): the own public-suffix lookup
// (safe port of libpsl's builtin-list path, fed the vendored public_suffix_list.dat) against the C libpsl kept
// linked through tr-libpsl-sys (dev-dependency) as the oracle.
use crate::web_utils::{psl_ace, psl_registrable_domain as rust_registrable, psl_to_lower};
use std::ffi::{c_char, CStr, CString};
use tr_libpsl_sys::*;

const LIST: &str = include_str!("../../../../upstream/third-party/libpsl/list/public_suffix_list.dat");

fn c_registrable(host: &[u8]) -> Option<usize> {
    let cut: Vec<u8> = host.iter().copied().take_while(|&c| c != 0).collect();
    let c = CString::new(cut).unwrap();
    // SAFETY: psl_builtin has no preconditions; c is a live NUL-terminated string for the call.
    let top: *const c_char = unsafe { tr_libpsl_sys::psl_registrable_domain(psl_builtin(), c.as_ptr()) };
    if top.is_null() {
        None
    } else {
        Some((top as usize) - (c.as_ptr() as usize))
    }
}

fn check(host: &[u8]) {
    assert_eq!(rust_registrable(host), c_registrable(host), "host {:?}", String::from_utf8_lossy(host));
}

/// (kind, rule) for every rule line: kind 0 plain, 1 wildcard (`*.x` gives x), 2 exception (`!x` gives x).
fn rules() -> Vec<(u8, String)> {
    let mut v = Vec::new();
    for line in LIST.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if let Some(r) = line.strip_prefix('!') {
            v.push((2, r.to_string()));
        } else if let Some(r) = line.strip_prefix("*.") {
            v.push((1, r.to_string()));
        } else if !line.starts_with('*') {
            v.push((0, line.to_string()));
        }
    }
    v
}

fn variants(base: &str, out: &mut Vec<String>) {
    out.push(base.to_string());
    for pre in ["a.", "a.b.", "www.", "x.y.z.", "a.b.c.d.e.f.g.h.", "."] {
        out.push(format!("{pre}{base}"));
    }
    out.push(format!("{base}."));
    out.push(base.to_ascii_uppercase());
    // every parent of the rule
    let mut rest = base;
    while let Some(i) = rest.find('.') {
        rest = &rest[i + 1..];
        out.push(rest.to_string());
        out.push(format!("sub.{rest}"));
    }
}

#[test]
fn psl_every_rule_wildcard_exception_and_punycode_form_matches_libpsl() {
    let rules = rules();
    assert!(rules.len() > 9000, "list parsed: {}", rules.len());
    assert!(rules.iter().any(|(k, _)| *k == 1) && rules.iter().any(|(k, _)| *k == 2));
    let mut non_ascii = 0;
    let mut n = 0usize;
    for (_, rule) in &rules {
        let mut spellings = vec![rule.clone()];
        if !rule.is_ascii() {
            non_ascii += 1;
            spellings.push(psl_ace(rule));
        }
        for sp in spellings {
            let mut hosts = Vec::new();
            variants(&sp, &mut hosts);
            for h in hosts {
                check(h.as_bytes());
                n += 1;
            }
        }
    }
    assert!(non_ascii > 300, "non-ASCII rules seen: {non_ascii}");
    assert!(n > 100_000);
}

#[test]
fn psl_known_forms_match_libpsl() {
    for h in [
        "", ".", "..", "a", "com", "co.uk", "www.example.co.uk", "example.com", "www.ck", "www.www.ck", "city.kobe.jp", "a.city.kobe.jp", "foo.kobe.jp",
        "a.b.kobe.jp", "xn--80ao21a", "xn--80ao21a.xn--80ao21a", "www.xn--mnchen-3ya.de", "example.xn--fiqs8s", "a.xn--fiqs8s", "forgot.his.name", "his.name",
        "a.b.c.d.e.f.g.h.i.j.k.example.co.uk", "A.B.EXAMPLE.CO.UK", "a..b.com", ".a.com", "a.com.", "example.blogspot.com", "x.example.s3.amazonaws.com",
        "localhost", "foo.bar.invalidtld", "127.0.0.1", "a.\u{4e2d}\u{56fd}", "\u{4e2d}\u{56fd}", "x.\u{65b0}\u{52a0}\u{5761}", "a\0b.example.com", "\u{ff}.example.com",
    ] {
        check(h.as_bytes());
    }
    check(b"\xff\xfe.example.co.uk");
    check(b"a.\xc3");
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }
}

#[test]
fn psl_random_hosts_match_libpsl() {
    let rules = rules();
    let mut pool: Vec<String> = ["a", "b", "www", "example", "EXAMPLE", "Co", "", "x-y", "0", "xn--", "_"].iter().map(|s| s.to_string()).collect();
    for (_, r) in rules.iter().step_by(7) {
        pool.extend(r.split('.').map(|s| s.to_string()));
    }
    let mut rng = Rng(24);
    for _ in 0..200_000 {
        let nl = 1 + rng.below(12);
        let host: Vec<String> = (0..nl).map(|_| pool[rng.below(pool.len())].clone()).collect();
        check(host.join(".").as_bytes());
    }
    // a whole rule from the list as the tail with random labels in front
    for _ in 0..100_000 {
        let (_, r) = &rules[rng.below(rules.len())];
        let nl = rng.below(4);
        let mut host: Vec<String> = (0..nl).map(|_| pool[rng.below(pool.len())].clone()).collect();
        host.push(r.clone());
        check(host.join(".").as_bytes());
    }
    // raw bytes
    for _ in 0..50_000 {
        let len = rng.below(24);
        let b: Vec<u8> = (0..len).map(|_| if rng.below(4) == 0 { b'.' } else { rng.next() as u8 }).collect();
        check(&b);
    }
}

#[test]
fn psl_lowercase_matches_psl_str_to_utf8lower() {
    let mut rng = Rng(25);
    let mut inputs: Vec<Vec<u8>> = vec![b"".to_vec(), b"WWW.Example.CO.UK".to_vec(), "\u{130}.EXAMPLE".as_bytes().to_vec(), b"a\0B".to_vec(), b"\xffA".to_vec()];
    for _ in 0..20_000 {
        let len = rng.below(16);
        inputs.push((0..len).map(|_| if rng.below(3) == 0 { b'A' + rng.below(26) as u8 } else { rng.next() as u8 % 130 }).collect());
    }
    for inp in inputs {
        let cut: Vec<u8> = inp.iter().copied().take_while(|&c| c != 0).collect();
        let c = CString::new(cut).unwrap();
        let mut lower: *mut c_char = std::ptr::null_mut();
        // SAFETY: c is NUL-terminated and live; lower is a valid out-pointer.
        let rc = unsafe { psl_str_to_utf8lower(c.as_ptr(), std::ptr::null(), std::ptr::null(), &mut lower) };
        let mine = psl_to_lower(&inp);
        if rc == psl_error_t::PSL_SUCCESS {
            // SAFETY: on success lower is a NUL-terminated string allocated by libpsl, freed once below.
            let theirs = unsafe { CStr::from_ptr(lower) }.to_bytes().to_vec();
            // SAFETY: lower was allocated by psl_str_to_utf8lower and is freed exactly once.
            unsafe { psl_free_string(lower) };
            assert_eq!(mine, Some(theirs), "{inp:?}");
        } else {
            assert_eq!(mine, None, "{inp:?}");
        }
    }
}

// Every prefix of every rule (ACE spelling), alone and behind one and two labels, and with a trailing dot:
// these are the keys on which libpsl's compiled DAFSA lookup can answer for a string that is no rule.
#[test]
fn psl_every_rule_prefix_matches_libpsl() {
    let mut n = 0usize;
    for (_, rule) in rules() {
        // ASCII (ACE) spelling only: a strict prefix of a non-ASCII UTF-8 rule ending inside the rule's non-ASCII text (e.g. the
        // Cyrillic letter that starts a longer TLD) is answered as a wildcard hit by libpsl's DAFSA. getSiteName never gets there,
        // because psl_str_to_utf8lower fails for non-ASCII hosts in this build and the host is returned unchanged.
        let sp = vec![psl_ace(&rule)];
        for r in sp {
            for (i, _) in r.char_indices().chain(std::iter::once((r.len(), ' '))) {
                if i == 0 {
                    continue;
                }
                let p = &r[..i];
                for h in [p.to_string(), format!("q.{p}"), format!("q.r.{p}"), format!("{p}.")] {
                    check(h.as_bytes());
                    n += 1;
                }
            }
        }
    }
    assert!(n > 300_000, "{n}");
}

// Every 1-3 character label over [a-z0-9-] behind one and two labels, and with a trailing dot.
#[test]
fn psl_every_short_tld_matches_libpsl() {
    let al: Vec<u8> = (b'a'..=b'z').chain(b'0'..=b'9').chain(*b"-").collect();
    let mut keys: Vec<String> = vec![String::new()];
    for &a in &al {
        keys.push((a as char).to_string());
        for &b in &al {
            keys.push(format!("{}{}", a as char, b as char));
            for &c in &al {
                keys.push(format!("{}{}{}", a as char, b as char, c as char));
            }
        }
    }
    for k in keys {
        for h in [format!("q.{k}"), format!("q.r.{k}"), format!("{k}.")] {
            check(h.as_bytes());
        }
    }
}
