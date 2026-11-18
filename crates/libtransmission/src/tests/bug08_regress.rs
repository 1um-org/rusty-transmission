// BUG-08 tests (not translated from upstream; no line format, no ledger row): the slice APIs of tr_arc4 and the MSE
// Filter, the empty-key rejection (UB-tr_arc4-001), and the in-place / skip forms that replace the raw-pointer calls.
use crate::peer_mse::*;
use crate::tr_arc4::tr_arc4;
use crate::*;

// RC4 test vector (RFC 6229 style / Wikipedia): key "Key", plaintext "Plaintext".
const RC4_KEY: &[u8] = b"Key";
const RC4_PLAIN: &[u8] = b"Plaintext";
const RC4_CIPHER: [u8; 9] = [0xBB, 0xF3, 0x16, 0xE8, 0xD9, 0x40, 0xAF, 0x0A, 0xD3];

#[test]
fn bug08_arc4_rejects_empty_key() {
    assert!(tr_arc4::new__2(&[]).is_none());
    let mut a = tr_arc4::new();
    assert!(!a.init(&[]));
    assert!(a.init(RC4_KEY));
}

#[test]
fn bug08_arc4_process_slices_match_vector() {
    let mut a = tr_arc4::new__2(RC4_KEY).unwrap();
    let mut out = [0u8; 16];
    a.process(RC4_PLAIN, &mut out);
    assert_eq!(&out[..9], &RC4_CIPHER);
    assert_eq!(&out[9..], &[0u8; 7]);
}

fn keyed_filter(incoming: bool, enc: bool) -> Filter {
    let mut a = DH::new(&DH::randomPrivateKey());
    let mut b = DH::new(&DH::randomPrivateKey());
    a.setPeerPublicKey(&b.publicKey());
    let mut f = Filter::new();
    let hash = [7u8; 20];
    if enc {
        f.encrypt_init(incoming, &a, &hash);
    } else {
        f.decrypt_init(incoming, &a, &hash);
    }
    f
}

#[test]
fn bug08_filter_inactive_copies_and_in_place_is_noop() {
    let mut f = Filter::new();
    let mut out = [0u8; 5];
    f.encrypt(b"hello", &mut out);
    assert_eq!(&out, b"hello");
    let mut buf = *b"world";
    f.decrypt_in_place(&mut buf);
    assert_eq!(&buf, b"world");
}

#[test]
fn bug08_filter_in_place_equals_out_of_place() {
    let mut f1 = keyed_filter(true, true);
    let mut f2 = f1;
    let plain: Vec<u8> = (0u8..200).collect();
    let mut out = vec![0u8; plain.len()];
    f1.encrypt(&plain, &mut out);
    let mut inplace = plain.clone();
    f2.encrypt_in_place(&mut inplace);
    assert_eq!(out, inplace);
    assert_ne!(out, plain);
}

#[test]
fn bug08_filter_skip_advances_keystream() {
    let mut f1 = keyed_filter(false, false);
    let mut f2 = f1;
    let data: Vec<u8> = (0u8..64).collect();
    let mut sink = vec![0u8; 10];
    f1.decrypt(&data[..10], &mut sink);
    let mut rest1 = vec![0u8; 54];
    f1.decrypt(&data[10..], &mut rest1);
    f2.decrypt_skip(10);
    let mut rest2 = vec![0u8; 54];
    f2.decrypt(&data[10..], &mut rest2);
    assert_eq!(rest1, rest2);
}

// RC4 known answer, RFC 6229 key 0x0102030405, first 16 keystream bytes.
#[test]
fn bug08_arc4_rfc6229_keystream() {
    let mut a = tr_arc4::new__2(&[1, 2, 3, 4, 5]).unwrap();
    let zeros = [0u8; 16];
    let mut out = [0u8; 16];
    a.process(&zeros, &mut out);
    assert_eq!(
        out,
        [0xb2, 0x39, 0x63, 0x05, 0xf0, 0x3d, 0xc0, 0x27, 0xcc, 0xc3, 0x52, 0x4a, 0x0a, 0x11, 0x18, 0xa8]
    );
}

// Release-mode regression: Filter::{en,de}crypt_init must actually key RC4 (init was inside TR_ASSERT!, a no-op in
// release). Known answer: RC4 keyed with SHA1("keyA" + secret + info_hash), first 1024 bytes discarded.
#[test]
fn bug08_filter_encrypt_init_keys_rc4_known_answer() {
    let mut a = DH::new(&DH::randomPrivateKey());
    let mut b = DH::new(&DH::randomPrivateKey());
    a.setPeerPublicKey(&b.publicKey());
    let hash = [9u8; 20];
    let mut f = Filter::new();
    f.encrypt_init(false, &a, &hash); // outgoing: "keyA"
    let plain: Vec<u8> = (0u8..100).collect();
    let mut out = vec![0u8; plain.len()];
    f.encrypt(&plain, &mut out);
    assert_ne!(out, plain);

    let key = crate::crypto_utils::tr_sha1::digest((sv!("keyA"), a.secret(), &hash));
    let mut r = tr_arc4::new__2(&key).unwrap();
    r.discard(1024);
    let mut expect = vec![0u8; plain.len()];
    r.process(&plain, &mut expect);
    assert_eq!(out, expect);

    let mut g = Filter::new();
    g.decrypt_init(true, &a, &hash); // incoming peer's outgoing stream also "keyA"
    let mut back = vec![0u8; plain.len()];
    g.decrypt(&out, &mut back);
    assert_eq!(back, plain);
}
