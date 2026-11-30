#![forbid(unsafe_code)]

use tr_codec::CodecError;
use tr_codec::blocklist::{Range, encode_v3, lookup, parse_text, parse_v3};
use tr_codec::ip::parse_ip;

// Mixed CIDR and PeerGuardian fixture from upstream blocklist-test.cc.
const UPSTREAM_RULES: &str = "\
10.5.6.7/8
Austin Law Firm:216.16.1.144-216.16.1.151
Sargent Controls and Aerospace:216.19.18.0-216.19.18.255
Corel Corporation:216.21.157.192-216.21.157.223
Fox Speed Channel:216.79.131.192-216.79.131.223
IPv6 example:2001:db8::-2001:db8:ffff:ffff:ffff:ffff:ffff:ffff
";

#[test]
fn upstream_text_fixture_lookup_and_updated_rule() -> Result<(), CodecError> {
    let ranges = parse_text(UPSTREAM_RULES);
    assert_eq!(ranges.len(), 6);
    for address in [
        "10.1.2.3",
        "216.16.1.144",
        "216.16.1.145",
        "216.16.1.146",
        "216.16.1.147",
        "216.16.1.148",
        "216.16.1.149",
        "216.16.1.150",
        "216.16.1.151",
        "2001:db8:dead:beef:dead:beef:dead:beef",
        "2001:db8:ffff:ffff:ffff:ffff:ffff:fffe",
    ] {
        assert!(lookup(&ranges, parse_ip(address)?), "{address}");
    }
    for address in [
        "0.0.0.1",
        "216.16.1.143",
        "216.16.1.152",
        "216.16.1.153",
        "217.0.0.1",
        "255.0.0.1",
        "fe80:1:1:1:1:1:1:1337",
        "2a05:d012:8b5:6501:b6d2:c4fb:b11:5181",
        "1::1",
        "ffff::ffff",
    ] {
        assert!(!lookup(&ranges, parse_ip(address)?), "{address}");
    }
    let updated = parse_text(&format!(
        "{UPSTREAM_RULES}Evilcorp:216.88.88.0-216.88.88.255\n"
    ));
    assert_eq!(updated.len(), 7);
    let added = parse_ip("216.88.88.255")?;
    assert!(lookup(&updated, added));
    assert!(!lookup(&ranges, added));
    assert!(parse_text("# nothing useful\n").is_empty());
    Ok(())
}

#[test]
fn text_dialects_merge_overlaps_in_sorted_family_order() -> Result<(), CodecError> {
    let rules = "\
2001:db8::1/126
reverse:10.0.0.9-10.0.0.5
10.0.0.4 - 10.0.0.7 , 1 , DAT
10.0.0.3/30
mixed:10.0.0.0-::1
10.0.0.0/33
";
    let ranges = parse_text(rules);
    let expected = [
        ("10.0.0.0", "10.0.0.3"),
        ("10.0.0.4", "10.0.0.9"),
        ("2001:db8::", "2001:db8::3"),
    ];
    assert_eq!(ranges.len(), expected.len());
    for (range, (first, second)) in ranges.iter().zip(expected) {
        assert_eq!(
            *range,
            Range {
                first: parse_ip(first)?,
                second: parse_ip(second)?,
            }
        );
    }
    assert!(!lookup(&ranges, parse_ip("10.0.0.10")?));
    assert!(!lookup(&ranges, parse_ip("2001:db8::4")?));
    Ok(())
}

#[test]
fn v3_binary_golden_encodes_both_address_families() -> Result<(), CodecError> {
    let bytes = b"-tr-blocklist-file-format-v3-\
\x00\0\0\0\x0a\0\0\x01\0\0\0\0\0\0\0\0\0\0\0\0\
\x00\0\0\0\x0a\0\0\x03\0\0\0\0\0\0\0\0\0\0\0\0\
\x01\0\0\0\x20\x01\x0d\xb8\0\0\0\0\0\0\0\0\0\0\0\x01\
\x01\0\0\0\x20\x01\x0d\xb8\0\0\0\0\0\0\0\0\0\0\0\x03";
    let ranges = parse_text("v4:10.0.0.1-10.0.0.3\nv6:2001:db8::1-2001:db8::3");
    assert_eq!(parse_v3(bytes)?, ranges);
    assert_eq!(encode_v3(&ranges), bytes);
    for tail in [b"".as_slice(), b"x", b"-tr-blocklist-file-format-v2-"] {
        assert!(parse_v3(tail).is_err());
    }
    assert!(parse_v3(&[bytes.as_slice(), b"\0"].concat()).is_err());
    Ok(())
}
