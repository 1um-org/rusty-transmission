use super::Bitfield;

#[test]
fn set_has_all_releases_flag_buffer() {
    let mut bf = Bitfield::new(80 * 8);
    let _ = bf.set_from_bools(&vec![true; 80 * 8]);
    bf.set_has_all();
    assert!(bf.has_all());
    assert_eq!(bf.flags.capacity(), 0);
}

#[test]
fn set_has_none_releases_flag_buffer() {
    let mut bf = Bitfield::new(16 * 8);
    let _ = bf.set_from_bools(&vec![true; 16 * 8]);
    bf.set_has_none();
    assert!(bf.has_none());
    assert_eq!(bf.flags.capacity(), 0);
}
