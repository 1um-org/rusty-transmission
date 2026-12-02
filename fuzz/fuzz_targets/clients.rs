#![no_main]
#![forbid(unsafe_code)]

use arbitrary::{Arbitrary, Unstructured};
use libfuzzer_sys::fuzz_target;
use tr_codec::clients::{identify_peer, CLIENTS};

#[derive(Arbitrary)]
struct Sample {
    peer_id: [u8; 20],
    version: [u8; 3],
    rule_index: u8,
}

fuzz_target!(|bytes: &[u8]| {
    check_raw(bytes);
    let Ok(input) = Sample::arbitrary(&mut Unstructured::new(bytes)) else {
        return;
    };
    check_tail(input.peer_id);
    let Some(rule) = CLIENTS.get(usize::from(input.rule_index) % CLIENTS.len()) else {
        std::process::abort();
    };
    let expected_name = match rule.prefix {
        // In the upstream equal range the shorter "M" and "Q" rules win.
        b"Mbrst" => "BitTorrent",
        b"QVOD" => "Queen Bee",
        _ => rule.name,
    };
    require(identify_peer(&with_prefix(rule.prefix, [b'0'; 20])).starts_with(expected_name));
    check_tail(with_prefix(rule.prefix, input.peer_id));
    check_unknown(input.peer_id);

    let [major, minor, patch] = input.version.map(|n| n % 10);
    let prefix = format!("-AZ{major}{minor}{patch}0-");
    let expected = format!("Azureus / Vuze {major}.{minor}.{patch}.0");
    require(identify_peer(&with_prefix(prefix.as_bytes(), input.peer_id)) == expected);

    let [version, ..] = input.version;
    let spirit = [0, version, b'B', b'S'];
    require(
        identify_peer(&with_prefix(&spirit, input.peer_id))
            == format!("BitSpirit {}", version.max(1)),
    );
});

fn with_prefix(prefix: &[u8], mut id: [u8; 20]) -> [u8; 20] {
    let Some(head) = id.get_mut(..prefix.len()) else {
        std::process::abort();
    };
    head.copy_from_slice(prefix);
    id
}

fn check_tail(mut id: [u8; 20]) {
    let before = identify_peer(&id);
    require(!before.is_empty() && !before.contains('\0'));
    for tail in id.iter_mut().skip(10) {
        *tail = !*tail;
    }
    require(identify_peer(&id) == before);
}

fn check_unknown(id: [u8; 20]) {
    let id = with_prefix(&[0xff], id);
    let mut expected = String::new();
    for &b in id.iter().take(8) {
        if b == b' ' || b.is_ascii_graphic() {
            expected.push(char::from(b));
        } else {
            expected.push_str(&format!("%{b:02X}"));
        }
    }
    require(identify_peer(&id) == expected);
}

fn check_raw(bytes: &[u8]) {
    if let Some(peer_id) = bytes.first_chunk::<20>() {
        check_tail(*peer_id);
    }
}

fn require(valid: bool) {
    if !valid {
        std::process::abort();
    }
}
