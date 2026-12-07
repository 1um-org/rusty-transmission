pub mod stream;

pub use stream::{Rc4, Xoshiro256, crc32c};

use sha1::{Digest as _, Sha1};
use sha2::Sha256;

/// Computes the SHA-1 digest of `data`.
#[must_use]
pub fn sha1_digest(data: &[u8]) -> [u8; 20] {
    Sha1::digest(data).into()
}

/// Computes the SHA-256 digest of `data`.
#[must_use]
pub fn sha256_digest(data: &[u8]) -> [u8; 32] {
    Sha256::digest(data).into()
}

/// Incremental SHA-1 hasher wrapper.
#[derive(Clone, Default)]
pub struct Sha1Hasher(Sha1);

impl Sha1Hasher {
    /// Creates a new SHA-1 hasher.
    #[must_use]
    pub fn new() -> Self {
        Self(Sha1::new())
    }

    /// Absorbs `data` into the hasher state.
    pub fn update(&mut self, data: &[u8]) {
        self.0.update(data);
    }

    /// Finalizes the hash and returns the 20-byte digest.
    #[must_use]
    pub fn finalize(self) -> [u8; 20] {
        self.0.finalize().into()
    }
}

/// Transmission salted SHA-1 (`{<40-hex><salt>`) password hashing.
pub mod ssha1 {
    use core::fmt::Write as _;
    use subtle::ConstantTimeEq as _;

    use super::Sha1Hasher;

    /// Alphabet used when generating random 8-character salts.
    pub const SALT_CHARS: &[u8; 64] =
        b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ./";

    /// Hashes `plaintext` with an explicit `salt` in `{<40-hex><salt>` format.
    #[must_use]
    pub fn hash_with_salt(plaintext: &str, salt: &str) -> String {
        let mut hasher = Sha1Hasher::new();
        hasher.update(plaintext.as_bytes());
        hasher.update(salt.as_bytes());
        let mut out = String::with_capacity(1 + 40 + salt.len());
        out.push('{');
        for b in hasher.finalize() {
            let _ = write!(out, "{b:02x}");
        }
        out.push_str(salt);
        out
    }

    /// Hashes `plaintext` with an 8-character salt derived from `rand_bytes`.
    #[must_use]
    pub fn hash_from_entropy(plaintext: &str, rand_bytes: [u8; 8]) -> String {
        let mut salt = String::with_capacity(8);
        for b in rand_bytes {
            let ch = SALT_CHARS.get(usize::from(b % 64)).copied().unwrap_or(b'0');
            salt.push(char::from(ch));
        }
        hash_with_salt(plaintext, &salt)
    }

    /// Returns `true` if `text` matches the `{<40-hex><salt>` format.
    #[must_use]
    pub fn is_salted_format(text: &str) -> bool {
        text.strip_prefix('{')
            .and_then(|rest| rest.as_bytes().get(..40))
            .is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit))
    }

    /// Constant-time verification of `plaintext` against a stored SSHA-1 hash.
    #[must_use]
    pub fn verify(stored: &str, plaintext: &str) -> bool {
        if !is_salted_format(stored) {
            return false;
        }
        let Some(salt) = stored.get(41..) else {
            return false;
        };
        let expected = hash_with_salt(plaintext, salt);
        bool::from(stored.as_bytes().ct_eq(expected.as_bytes()))
    }
}

/// Oakley Group 1 768-bit Diffie-Hellman key exchange for BitTorrent MSE/PE.
pub mod dh768 {
    use crypto_bigint::{U192, U768, const_monty_params, modular::ConstMontyForm};

    use super::Sha1Hasher;
    use crate::CodecError;

    const OAKLEY_P_HEX: &str = "FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245E485B576625E7EC6F44C42E9A63A36210000000000090563";
    const_monty_params!(
        OakleyPrime,
        U768,
        "FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245E485B576625E7EC6F44C42E9A63A36210000000000090563"
    );

    type Monty768 = ConstMontyForm<OakleyPrime, { U768::LIMBS }>;
    const GEN_2: Monty768 = Monty768::new(&U768::from_u8(2));
    const MIN_PUBKEY: U768 = U768::from_u8(2);
    const P: U768 = U768::from_be_hex(OAKLEY_P_HEX);
    const P_MINUS_1: U768 = P.wrapping_sub(&U768::from_u8(1));

    /// 768-bit DH keypair backed by a 160-bit private exponent.
    #[derive(Clone)]
    pub struct Dh768 {
        priv_key: [u8; 20],
    }

    impl Dh768 {
        /// Constructs a `Dh768` instance from a 20-byte big-endian private key.
        #[must_use]
        pub const fn from_private(priv_key: [u8; 20]) -> Self {
            Self { priv_key }
        }

        fn priv_exp(&self) -> U192 {
            let mut padded_priv = [0u8; 24];
            if let Some(tail) = padded_priv.get_mut(4..) {
                tail.copy_from_slice(&self.priv_key);
            }
            U192::from_be_slice(&padded_priv)
        }

        /// Computes `2^priv_key mod P` as 96 big-endian bytes.
        #[must_use]
        pub fn public_key(&self) -> [u8; 96] {
            let exp = self.priv_exp();
            GEN_2
                .pow_bounded_exp(&exp, 160)
                .retrieve()
                .to_be_bytes()
                .into()
        }

        /// Computes `peer_pub^priv_key mod P`; rejects weak/out-of-range keys (`<= 1` or `>= P - 1`).
        pub fn shared_secret(&self, peer_pub: &[u8; 96]) -> Result<[u8; 96], CodecError> {
            let base = U768::from_be_slice(peer_pub);
            if base < MIN_PUBKEY || base >= P_MINUS_1 {
                return Err(CodecError::Invalid(
                    "weak or out-of-range DH public key".into(),
                ));
            }
            let exp = self.priv_exp();
            Ok(Monty768::new(&base)
                .pow_bounded_exp(&exp, 160)
                .retrieve()
                .to_be_bytes()
                .into())
        }
    }

    fn derive_key(label: &[u8], secret: &[u8; 96], ih: &crate::InfoHash) -> [u8; 20] {
        let mut h = Sha1Hasher::new();
        h.update(label);
        h.update(secret);
        h.update(ih.as_bytes());
        h.finalize()
    }

    /// Derives MSE/PE RC4 session keys `(keyA, keyB)` from `secret` and `ih`.
    #[must_use]
    pub fn session_keys(secret: &[u8; 96], ih: &crate::InfoHash) -> ([u8; 20], [u8; 20]) {
        (
            derive_key(b"keyA", secret, ih),
            derive_key(b"keyB", secret, ih),
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn to_bytes(v: U768) -> [u8; 96] {
            v.to_be_bytes().into()
        }

        #[test]
        fn rejects_weak_and_out_of_range_pubkeys() {
            let dh = Dh768::from_private([0x11; 20]);
            let one = U768::from_u8(1);
            let two = U768::from_u8(2);
            let p_minus_2 = P.wrapping_sub(&two);
            let p_plus_1 = P.wrapping_add(&one);
            for bad in [
                [0u8; 96],
                to_bytes(one),
                to_bytes(P_MINUS_1),
                to_bytes(P),
                to_bytes(p_plus_1),
                [0xff; 96],
            ] {
                assert!(matches!(
                    dh.shared_secret(&bad),
                    Err(CodecError::Invalid(_))
                ));
            }
            assert!(dh.shared_secret(&to_bytes(two)).is_ok());
            assert!(dh.shared_secret(&to_bytes(p_minus_2)).is_ok());
        }
    }
}
