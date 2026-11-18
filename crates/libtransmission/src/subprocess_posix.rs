use crate::*;
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::process::Command;
use crate::error::*;
use crate::shim::*;
use crate::utils::*;
use libc;
//@ rewritten-from: libtransmission/subprocess-posix.cc
// [deviation: subprocess_posix.003]
// Child processes are created with std::process::Command: the exec failure comes back from spawn() (std reports it
// through its own close-on-exec pipe), and each child gets a waiter thread that reaps only that child. There is no
// SIGCHLD handler and no waitpid(-1), so unrelated children of this process are never reaped here.

// [deviation: subprocess_posix.003]
fn set_system_error(code: i32, what: &[u8]) -> tr_error {
    let mut error = tr_error::new();
    // SAFETY: tr_strerror returns a NUL-terminated string.
    let strerror_text = unsafe { shim::cstr_to_sv(tr_strerror(code)) };
    error.set(code, bformat!("{} failed: {} ({})", B(what), B(strerror_text), code));
    error
}

// [deviation: subprocess_posix.003]
pub fn tr_spawn_async(argv: &[&[u8]], env: &BTreeMap<&[u8], &[u8]>, work_dir: &[u8]) -> Result<(), tr_error> {
    // [deviation: subprocess_posix.003]
    let Some((program, args)) = argv.split_first() else {
        return Err(set_system_error(libc::EINVAL, b"Child process setup"));
    };

    let mut command = Command::new(OsStr::from_bytes(program));
    command.args(args.iter().map(|arg| OsStr::from_bytes(arg)));
    for (key, value) in env {
        command.env(OsStr::from_bytes(key), OsStr::from_bytes(value));
    }
    if !work_dir.is_empty() {
        command.current_dir(OsStr::from_bytes(work_dir));
    }

    let mut child = command.spawn().map_err(|err| {
        set_system_error(err.raw_os_error().unwrap_or(libc::EINVAL), b"Child process setup")
    })?;

    // [deviation: subprocess_posix.003]
    // Reap only this child; the thread ends when the child has exited.
    std::thread::spawn(move || {
        let _ = child.wait();
    });

    Ok(())
}
