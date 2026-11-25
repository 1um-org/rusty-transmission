//! TEST-ONLY definitions of the callbacks `dht.c` requires from its embedder. The translated
//! libtransmission supplies the real ones (see tr-dht.cc); the sys crate defines none.
use std::net::UdpSocket;
use std::os::raw::{c_int, c_void};
use std::os::unix::io::AsRawFd;
use tr_dht_sys::*;

extern "C" {
    fn sendto(
        fd: c_int,
        buf: *const c_void,
        len: usize,
        flags: c_int,
        to: *const c_void,
        tolen: u32,
    ) -> isize;
}

#[no_mangle]
pub extern "C" fn dht_blacklisted(_sa: *const c_void, _salen: c_int) -> c_int {
    0
}

#[no_mangle]
unsafe extern "C" fn dht_hash(
    hash_return: *mut c_void,
    hash_size: c_int,
    v1: *const c_void,
    len1: c_int,
    _v2: *const c_void,
    _len2: c_int,
    _v3: *const c_void,
    _len3: c_int,
) {
    // Test-only trivial "hash": zero-fill then copy leading bytes of v1.
    // SAFETY: the DHT caller passes hash_return valid for hash_size bytes.
    let out =
        unsafe { std::slice::from_raw_parts_mut(hash_return.cast::<u8>(), hash_size as usize) };
    out.fill(0);
    let n = out.len().min(len1 as usize);
    // SAFETY: the DHT caller passes v1 valid for len1 bytes and n <= len1.
    out[..n].copy_from_slice(unsafe { std::slice::from_raw_parts(v1.cast::<u8>(), n) });
}

#[no_mangle]
unsafe extern "C" fn dht_random_bytes(buf: *mut c_void, size: usize) -> c_int {
    // Test-only deterministic filler.
    // SAFETY: the DHT caller passes buf valid for size writable bytes.
    for (i, b) in unsafe { std::slice::from_raw_parts_mut(buf.cast::<u8>(), size) }
        .iter_mut()
        .enumerate()
    {
        *b = (i as u8).wrapping_mul(37).wrapping_add(11);
    }
    size as c_int
}

#[no_mangle]
unsafe extern "C" fn dht_sendto(
    fd: c_int,
    buf: *const c_void,
    len: c_int,
    flags: c_int,
    to: *const c_void,
    tolen: c_int,
) -> c_int {
    // SAFETY: arguments are forwarded unchanged from the DHT caller, which upholds sendto's contract.
    unsafe { sendto(fd, buf, len as usize, flags, to, tolen as u32) as c_int }
}

#[test]
fn init_and_uninit_on_loopback_socket() {
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let id = [0x42_u8; 20];
    unsafe {
        let rc = dht_init(sock.as_raw_fd(), -1, id.as_ptr(), std::ptr::null());
        assert_eq!(rc, 1, "dht_init failed");
        let (mut good, mut dubious, mut cached, mut incoming) = (0, 0, 0, 0);
        dht_nodes(
            libc_af_inet(),
            &mut good,
            &mut dubious,
            &mut cached,
            &mut incoming,
        );
        assert_eq!(good, 0);
        assert_eq!(dht_uninit(), 1);
    }
}

fn libc_af_inet() -> c_int {
    2 // AF_INET on Linux and macOS
}
