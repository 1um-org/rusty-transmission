use tr_libb64_sys::*;

#[test]
fn encode_decode_roundtrip() {
    let input = b"Hello, Transmission!";
    let mut enc = [0u8; 128];
    let (elen, raw) = unsafe {
        let mut st: base64_encodestate = std::mem::zeroed();
        base64_init_encodestate(&mut st);
        let mut n = base64_encode_block(
            input.as_ptr().cast(),
            input.len(),
            enc.as_mut_ptr().cast(),
            &mut st,
        );
        n += base64_encode_blockend(enc.as_mut_ptr().add(n).cast(), &mut st);
        (n, enc[..n].to_vec())
    };
    // The encoder's return value counts the newlines it inserts; it must equal the raw output length.
    assert_eq!(elen, raw.len());
    let text: Vec<u8> = raw
        .iter()
        .copied()
        .filter(|c| *c != b'\n' && *c != b'\r')
        .collect();
    assert_eq!(text, b"SGVsbG8sIFRyYW5zbWlzc2lvbiE=");

    let mut dec = [0u8; 64];
    let n = unsafe {
        let mut st: base64_decodestate = std::mem::zeroed();
        base64_init_decodestate(&mut st);
        base64_decode_block(
            text.as_ptr().cast(),
            text.len(),
            dec.as_mut_ptr().cast(),
            &mut st,
        )
    };
    assert_eq!(&dec[..n], input);
}
