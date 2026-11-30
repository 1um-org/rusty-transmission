use std::io::Write;

use super::table::FormatterKind;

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

pub(crate) fn strint(bytes: &[u8], base: u32) -> i32 {
    if !(2..=36).contains(&base) {
        return 0;
    }
    let (neg, digits) = match bytes.split_first() {
        Some((&b'-', rest)) => (true, rest),
        _ => (false, bytes),
    };
    let Ok(base_i32) = i32::try_from(base) else {
        return 0;
    };
    let mut acc: i32 = 0;
    let mut count = 0usize;
    for &b in digits {
        let val = match b {
            b'0'..=b'9' => u32::from(b - b'0'),
            b'a'..=b'z' => u32::from(b - b'a') + 10,
            b'A'..=b'Z' => u32::from(b - b'A') + 10,
            _ => break,
        };
        if val >= base {
            break;
        }
        let Ok(d) = i32::try_from(val) else {
            return 0;
        };
        let next = acc.checked_mul(base_i32).and_then(|v| {
            if neg {
                v.checked_sub(d)
            } else {
                v.checked_add(d)
            }
        });
        let Some(n) = next else {
            return 0;
        };
        acc = n;
        count += 1;
    }
    if count == 0 { 0 } else { acc }
}

fn byte(id: &[u8; 20], idx: usize) -> u8 {
    id.get(idx).copied().unwrap_or(0)
}

fn slice(id: &[u8; 20], start: usize, end: usize) -> &[u8] {
    id.get(start..end).unwrap_or(&[])
}

fn push_named(name: &str, out: &mut Vec<u8>, suffix: &[u8]) {
    out.extend_from_slice(name.as_bytes());
    out.extend_from_slice(suffix);
}

fn write_three_digit(name: &str, id: &[u8; 20], out: &mut Vec<u8>) {
    let b62 = |i| base62_str(byte(id, i));
    let _ = write!(out, "{name} {}.{}.{}", b62(3), b62(4), b62(5));
}

pub(crate) fn format_client(name: &str, kind: FormatterKind, id: &[u8; 20], out: &mut Vec<u8>) {
    let b = |i| byte(id, i);
    let s = |a, c| slice(id, a, c);
    let b62 = |i| base62_str(byte(id, i));
    match kind {
        FormatterKind::ThreeDigit => write_three_digit(name, id, out),
        FormatterKind::FourDigit => {
            let _ = write!(out, "{name} {}.{}.{}.{}", b62(3), b62(4), b62(5), b62(6));
        }
        FormatterKind::NoVersion => out.extend_from_slice(name.as_bytes()),
        FormatterKind::TwoMajorTwoMinor => {
            let _ = write!(
                out,
                "{name} {}.{:02}",
                strint(s(3, 5), 10),
                strint(s(5, 7), 10)
            );
        }
        FormatterKind::Amazon => push_named(name, out, &[b' ', b(3), b'.', b(5), b'.', b(7)]),
        FormatterKind::Aria2 => {
            if b(4) == b'-' && b(6) == b'-' && b(8) == b'-' {
                push_named(name, out, &[b' ', b(3), b'.', b(5), b'.', b(7)]);
            } else if b(4) == b'-' && b(7) == b'-' && b(9) == b'-' {
                push_named(name, out, &[b' ', b(3), b'.', b(5), b(6), b'.', b(8)]);
            } else {
                out.extend_from_slice(name.as_bytes());
            }
        }
        FormatterKind::BitBuddy => push_named(name, out, &[b' ', b(3), b'.', b(4), b(5), b(6)]),
        FormatterKind::BitLord => {
            push_named(name, out, &[b' ', b(3), b'.', b(4), b'.', b(5), b'-']);
            out.extend_from_slice(s(6, 9));
        }
        FormatterKind::BitRocket => {
            push_named(
                name,
                out,
                &[b' ', b(3), b'.', b(4), b' ', b'(', b(5), b(6), b')'],
            );
        }
        FormatterKind::BitTorrentDna => {
            let _ = write!(
                out,
                "{name} {}.{}.{}",
                strint(s(3, 5), 10),
                strint(s(5, 7), 10),
                strint(s(7, 9), 10),
            );
        }
        FormatterKind::BitsOnWheels => match s(4, 7) {
            b"A0B" => push_named(name, out, b" 1.0.5"),
            b"A0C" => push_named(name, out, b" 1.0.6"),
            _ => push_named(name, out, &[b' ', b(4), b'.', b(5), b'.', b(6)]),
        },
        FormatterKind::Blizzard => {
            let _ = write!(out, "{name} {}{}", u16::from(b(3)) + 1, b(4));
        }
        FormatterKind::Btpd => {
            push_named(name, out, b" ");
            out.extend_from_slice(s(5, 8));
        }
        FormatterKind::Burst => push_named(name, out, &[b' ', b(5), b'.', b(7), b'.', b(9)]),
        FormatterKind::Ctorrent => {
            let _ = write!(out, "{name} {}.{}.", b62(3), b62(4));
            out.extend_from_slice(&[b(5), b(6)]);
        }
        FormatterKind::Folx => {
            let _ = write!(out, "{name} {}.x", b62(3));
        }
        FormatterKind::Ktorrent => match b(5) {
            b'D' => {
                let _ = write!(out, "{name} {}.{} Dev {}", b62(3), b62(4), b62(6));
            }
            b'R' => {
                let _ = write!(out, "{name} {}.{} RC {}", b62(3), b62(4), b62(6));
            }
            _ => write_three_digit(name, id, out),
        },
        FormatterKind::Mainline => {
            if b(4) == b'-' && b(6) == b'-' {
                push_named(name, out, &[b' ', b(1), b'.', b(3), b'.', b(5)]);
            } else if b(5) == b'-' {
                push_named(name, out, &[b' ', b(1), b'.', b(3), b(4), b'.', b(6)]);
            } else {
                out.extend_from_slice(name.as_bytes());
            }
        }
        FormatterKind::MediaGet => {
            let _ = write!(out, "{name} {}.{}", b62(3), b62(4));
        }
        FormatterKind::Mldonkey => {
            push_named(name, out, b" ");
            out.extend_from_slice(s(3, 8));
        }
        FormatterKind::Opera => {
            push_named(name, out, b" ");
            out.extend_from_slice(s(2, 6));
        }
        FormatterKind::Picotorrent => {
            let _ = write!(out, "{name} {}.", b62(3));
            out.extend_from_slice(&[b(4), b(5), b'.']);
            out.extend_from_slice(b62(6).as_bytes());
        }
        FormatterKind::Plus => push_named(name, out, &[b' ', b(4), b'.', b(5), b(6)]),
        FormatterKind::Qvod => {
            let _ = write!(out, "{name} {}.{}.{}.{}", b62(4), b62(5), b62(6), b62(7));
        }
        FormatterKind::Transmission => format_transmission(name, id, out),
        FormatterKind::Utorrent => format_utorrent(name, id, out),
        FormatterKind::Xbt => {
            push_named(name, out, &[b' ', b(3), b'.', b(4), b'.', b(5)]);
            out.extend_from_slice(ut_suffix(b(6)).as_bytes());
        }
        FormatterKind::Xfplay => {
            if b(6) == b'0' {
                write_three_digit(name, id, out);
            } else {
                push_named(name, out, &[b' ', b(3), b'.', b(4), b'.', b(5), b(6)]);
            }
        }
        FormatterKind::Xtorrent => {
            let _ = write!(out, "{name} {}.{} ({}", b62(3), b62(4), strint(s(5, 7), 10));
        }
    }
}

fn format_transmission(name: &str, id: &[u8; 20], out: &mut Vec<u8>) {
    if slice(id, 3, 6) == b"000" {
        push_named(name, out, b" 0.");
        out.push(byte(id, 6));
    } else if slice(id, 3, 5) == b"00" {
        let _ = write!(out, "{name} 0.{:02}", strint(slice(id, 5, 7), 10));
    } else if byte(id, 3) <= b'3' {
        let _ = write!(
            out,
            "{name} {}.{:02}{}",
            base62_str(byte(id, 3)),
            strint(slice(id, 4, 6), 10),
            ut_suffix(byte(id, 6)),
        );
    } else {
        let _ = write!(
            out,
            "{name} {}.{}.{}{}",
            base62_str(byte(id, 3)),
            base62_str(byte(id, 4)),
            base62_str(byte(id, 5)),
            ut_suffix(byte(id, 6)),
        );
    }
}

fn format_utorrent(name: &str, id: &[u8; 20], out: &mut Vec<u8>) {
    let maj = strint(slice(id, 3, 4), 16);
    let min = strint(slice(id, 4, 5), 16);
    if byte(id, 7) == b'-' {
        let _ = write!(
            out,
            "{name} {maj}.{min}.{}{}",
            strint(slice(id, 5, 6), 16),
            ut_suffix(byte(id, 6)),
        );
    } else {
        let _ = write!(
            out,
            "{name} {maj}.{min}.{}{}",
            strint(slice(id, 5, 7), 10),
            ut_suffix(byte(id, 7)),
        );
    }
}
