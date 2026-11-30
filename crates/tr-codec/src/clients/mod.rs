use std::io::Write;

mod formatters;
mod table;

pub use formatters::{base62_str, base62_value, ut_suffix};
pub use table::{CLIENTS, ClientRule, FormatterKind};

#[cfg(test)]
mod clients_tests;

fn shad0w_digit(ch: u8) -> Option<u8> {
    const ALPHABET: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz.-";
    ALPHABET
        .iter()
        .position(|&c| c == ch)
        .and_then(|pos| u8::try_from(pos).ok())
}

fn decode_shad0w(id: &[u8; 20], out: &mut Vec<u8>) -> bool {
    if id.get(6..9) != Some(b"---") {
        return false;
    }
    let mut peer_id = id.get(0..9).unwrap_or(&[]);
    while let Some((&b'-', rest)) = peer_id.split_last() {
        peer_id = rest;
    }
    let Some((&first, version_bytes)) = peer_id.split_first() else {
        return false;
    };
    if version_bytes.iter().any(|&b| shad0w_digit(b).is_none()) {
        return false;
    }
    let name = match first {
        b'A' => "ABC",
        b'O' => "Osprey",
        b'Q' => "BTQueue",
        b'R' => "Tribler",
        b'S' => "Shad0w",
        b'T' => "BitTornado",
        b'U' => "UPnP NAT Bit Torrent",
        _ => return false,
    };
    out.extend_from_slice(name.as_bytes());
    for (idx, &b) in version_bytes.iter().enumerate() {
        if let Some(val) = shad0w_digit(b) {
            let sep = if idx == 0 { ' ' } else { '.' };
            let _ = write!(out, "{sep}{val}");
        }
    }
    true
}

fn decode_bitcomet(id: &[u8; 20], out: &mut Vec<u8>) -> bool {
    let mod_str = match id.get(0..4) {
        Some(b"exbc") => "",
        Some(b"FUTB") => "(Solidox Mod) ",
        Some(b"xUTB") => "(Mod 2) ",
        _ => return false,
    };
    let name = if id.get(6..10) == Some(b"LORD") {
        "BitLord"
    } else {
        "BitComet"
    };
    let major = id.get(4).copied().unwrap_or(0);
    let minor = id.get(5).copied().unwrap_or(0);
    let _ = write!(out, "{name} {mod_str}{major}.{minor:02}");
    true
}

fn key_for_rule(id: &[u8; 20], prefix_len: usize) -> &[u8] {
    id.get(..prefix_len).unwrap_or(id.as_slice())
}

fn cmp_client_lt_key(client: &ClientRule, id: &[u8; 20]) -> bool {
    client.prefix < key_for_rule(id, client.prefix.len())
}

fn cmp_key_lt_client(id: &[u8; 20], client: &ClientRule) -> bool {
    key_for_rule(id, client.prefix.len()) < client.prefix
}

fn lower_bound_prefix(mut first: usize, last: usize, id: &[u8; 20]) -> usize {
    let mut len = last.saturating_sub(first);
    while len > 0 {
        let half = len / 2;
        let mid = first + half;
        if let Some(c) = CLIENTS.get(mid)
            && cmp_client_lt_key(c, id)
        {
            first = mid + 1;
            len = len - half - 1;
        } else {
            len = half;
        }
    }
    first
}

fn equal_range_lookup(id: &[u8; 20]) -> Option<&'static ClientRule> {
    let mut first = 0usize;
    let mut len = CLIENTS.len();
    while len > 0 {
        let half = len / 2;
        let mid = first + half;
        let client = CLIENTS.get(mid)?;
        if cmp_client_lt_key(client, id) {
            first = mid + 1;
            len = len - half - 1;
        } else if cmp_key_lt_client(id, client) {
            len = half;
        } else {
            let eq_begin = lower_bound_prefix(first, mid, id);
            return CLIENTS.get(eq_begin);
        }
    }
    None
}

fn ascii_prefix(id: &[u8; 20], out: &mut Vec<u8>) {
    for &b in id.iter().take(8) {
        if matches!(b, 0x20..=0x7E) {
            out.push(b);
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
}

pub fn identify_peer(peer_id: &[u8; 20]) -> String {
    let mut out = Vec::with_capacity(32);
    if decode_shad0w(peer_id, &mut out) || decode_bitcomet(peer_id, &mut out) {
        // decoded into `out`
    } else if let [0, ver, b'B', b'S', ..] = *peer_id {
        let v = if ver == 0 { 1 } else { ver };
        let _ = write!(out, "BitSpirit {v}");
    } else if let Some(rule) = equal_range_lookup(peer_id) {
        formatters::format_client(rule.name, rule.formatter, peer_id, &mut out);
    } else {
        ascii_prefix(peer_id, &mut out);
    }
    let end = out.iter().position(|&b| b == 0).unwrap_or(out.len());
    let out_slice = out.get(..end).unwrap_or(&[]);
    String::from_utf8_lossy(out_slice).into_owned()
}
