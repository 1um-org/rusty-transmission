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
