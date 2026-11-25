use tr_libdeflate_sys::*;

#[test]
fn gzip_compress_header_and_trailer() {
    let data = b"123456789";
    unsafe {
        let c = libdeflate_alloc_compressor(6);
        assert!(!c.is_null());
        let mut out = [0u8; 64];
        let n = libdeflate_gzip_compress(
            c,
            data.as_ptr().cast(),
            data.len(),
            out.as_mut_ptr().cast(),
            out.len(),
        );
        libdeflate_free_compressor(c);
        assert!(n > 18);
        assert_eq!(&out[..2], &[0x1f, 0x8b]);
        // gzip trailer: CRC-32 of the input (0xCBF43926 for "123456789"), little endian.
        assert_eq!(&out[n - 8..n - 4], &0xCBF4_3926u32.to_le_bytes());
        // gzip trailer: ISIZE (input length mod 2^32) = 9, little endian.
        assert_eq!(&out[n - 4..n], &9u32.to_le_bytes());
    }
}

/// Round-trips `input` through gzip. The output buffer uses the gzip bound: the deflate bound plus the
/// 18-byte gzip header and trailer (`libdeflate_gzip_compress_bound` in gzip_compress.c:85-90). The
/// deflate bound alone is too small for incompressible input.
fn gzip_round_trip(input: &[u8]) -> usize {
    unsafe {
        let c = libdeflate_alloc_compressor(6);
        assert!(!c.is_null());
        let bound = libdeflate_deflate_compress_bound(c, input.len()) + 18;
        let mut comp = vec![0u8; bound];
        let clen = libdeflate_gzip_compress(
            c,
            input.as_ptr().cast(),
            input.len(),
            comp.as_mut_ptr().cast(),
            comp.len(),
        );
        libdeflate_free_compressor(c);
        assert!(clen > 0 && clen <= bound);
        assert_eq!(&comp[..2], &[0x1f, 0x8b]);

        let d = libdeflate_alloc_decompressor();
        assert!(!d.is_null());
        let mut out = vec![0u8; input.len()];
        let mut actual = 0usize;
        let r = libdeflate_gzip_decompress(
            d,
            comp.as_ptr().cast(),
            clen,
            out.as_mut_ptr().cast(),
            out.len(),
            &mut actual,
        );
        libdeflate_free_decompressor(d);
        assert_eq!(r, libdeflate_result::LIBDEFLATE_SUCCESS);
        assert_eq!(actual, input.len());
        assert_eq!(out, input);
        clen
    }
}

#[test]
fn gzip_round_trip_compressible() {
    let input: Vec<u8> = b"hello deflate world, "
        .iter()
        .cycle()
        .take(10_000)
        .copied()
        .collect();
    let clen = gzip_round_trip(&input);
    assert!(clen < input.len());
}

#[test]
fn gzip_round_trip_incompressible() {
    // xorshift64 bytes: no repetition for the compressor to use, so the output is larger than the input.
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let input: Vec<u8> = (0..10_000)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect();
    gzip_round_trip(&input);
}
