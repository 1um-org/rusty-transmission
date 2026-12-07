//! Hardening regression tests F-01..F-06 for `tr-codec`.
#![forbid(unsafe_code)]

#[path = "hardening_codec/bench_budget.rs"]
mod bench_budget;
#[path = "hardening_codec/memleak_metainfo.rs"]
mod memleak_metainfo;
#[path = "hardening_codec/resume_compat.rs"]
mod resume_compat;

use tr_codec::bitfield::Bitfield;
use tr_codec::metainfo::{MAX_ANNOUNCE_ENTRIES, parse_torrent};
use tr_codec::settings_schema::{SettingsSchema, normalize_setting_value};
use tr_codec::url::Url;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// 10 TiB of 16 MiB pieces.
const PIECES_10_TIB: usize = 655_360;

#[test]
fn f01_has_all_and_has_none_release_flags() -> TestResult {
    let mut bf = Bitfield::new(PIECES_10_TIB);
    for i in (0..PIECES_10_TIB).step_by(3) {
        bf.set(i, true);
    }
    let sparse_len = bf.raw().len();
    assert_eq!(sparse_len, PIECES_10_TIB.div_ceil(8));
    assert!(bf.raw_slice().is_some());
    assert!(bf.is_valid());

    bf.set_has_all();
    assert!(bf.has_all() && !bf.has_none());
    assert!(bf.raw_slice().is_none());
    assert_eq!(bf.count(), PIECES_10_TIB);
    assert!(bf.is_valid());
    assert!(bf.test(PIECES_10_TIB - 1));
    assert_eq!(bf.count_range(0, PIECES_10_TIB), PIECES_10_TIB);

    for i in (0..PIECES_10_TIB).step_by(5) {
        bf.set(i, false);
    }
    assert!(!bf.has_all());
    assert!(bf.raw_slice().is_some());
    bf.set_has_none();
    assert!(bf.has_none() && !bf.has_all());
    assert!(bf.raw_slice().is_none());
    assert_eq!(bf.count(), 0);
    assert!(bf.is_valid());
    assert!(!bf.test(0));
    assert_eq!(bf.count_range(0, PIECES_10_TIB), 0);
    Ok(())
}

#[test]
fn f01_bitfield_with_ten_million_pieces() {
    let mut bf = Bitfield::new(10_485_760);
    bf.set(10_485_759, true);
    assert!(bf.raw_slice().is_some());
    bf.set_has_all();
    assert!(bf.raw_slice().is_none());
    assert_eq!(bf.count(), 10_485_760);
    bf.set(0, false);
    assert!(bf.raw_slice().is_some());
    bf.set_has_none();
    assert!(bf.raw_slice().is_none());
    assert_eq!(bf.count(), 0);
}

fn torrent_bytes(piece_length: &str, announce: &str) -> Vec<u8> {
    format!(
        "d{announce}4:infod6:lengthi10e4:name1:a12:piece lengthi{piece_length}e6:pieces20:aaaaaaaaaaaaaaaaaaaaee"
    )
    .into_bytes()
}

#[test]
fn f02_piece_length_above_u32_max_is_error() {
    for len in ["4294967296", "8589934592", "9223372036854775807"] {
        let res = parse_torrent(&torrent_bytes(len, ""));
        assert!(res.is_err(), "piece length {len} must be rejected");
    }
    assert!(parse_torrent(&torrent_bytes("16384", "")).is_ok());
}

fn announce_list(tiers: &[Vec<String>]) -> String {
    let mut s = String::from("13:announce-listl");
    for tier in tiers {
        s.push('l');
        for url in tier {
            s.push_str(&format!("{}:{url}", url.len()));
        }
        s.push('e');
    }
    s.push('e');
    s
}

#[test]
fn f03_announce_list_caps_at_256() -> TestResult {
    let tiers: Vec<Vec<String>> = (0..(MAX_ANNOUNCE_ENTRIES + 100))
        .map(|i| vec![format!("https://t{i}.example.com/announce")])
        .collect();
    let meta = parse_torrent(&torrent_bytes("16384", &announce_list(&tiers)))?;
    assert!(meta.announce_list.len() <= 256);
    assert_eq!(meta.announce_list.len(), MAX_ANNOUNCE_ENTRIES);
    Ok(())
}

#[test]
fn f03_announce_list_deduplicates() -> TestResult {
    let urls: Vec<String> = (0..5)
        .map(|i| format!("https://d{i}.example.com/announce"))
        .collect();
    let doubled: Vec<String> = urls.iter().chain(urls.iter()).cloned().collect();
    let tiers = vec![doubled.clone(), doubled];
    let meta = parse_torrent(&torrent_bytes("16384", &announce_list(&tiers)))?;
    assert_eq!(meta.announce_list.len(), 5);
    Ok(())
}

#[test]
fn f07_url_strips_userinfo_and_lowercases_schemes() -> TestResult {
    let u = Url::parse_tracker("HTTP://user:s3cr3t@tracker.example.com:8080/announce")?;
    assert_eq!(
        (
            u.scheme.as_str(),
            u.host.as_str(),
            u.host_wo_brackets.as_str(),
            u.sitename.as_str(),
            u.port
        ),
        (
            "http",
            "tracker.example.com",
            "tracker.example.com",
            "example",
            8080
        )
    );
    let v6 = Url::parse("HTTPS://alice:pw@[2001:db8::1]:9443/p")?;
    assert_eq!(
        (
            v6.scheme.as_str(),
            v6.host.as_str(),
            v6.host_wo_brackets.as_str(),
            v6.port
        ),
        ("https", "[2001:db8::1]", "2001:db8::1", 9443)
    );
    let no_port = Url::parse("http://user:pw@e.com/a")?;
    assert_eq!((no_port.host.as_str(), no_port.port), ("e.com", 80));
    assert!(Url::parse("http://user:pw@/a").is_err());
    Ok(())
}

#[test]
fn f21_settings_schema_normalizes_dual_type_spellings() -> TestResult {
    use serde_json::json;

    let cases = [
        ("umask", json!(18), json!("022")),
        ("umask", json!(2), json!("002")),
        ("umask", json!(0), json!("000")),
        ("rpc-socket-mode", json!(488), json!("0750")),
        ("rpc_socket_mode", json!(448), json!("0700")),
        ("preallocation", json!("off"), json!(0)),
        ("preallocation", json!("sparse"), json!(1)),
        ("preallocation", json!("FULL"), json!(2)),
        ("message-level", json!("none"), json!(0)),
        ("message_level", json!("warning"), json!(3)),
        ("message-level", json!("debug"), json!(5)),
        ("message_level", json!("trace"), json!(6)),
        ("torrent-added-verify-mode", json!(0), json!("fast")),
        ("torrent_added_verify_mode", json!(1), json!("full")),
        ("peer-socket-tos", json!(16), json!("16")),
        ("peer_socket_diffserv", json!(0), json!("0")),
        ("preferred_transports", json!("utp"), json!(["utp"])),
        ("preferred_transports", json!(" TCP "), json!(["tcp"])),
        ("preferred_transports", json!(0), json!(["utp"])),
        ("preferred_transports", json!(1), json!(["tcp"])),
    ];
    for (key, mut val, expected) in cases {
        normalize_setting_value(key, &mut val);
        assert_eq!(val, expected, "key={key}");
    }
    // Out-of-range or invalid values remain untouched for downstream validation.
    for (key, bad) in [
        ("umask", json!(0o1000)),
        ("umask", json!(-1)),
        ("rpc-socket-mode", json!(0o10000)),
        ("preallocation", json!("bogus")),
        ("message_level", json!("loud")),
        ("torrent_added_verify_mode", json!(2)),
        ("peer_socket_diffserv", json!(256)),
        ("preferred_transports", json!("quic")),
        ("preferred_transports", json!(2)),
    ] {
        let mut val = bad.clone();
        normalize_setting_value(key, &mut val);
        assert_eq!(val, bad, "invalid value should stay untouched for {key}");
    }
    let schema = SettingsSchema::canonical();
    assert_eq!(
        schema.validate_env("preallocation", "full")?,
        ("preallocation", json!(2))
    );
    assert_eq!(
        schema.validate_env("message_level", "warn")?,
        ("message_level", json!(3))
    );
    assert_eq!(
        schema.validate_env("preferred_transports", "utp")?,
        ("preferred_transports", json!(["utp"]))
    );
    Ok(())
}
