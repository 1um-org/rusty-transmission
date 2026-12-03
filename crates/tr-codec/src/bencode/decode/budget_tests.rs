use super::*;

#[test]
fn excessive_node_count_fails_fast() {
    let mut payload = vec![b'l'];
    for _ in 0..100 {
        payload.extend_from_slice(b"i1e");
    }
    payload.push(b'e');
    assert!(matches!(
        decode_budget(&payload, 8, 50),
        Err(CodecError::TooLarge { max: 50 })
    ));
    assert!(decode_budget(&payload, 8, 101).is_ok());
    assert!(decode(&payload, 8).is_ok());
}
