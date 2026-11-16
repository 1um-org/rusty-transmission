// Phase 6 U16 tests (not translated from upstream; no line format, no ledger row): the own table-driven
// tr_crc32c against the C crcany crc32c kept linked through tr-crcany-sys (dev-dependency) as the oracle.
use crate::crypto_utils::tr_crc32c;
use std::os::raw::c_void;

use super::*;

// Oracle: the C crcany crc32c kept linked through tr-crcany-sys.
fn c_crc32c(data: &[u8]) -> u32 {
    // SAFETY: data is a live slice of data.len() bytes.
    unsafe { tr_crcany_sys::crc32iscsi_byte(0, data.as_ptr() as *const c_void, data.len()) }
}

fn rust_crc32c(data: &[u8]) -> u32 {
    tr_crc32c(data.as_ptr() as *const c_void, data.len())
}

// RFC 3720 appendix B.4 check vectors, plus the standard "123456789".
#[test]
fn crc32c_rfc3720_vectors() {
    let inc: Vec<u8> = (0u8..32).collect();
    let dec: Vec<u8> = (0u8..32).rev().collect();
    let iscsi_read_pdu: [u8; 48] = [
        0x01, 0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00,
        0x00, 0x14, 0x00, 0x00, 0x00, 0x18, 0x28, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    let cases: [(&[u8], u32); 5] = [
        (&[0u8; 32], 0x8A91_36AA),
        (&[0xffu8; 32], 0x62A8_AB43),
        (&inc, 0x46DD_794E),
        (&dec, 0x113F_DB5C),
        (&iscsi_read_pdu, 0xD9963A56),
    ];
    for (data, want) in cases {
        assert_eq!(rust_crc32c(data), want);
        assert_eq!(c_crc32c(data), want);
    }
    assert_eq!(rust_crc32c(b"123456789"), 0xE306_9283);
}

#[test]
fn crc32c_empty_and_null() {
    assert_eq!(rust_crc32c(&[]), c_crc32c(&[]));
    assert_eq!(tr_crc32c(std::ptr::null(), 0), 0);
    // SAFETY: a null data pointer is accepted by the C function (returns 0).
    assert_eq!(unsafe { tr_crcany_sys::crc32iscsi_byte(0, std::ptr::null(), 5) }, tr_crc32c(std::ptr::null(), 5));
}

#[test]
fn crc32c_matches_c_short_and_unaligned() {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut buf = vec![0u8; 300];
    for b in buf.iter_mut() {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        *b = (state >> 56) as u8;
    }
    for len in 0..=64usize {
        for off in 0..8usize {
            let s = &buf[off..off + len];
            assert_eq!(rust_crc32c(s), c_crc32c(s), "len {len} off {off}");
        }
    }
    for len in 127..=256usize {
        assert_eq!(rust_crc32c(&buf[1..1 + len]), c_crc32c(&buf[1..1 + len]), "len {len}");
    }
}

#[test]
fn crc32c_matches_c_random_1mib() {
    let mut state: u64 = 0x0123_4567_89AB_CDEF;
    for round in 0..4usize {
        let mut buf = vec![0u8; (1 << 20) + round];
        for b in buf.iter_mut() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *b = (state >> 24) as u8;
        }
        let s = &buf[round..];
        assert_eq!(rust_crc32c(s), c_crc32c(s), "round {round}");
    }
}
