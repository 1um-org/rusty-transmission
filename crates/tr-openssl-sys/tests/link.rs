use tr_openssl_sys::*;

#[test]
fn sha1_of_abc() {
    unsafe {
        let ctx = EVP_MD_CTX_new();
        assert!(!ctx.is_null());
        assert_eq!(EVP_DigestInit_ex(ctx, EVP_sha1(), std::ptr::null_mut()), 1);
        assert_eq!(EVP_DigestUpdate(ctx, b"abc".as_ptr().cast(), 3), 1);
        let mut md = [0u8; EVP_MAX_MD_SIZE as usize];
        let mut len: u32 = 0;
        assert_eq!(EVP_DigestFinal_ex(ctx, md.as_mut_ptr(), &mut len), 1);
        EVP_MD_CTX_free(ctx);
        let hex: String = md[..len as usize]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(hex, "a9993e364706816aba3e25717850c26c9cd0d89d");
    }
}

#[test]
fn rand_bytes_succeeds() {
    let mut buf = [0u8; 32];
    // SAFETY: `buf` is a live 32-byte array and the pointer and length passed match it exactly;
    // RAND_bytes writes at most that many bytes into it.
    let uv = unsafe { RAND_bytes(buf.as_mut_ptr(), buf.len() as i32) };
    assert_eq!(uv, 1);
    assert_ne!(buf, [0u8; 32]);
}

#[test]
fn x509_free_null_is_noop() {
    unsafe { X509_free(std::ptr::null_mut()) };
}

#[test]
fn d2i_x509_garbage_returns_null() {
    let garbage = [0xffu8; 16];
    let mut p: *const u8 = garbage.as_ptr();
    let cert = unsafe {
        d2i_X509(
            std::ptr::null_mut(),
            &mut p,
            garbage.len() as std::os::raw::c_long,
        )
    };
    assert!(cert.is_null());
}

#[test]
fn version_is_openssl3() {
    let v = std::hint::black_box(OPENSSL_VERSION_NUMBER);
    assert!(v >= 0x3000_0000);
}
