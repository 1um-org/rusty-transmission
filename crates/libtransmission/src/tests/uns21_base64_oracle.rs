// UNS-21 tests (not translated from upstream; no line format, no ledger row): the own tr_base64_encode/decode
// (base64 crate plus parity shim) against the C libb64 kept linked through tr-libb64-sys (dev-dependency) as the oracle.
use crate::crypto_utils::{tr_base64_decode, tr_base64_encode};
use std::os::raw::{c_char, c_void};
use tr_libb64_sys::*;

fn c_encode(input: &[u8]) -> Vec<u8> {
    let mut buf = vec![0u8; input.len() * 4 + 64];
    // SAFETY: base64_encodestate is a plain C struct of integers, for which all-zero is a valid value.
    let mut state: base64_encodestate = unsafe { std::mem::zeroed() };
    // SAFETY: state is live; buf holds more than the encoded size of input plus line breaks and padding.
    let len = unsafe {
        base64_init_encodestate(&mut state);
        let mut len = base64_encode_block(input.as_ptr() as *const c_void, input.len(), buf.as_mut_ptr() as *mut c_char, &mut state);
        len += base64_encode_blockend(buf.as_mut_ptr().add(len) as *mut c_char, &mut state);
        len
    };
    buf[..len].iter().copied().filter(|&c| c != b'\r' && c != b'\n').collect()
}

fn c_decode(input: &[u8]) -> Vec<u8> {
    let mut buf = vec![0u8; input.len() + 8];
    // SAFETY: base64_decodestate is a plain C struct of integers, for which all-zero is a valid value.
    let mut state: base64_decodestate = unsafe { std::mem::zeroed() };
    // SAFETY: state is live; buf holds input.len() + 8 bytes, the bound the old code relied on.
    let len = unsafe {
        base64_init_decodestate(&mut state);
        base64_decode_block(input.as_ptr() as *const c_char, input.len(), buf.as_mut_ptr() as *mut c_void, &mut state)
    };
    buf[..len].to_vec()
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }
}

const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn check_encode(input: &[u8]) {
    assert_eq!(tr_base64_encode(input), c_encode(input), "encode {input:?}");
}

fn check_decode(input: &[u8]) {
    assert_eq!(tr_base64_decode(input), c_decode(input), "decode {input:?}");
}

#[test]
fn base64_encode_matches_libb64() {
    check_encode(b"");
    for a in 0..=255u8 {
        check_encode(&[a]);
        for b in 0..=255u8 {
            check_encode(&[a, b]);
        }
    }
    let mut rng = Rng(1);
    for len in 0..400usize {
        for _ in 0..20 {
            let v: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
            check_encode(&v);
        }
    }
    for len in [1000usize, 4095, 4096, 65537] {
        let v: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
        check_encode(&v);
    }
}

#[test]
fn base64_decode_matches_libb64_exhaustive_short() {
    // every string of up to 3 bytes over the alphabet, padding, line breaks, space, dash and high bytes
    let mut syms: Vec<u8> = ALPHABET.to_vec();
    syms.extend_from_slice(b"=\r\n -_,\0\x7f\x80\xff\xc3");
    check_decode(b"");
    for &a in &syms {
        check_decode(&[a]);
        for &b in &syms {
            check_decode(&[a, b]);
            for &c in &syms {
                check_decode(&[a, b, c]);
            }
        }
    }
    // every 2-byte string
    for a in 0..=255u8 {
        for b in 0..=255u8 {
            check_decode(&[a, b]);
        }
    }
}

#[test]
fn base64_decode_matches_libb64_random() {
    let mut rng = Rng(2);
    // pure random bytes, and biased streams with alphabet bytes mixed with junk, padding and newlines
    for len in 0..200usize {
        for _ in 0..50 {
            let v: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
            check_decode(&v);
            let w: Vec<u8> = (0..len)
                .map(|_| match rng.below(10) {
                    0 => b'=',
                    1 => b'\n',
                    2 => rng.next() as u8,
                    _ => ALPHABET[rng.below(64)],
                })
                .collect();
            check_decode(&w);
        }
    }
}

#[test]
fn base64_roundtrip_and_known_forms_match_libb64() {
    let mut rng = Rng(3);
    for len in 0..300usize {
        let v: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
        let enc = tr_base64_encode(&v);
        assert_eq!(tr_base64_decode(&enc), v);
        // padding stripped, extra padding, embedded line breaks every 7 chars
        let stripped: Vec<u8> = enc.iter().copied().filter(|&c| c != b'=').collect();
        check_decode(&stripped);
        let mut padded = enc.clone();
        padded.extend_from_slice(b"==");
        check_decode(&padded);
        let broken: Vec<u8> = enc.chunks(7).flat_map(|c| c.iter().copied().chain(*b"\r\n")).collect();
        check_decode(&broken);
        assert_eq!(tr_base64_decode(&broken), v);
    }
    // non-zero trailing bits, lone trailing char
    for s in [&b"QQ=="[..], b"QR==", b"QRR=", b"Q", b"QUJDR", b"QUJDRA", b"QUJDREV", b"====", b"A", b"AAAAA"] {
        check_decode(s);
    }
}
