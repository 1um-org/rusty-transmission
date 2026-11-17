// UNS-25 tests (not translated from upstream; no line format, no ledger row): the own tr_sha1/tr_sha256/tr_rand_buffer_crypto
// (openssl crate) against the C libcrypto EVP API kept linked through tr-openssl-sys (dev-dependency) as the oracle.
use crate::crypto_utils::*;
use crate::crypto_utils_openssl::*;
use std::os::raw::c_void;
use tr_openssl_sys::*;

fn c_digest(is_sha256: bool, chunks: &[&[u8]]) -> Vec<u8> {
    let mut md = [0u8; EVP_MAX_MD_SIZE as usize];
    let mut len: u32 = 0;
    // SAFETY: the context is created, used and freed inside this block; chunk pointers/lengths come from live slices; md holds EVP_MAX_MD_SIZE bytes.
    unsafe {
        let ctx = EVP_MD_CTX_new();
        assert!(!ctx.is_null());
        let alg = if is_sha256 { EVP_sha256() } else { EVP_sha1() };
        assert_eq!(EVP_DigestInit_ex(ctx, alg, std::ptr::null_mut()), 1);
        for c in chunks {
            if !c.is_empty() {
                assert_eq!(EVP_DigestUpdate(ctx, c.as_ptr() as *const c_void, c.len()), 1);
            }
        }
        assert_eq!(EVP_DigestFinal_ex(ctx, md.as_mut_ptr(), &mut len), 1);
        EVP_MD_CTX_free(ctx);
    }
    md[..len as usize].to_vec()
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
}

fn split_random<'a>(rng: &mut Rng, data: &'a [u8]) -> Vec<&'a [u8]> {
    let mut parts = Vec::new();
    let mut rest = data;
    while !rest.is_empty() {
        let n = (rng.next() as usize % (rest.len() + 1)).min(rest.len());
        let (a, b) = rest.split_at(n);
        parts.push(a);
        rest = b;
    }
    parts
}

fn own_sha1(chunks: &[&[u8]]) -> Vec<u8> {
    let mut ctx = tr_sha1::new();
    for c in chunks {
        ctx.add(c.as_ptr() as *const c_void, c.len());
    }
    ctx.finish().to_vec()
}

fn own_sha256(chunks: &[&[u8]]) -> Vec<u8> {
    let mut ctx = tr_sha256::new();
    for c in chunks {
        ctx.add(c.as_ptr() as *const c_void, c.len());
    }
    ctx.finish().to_vec()
}

#[test]
fn sha_known_and_empty_match_libcrypto() {
    assert_eq!(own_sha1(&[]), c_digest(false, &[]));
    assert_eq!(own_sha256(&[]), c_digest(true, &[]));
    assert_eq!(own_sha1(&[b""]), c_digest(false, &[]));
    assert_eq!(own_sha256(&[b"", b""]), c_digest(true, &[]));
    assert_eq!(own_sha1(&[b"abc"]), c_digest(false, &[b"abc"]));
    assert_eq!(own_sha256(&[b"abc"]), c_digest(true, &[b"abc"]));
    assert_eq!(own_sha1(&[b"abc"])[..4], [0xa9, 0x99, 0x3e, 0x36]);
    assert_eq!(own_sha256(&[b"abc"])[..4], [0xba, 0x78, 0x16, 0xbf]);
}

#[test]
fn sha_random_multi_update_matches_libcrypto() {
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let sizes = [0usize, 1, 2, 55, 56, 57, 63, 64, 65, 119, 120, 127, 128, 129, 1000, 65536, 300_000];
    for &n in &sizes {
        let data = rng.bytes(n);
        let chunks = split_random(&mut rng, &data);
        assert_eq!(own_sha1(&chunks), c_digest(false, &[&data]), "sha1 len {n}");
        assert_eq!(own_sha256(&chunks), c_digest(true, &[&data]), "sha256 len {n}");
    }
    for _ in 0..2000 {
        let n = (rng.next() % 500) as usize;
        let data = rng.bytes(n);
        let chunks = split_random(&mut rng, &data);
        assert_eq!(own_sha1(&chunks), c_digest(false, &chunks), "sha1 chunks");
        assert_eq!(own_sha256(&chunks), c_digest(true, &chunks), "sha256 chunks");
    }
}

#[test]
fn sha_finish_resets_context_like_upstream() {
    let mut a = tr_sha1::new();
    a.add(b"first".as_ptr() as *const c_void, 5);
    let _ = a.finish();
    a.add(b"abc".as_ptr() as *const c_void, 3);
    assert_eq!(a.finish().to_vec(), c_digest(false, &[b"abc"]));
    let mut b = tr_sha256::new();
    b.add(b"first".as_ptr() as *const c_void, 5);
    b.clear();
    b.add(b"abc".as_ptr() as *const c_void, 3);
    assert_eq!(b.finish().to_vec(), c_digest(true, &[b"abc"]));
    assert_eq!(tr_sha1::digest((b"a".as_slice(), b"bc".as_slice())).to_vec(), c_digest(false, &[b"abc"]));
}

#[test]
fn rand_buffer_crypto_lengths_and_entropy() {
    // zero length with a null buffer is allowed and succeeds, as in upstream
    assert!(tr_rand_buffer_crypto(std::ptr::null_mut(), 0));
    for &n in &[1usize, 2, 7, 16, 20, 255, 4096, 100_000] {
        let mut buf = vec![0u8; n + 2];
        buf[0] = 0xAA;
        buf[n + 1] = 0x55;
        assert!(tr_rand_buffer_crypto(buf[1..].as_mut_ptr() as *mut c_void, n));
        assert_eq!(buf[0], 0xAA, "wrote before the buffer");
        assert_eq!(buf[n + 1], 0x55, "wrote past the buffer");
        if n >= 16 {
            assert!(buf[1..=n].iter().any(|&b| b != 0), "all zero for len {n}");
            let mut again = vec![0u8; n];
            assert!(tr_rand_buffer_crypto(again.as_mut_ptr() as *mut c_void, n));
            assert_ne!(&buf[1..=n], &again[..], "two draws identical for len {n}");
        }
    }
}

#[test]
fn rand_matches_libcrypto_shape() {
    // the oracle: RAND_bytes of the C library fills a buffer of the same length with 1 as result
    let mut c_buf = vec![0u8; 64];
    // SAFETY: c_buf is a live 64-byte buffer.
    assert_eq!(unsafe { RAND_bytes(c_buf.as_mut_ptr(), 64) }, 1);
    let mut r_buf = vec![0u8; 64];
    assert!(tr_rand_buffer_crypto(r_buf.as_mut_ptr() as *mut c_void, 64));
    assert!(c_buf.iter().any(|&b| b != 0) && r_buf.iter().any(|&b| b != 0));
}
