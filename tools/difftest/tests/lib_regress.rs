//! Phase 4 U9a regression tests for the three Phase 3 behaviour fixes (tr_dht.020, remote.361, session.455)
//! and for the class-A findings of the replaced-library differential test (docs/phase4/U9a-replaced-libs.md).
//! Expected values come from the C++ reference (4.1.4) run on the same inputs by scripts/difftest-lib.sh.

#![recursion_limit = "1024"]

#[path = "../src/common.rs"]
mod common;
#[path = "../src/lib_dht.rs"]
mod dht;

use std::sync::Mutex;

static DHT_LOCK: Mutex<()> = Mutex::new(());

fn ping_list(s: &str) -> Vec<String> {
    let inner = s.split_once('[').unwrap().1.trim_end_matches(']');
    inner
        .split(',')
        .filter(|x| !x.is_empty())
        .map(str::to_string)
        .collect()
}

/// tr_dht.020: the `dht.bootstrap` port is read the way `std::istringstream >> uint16_t` reads it (libstdc++).
/// Each pair is (file content, nodes the C++ reference pinged first); the daemon may append resolver results after them.
#[test]
fn tr_dht_020_bootstrap_port_parse_matches_libstdcxx() {
    let _g = DHT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    <dyn libtransmission::session_thread::tr_session_thread>::tr_evthread_init();
    let table: &[(&str, &[&str])] = &[
        ("127.0.0.1 80\n", &["127.0.0.1:80"]),
        ("127.0.0.1\t81\n", &["127.0.0.1:81"]),
        ("  127.0.0.1   82\n", &["127.0.0.1:82"]),
        ("127.0.0.1 65535\n", &["127.0.0.1:65535"]),
        // deviation tr_dht.023 (BUG-43c): C++ 65536 pinged 127.0.0.1:65535; now skipped, see `skipped` below
        // deviation tr_dht.023 (BUG-43c): C++ overflow pinged 127.0.0.1:65535; now skipped, see `skipped` below
        ("127.0.0.1 -1\n", &["127.0.0.1:65535"]),
        ("127.0.0.1 -80\n", &["127.0.0.1:65456"]),
        ("127.0.0.1 -65535\n", &["127.0.0.1:1"]),
        // deviation tr_dht.023 (BUG-43c): C++ -65536 pinged 127.0.0.1:65535; now skipped, see `skipped` below
        ("127.0.0.1 +80\n", &["127.0.0.1:80"]),
        // deviation tr_dht.023 (BUG-43c): C++ "+" pinged 127.0.0.1:0; now skipped, see `skipped` below
        ("127.0.0.1 80abc\n", &["127.0.0.1:80"]),
        // deviation tr_dht.023 (BUG-43c): C++ "abc" pinged 127.0.0.1:0; now skipped, see `skipped` below
        ("127.0.0.1 0x50\n", &["127.0.0.1:0"]),
        ("127.0.0.1 8.5\n", &["127.0.0.1:8"]),
        ("127.0.0.1 1e3\n", &["127.0.0.1:1"]),
        ("127.0.0.1 80 90\n", &["127.0.0.1:80"]),
        // deviation tr_dht.023 (BUG-43c): C++ a missing port pinged 127.0.0.1:0; now skipped, see `skipped` below
        ("::1 -5\n", &["[::1]:65531"]),
        ("[::1] 5\n", &[]),
        ("\n# comment 5\n   \n", &[]),
        ("127.0.0.1 -32769\n", &["127.0.0.1:32767"]),
        (
            "127.0.0.1 80\r\n127.0.0.1 81\r\n",
            &["127.0.0.1:80", "127.0.0.1:81"],
        ),
    ];
    // deviation tr_dht.023 (BUG-43c): a missing, non-numeric or overflowing port skips the node, so nothing may come
    // from the file (the resolver defaults still follow, none of them on 127.0.0.1).
    let skipped: &[&str] = &[
        "127.0.0.1 65536\n",
        "127.0.0.1 99999999999999999999\n",
        "127.0.0.1 -65536\n",
        "127.0.0.1 +\n",
        "127.0.0.1 abc\n",
        "127.0.0.1\n",
    ];
    for (n, content) in skipped.iter().enumerate() {
        let got = ping_list(&dht::run(content.as_bytes(), 2000 + n));
        assert!(
            got.iter().all(|g| !g.starts_with("127.0.0.1:")),
            "bootstrap file {content:?}: pinged {got:?}, tr_dht.023 skips the node"
        );
    }
    for (n, (content, expected)) in table.iter().enumerate() {
        let got = ping_list(&dht::run(content.as_bytes(), 1000 + n));
        if expected.is_empty() {
            // Nothing may come from the file: a prefix match against an empty list would accept any output.
            assert!(
                got.iter()
                    .all(|g| !g.ends_with(":5") && !g.contains("[::1]")),
                "bootstrap file {content:?}: pinged {got:?}, C++ pinged nothing from it"
            );
            continue;
        }
        assert!(
            got.len() >= expected.len() && got[..expected.len()] == **expected,
            "bootstrap file {content:?}: pinged {got:?}, C++ pinged {expected:?}"
        );
    }
}

fn repo_file(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

/// remote.361: CURLOPT_HTTPAUTH gets the value of C's CURLAUTH_ANY, `~CURLAUTH_DIGEST_IE` as an unsigned long.
#[test]
fn remote_361_curlopt_httpauth_equals_curlauth_any() {
    let src = std::fs::read_to_string(repo_file("crates/utils/src/remote.rs")).unwrap();
    // RW-24: the curl crate's `Auth::auto(true)` sets CURLAUTH_ANY (curl-rust easy/handle.rs), so the call itself is the pinned expression.
    let line = src
        .lines()
        .find(|l| l.contains("curl.http_auth(") && !l.trim_start().starts_with("//"))
        .expect("the http_auth call in remote.rs");
    assert!(
        line.contains("curl.http_auth(Auth::new().auto(true))"),
        "the HTTP auth set in remote.rs is no longer Auth::auto(true) (CURLAUTH_ANY): {line}"
    );
    let rust_value = !(1i64 << 4);
    // The value of the macros in the libcurl headers of this image (skipped, with a note, when the header is absent).
    let candidates = [
        "/usr/include/curl/curl.h",
        "/usr/include/aarch64-linux-gnu/curl/curl.h",
        "/usr/include/x86_64-linux-gnu/curl/curl.h",
    ];
    let Some(header) = candidates
        .iter()
        .find_map(|p| std::fs::read_to_string(p).ok())
    else {
        eprintln!("note: no curl.h found; compared against the constant 0xffffffffffffffef only");
        assert_eq!(rust_value as u64, 0xffff_ffff_ffff_ffef);
        return;
    };
    let any = header
        .lines()
        .find(|l| l.starts_with("#define CURLAUTH_ANY"))
        .expect("CURLAUTH_ANY in curl.h");
    assert!(
        any.contains("(~CURLAUTH_DIGEST_IE)"),
        "CURLAUTH_ANY is no longer ~CURLAUTH_DIGEST_IE: {any}"
    );
    let ie = header
        .lines()
        .find(|l| l.starts_with("#define CURLAUTH_DIGEST_IE"))
        .expect("CURLAUTH_DIGEST_IE in curl.h");
    let shift: u32 = ie
        .rsplit("<<")
        .next()
        .unwrap()
        .trim()
        .trim_end_matches(')')
        .trim()
        .parse()
        .expect("shift in curl.h");
    let c_value: u64 = !(1u64 << shift); // unsigned long is 64 bits on the Linux targets
    assert_eq!(rust_value as u64, c_value);
}

/// session.455: QueueInterval and SaveInterval equal the values in upstream session.cc.
#[test]
fn session_455_intervals_equal_upstream() {
    let src = std::fs::read_to_string(repo_file("upstream/libtransmission/session.cc")).unwrap();
    let secs = |name: &str| -> i64 {
        let l = src
            .lines()
            .find(|l| l.starts_with(&format!("auto constexpr {name} = ")))
            .unwrap();
        l.split('=')
            .nth(1)
            .unwrap()
            .trim()
            .trim_end_matches(';')
            .trim_end_matches('s')
            .parse()
            .unwrap()
    };
    assert_eq!(
        libtransmission::session::QueueInterval.0,
        secs("QueueInterval") * 1000
    );
    assert_eq!(
        libtransmission::session::SaveInterval.0,
        secs("SaveInterval") * 1000
    );
    assert_eq!(libtransmission::session::QueueInterval.0, 1000);
    assert_eq!(libtransmission::session::SaveInterval.0, 360_000);
}

// ---- class-A findings of U9a, fixed in U9c (shim::fmt_locale_float NaN, shim::equal_range in tr_clientForId)

#[test]
fn tr_strpercent_nan_prints_like_fmt() {
    assert_eq!(libtransmission::utils::tr_strpercent(f64::NAN), b"nan");
    assert_eq!(libtransmission::utils::tr_strpercent(-f64::NAN), b"-nan");
}

#[test]
fn client_for_id_finds_bitlet_and_mainline() {
    let name = |id: &[u8; 20]| {
        let mut buf = [0u8; 128];
        libtransmission::clients::tr_clientForId_buf(&mut buf, *id);
        let end = buf.iter().position(|&c| c == 0).unwrap();
        String::from_utf8_lossy(&buf[..end]).into_owned()
    };
    // C++ 4.1.4: "BitLet 1.3.8.6" and "BitTorrent"
    assert_eq!(name(b"-WT1386-NCS)hSBS`rp8"), "BitLet 1.3.8.6");
    assert_eq!(name(b"Mi'Yv7pBxlL&\\,[;GD^p"), "BitTorrent");
}

/// B67 RS-16 review fix: a `tr_dht__PingAddr` whose stored family does not name its variant (safe code can build one)
/// is not parsed by the mock `ping_node` (no read past the 16-byte `sockaddr_in`); a matching one is recorded.
#[test]
fn ping_addr_with_mismatched_family_is_not_parsed() {
    use libtransmission::tr_dht::{tr_dht__API, tr_dht__PingAddr};
    let pinged = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut api = dht::MockDht {
        pinged: pinged.clone(),
    };
    // SAFETY: sockaddr_in is a plain C struct for which all-zero bytes are a valid value.
    let mut sin: tr_dht_sys::sockaddr_in = unsafe { std::mem::zeroed() };
    sin.sin_family = libc::AF_INET6 as _;
    assert!(!tr_dht__PingAddr::V4(&sin).family_matches());
    assert_eq!(api.ping_node(tr_dht__PingAddr::V4(&sin)), 0);
    assert!(pinged.borrow().is_empty());
    sin.sin_family = libc::AF_INET as _;
    sin.sin_port = 80u16.to_be();
    sin.sin_addr.s_addr = u32::from_ne_bytes([127, 0, 0, 1]);
    assert!(tr_dht__PingAddr::V4(&sin).family_matches());
    api.ping_node(tr_dht__PingAddr::V4(&sin));
    assert_eq!(*pinged.borrow(), vec!["127.0.0.1:80".to_string()]);
    // SAFETY: sockaddr_in6 is a plain C struct for which all-zero bytes are a valid value.
    let mut sin6: tr_dht_sys::sockaddr_in6 = unsafe { std::mem::zeroed() };
    sin6.sin6_family = libc::AF_INET as _;
    assert!(!tr_dht__PingAddr::V6(&sin6).family_matches());
    api.ping_node(tr_dht__PingAddr::V6(&sin6));
    assert_eq!(pinged.borrow().len(), 1);
}
