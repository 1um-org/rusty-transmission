use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::{CLIENTS, base62_str, identify_peer, ut_suffix};
use crate::crypto::Xoshiro256;

fn with_prefix(prefix: &[u8], fill: u8) -> [u8; 20] {
    let mut id = [fill; 20];
    for (dst, src) in id.iter_mut().zip(prefix.iter()) {
        *dst = *src;
    }
    id
}

fn with_rand_tail(rng: &mut Xoshiro256, prefix: &[u8]) -> [u8; 20] {
    let mut id = [0u8; 20];
    rng.fill_bytes(&mut id);
    for (dst, src) in id.iter_mut().zip(prefix.iter()) {
        *dst = *src;
    }
    id
}

#[test]
fn golden_vectors_match_upstream() {
    const GOLDEN: [(&[u8], &str); 47] = [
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
        (b"-FD51@\xff-", "Free Download Manager 5.1.x"),
        (b"-FD51R\xff-", "Free Download Manager 5.1.27"),
        (b"-FD51W\xff-", "Free Download Manager 5.1.32"),
        (b"-FD51\x5d\xc7-", "Free Download Manager 5.1.x"),
        (b"-FL51FF-", "Folx 5.x"),
        (b"-FW6830-", "FrostWire 6.8.3"),
        (b"-IIO\x10\x2d\x04-", "-IIO%10-%04-"),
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
        (b"-UT341\0-", "\u{b5}Torrent 3.4.1"),
        (b"-UT7a5\0-", "\u{b5}Torrent 7.10.5"),
        (b"-UW110Q-", "\u{b5}Torrent Web 1.1.0"),
        (b"-UW1110Q", "\u{b5}Torrent Web 1.1.10"),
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
            b"\x65\x78\x62\x63\x00\x38\x4c\x4f\x52\x44\x32\x00\x04\x8e\xce\xd5\x7b\xd7\x10\x28",
            "BitLord 0.56",
        ),
        (
            b"\x65\x78\x62\x63\x00\x38\x7a\x44\x63\x10\x2d\x6e\x9a\xd6\x72\x3b\x33\x9f\x35\xa9",
            "BitComet 0.56",
        ),
    ];
    assert_eq!(GOLDEN.len(), 47);
    let mut rng = Xoshiro256::from_seed(0x1234_5678_9abc_def0);
    for &(prefix, expected) in &GOLDEN {
        let id = with_rand_tail(&mut rng, prefix);
        assert_eq!(identify_peer(&id), expected);
    }
}

#[test]
fn clients_table_sorted_and_all_131_prefixes() {
    assert_eq!(CLIENTS.len(), 131);
    for pair in CLIENTS.windows(2) {
        if let [a, b] = pair {
            assert!(a.prefix < b.prefix);
        }
    }

    const PREFIXES: &str = "-AD -AG -AR -AT -AV -AX -AZ -A~ -BB -BC -BE -BF -BG -BH -BI -BL \
        -BM -BN -BOW -BP -BR -BS -BT -BW -BX -CD -CT -DE -DP -EB -ES -FC -FD -FG -FL -FT -FW \
        -FX -G3 -GR -GS -HK -HL -HN -KG -KT -LC -LH -LP -LT -LW -Lr -MG -MK -ML -MO -MP -MR \
        -MT -NE -NX -OS -OT -PD -PI -QD -QT -RS -RT -RZ -SB -SD -SM -SP -SS -ST -SZ -S~ -TB \
        -TN -TR -TS -TT -UE -UL -UM -UT -UW -VG -WS -WT -WT- -WW -WY -XC -XF -XL -XS -XT -XX \
        -ZO -ZT -bk -lt -pb -qB -st 10------- 346- A2 AZ2500BT BLZ DNA FD6 LIME M Mbrst OP \
        Pando Plus Q QVOD S3 TIX XBT a00---0 a02---0 aria2- btpd eX martini";

    const SUFFIXES: &str = concat!(
        " 0.0.0| 0.0.0.0| 0.0.0.0| 0.0.0.0| 0.0.0.0| 0.00| 0.0.0.0| 0.0.0| 0.000| 0.00|",
        " 0.0.0.0|| 0.0.0.0| 0.0.0.0| 0.0.0.0| 0.0.0-000| 0.0.0.0|| 0.0.0| 0.0.0.0|",
        " 0.0 (00)| 0.0.0.0| 0.0.0| 0.0.0| 0.0.0.0| 0.00| 0.0.00| 0.0.0.0| 0.0.0.0| 0.0.0.0|",
        " 0.0.0| 0.0.0.0| 0.0.0| 0.00| 0.x| 0.0.0.0| 0.0.0| 0.0.0.0|| 0.0.0.0|",
        " 0.0.0.0| 0.0.0.0| 0.0.0| 0.0.0.0| 0.0.0.0| 0.0.0| 0.0.0.0| 0.0.0.0| 0.00| 0.0.0|",
        "| 0.0.0| 0.0| 0.0.0.0| 00000| 0.0.0.0| 0.0.0| 0.0.0.0| 0.0.0.0| 0.0.0.0|",
        " 0.0.0.0| 0.0.0.0| 0.0.0.0| 0.0.0.0| 0.00.0| 0.0.0.0| 0.0.0.0| 0.0.0.0| 0.0.0.0| 0.0.0.0|",
        " 0.0.0.0| 0.0.0.0| 0.0.0.0| 0.0.0| 0.0.0.0| 0.0.0.0| 0.0.0.0| 0.0.0.0|| 0.0.0.0|",
        " 0.0| 0.0.0.0| 0.0.0.0| 0.0.0| 0.0.0.0| 0.0.0| 0.0.0| 0.0.0| 0.0.0.0||",
        " 0.0.0.0|=BitLet x.0.0.0| 0.0.0.0| 0.0.0.0| 0.0 (0| 0.0.0| 0.0.0.0| 0.0.0.0| 0.0.0.0| 0.0 (0|",
        " 0.0.0.0| 0.0.0.0| 0.0.0.0| 0.0.0| 0.0.0| 0.0.0| 0.0.0.0||||",
        "| 4948| 0.0.0||||=BitTorrent| 0000|| 0.00|",
        "|=Queen Bee| 0.0.0| 0.00| 0.0.0|||| 000||",
    );

    assert_eq!(PREFIXES.split(' ').count(), 131);
    assert_eq!(SUFFIXES.split('|').count(), 131);
    for ((rule, exp_prefix), suffix) in CLIENTS
        .iter()
        .zip(PREFIXES.split(' '))
        .zip(SUFFIXES.split('|'))
    {
        assert_eq!(rule.prefix, exp_prefix.as_bytes());
        assert!(!rule.name.is_empty());
        let expected = suffix
            .strip_prefix('=')
            .map_or_else(|| format!("{}{suffix}", rule.name), str::to_owned);
        assert_eq!(identify_peer(&with_prefix(rule.prefix, b'0')), expected);
    }
}

#[test]
fn custom_formatters_base62_ut_suffix_and_strint_edges() {
    for b in 0u8..=255u8 {
        let exp_b62 = match b {
            b'0'..=b'9' => (b - b'0').to_string(),
            b'A'..=b'Z' => (b - b'A' + 10).to_string(),
            b'a'..=b'z' => (b - b'a' + 36).to_string(),
            _ => "x".to_owned(),
        };
        assert_eq!(base62_str(b), exp_b62);
        let exp_ut = match b {
            b'b' | b'B' => " (Beta)",
            b'd' => " (Debug)",
            b'x' | b'X' | b'Z' => " (Dev)",
            _ => "",
        };
        assert_eq!(ut_suffix(b), exp_ut);
    }

    const CASES: [(&[u8], &str); 26] = [
        (b"S3-1-2-3-", "Amazon S3 1.2.3"),
        (b"A2-1-2-3x", "aria2"),
        (b"-BB1234-", "BitBuddy 1.234"),
        (b"-BR0345-", "BitRocket 0.3 (45)"),
        (b"DNA010203", "BitTorrent DNA 1.2.3"),
        (b"-BOWA0B-", "Bits on Wheels 1.0.5"),
        (b"-BOWA0C-", "Bits on Wheels 1.0.6"),
        (b"-BOWA0D-", "Bits on Wheels A.0.D"),
        (b"BLZ\x00\x01", "Blizzard Downloader 11"),
        (b"btpd-123", "BT Protocol Daemon 123"),
        (b"-CTA234-", "CTorrent 10.2.34"),
        (b"-KT41R2-", "KTorrent 4.1 RC 2"),
        (b"-KT4201-", "KTorrent 4.2.0"),
        (b"M1-2-3--", "BitTorrent 1.2.3"),
        (b"M4-12-3-", "BitTorrent 4.12.3"),
        (b"Mbadxxxx", "BitTorrent"),
        (b"-MG1A00-", "MediaGet 1.10"),
        (b"-ML2.7.2-", "MLDonkey 2.7.2"),
        (b"OP9123ab", "Opera 9123"),
        (b"Plus1234", "Plus! 1.23"),
        (b"-UTaBcB-", "\u{b5}Torrent 10.11.12 (Beta)"),
        (b"-UT341d-", "\u{b5}Torrent 3.4.1 (Debug)"),
        (b"XBT091B-", "XBT Client 0.9.1 (Beta)"),
        (b"-XC1234-", "Xtorrent 1.2 (34"),
        (b"-BC1x2y-", "BitComet 1.02"),
        (b"QW000000", "QW000000"),
    ];
    for &(prefix, expected) in &CASES {
        assert_eq!(identify_peer(&with_prefix(prefix, b'0')), expected);
    }
    assert_eq!(
        identify_peer(&with_prefix(b"-BC-1-2-", b'0')),
        "BitComet -1.-2"
    );
    assert_eq!(
        identify_peer(&with_prefix(b"-BCxx2y-", b'0')),
        "BitComet 0.02"
    );
    assert_eq!(
        identify_peer(&with_prefix(b"-TR12x-", b'0')),
        "Transmission 1.02"
    );
}

#[test]
fn shad0w_bitcomet_and_bitspirit_variants() {
    const CASES: [(&[u8], u8, &str); 21] = [
        (b"A58B-----", b'0', "ABC 5.8.11"),
        (b"O58B-----", b'0', "Osprey 5.8.11"),
        (b"Q58B-----", b'0', "BTQueue 5.8.11"),
        (b"R58B-----", b'0', "Tribler 5.8.11"),
        (b"S58B-----", b'0', "Shad0w 5.8.11"),
        (b"S5.1-----", b'0', "Shad0w 5.62.1"),
        (b"T58B-----", b'0', "BitTornado 5.8.11"),
        (b"U58B-----", b'0', "UPnP NAT Bit Torrent 5.8.11"),
        (b"S--------", b'0', "Shad0w"),
        (b"S5?B-----", b'0', "S5?B----"),
        (b"---------", b'0', "--------"),
        (b"exbc\x00\x3aABCD", b'0', "BitComet 0.58"),
        (b"exbc\x00\x3aLORD", b'0', "BitLord 0.58"),
        (b"FUTB\x01\x05ABCD", b'0', "BitComet (Solidox Mod) 1.05"),
        (b"FUTB\x01\x05LORD", b'0', "BitLord (Solidox Mod) 1.05"),
        (b"xUTB\x02\x78ABCD", b'0', "BitComet (Mod 2) 2.120"),
        (b"xUTB\x02\x78LORD", b'0', "BitLord (Mod 2) 2.120"),
        (b"\x00\x00BS", b'0', "BitSpirit 1"),
        (b"\x00\x03BS", b'0', "BitSpirit 3"),
        (b"\x00\xc8BS", b'0', "BitSpirit 200"),
        (b"\x00\x03BT", b' ', "%00%03BT    "),
    ];
    for &(prefix, fill, expected) in &CASES {
        assert_eq!(identify_peer(&with_prefix(prefix, fill)), expected);
    }
}

#[test]
fn boundary_lossy_nul_fuzz_regressions_and_random_loop() -> Result<(), String> {
    assert_eq!(
        identify_peer(&with_prefix(b"-ML\xffa\xfeb", b'0')),
        "MLDonkey \u{fffd}a\u{fffd}b0"
    );
    let op_lossy = identify_peer(&with_prefix(b"OP\xff\xfe\xfd\xfc", b'0'));
    assert!(op_lossy.starts_with("Opera ") && op_lossy.contains('\u{fffd}'));
    assert_eq!(
        identify_peer(&with_prefix(b"\x7f\x80\xff     ", b' ')),
        "%7F%80%FF     "
    );

    assert_eq!(identify_peer(&with_prefix(b"-ML\0abcd", b'0')), "MLDonkey ");
    assert_eq!(identify_peer(&with_prefix(b"OP\0abc", b'0')), "Opera ");
    assert_eq!(
        identify_peer(&with_prefix(b"btpd-\0ab", b'0')),
        "BT Protocol Daemon "
    );
    assert_eq!(
        identify_peer(&with_prefix(b"-BL123\0ab", b'0')),
        "BitLord 1.2.3-"
    );

    const FUZZ_REGRESSIONS: [&str; 5] = [
        "LVJTp3u+Aptl01HjzTHXVC5b9g4=",
        "LWJrHb2OpoNsJdODHA7iyXjnHxc=",
        "LU1PjpTjmvUth+f15YTOOggXl3k=",
        "LUxU1gO7xhfBD4bmyZkB+neZIx0=",
        "LVJTp3u+Aptl01HjzTHXVC5b9g4=",
    ];
    for b64 in FUZZ_REGRESSIONS {
        let raw = STANDARD.decode(b64).map_err(|e| e.to_string())?;
        let id: [u8; 20] = raw
            .as_slice()
            .try_into()
            .map_err(|_| format!("invalid decoded len for {b64}"))?;
        assert!(!identify_peer(&id).is_empty());
    }

    let mut rng = Xoshiro256::from_seed(0x5452_434c_4945_4e54);
    let mut id = [0u8; 20];
    for _ in 0..10_000 {
        rng.fill_bytes(&mut id);
        let out = identify_peer(&id);
        assert!(!out.is_empty());
        assert!(core::str::from_utf8(out.as_bytes()).is_ok());
    }
    Ok(())
}
