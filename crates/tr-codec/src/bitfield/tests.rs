use super::Bitfield;

#[test]
fn set_has_all_releases_flag_buffer() {
    let mut bf = Bitfield::new(80 * 8);
    let mut bits = vec![true; 80 * 8];
    if let Some(last) = bits.last_mut() {
        *last = false;
    }
    assert!(bf.set_from_bools(&bits).is_ok());
    assert!(bf.raw_slice().is_some());
    assert!(bf.flags.capacity() > 0);
    bf.set_has_all();
    assert!(bf.has_all());
    assert!(bf.raw_slice().is_none());
    assert_eq!(bf.flags.capacity(), 0);
}

#[test]
fn set_has_none_releases_flag_buffer() {
    let mut bf = Bitfield::new(16 * 8);
    let mut bits = [true; 16 * 8];
    if let Some(last) = bits.last_mut() {
        *last = false;
    }
    assert!(bf.set_from_bools(&bits).is_ok());
    assert!(bf.raw_slice().is_some());
    assert!(bf.flags.capacity() > 0);
    bf.set_has_none();
    assert!(bf.has_none());
    assert!(bf.raw_slice().is_none());
    assert_eq!(bf.flags.capacity(), 0);
}
