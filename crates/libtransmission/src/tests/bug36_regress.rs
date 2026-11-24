// BUG-36 regression tests (not translated from upstream; no line format, no ledger row).
// UB-file_posix-003, UB-file_posix-004, UB-inout-001 tail, DISKIO-B3..B6, B10, B15.
use super::test_fixtures::*;
use crate::error::*;
use crate::file::*;
use crate::file_posix::*;
use crate::open_files::*;
use crate::tr_strbuf::*;
use crate::*;
use std::ffi::{c_char, CString};
use std::os::unix::ffi::OsStrExt;
use std::sync::mpsc;
use std::time::Duration;

fn scratch_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "bug36-{}-{}-{:?}",
        tag,
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn cpath(p: &std::path::Path) -> CString {
    CString::new(p.as_os_str().as_bytes()).unwrap()
}

// A sysfs file reports a 4096-byte size but yields a few bytes: the copy used to spin forever on 0-byte reads.
#[test]
fn bug36_copy_of_source_shorter_than_stat_terminates_with_error() {
    let candidates = [
        "/sys/kernel/uevent_seqnum",
        "/sys/devices/system/cpu/online",
        "/sys/devices/system/cpu/possible",
        "/sys/kernel/mm/transparent_hugepage/enabled",
    ];
    let Some(src) = candidates.iter().find(|p| {
        let len = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        let content = std::fs::read(p).map(|c| c.len() as u64).unwrap_or(0);
        len > content && content > 0
    }) else {
        eprintln!("no sysfs file with size > content here; skipped");
        return;
    };
    let dir = scratch_dir("copy");
    let dst = dir.join("out.bin");
    let src_c = CString::new(*src).unwrap();
    let dst_c = cpath(&dst);
    let (tx, rx) = mpsc::channel();
    // leaked on purpose: with the bug present the worker spins forever after the assertion fails
    std::thread::spawn(move || {
        let mut err = tr_error::new();
        let ok = tr_sys_path_copy(
            src_c.as_ptr() as *const c_char,
            dst_c.as_ptr() as *const c_char,
            Some(&mut err),
        );
        let _ = tx.send((ok, err.operator_bool()));
    });
    let res = rx.recv_timeout(Duration::from_secs(20));
    assert!(
        res.is_ok(),
        "tr_sys_path_copy never returned (0-byte progress loop)"
    );
    let (ok, has_err) = res.unwrap();
    assert!(!ok, "a short source must make the copy fail");
    assert!(has_err, "the failed copy must record an error");
    let _ = std::fs::remove_dir_all(&dir);
}

// EOF on a positioned read used to return false with no error recorded.
#[test]
fn bug36_read_at_eof_sets_error() {
    let dir = scratch_dir("eof");
    let f = dir.join("small.bin");
    std::fs::write(&f, b"abcd").unwrap();
    let c = cpath(&f);
    let fd = tr_sys_file_open(c.as_ptr(), TR_SYS_FILE_READ.0 as i32, 0, None);
    assert_ne!(fd, TR_BAD_SYS_FILE);
    let mut buf = [0u8; 16];
    let mut n = 0u64;
    let mut err = tr_error::new();
    let ok = tr_sys_file_read_at_slice(fd, &mut buf[..16], 100, Some(&mut n), Some(&mut err));
    tr_sys_file_close(fd, None);
    assert!(!ok);
    assert!(err.operator_bool(), "EOF read must set an error");
    let _ = std::fs::remove_dir_all(&dir);
}

// An invalid lock operation took a shared lock (or aborted a debug build) instead of failing with EINVAL.
#[test]
fn bug36_invalid_lock_operation_is_einval() {
    let dir = scratch_dir("lock");
    let f = dir.join("lock.bin");
    std::fs::write(&f, b"x").unwrap();
    let c = cpath(&f);
    let fd = tr_sys_file_open(
        c.as_ptr(),
        (TR_SYS_FILE_READ.0 as i32) | (TR_SYS_FILE_WRITE.0 as i32),
        0,
        None,
    );
    assert_ne!(fd, TR_BAD_SYS_FILE);
    for op in [
        0,
        TR_SYS_FILE_LOCK_NB.0 as i32,
        (TR_SYS_FILE_LOCK_SH.0 | TR_SYS_FILE_LOCK_EX.0) as i32,
        1 << 6,
    ] {
        let mut err = tr_error::new();
        assert!(
            !tr_sys_file_lock(fd, op, Some(&mut err)),
            "op {op} must fail"
        );
        assert_eq!(err.code(), libc::EINVAL, "op {op}");
    }
    let mut err = tr_error::new();
    assert!(tr_sys_file_lock(
        fd,
        TR_SYS_FILE_LOCK_EX.0 as i32,
        Some(&mut err)
    ));
    tr_sys_file_close(fd, None);
    let _ = std::fs::remove_dir_all(&dir);
}

// A missing folder or a non-folder looked like an empty folder; the error was never recorded.
#[test]
fn bug36_dir_get_files_reports_error() {
    let dir = scratch_dir("dirs");
    let missing = dir.join("no-such-dir");
    let mut err = tr_error::new();
    tr_sys_dir_get_files(
        missing.as_os_str().as_bytes(),
        &mut |_: &[u8]| true,
        Some(&mut err),
    );
    assert!(err.operator_bool(), "missing folder must be an error");
    assert_eq!(err.code(), libc::ENOENT);

    let plain = dir.join("plain.txt");
    std::fs::write(&plain, b"x").unwrap();
    let mut err = tr_error::new();
    tr_sys_dir_get_files(
        plain.as_os_str().as_bytes(),
        &mut |_: &[u8]| true,
        Some(&mut err),
    );
    assert!(err.operator_bool(), "non-folder must be an error");

    std::fs::write(dir.join("a.txt"), b"x").unwrap();
    let mut err = tr_error::new();
    let files = tr_sys_dir_get_files(
        dir.as_os_str().as_bytes(),
        &mut |n: &[u8]| n == b"a.txt",
        Some(&mut err),
    );
    assert!(!err.operator_bool());
    assert_eq!(files, vec![b"a.txt".to_vec()]);
    let _ = std::fs::remove_dir_all(&dir);
}

pub type Bug36OpenFilesTest = SessionTest;

// already_existed comes from O_CREAT|O_EXCL, not from a stat: a dangling symlink makes the stat say "no file" while the
// path exists, so the exclusive create fails with EEXIST and no preallocation happens.
TEST_F!(
    Bug36OpenFilesTest,
    exclusive_create_decides_already_existed,
    |this| {
        let base = String::from_utf8(this.base.sandboxDir().to_vec()).unwrap();
        let target = std::path::PathBuf::from(&base).join("excl-target.bin");
        let link = std::path::PathBuf::from(&base).join("excl-link.bin");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let filename = tr_pathbuf::from_parts(&[&link.as_os_str().as_bytes()]);
        // SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
        let fd = unsafe { (*this.session_).openFiles() }.get__2(
            0,
            0,
            true,
            filename.sv(),
            tr_open_files__Preallocation::Full,
            4096,
        );
        EXPECT_TRUE!(fd.is_some());
        EXPECT_EQ!(
            0u64,
            std::fs::metadata(&target)
                .map(|m| m.len())
                .unwrap_or(u64::MAX)
        );
    }
);

// BUG-38 (DISKIO-B13, file part): the read and write functions take slices, so the byte count cannot exceed the buffer.
// A read into a 3-byte slice returns at most 3 bytes even though more are available; a write writes exactly the slice.
#[test]
fn bug38f_file_io_is_bounded_by_the_slice() {
    let dir = scratch_dir("b38rw");
    let f = dir.join("rw.bin");
    std::fs::write(&f, b"abcdefgh").unwrap();
    let c = cpath(&f);
    let fd = tr_sys_file_open(
        c.as_ptr(),
        (TR_SYS_FILE_READ.0 as i32) | (TR_SYS_FILE_WRITE.0 as i32),
        0,
        None,
    );
    assert_ne!(fd, TR_BAD_SYS_FILE);
    let mut small = [0u8; 3];
    let mut n = 0u64;
    assert!(tr_sys_file_read_at_slice(
        fd,
        &mut small,
        2,
        Some(&mut n),
        None
    ));
    assert_eq!(n, 3);
    assert_eq!(&small, b"cde");
    let mut head = [0u8; 2];
    assert!(tr_sys_file_read(fd, &mut head, Some(&mut n), None));
    assert_eq!((n, &head), (2, b"ab"));
    assert!(tr_sys_file_write_at(fd, b"XY", 6, Some(&mut n), None));
    assert_eq!(n, 2);
    assert!(tr_sys_file_write(fd, &[], Some(&mut n), None));
    assert_eq!(n, 0);
    tr_sys_file_close(fd, None);
    assert_eq!(std::fs::read(&f).unwrap(), b"abcdefXY");
    let _ = std::fs::remove_dir_all(&dir);
}

// BUG-38 (DISKIO-B13): tr_sys_dir_read_name returns a CStr borrowed from the handle, and the dir/temp-dir functions take
// byte slices instead of raw C strings.
#[test]
fn bug38f_dir_functions_take_slices_and_borrow() {
    let dir = scratch_dir("b38dir");
    std::fs::write(dir.join("one"), b"1").unwrap();
    std::fs::write(dir.join("two"), b"2").unwrap();
    let mut h = tr_sys_dir_open(dir.as_os_str().as_bytes(), None);
    assert_ne!(h, TR_BAD_SYS_DIR);
    let mut names = std::collections::BTreeSet::new();
    while let Some(name) = tr_sys_dir_read_name(&mut h, None) {
        names.insert(name.to_bytes().to_vec());
    }
    tr_sys_dir_close(h, None);
    for want in [&b"."[..], b"..", b"one", b"two"] {
        assert!(names.contains(want), "missing {:?}", want);
    }

    let sub = dir.join("a").join("b");
    assert!(tr_sys_dir_create(
        sub.as_os_str().as_bytes(),
        TR_SYS_DIR_CREATE_PARENTS.0 as i32,
        0o700,
        None
    ));
    assert!(sub.is_dir());

    let mut tmpl = dir.join("tmp-XXXXXX").as_os_str().as_bytes().to_vec();
    assert!(tr_sys_dir_create_temp(&mut tmpl, None));
    assert!(!tmpl.ends_with(b"XXXXXX"));
    assert!(std::path::Path::new(std::ffi::OsStr::from_bytes(&tmpl)).is_dir());
    let _ = std::fs::remove_dir_all(&dir);
}

// UNS-13a: the file layer runs on std; these pin the behaviour that was rebuilt (templates, dot entries, errno texts).
#[test]
fn uns13a_temp_templates_follow_mkstemp_rules() {
    let dir = scratch_dir("u13tmp");
    // a template without six trailing X fails with EINVAL, as mkstemp does
    let mut bad = dir.join("no-template").as_os_str().as_bytes().to_vec();
    bad.push(0);
    let mut err = tr_error::new();
    let bad_c = CString::from_vec_with_nul(bad).unwrap();
    let raw = bad_c.into_raw();
    // SAFETY: raw is a NUL-terminated, writable CString buffer (into_raw above), as the template contract requires.
    assert_eq!(unsafe { tr_sys_file_open_temp(raw, Some(&mut err)) }, TR_BAD_SYS_FILE);
    assert_eq!(err.code(), libc::EINVAL);
    // SAFETY: raw came from CString::into_raw just above and is reclaimed exactly once.
    drop(unsafe { CString::from_raw(raw) });

    // two creations from one template give two different, empty, owner-only files
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..2 {
        let tmpl = CString::new(dir.join("f-XXXXXX").as_os_str().as_bytes()).unwrap();
        let raw = tmpl.into_raw();
        // SAFETY: raw is a NUL-terminated, writable CString buffer (into_raw above), as the template contract requires.
        let fd = unsafe { tr_sys_file_open_temp(raw, None) };
        assert_ne!(fd, TR_BAD_SYS_FILE);
        tr_sys_file_close(fd, None);
        // SAFETY: raw came from CString::into_raw just above and is reclaimed exactly once.
        let name = unsafe { CString::from_raw(raw) };
        let path = std::path::PathBuf::from(std::ffi::OsStr::from_bytes(name.to_bytes()));
        assert!(!name.to_bytes().ends_with(b"XXXXXX"));
        let md = std::fs::metadata(&path).unwrap();
        assert_eq!(std::os::unix::fs::MetadataExt::mode(&md) & 0o777, 0o600);
        assert!(seen.insert(path));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// readdir returned "." and ".."; std's read_dir omits them, so tr_sys_dir_read_name adds them back.
#[test]
fn uns13a_dir_read_name_still_lists_dot_entries() {
    let dir = scratch_dir("u13dots");
    let mut h = tr_sys_dir_open(dir.as_os_str().as_bytes(), None);
    assert_ne!(h, TR_BAD_SYS_DIR);
    let mut names = Vec::new();
    while let Some(n) = tr_sys_dir_read_name(&mut h, None) {
        names.push(n.to_bytes().to_vec());
    }
    assert!(tr_sys_dir_close(h, None));
    names.sort();
    assert_eq!(names, vec![b".".to_vec(), b"..".to_vec()]);
    let _ = std::fs::remove_dir_all(&dir);
}

// the errno texts of the std-backed calls are the C ones (same errno, same strerror).
#[test]
fn uns13a_errors_keep_the_c_messages() {
    let dir = scratch_dir("u13err");
    let missing = dir.join("missing");
    let mut err = tr_error::new();
    assert!(tr_sys_path_get_info(missing.as_os_str().as_bytes(), 0, Some(&mut err)).is_none());
    assert_eq!(
        (err.code(), err.message()),
        (libc::ENOENT, &b"No such file or directory"[..])
    );
    let mut err = tr_error::new();
    let c = cpath(&missing);
    assert!(!tr_sys_path_remove(c.as_ptr(), Some(&mut err)));
    assert_eq!(
        (err.code(), err.message()),
        (libc::ENOENT, &b"No such file or directory"[..])
    );
    let mut err = tr_error::new();
    assert!(tr_sys_dir_open(missing.as_os_str().as_bytes(), Some(&mut err)) == TR_BAD_SYS_DIR);
    assert_eq!(err.code(), libc::ENOENT);
    // remove() takes a directory too (unlink fails with EISDIR, then rmdir)
    let sub = dir.join("sub");
    std::fs::create_dir(&sub).unwrap();
    let c = cpath(&sub);
    assert!(tr_sys_path_remove(c.as_ptr(), None));
    assert!(!sub.exists());
    let _ = std::fs::remove_dir_all(&dir);
}
