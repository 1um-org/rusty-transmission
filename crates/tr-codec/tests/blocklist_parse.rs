#![forbid(unsafe_code)]

use tr_codec::blocklist::{
    BIN_V3_PREFIX, Range, encode_v3, lookup, merge_ranges, parse_text, parse_text_bytes,
    parse_text_line, parse_text_line_bytes, parse_v3,
};
use tr_codec::gzip::{MAX_BLOCKLIST_BODY, decode_blocklist, decode_capped, encode};
use tr_codec::{CodecError, IpAddr};

fn v4(a: u8, b: u8, c: u8, d: u8) -> IpAddr {
    IpAddr::V4([a, b, c, d])
}

#[test]
fn v3_roundtrip_and_errors() {
    assert_eq!(
        parse_v3(b"short"),
        Err(CodecError::Truncated("blocklist v3 header"))
    );
    assert!(matches!(parse_v3(&[b'x'; 29]), Err(CodecError::Invalid(_))));
    let bad_len = [BIN_V3_PREFIX, &[0]].concat();
    assert!(matches!(parse_v3(&bad_len), Err(CodecError::Invalid(_))));
    let rs = [
        Range {
            first: v4(1, 2, 3, 4),
            second: v4(1, 2, 3, 9),
        },
        Range {
            first: IpAddr::V6([1; 16]),
            second: IpAddr::V6([2; 16]),
        },
    ];
    let mut bin = encode_v3(&rs);
    if let Some(p) = bin.get_mut(BIN_V3_PREFIX.len() + 1) {
        *p = 0xff;
    }
    assert_eq!(parse_v3(&bin), Ok(rs.to_vec()));
    if let Some(s) = bin.get_mut(BIN_V3_PREFIX.len()) {
        *s = 2;
    }
    assert!(matches!(parse_v3(&bin), Err(CodecError::Invalid(_))));
}

#[test]
fn text_merge_and_lookup() {
    assert_eq!(parse_text_line("10.0.0.1"), None);
    assert_eq!(parse_text_line("bad:10.0.0.1-::1"), None);
    assert_eq!(parse_text_line("10.0.0.1/33"), None);
    assert_eq!(
        parse_text_line("0.0.0.0/0"),
        Some(Range {
            first: v4(0, 0, 0, 0),
            second: v4(255, 255, 255, 255)
        })
    );
    assert_eq!(
        parse_text_line("::/0"),
        Some(Range {
            first: IpAddr::V6([0; 16]),
            second: IpAddr::V6([0xff; 16])
        })
    );
    let rs = parse_text(
        "# c\npg:10.0.0.10-10.0.0.5\n10.0.0.1 - 10.0.0.3 , 1 , e\n10.0.0.4 - 10.0.0.6 , 1 , s\n192.168.1.5/24\n2001:db8::/126\n",
    );
    assert_eq!(rs.len(), 4);
    assert!(
        lookup(&rs, v4(10, 0, 0, 3))
            && lookup(&rs, v4(10, 0, 0, 4))
            && lookup(&rs, v4(10, 0, 0, 10))
    );
    assert!(!lookup(&rs, v4(10, 0, 0, 11)) && lookup(&rs, v4(192, 168, 1, 255)));
    assert!(lookup(
        &rs,
        IpAddr::V6([0x20, 1, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3])
    ));
    assert!(!lookup(
        &rs,
        IpAddr::V6([0x20, 1, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4])
    ));
}

#[test]
fn merge_ranges_compacts_capacity() {
    let mut ranges: Vec<Range> = (0u32..10_000)
        .map(|i| Range {
            first: IpAddr::V4((0x0a00_0000 + i).to_be_bytes()),
            second: IpAddr::V4((0x0a00_0000 + i + 2).to_be_bytes()),
        })
        .collect();
    merge_ranges(&mut ranges);
    assert_eq!(
        ranges,
        vec![Range {
            first: IpAddr::V4(0x0a00_0000u32.to_be_bytes()),
            second: IpAddr::V4((0x0a00_0000u32 + 10_001).to_be_bytes()),
        }]
    );
    assert!(ranges.capacity() < 128);
}

#[test]
fn peerguardian_colons_comments_emule_zero_pad_and_latin1() {
    assert_eq!(
        parse_text_line("# disabled:192.168.1.1-192.168.1.255"),
        None
    );
    assert_eq!(parse_text_line("   # indented:10.0.0.1-10.0.0.2"), None);

    assert_eq!(
        parse_text_line("US:Org:Sub-Unit:1.2.3.4-1.2.3.5"),
        Some(Range {
            first: v4(1, 2, 3, 4),
            second: v4(1, 2, 3, 5),
        })
    );
    assert_eq!(
        parse_text_line("US:Org:2001:db8::1-2001:db8::2"),
        Some(Range {
            first: IpAddr::V6([0x20, 1, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]),
            second: IpAddr::V6([0x20, 1, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2]),
        })
    );
    assert_eq!(
        parse_text_line("a:b:c:::1-::2"),
        Some(Range {
            first: IpAddr::V6([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]),
            second: IpAddr::V6([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2]),
        })
    );

    assert_eq!(
        parse_text_line("001.002.003.000 - 001.002.003.255 , 000 , Zero Padded"),
        Some(Range {
            first: v4(1, 2, 3, 0),
            second: v4(1, 2, 3, 255),
        })
    );
    assert_eq!(
        parse_text_line("000.000.000.001-000.000.000.002,000,Compact"),
        Some(Range {
            first: v4(0, 0, 0, 1),
            second: v4(0, 0, 0, 2),
        })
    );
    assert_eq!(
        parse_text_line("0001.002.003.004 - 0001.002.003.005 , 000 , TooWide"),
        None
    );
    assert_eq!(
        parse_text_line("256.000.000.001 - 256.000.000.002 , 000 , OutOfRange"),
        None
    );
    // Strict leading-zero rejection still holds for PeerGuardian lines.
    assert_eq!(parse_text_line("lz:01.2.3.4-1.2.3.5"), None);

    // Latin-1 / ISO-8859-1 accented descriptions in both PeerGuardian and eMule DAT.
    let latin1_pg = b"Caf\xe9:US:10.20.30.1-10.20.30.2";
    assert_eq!(
        parse_text_line_bytes(latin1_pg),
        Some(Range {
            first: v4(10, 20, 30, 1),
            second: v4(10, 20, 30, 2),
        })
    );
    let latin1_dat = b"010.020.030.003 - 010.020.030.004 , 000 , M\xfcnchen";
    assert_eq!(
        parse_text_line_bytes(latin1_dat),
        Some(Range {
            first: v4(10, 20, 30, 3),
            second: v4(10, 20, 30, 4),
        })
    );
    let raw = [
        b"\xef\xbb\xbf# comment:9.9.9.9-9.9.9.10\r\n".as_slice(),
        latin1_pg,
        b"\r\n",
        latin1_dat,
        b"\n",
    ]
    .concat();
    let parsed = parse_text_bytes(&raw);
    assert_eq!(
        parsed,
        vec![
            Range {
                first: v4(10, 20, 30, 1),
                second: v4(10, 20, 30, 2),
            },
            Range {
                first: v4(10, 20, 30, 3),
                second: v4(10, 20, 30, 4),
            },
        ]
    );
    assert!(!lookup(&parsed, v4(9, 9, 9, 9)));
}

#[test]
fn gzip_multi_member_cap_and_corrupt_rejection() {
    assert_eq!(MAX_BLOCKLIST_BODY, 256 * 1024 * 1024);

    let m1 = encode(b"one:10.0.0.1-10.0.0.2\n");
    let m2 = encode(b"two:10.0.0.5-10.0.0.6\n");
    let m3 = encode(b"");
    let joined = [m1.as_slice(), m2.as_slice(), m3.as_slice()].concat();
    let expected = b"one:10.0.0.1-10.0.0.2\ntwo:10.0.0.5-10.0.0.6\n";

    assert_eq!(
        decode_capped(&joined, expected.len()).as_deref(),
        Ok(expected.as_slice())
    );
    assert_eq!(
        decode_capped(&joined, expected.len() - 1),
        Err(CodecError::TooLarge {
            max: expected.len() - 1
        })
    );
    let decoded = decode_blocklist(&joined);
    assert!(decoded.as_ref().is_ok_and(|b| b.as_slice() == expected));

    // Corrupt single member (bad deflate / bad CRC / truncated) must fail, never return empty.
    assert!(matches!(
        decode_blocklist(&[0x1F, 0x8B, 0x08, 0x00]),
        Err(CodecError::Invalid(_))
    ));
    let mut bad_crc = m1.clone();
    if let Some(b) = bad_crc.get_mut(m1.len() - 8) {
        *b ^= 0xFF;
    }
    assert!(matches!(
        decode_blocklist(&bad_crc),
        Err(CodecError::Invalid(_))
    ));

    // Valid member 1 followed by truncated or corrupt member 2 must fail.
    let trunc_m2 = [m1.as_slice(), [0x1Fu8, 0x8B, 0x08, 0x00].as_slice()].concat();
    assert!(matches!(
        decode_capped(&trunc_m2, 1024),
        Err(CodecError::Invalid(_))
    ));
    let mut corrupt_m2 = m2.clone();
    if let Some(b) = corrupt_m2.get_mut(m2.len() - 1) {
        *b ^= 0x01;
    }
    let bad_second = [m1.as_slice(), corrupt_m2.as_slice()].concat();
    assert!(matches!(
        decode_capped(&bad_second, 1024),
        Err(CodecError::Invalid(_))
    ));
}
