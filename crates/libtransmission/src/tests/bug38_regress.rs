//! BUG-38 regression tests (DISKIO-B11, B12, B14). Not translated.
use crate::tr_buffer::*;
use crate::watchdir_inotify::filename_short_read_message;

// DISKIO-B11: the "expected" value of a short file-name read is the name length, not sizeof(inotify_event).
#[test]
fn bug38_short_name_read_message_uses_expected_length() {
    let msg = filename_short_read_message(48, 7);
    assert_eq!(
        String::from_utf8(msg).unwrap(),
        "Couldn't read filename: expected 48, got 7"
    );
}

// DISKIO-B12: reserve_space compacts (moves the data to the front) instead of growing; the content survives.
#[test]
fn bug38_stackbuffer_compaction_keeps_content() {
    let mut buf = StackBuffer::<64, u8>::new();
    let a: Vec<u8> = (0..40u8).collect();
    buf.add__2(&a);
    buf.drain(30);
    let b: Vec<u8> = (100..150u8).collect();
    // free space at the end is 24 < 50 < 24 + 30: forces compaction
    buf.add__2(&b);
    let mut want: Vec<u8> = a[30..].to_vec();
    want.extend_from_slice(&b);
    assert_eq!(buf.to_string(), want);
    // compaction with an overlapping source (begin_pos_ < size)
    let mut buf = StackBuffer::<64, u8>::new();
    buf.add__2(&(0..60u8).collect::<Vec<u8>>());
    buf.drain(10);
    buf.add__2(&[7u8; 14]);
    let mut want: Vec<u8> = (10..60u8).collect();
    want.extend_from_slice(&[7u8; 14]);
    assert_eq!(buf.to_string(), want);
}

// DISKIO-B13: the byte API works on slices; no raw pointer is dereferenced by a safe function.
// Type-level: this does not compile on the parent (no add_slice, to_slice, as_slice, reserve_slice).
#[test]
fn bug38_stackbuffer_slice_api_roundtrip() {
    let mut buf = StackBuffer::<64, u8>::new();
    buf.add_slice(b"hello");
    buf.push_back(b'!');
    buf.add_uint16(0x0102);
    buf.add_uint32(0x0304_0506);
    buf.add_uint64(0x0708_090a_0b0c_0d0e);
    assert_eq!(BufferReader::<u8>::as_slice(&buf), &buf.to_string()[..]);
    assert!(buf.starts_with(b"hello!"));
    let mut head = [0u8; 6];
    assert_eq!(buf.to_slice(&mut head), 6);
    assert_eq!(&head, b"hello!");
    assert_eq!(buf.to_uint16(), 0x0102);
    assert_eq!(buf.to_uint32(), 0x0304_0506);
    assert_eq!(buf.to_uint64(), 0x0708_090a_0b0c_0d0e);
    assert_eq!(BufferReader::<u8>::size(&buf), 0);
    // a short read fills only what is there and reports the count
    buf.add_slice(&[9, 8, 7]);
    let mut dst = [0u8; 8];
    assert_eq!(buf.to_slice(&mut dst), 3);
    assert_eq!(&dst[..3], &[9, 8, 7]);
    // reserve_slice hands out a writable slice of exactly the requested length
    let room = buf.reserve_slice(5);
    assert_eq!(room.len(), 5);
    room.copy_from_slice(b"abcde");
    BufferWriter::<u8>::commit_space(&mut buf, 5);
    assert_eq!(buf.to_string(), b"abcde".to_vec());
}
