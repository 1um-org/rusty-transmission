// Phase 5 regression tests (not translated from upstream; no line format, no ledger row).
// U4c: tests for the x86_64 `c_char` signedness fixes of U4b (docs/phase5/U4b-x86.md, "Signedness audit").
// Upstream's `char` is signed on x86_64 and unsigned on aarch64; each test asserts what C++ 4.1.4 gives on
// the platform it runs on, chosen with `c_char::MIN < 0`. (The fourth fix, `bitzi::base32_to_sha1`, is
// private to magnet_metainfo.rs and is tested in its `#[cfg(test)]` module `u4c_signedness_tests`.)
use crate::clients::*;
use crate::*;
use std::ffi::c_char;

fn signed_char() -> bool {
    c_char::MIN < 0
}

fn client_for_id(id: &[u8; 20]) -> String {
    let mut buf = [0u8; 128];
    tr_clientForId(buf.as_mut_ptr() as *mut c_char, buf.len(), *id);
    let end = buf.iter().position(|&c| c == 0).unwrap();
    String::from_utf8(buf[..end].to_vec()).unwrap()
}

fn peer_id(prefix: &[u8]) -> [u8; 20] {
    let mut id = [b'x'; 20];
    id[..prefix.len()].copy_from_slice(prefix);
    id
}

// clients.cc:324 `buf_append(buf, buflen, name, ' ', int(id[3] + 1), int(id[4]))`: `id[3] + 1` and `int(id[4])`
// promote a `char`. id[3] = 0xFE, id[4] = 0x81: x86_64 gives (-2 + 1) = -1 and -127, aarch64 gives 255 and 129.
TEST!(Phase5Regress, clients_blizzard_formatter_char_signedness, {
    let got = client_for_id(&peer_id(b"BLZ\xFE\x81"));
    if signed_char() {
        EXPECT_EQ!("Blizzard Downloader -1-127", got);
    } else {
        EXPECT_EQ!("Blizzard Downloader 255129", got);
    }
});

// clients.cc:431 `else if (id[3] <= '3')` compares `char` values. id[3] = 0x80 is <= '3' on x86_64
// (-128), so the "{base62str(id[3])}.{:02d}{utSuffix}" branch runs: "x" (base62str of 0x80), strint("10") = 10,
// utSuffix('Z') = " (Dev)". On aarch64 (128 > '3') the else branch runs: "x.1.0 (Dev)".
TEST!(Phase5Regress, clients_transmission_formatter_char_signedness, {
    let got = client_for_id(&peer_id(b"-TR\x8010Z-"));
    if signed_char() {
        EXPECT_EQ!("Transmission x.10 (Dev)", got);
    } else {
        EXPECT_EQ!("Transmission x.1.0 (Dev)", got);
    }
});

// clients.cc:652 `"BitSpirit {:d}", peer_id[1] == '\0' ? 1 : int(peer_id[1])`. peer_id[1] = 0x90:
// -112 on x86_64, 144 on aarch64.
TEST!(Phase5Regress, clients_bitspirit_char_signedness, {
    let mut id = peer_id(b"\0\x90BS");
    id[4..].fill(b'x');
    let got = client_for_id(&id);
    if signed_char() {
        EXPECT_EQ!("BitSpirit -112", got);
    } else {
        EXPECT_EQ!("BitSpirit 144", got);
    }
});
