use crate::CodecError;
use crate::bitfield::Bitfield;
use crate::geometry::{BlockInfo, FilePieceMap};
use crate::psl::{is_public_suffix, registrable_domain};
use crate::tzif::{LocalDateTime, LocalZone};
use crate::tzif_posix::PosixTz;
use crate::wildmat;

fn err_str(e: CodecError) -> String {
    e.to_string()
}

fn tzif_hdr(ver: u8, timecnt: u32, typecnt: u32, charcnt: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(44);
    out.extend_from_slice(b"TZif");
    out.push(ver);
    out.extend_from_slice(&[0u8; 15]);
    for n in [0u32, 0, 0, timecnt, typecnt, charcnt] {
        out.extend_from_slice(&n.to_be_bytes());
    }
    out
}

#[test]
fn bitfield_ops_and_guards() -> Result<(), String> {
    let mut empty = Bitfield::new(0);
    assert!(!empty.has_all() && !empty.has_none() && empty.is_empty());
    assert_eq!((empty.size(), empty.count()), (0, 0));
    empty.set_has_none();
    assert!(empty.has_none() && !empty.has_all());
    empty.set_has_all();
    assert!(empty.has_all() && !empty.has_none());

    let mut bf = Bitfield::new(10);
    assert!(bf.is_valid() && !bf.is_empty() && bf.size() == 10);
    assert!(bf.set_raw(&[0xff]).is_err());
    assert!(bf.set_raw(&[0b1010_0000, 0b0111_1111]).is_err());
    bf.set_raw(&[0b1010_0000, 0b0100_0000]).map_err(err_str)?;
    assert_eq!(bf.count(), 3);
    assert!(bf.test(0) && !bf.test(1) && bf.test(2) && bf.test(9));
    assert_eq!(
        bf.raw().get(..),
        Some([0b1010_0000u8, 0b0100_0000].as_slice())
    );

    assert!(bf.set_from_bools(&[true, false]).is_err());
    let mut bools = [false; 10];
    if let Some(half) = bools.get_mut(..5) {
        half.fill(true);
    }
    bf.set_from_bools(&bools).map_err(err_str)?;
    assert_eq!(bf.count(), 5);
    assert!((bf.percent() - 0.5).abs() < 1e-5);

    bf.set_has_all();
    assert!(bf.has_all() && !bf.has_none() && (bf.percent() - 1.0).abs() < 1e-5);
    bf.set_has_none();
    assert!(bf.has_none() && !bf.has_all() && (bf.percent() - 0.0).abs() < 1e-5);

    bf.set(1, true);
    bf.set(999, true);
    assert!(!bf.test(999));
    bf.unset(1);
    bf.set_span(2, 7, true);
    bf.unset_span(4, 6);
    bf.set_span(10, 5, true);
    assert_eq!(
        (bf.count(), bf.count_range(10, 5), bf.count_range(0, 1000)),
        (3, 0, 3)
    );

    let (mut a, mut b, mut c) = (Bitfield::new(10), Bitfield::new(10), Bitfield::new(10));
    a.set(0, true);
    a.set(3, true);
    b.set(3, true);
    b.set(8, true);
    c.set(1, true);
    assert!(a.intersects(&b));
    a |= &b;
    assert_eq!(a.count(), 3);
    a &= &b;
    assert_eq!(a.count(), 2);
    assert!(!a.test(0) && a.test(3) && a.test(8) && !a.intersects(&c));
    Ok(())
}

#[test]
fn geometry_block_info_and_file_map() -> Result<(), String> {
    let uninit = BlockInfo::new(100, 0).map_err(err_str)?;
    assert!(!uninit.is_initialized());
    assert_eq!((uninit.piece_count(), uninit.block_count()), (0, 0));
    assert!(BlockInfo::new(100_000, 8_192).is_err());

    let bi = BlockInfo::new(70_000, 32_768).map_err(err_str)?;
    assert_eq!(
        (
            bi.total_size(),
            bi.piece_size(),
            bi.piece_count(),
            bi.block_count()
        ),
        (70_000, 32_768, 3, 5)
    );
    assert_eq!((bi.piece_size_at(0), bi.piece_size_at(2)), (32_768, 4_464));
    assert_eq!((bi.block_size_at(0), bi.block_size_at(4)), (16_384, 4_464));

    let loc = bi.byte_loc(32_768);
    assert_eq!(
        (loc.piece, loc.piece_offset, loc.block, loc.block_offset),
        (1, 0, 2, 0)
    );
    assert_eq!(bi.block_loc(2), loc);
    assert_eq!(bi.block_last_loc(4).byte, 69_999);
    assert_eq!(bi.piece_loc(1, 100, 200).byte, 33_068);
    let (bs, ys) = (bi.block_span_for_piece(2), bi.byte_span_for_piece(2));
    assert_eq!((bs.begin, bs.end, ys.begin, ys.end), (4, 5, 65_536, 70_000));

    let sizes = [0u64, 32_768, 0, 37_232, 0];
    let fpm = FilePieceMap::from_file_sizes(&bi, &sizes).map_err(err_str)?;
    assert_eq!(fpm.file_offset(0), Some((1, 0)));
    assert_eq!(fpm.file_offset(32_768), Some((3, 0)));
    assert_eq!(fpm.file_offset(69_999), Some((3, 37_231)));
    assert_eq!(fpm.file_offset(70_000), None);
    let fspan = fpm.file_span_for_piece(1);
    let pspan = fpm.piece_span_for_file(3).ok_or("missing file 3 span")?;
    assert_eq!(
        (fspan.begin, fspan.end, pspan.begin, pspan.end),
        (2, 4, 1, 3)
    );
    Ok(())
}

#[test]
fn wildmat_and_psl() {
    assert!(wildmat::matches("abc", "abc") && !wildmat::matches("abc", "abd"));
    assert!(wildmat::matches("aXc", "a?c") && wildmat::matches("hello", "he**o"));
    assert!(wildmat::matches("a*c", "a\\*c") && !wildmat::matches("abc", "a\\*c"));
    assert!(wildmat::matches("a?c", "a\\?c") && wildmat::matches("a[c", "a\\[c"));
    assert!(wildmat::matches("b", "[abc]") && wildmat::matches("m", "[a-z]"));
    assert!(wildmat::matches("a", "[^0-9]") && !wildmat::matches("5", "[^0-9]"));
    assert!(!wildmat::matches("a", "[a") && !wildmat::matches("a", "a\\"));
    let long = format!("abc{}", "x".repeat(500));
    let stars = "*".repeat(500);
    assert!(!wildmat::matches(&long, "*a*b*c*d"));
    assert!(wildmat::matches("anything", &stars));
    assert!(!wildmat::matches(&long, &format!("{stars}z")));

    assert_eq!(registrable_domain("www.example.com"), Some("example.com"));
    assert_eq!(
        registrable_domain("www.example.co.uk"),
        Some("example.co.uk")
    );
    assert_eq!(
        registrable_domain("WWW.EXAMPLE.CO.UK"),
        Some("EXAMPLE.CO.UK")
    );
    assert_eq!(registrable_domain("com"), None);
    assert_eq!(registrable_domain(""), None);
    assert_eq!(registrable_domain(".example.com"), None);
    assert_eq!(
        registrable_domain("whoever.forgot.his.name"),
        Some("whoever.forgot.his.name")
    );
    assert_eq!(registrable_domain("forgot.his.name"), None);
    assert_eq!(registrable_domain("his.name"), Some("his.name"));
    assert_eq!(
        registrable_domain("myblog.blogspot.com"),
        Some("myblog.blogspot.com")
    );
    assert_eq!(registrable_domain("blogspot.com"), None);
    assert!(is_public_suffix("blogspot.com") && is_public_suffix("foo.ck"));
    assert_eq!(registrable_domain("foo.ck"), None);
    assert_eq!(registrable_domain("www.ck"), Some("www.ck"));
    assert_eq!(registrable_domain("sub.www.ck"), Some("www.ck"));
    assert!(!is_public_suffix("www.ck"));
    assert_eq!(
        registrable_domain("a.b.c.d.e.f.g.h.i.example.com"),
        Some("example.com")
    );
    assert_eq!(
        registrable_domain("1.2.3.4.5.6.7.8.9.forgot.his.name"),
        Some("9.forgot.his.name")
    );
}

#[test]
fn tzif_and_posix_zones() -> Result<(), String> {
    let utc = LocalZone::utc();
    assert_eq!(utc.format_log_ts(0, 7), "1970-01-01T00:00:00.007+0000");
    assert_eq!(utc.format_ctime(0), "Thu Jan 01 00:00:00 1970\n");
    let dt: LocalDateTime = utc.local_parts(0);
    assert_eq!(dt.weekday, 4);

    let est = LocalZone::from_posix_tz("EST5EDT,M3.2.0,M11.1.0").map_err(err_str)?;
    let (win, sum) = (1_705_320_000i64, 1_721_044_800i64);
    assert_eq!(est.format_log_ts(win, 0), "2024-01-15T07:00:00.000-0500");
    assert_eq!(est.format_log_ts(sum, 0), "2024-07-15T08:00:00.000-0400");
    let ist = PosixTz::parse("IST-5:30").map_err(err_str)?;
    assert_eq!(ist.offset_at(0), (19_800, false));
    let syd = PosixTz::parse("AEST-10AEDT,M10.1.0,M4.1.0/3").map_err(err_str)?;
    assert_eq!(
        (syd.offset_at(win), syd.offset_at(sum)),
        ((39_600, true), (36_000, false))
    );
    assert!(PosixTz::parse("").is_err());
    assert!(PosixTz::parse("EST5EDT").is_err());
    assert!(PosixTz::parse("EST5EDT,M13.1.0,M11.1.0").is_err());

    let mut blob = tzif_hdr(b'2', 0, 1, 4);
    blob.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    blob.extend_from_slice(b"UTC\0");
    blob.extend(tzif_hdr(b'2', 1, 2, 8));
    blob.extend_from_slice(&1_720_000_000i64.to_be_bytes());
    blob.push(1);
    blob.extend_from_slice(&(-18_000i32).to_be_bytes());
    blob.extend_from_slice(&[0, 0]);
    blob.extend_from_slice(&(-14_400i32).to_be_bytes());
    blob.extend_from_slice(&[1, 4]);
    blob.extend_from_slice(b"EST\0EDT\0");
    blob.extend_from_slice(b"\nEST5EDT,M3.2.0,M11.1.0\n");

    let zone = LocalZone::from_tzif(&blob).map_err(err_str)?;
    assert_eq!(zone.format_log_ts(0, 0), "1969-12-31T19:00:00.000-0500");
    assert_eq!(
        zone.format_log_ts(1_720_000_000, 0),
        "2024-07-03T05:46:40.000-0400"
    );
    assert_eq!(
        zone.format_log_ts(1_736_942_400, 0),
        "2025-01-15T07:00:00.000-0500"
    );
    let fallback = LocalZone::resolve(Some(":bad"), Some(b"bad-tzif"));
    assert_eq!(fallback.format_log_ts(0, 7), "1970-01-01T00:00:00.007+0000");
    Ok(())
}

#[test]
fn tracker_log_name_drops_path_tail_and_cleans_scheme() {
    let out =
        crate::url::tracker_log_name("https://u:p@t.test:8080/secretpasskey/announce?passkey=x");
    assert_eq!(out, "https://t.test:8080");
    assert!(!out.contains("secret") && !out.contains("passkey"));
    for (input, want) in [
        ("https://u:p/ass@t.test/k", "https://<redacted>"),
        ("https://user:p/a?ss@t.test/announce", "https://<redacted>"),
        ("https://t.test/a?k=1@secret", "https://t.test:443"),
        ("'https://t.test/a?k=1@secret", "https://t.test"),
        ("https://u:p@host/a@b", "https://host"),
        ("https://user:123@t.test/announce", "https://t.test"),
        ("'https://u:p@t.test/secret", "https://t.test"),
        ("https://u:p@[::1]:8080/a@b", "https://[::1]:8080"),
        ("https://[::1/a@b", "https://<redacted>"),
        ("123://t.test/secret", "<redacted-url>"),
        ("bad scheme://t.test/secret", "<redacted-url>"),
    ] {
        assert_eq!(crate::url::tracker_log_name(input), want, "{input}");
    }
}
