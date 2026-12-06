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
    assert!(bf.is_valid());

    bf.set_has_all();
    assert!(bf.has_all() && !bf.has_none());
    assert_eq!(bf.count(), PIECES_10_TIB);
    assert!(bf.is_valid());
    assert!(bf.test(PIECES_10_TIB - 1));
    assert_eq!(bf.count_range(0, PIECES_10_TIB), PIECES_10_TIB);

    for i in (0..PIECES_10_TIB).step_by(5) {
        bf.set(i, false);
    }
    assert!(!bf.has_all());
    bf.set_has_none();
    assert!(bf.has_none() && !bf.has_all());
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
    bf.set_has_all();
    assert_eq!(bf.count(), 10_485_760);
    bf.set_has_none();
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
