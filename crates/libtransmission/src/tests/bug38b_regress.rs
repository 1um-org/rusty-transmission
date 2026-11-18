// BUG-38 (deferred hunks) regression tests (not translated from upstream; no line format, no ledger row).
// DISKIO-B13: the raw-pointer tr_buffer and positioned-read callers in verify.rs, announcer_udp.rs, peer_socket.rs,
// peer_io.rs and webseed.rs moved to the slice APIs. The type-level part (the raw `tr_sys_file_read_at` is gone) is the
// compile_fail doctest on `tr_sys_file_read_at_slice` in file_posix.rs; these tests pin the behaviour of the moved paths.
use crate::error::*;
use crate::file::*;
use crate::file_posix::*;
use crate::tr_buffer::*;
use std::os::unix::ffi::OsStrExt;

// verify.rs reads a piece chunk into `&mut buffer[..bytes_this_pass]`: the read never writes past that sub-slice.
#[test]
fn bug38b_read_at_slice_is_bounded_by_the_subslice() {
    let path = std::env::temp_dir().join(format!(
        "bug38b-read-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::write(&path, b"0123456789").unwrap();
    let mut c = path.as_os_str().as_bytes().to_vec();
    c.push(0);
    let fd = tr_sys_file_open(
        c.as_ptr() as *const std::ffi::c_char,
        TR_SYS_FILE_READ.0 as i32,
        0,
        None,
    );
    assert_ne!(fd, TR_BAD_SYS_FILE);
    let mut buf = [0xEEu8; 16];
    let mut n = 0u64;
    let mut err = tr_error::new();
    assert!(tr_sys_file_read_at_slice(
        fd,
        &mut buf[..4],
        2,
        Some(&mut n),
        Some(&mut err)
    ));
    tr_sys_file_close(fd, None);
    let _ = std::fs::remove_file(&path);
    assert_eq!(n, 4);
    assert_eq!(&buf[..4], b"2345");
    assert!(
        buf[4..].iter().all(|&b| b == 0xEE),
        "the read wrote past the sub-slice"
    );
}

// peer_io / webseed / announcer_udp append with add_slice, read with as_slice and copy out with to_slice.
#[test]
fn bug38b_slice_buffer_round_trip_matches_the_raw_paths() {
    let mut buf = StackBuffer::<16, u8>::new();
    buf.add_slice(b"hello ");
    buf.add_slice(b"world");
    assert_eq!(buf.as_slice(), b"hello world");
    let mut out = [0u8; 5];
    assert_eq!(buf.to_slice(&mut out), 5);
    assert_eq!(&out, b"hello");
    assert_eq!(buf.as_slice(), b" world");
    // a destination larger than the content copies only what exists
    let mut big = [0u8; 32];
    assert_eq!(buf.to_slice(&mut big), 6);
    assert!(buf.as_slice().is_empty());
    // reserve_slice hands out exactly n bytes
    let room = buf.reserve_slice(3);
    assert_eq!(room.len(), 3);
    room.copy_from_slice(b"abc");
    buf.commit_space(3);
    assert_eq!(buf.as_slice(), b"abc");
}
