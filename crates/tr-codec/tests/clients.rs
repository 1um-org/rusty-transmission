#![forbid(unsafe_code)]

use tr_codec::clients::{CLIENTS, identify_peer};
use tr_codec::crypto::Xoshiro256;

fn with_prefix(prefix: &[u8], mut id: [u8; 20]) -> [u8; 20] {
    for (byte, value) in id.iter_mut().zip(prefix) {
        *byte = *value;
    }
    id
}

#[test]
fn upstream_client_id_fixtures() {
    let cases: [(&[u8], &str); 47] = [
        (b"-ADB560-", "Advanced Download Manager 11.5.6"),
        (b"-AZ8421-", "Azureus / Vuze 8.4.2.1"),
        (b"-BC0241-", "BitComet 2.41"),
        (b"-BI2300-", "BiglyBT 2.3.0.0"),
        (b"-BL246326", "BitLord 2.4.6-326"),
        (b"-BN0001-", "Baidu Netdisk"),
        (b"-BT791B-", "BitTorrent 7.9.1 (Beta)"),
        (b"-BT791\0-", "BitTorrent 7.9.1"),
        (b"-BW1293-", "BitTorrent Web 1.2.9"),
        (b"-FC1013-", "FileCroc 1.0.1.3"),
        (b"-FC1013-", "FileCroc 1.0.1.3"),
        (b"-FD51@\xFF-", "Free Download Manager 5.1.x"),
        (b"-FD51R\xFF-", "Free Download Manager 5.1.27"),
        (b"-FD51W\xFF-", "Free Download Manager 5.1.32"),
        (b"-FD51\x5D\xC7-", "Free Download Manager 5.1.x"),
        (b"-FL51FF-", "Folx 5.x"),
        (b"-FW6830-", "FrostWire 6.8.3"),
        (b"-IIO\x10\x2D\x04-", "-IIO%10-%04-"),
        (b"-I\x05O\x08\x03\x01-", "-I%05O%08%03%01-"),
        (b"-KT33D1-", "KTorrent 3.3 Dev 1"),
        (b"-Lr10X0-", "LibreTorrent 1.0.33"),
        (b"-MR1100-", "Miro 1.1.0.0"),
        (b"-PI0091-", "PicoTorrent 0.09.1"),
        (b"-PI0120-", "PicoTorrent 0.12.0"),
        (b"-TB2137-", "Torch Browser"),
        (b"-TR0006-", "Transmission 0.6"),
        (b"-TR0072-", "Transmission 0.72"),
        (b"-TR111Z-", "Transmission 1.11 (Dev)"),
        (b"-TR400B-", "Transmission 4.0.0 (Beta)"),
        (b"-TR4000-", "Transmission 4.0.0"),
        (b"-TR4Az0-", "Transmission 4.10.61"),
        (b"-UT341\0-", "µTorrent 3.4.1"),
        (b"-UT7a5\0-", "µTorrent 7.10.5"),
        (b"-UW110Q-", "µTorrent Web 1.1.0"),
        (b"-UW1110Q", "µTorrent Web 1.1.10"),
        (b"-WS1000-", "HTTP Seed"),
        (b"-WW0007-", "WebTorrent 0.0.0.7"),
        (b"-XF9990-", "Xfplay 9.9.9"),
        (b"-XF9992-", "Xfplay 9.9.92"),
        (b"A2-1-18-8-", "aria2 1.18.8"),
        (b"A2-1-2-0-", "aria2 1.2.0"),
        (b"FD6k4SYy9BOU4U4rk3-J", "Free Download Manager 6"),
        (b"S58B-----", "Shad0w 5.8.11"),
        (b"Q1-23-4-", "Queen Bee 1.23.4"),
        (b"TIX0193-", "Tixati 1.93"),
        (
            b"\x65\x78\x62\x63\x00\x38\x4C\x4F\x52\x44\x32\x00\x04\x8E\xCE\xD5\x7B\xD7\x10\x28",
            "BitLord 0.56",
        ),
        (
            b"\x65\x78\x62\x63\x00\x38\x7A\x44\x63\x10\x2D\x6E\x9A\xD6\x72\x3B\x33\x9F\x35\xA9",
            "BitComet 0.56",
        ),
    ];
    let mut rng = Xoshiro256::from_seed(0x5452_434c_4945_4e54);
    for (prefix, expected) in cases {
        let mut tail = [0; 20];
        rng.fill_bytes(&mut tail);
        assert_eq!(
            identify_peer(&with_prefix(prefix, tail)),
            expected,
            "{prefix:?}"
        );
    }
}

#[test]
fn prefix_lookup_exercises_all_131_rules() {
    // Prefix order from upstream libtransmission/clients.cc.
    let prefixes = "\
        -AD -AG -AR -AT -AV -AX -AZ -A~ -BB -BC -BE -BF -BG -BH -BI -BL -BM -BN -BOW -BP -BR -BS \
        -BT -BW -BX -CD -CT -DE -DP -EB -ES -FC -FD -FG -FL -FT -FW -FX -G3 -GR -GS -HK -HL -HN \
        -KG -KT -LC -LH -LP -LT -LW -Lr -MG -MK -ML -MO -MP -MR -MT -NE -NX -OS -OT -PD -PI -QD \
        -QT -RS -RT -RZ -SB -SD -SM -SP -SS -ST -SZ -S~ -TB -TN -TR -TS -TT -UE -UL -UM -UT -UW \
        -VG -WS -WT -WT- -WW -WY -XC -XF -XL -XS -XT -XX -ZO -ZT -bk -lt -pb -qB -st 10------- \
        346- A2 AZ2500BT BLZ DNA FD6 LIME M Mbrst OP Pando Plus Q QVOD S3 TIX XBT a00---0 \
        a02---0 aria2- btpd eX martini";
    assert_eq!(CLIENTS.len(), 131);
    for pair in CLIENTS.windows(2) {
        assert!(matches!(pair, [first, second] if first.prefix < second.prefix));
    }
    assert_eq!(prefixes.split_ascii_whitespace().count(), 131);
    for (rule, prefix) in CLIENTS.iter().zip(prefixes.split_ascii_whitespace()) {
        assert_eq!(rule.prefix, prefix.as_bytes());
        let id = with_prefix(rule.prefix, [b'0'; 20]);
        // Queen Bee's formatter requires a dash-delimited version.
        let id = if rule.prefix == b"Q" {
            with_prefix(b"Q1-23-4-", id)
        } else {
            id
        };
        // The equal-range lookup can select an earlier, shorter prefix.
        let label = match rule.prefix {
            b"Mbrst" => "BitTorrent",
            b"QVOD" => "Queen Bee",
            _ => rule.name,
        };
        assert!(
            identify_peer(&id).starts_with(label),
            "prefix {:?}: {}",
            rule.prefix,
            identify_peer(&id)
        );
    }
}

#[test]
fn shared_prefixes_and_legacy_ids_have_stable_precedence() {
    let cases: [(&[u8], &str); 9] = [
        (b"-WT0000-", "BitLet 0.0.0.0"),
        (b"-WT-1234", "BitLet x.1.2.3"),
        (b"S5.1-----", "Shad0w 5.62.1"),
        (b"S5?B-----", "S5?B----"),
        (b"FUTB\x01\x05ABCD", "BitComet (Solidox Mod) 1.05"),
        (b"xUTB\x02\x78LORD", "BitLord (Mod 2) 2.120"),
        (b"\0\0BS", "BitSpirit 1"),
        (b"\0\xc8BS", "BitSpirit 200"),
        (b"\0\x03BT", "%00%03BT0000"),
    ];
    for (prefix, expected) in cases {
        assert_eq!(
            identify_peer(&with_prefix(prefix, [b'0'; 20])),
            expected,
            "{prefix:?}"
        );
    }
}
