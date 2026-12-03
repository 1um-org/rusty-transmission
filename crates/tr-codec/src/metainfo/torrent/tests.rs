use super::parse_torrent;

#[test]
fn piece_length_above_u32_max_is_rejected() {
    let bytes = b"d4:infod6:lengthi10e4:name1:a12:piece lengthi4294967296e6:pieces20:aaaaaaaaaaaaaaaaaaaaee";
    let err = parse_torrent(bytes).err();
    assert!(
        matches!(&err, Some(e) if format!("{e:?}").contains("piece length")),
        "expected piece length error, got {err:?}"
    );
}

#[test]
fn negative_piece_length_is_rejected() {
    let bytes =
        b"d4:infod6:lengthi10e4:name1:a12:piece lengthi-1e6:pieces20:aaaaaaaaaaaaaaaaaaaaee";
    assert!(parse_torrent(bytes).is_err());
}
