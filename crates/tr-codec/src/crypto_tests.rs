use crate::crypto::dh768::{Dh768, session_keys};
use crate::crypto::{Rc4, Sha1Hasher, Xoshiro256, crc32c, sha1_digest, sha256_digest, ssha1};
use crate::{CodecError, InfoHash};

fn err_str(e: CodecError) -> String {
    e.to_string()
}

#[test]
fn sha1_sha256_and_streaming() {
    let sha1_abc: [u8; 20] = [
        0xa9, 0x99, 0x3e, 0x36, 0x47, 0x06, 0x81, 0x6a, 0xba, 0x3e, 0x25, 0x71, 0x78, 0x50, 0xc2,
        0x6c, 0x9c, 0xd0, 0xd8, 0x9d,
    ];
    let sha256_abc: [u8; 32] = [
        0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22,
        0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00,
        0x15, 0xad,
    ];

    assert_eq!(sha1_digest(b"abc"), sha1_abc);
    assert_eq!(sha256_digest(b"abc"), sha256_abc);

    let mut hasher = Sha1Hasher::new();
    hasher.update(b"a");
    hasher.update(b"b");
    hasher.update(b"c");
    assert_eq!(hasher.finalize(), sha1_abc);

    let mut test_hasher = Sha1Hasher::new();
    test_hasher.update(b"te");
    test_hasher.update(b"st");
    assert_eq!(test_hasher.finalize(), sha1_digest(b"test"));
}

#[test]
fn ssha1_salts_and_verify() {
    let zero_salt = ssha1::hash_with_salt("test", "");
    assert_eq!(zero_salt, "{a94a8fe5ccb19ba61c4c0873d391e987982fbbd3");
    assert!(ssha1::is_salted_format(&zero_salt));
    assert!(ssha1::verify(&zero_salt, "test"));
    assert!(!ssha1::verify(&zero_salt, "wrong"));

    let kat = "{15ad0621b259a84d24dcd4e75b09004e98a3627bAMbyRHJy";
    assert!(ssha1::is_salted_format(kat));
    assert!(ssha1::verify(kat, "test"));
    assert!(!ssha1::verify(kat, "tset"));

    let generated = ssha1::hash_from_entropy("secret-pw", [1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(generated.len(), 49);
    assert!(ssha1::is_salted_format(&generated));
    assert!(ssha1::verify(&generated, "secret-pw"));
    assert!(!ssha1::verify(&generated, "secret-px"));

    assert!(!ssha1::is_salted_format(""));
    assert!(!ssha1::is_salted_format("{short"));
    assert!(!ssha1::is_salted_format(
        "{zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"
    ));
    assert!(!ssha1::verify("not-salted", "test"));
}

#[test]
fn dh768_key_agreement_and_session_keys() -> Result<(), String> {
    let alice = Dh768::from_private([0x11; 20]);
    let bob = Dh768::from_private([0x22; 20]);
    let alice_pub = alice.public_key();
    let bob_pub = bob.public_key();

    assert_ne!(alice_pub, [0u8; 96]);
    assert_ne!(alice_pub, bob_pub);

    let secret_a = alice.shared_secret(&bob_pub).map_err(err_str)?;
    let secret_b = bob.shared_secret(&alice_pub).map_err(err_str)?;
    assert_eq!(secret_a, secret_b);
    assert!(matches!(
        alice.shared_secret(&[0u8; 96]),
        Err(CodecError::Invalid(_))
    ));

    let ih = InfoHash::from_bytes([0x42; 20]);
    let (key_a1, key_b1) = session_keys(&secret_a, &ih);
    let (key_a2, key_b2) = session_keys(&secret_a, &ih);
    assert_eq!((key_a1, key_b1), (key_a2, key_b2));
    assert_ne!(key_a1, key_b1);

    let other_ih = InfoHash::from_bytes([0x43; 20]);
    let (key_a_other, _) = session_keys(&secret_a, &other_ih);
    assert_ne!(key_a1, key_a_other);
    Ok(())
}

#[test]
fn rc4_crc32c_and_xoshiro256() -> Result<(), String> {
    assert!(matches!(Rc4::new_mse(b""), Err(CodecError::Invalid(_))));

    let key = b"mse-session-key-0123";
    let plaintext = b"BitTorrent MSE payload roundtrip";
    let mut enc = Rc4::new_mse(key).map_err(err_str)?;
    let mut ciphertext = plaintext.to_vec();
    enc.apply(&mut ciphertext);
    assert_ne!(ciphertext.as_slice(), plaintext.as_slice());

    let mut no_drop = Rc4::new(key).map_err(err_str)?;
    let mut raw_cipher = plaintext.to_vec();
    no_drop.apply(&mut raw_cipher);
    assert_ne!(ciphertext, raw_cipher);

    let mut dec = Rc4::new_mse(key).map_err(err_str)?;
    let mut recovered = vec![0u8; ciphertext.len()];
    dec.process(&ciphertext, &mut recovered).map_err(err_str)?;
    assert_eq!(recovered.as_slice(), plaintext.as_slice());
    assert!(dec.process(b"ab", &mut [0u8; 1]).is_err());

    assert_eq!(crc32c(b"123456789"), 0xe306_9283);
    assert_eq!(crc32c(b""), 0);

    let mut r1 = Xoshiro256::from_seed(0xdead_beef_cafe_babe);
    let mut r2 = Xoshiro256::from_seed(0xdead_beef_cafe_babe);
    let mut r3 = Xoshiro256::from_seed(1);
    let v1 = r1.next_u64();
    assert_eq!(v1, r2.next_u64());
    assert_ne!(v1, r3.next_u64());

    let mut a = [0u8; 13];
    let mut b = [0u8; 13];
    r1.fill_bytes(&mut a);
    r2.fill_bytes(&mut b);
    assert_eq!(a, b);
    assert_ne!(a, [0u8; 13]);
    Ok(())
}
