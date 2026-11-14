//! System (section 11): `errno`.

#[cfg(any(target_os = "linux", target_os = "android"))]
fn errno_location() -> *mut i32 {
    // SAFETY: always valid for the calling thread.
    unsafe { libc::__errno_location() }
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd"))]
fn errno_location() -> *mut i32 {
    // SAFETY: always valid for the calling thread.
    unsafe { libc::__error() }
}

/// The calling thread's `errno`.
pub fn errno() -> i32 {
    // SAFETY: errno_location returns the thread's own errno slot.
    unsafe { *errno_location() }
}

pub fn set_errno(v: i32) {
    // SAFETY: as above.
    unsafe { *errno_location() = v }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errno_roundtrip_and_thread_local() {
        set_errno(libc::ENOENT);
        assert_eq!(errno(), libc::ENOENT);
        std::thread::spawn(|| {
            set_errno(libc::EINVAL);
            assert_eq!(errno(), libc::EINVAL);
        })
        .join()
        .unwrap();
        assert_eq!(errno(), libc::ENOENT);
        // a failing syscall sets it
        // SAFETY: path is a valid NUL-terminated string.
        let r = unsafe { libc::open(c"/nonexistent/zz".as_ptr(), libc::O_RDONLY) };
        assert_eq!(r, -1);
        assert_eq!(errno(), libc::ENOENT);
    }
}
