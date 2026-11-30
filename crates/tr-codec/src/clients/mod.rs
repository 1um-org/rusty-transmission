use core::fmt::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatterKind {
    FourDigit,
    ThreeDigit,
    TwoMajorTwoMinor,
    NoVersion,
    Mainline,
    Custom(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientRule {
    pub prefix: &'static [u8],
    pub name: &'static str,
    pub formatter: FormatterKind,
}

const FMT_TR: u8 = 0;
const FMT_UT: u8 = 1;

const RULES: &[ClientRule] = &[
    ClientRule {
        prefix: b"-AZ",
        name: "Azureus / Vuze",
        formatter: FormatterKind::FourDigit,
    },
    ClientRule {
        prefix: b"-BC",
        name: "BitComet",
        formatter: FormatterKind::TwoMajorTwoMinor,
    },
    ClientRule {
        prefix: b"-BI",
        name: "BiglyBT",
        formatter: FormatterKind::FourDigit,
    },
    ClientRule {
        prefix: b"-BT",
        name: "BitTorrent",
        formatter: FormatterKind::Custom(FMT_UT),
    },
    ClientRule {
        prefix: b"-DE",
        name: "Deluge",
        formatter: FormatterKind::FourDigit,
    },
    ClientRule {
        prefix: b"-LT",
        name: "libtorrent (Rasterbar)",
        formatter: FormatterKind::ThreeDigit,
    },
    ClientRule {
        prefix: b"-TR",
        name: "Transmission",
        formatter: FormatterKind::Custom(FMT_TR),
    },
    ClientRule {
        prefix: b"-UT",
        name: "\u{b5}Torrent",
        formatter: FormatterKind::Custom(FMT_UT),
    },
    ClientRule {
        prefix: b"-WS",
        name: "HTTP Seed",
        formatter: FormatterKind::NoVersion,
    },
    ClientRule {
        prefix: b"-qB",
        name: "qBittorrent",
        formatter: FormatterKind::ThreeDigit,
    },
    ClientRule {
        prefix: b"M",
        name: "BitTorrent",
        formatter: FormatterKind::Mainline,
    },
    ClientRule {
        prefix: b"Q",
        name: "Queen Bee",
        formatter: FormatterKind::Mainline,
    },
    ClientRule {
        prefix: b"TIX",
        name: "Tixati",
        formatter: FormatterKind::TwoMajorTwoMinor,
    },
];

pub fn base62_value(ch: u8) -> Option<u8> {
    match ch {
        b'0'..=b'9' => Some(ch - b'0'),
        b'A'..=b'Z' => Some(ch - b'A' + 10),
        b'a'..=b'z' => Some(ch - b'a' + 36),
        _ => None,
    }
}

pub fn base62_str(ch: u8) -> &'static str {
    const TABLE: [&str; 62] = [
        "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
        "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "30", "31",
        "32", "33", "34", "35", "36", "37", "38", "39", "40", "41", "42", "43", "44", "45", "46",
        "47", "48", "49", "50", "51", "52", "53", "54", "55", "56", "57", "58", "59", "60", "61",
    ];
    base62_value(ch)
        .and_then(|v| TABLE.get(usize::from(v)).copied())
        .unwrap_or("x")
}

pub fn ut_suffix(ch: u8) -> &'static str {
    match ch {
        b'b' | b'B' => " (Beta)",
        b'd' => " (Debug)",
        b'x' | b'X' | b'Z' => " (Dev)",
        _ => "",
    }
}

pub fn identify_peer(peer_id: &[u8; 20]) -> String {
    if let [0, ver, b'B', b'S', ..] = *peer_id {
        let v = if ver == 0 { 1 } else { ver };
        return format!("BitSpirit {v}");
    }
    if let Some(rule) = RULES.iter().find(|r| peer_id.starts_with(r.prefix)) {
        return format_client(rule.name, rule.formatter, peer_id);
    }
    if let [b'-', c0, c1, v0, v1, v2, v3, b'-', ..] = *peer_id
        && c0.is_ascii_alphabetic()
        && c1.is_ascii_alphabetic()
        && [v0, v1, v2, v3].iter().all(|&b| base62_value(b).is_some())
    {
        return format!(
            "{}{} {}.{}.{}.{}",
            char::from(c0),
            char::from(c1),
            base62_str(v0),
            base62_str(v1),
            base62_str(v2),
            base62_str(v3),
        );
    }
    ascii_prefix(peer_id)
}

fn parse_radix(bytes: &[u8], radix: u32) -> u32 {
    bytes
        .iter()
        .try_fold(0u32, |acc, &b| {
            char::from(b)
                .to_digit(radix)
                .map(|d| acc.saturating_mul(radix).saturating_add(d))
        })
        .unwrap_or(0)
}

fn format_client(name: &str, kind: FormatterKind, id: &[u8; 20]) -> String {
    let [_, _, _, d0, d1, d2, d3, d4, ..] = *id;
    match kind {
        FormatterKind::FourDigit => format!(
            "{name} {}.{}.{}.{}",
            base62_str(d0),
            base62_str(d1),
            base62_str(d2),
            base62_str(d3)
        ),
        FormatterKind::ThreeDigit => {
            format!(
                "{name} {}.{}.{}",
                base62_str(d0),
                base62_str(d1),
                base62_str(d2)
            )
        }
        FormatterKind::TwoMajorTwoMinor => {
            format!(
                "{name} {}.{:02}",
                parse_radix(&[d0, d1], 10),
                parse_radix(&[d2, d3], 10)
            )
        }
        FormatterKind::NoVersion => name.to_owned(),
        FormatterKind::Mainline => match *id {
            [_, m, _, y, b'-', z, b'-', ..] => format!(
                "{name} {}.{}.{}",
                char::from(m),
                char::from(y),
                char::from(z)
            ),
            [_, m, _, y0, y1, b'-', z, ..] => format!(
                "{name} {}.{}{}.{}",
                char::from(m),
                char::from(y0),
                char::from(y1),
                char::from(z)
            ),
            _ => name.to_owned(),
        },
        FormatterKind::Custom(FMT_TR) => format_transmission(name, [d0, d1, d2, d3]),
        FormatterKind::Custom(FMT_UT) => format_utorrent(name, [d0, d1, d2, d3, d4]),
        FormatterKind::Custom(_) => name.to_owned(),
    }
}

fn format_transmission(name: &str, [d0, d1, d2, d3]: [u8; 4]) -> String {
    if [d0, d1, d2] == *b"000" {
        format!("{name} 0.{}", char::from(d3))
    } else if [d0, d1] == *b"00" {
        format!("{name} 0.{:02}", parse_radix(&[d2, d3], 10))
    } else if d0 <= b'3' {
        format!(
            "{name} {}.{:02}{}",
            base62_str(d0),
            parse_radix(&[d1, d2], 10),
            ut_suffix(d3)
        )
    } else {
        format!(
            "{name} {}.{}.{}{}",
            base62_str(d0),
            base62_str(d1),
            base62_str(d2),
            ut_suffix(d3)
        )
    }
}

fn format_utorrent(name: &str, [d0, d1, d2, d3, d4]: [u8; 5]) -> String {
    let (maj, min) = (parse_radix(&[d0], 16), parse_radix(&[d1], 16));
    if d4 == b'-' {
        format!(
            "{name} {maj}.{min}.{}{}",
            parse_radix(&[d2], 16),
            ut_suffix(d3)
        )
    } else {
        format!(
            "{name} {maj}.{min}.{}{}",
            parse_radix(&[d2, d3], 10),
            ut_suffix(d4)
        )
    }
}

fn ascii_prefix(peer_id: &[u8; 20]) -> String {
    let mut out = String::with_capacity(24);
    for &b in peer_id.iter().take(8) {
        if matches!(b, b' '..=b'~') {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}
