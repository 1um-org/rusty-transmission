use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/subprocess-posix.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
use libc;
//| #include <csignal>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdlib>
// [no-equivalent: #include of C/C++ standard library]
//| #include <map>
// [no-equivalent: #include of C++ standard library]
use std::collections::BTreeMap;
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fcntl.h>
// [no-equivalent: already imported]
//| #include <sys/wait.h>
// [no-equivalent: already imported]
//| #include <unistd.h>
// [no-equivalent: already imported]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/subprocess.h"
use crate::subprocess::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| void handle_sigchld(int /*i*/)
//| {
// SAFETY: installed as a signal handler; it only calls waitpid, which is async-signal-safe.
unsafe extern "C" fn handle_sigchld(_: i32) {
//|     for (;;)
//|     {
loop {
//|         // FIXME: only check for our own PIDs
//|         auto const res = waitpid(-1, nullptr, WNOHANG);
// SAFETY: a null status pointer is allowed by waitpid; the call only reaps children.
let res: i32 = unsafe { libc::waitpid(-1, std::ptr::null_mut(), libc::WNOHANG) };
//|
//|         if ((res == 0) || (res == -1 && errno != EINTR))
//|         {
if res == 0 || (res == -1 && shim::errno() != libc::EINTR) {
//|             break;
break;
//|         }
}
//|     }
}
//|
//|     // FIXME: Call old handler, if any
//| }
}

//|
//| void set_system_error(tr_error* error, int code, std::string_view what)
//| {
fn set_system_error(error: Option<&mut tr_error>, code: i32, what: &[u8]) {
//|     if (error != nullptr)
//|     {
if error.is_some() {
//|         error->set(code, fmt::format("{:s} failed: {:s} ({:d})", what, tr_strerror(code), code));
// SAFETY: tr_strerror returns a NUL-terminated string.
let strerror_text = unsafe { cstr_to_sv(tr_strerror(code)) };
error.unwrap().set(code, bformat!("{} failed: {} ({})", B(what), B(strerror_text), code));
//|     }
}
//| }
}

//|
//| [[nodiscard]] bool tr_spawn_async_in_child(
//|     char const* const* cmd,
//|     std::map<std::string_view, std::string_view> const& env,
//|     std::string_view work_dir)
//| {
fn tr_spawn_async_in_child(cmd: *const *const c_char, env: &BTreeMap<&[u8], &[u8]>, work_dir: &[u8]) -> bool {
//|     auto key_sz = std::string{};
let mut key_sz: Vec<u8> = Vec::new();
//|     auto val_sz = std::string{};
let mut val_sz: Vec<u8> = Vec::new();
//|
//|     for (auto const& [key_sv, val_sv] : env)
//|     {
for (key_sv, val_sv) in env.iter() {
//|         key_sz = key_sv;
key_sz = key_sv.to_vec();
//|         val_sz = val_sv;
val_sz = val_sv.to_vec();
//|
//|         if (setenv(key_sz.c_str(), val_sz.c_str(), 1) != 0)
//|         {
// SAFETY: key_sz and val_sz are NUL-terminated copies that live across the call.
if (unsafe { libc::setenv(shim::c_str(&key_sz).as_ptr(), shim::c_str(&val_sz).as_ptr(), 1) }) != 0 {
//|             return false;
return false;
//|         }
}
//|     }
}
//|
//|     if (!std::empty(work_dir) && chdir(tr_pathbuf{ work_dir }) == -1)
//|     {
if !work_dir.is_empty()
    // SAFETY: the path is NUL-terminated by tr_pathbuf and alive for the call; chdir has no other preconditions.
    && (unsafe { libc::chdir(tr_pathbuf::new__2((&work_dir,)).operator_auto() as *const c_char) }) == -1
{
//|         return false;
return false;
//|     }
}
//|
//|     if (execvp(cmd[0], const_cast<char* const*>(cmd)) == -1)
//|     {
// SAFETY: cmd is an argv array of C strings terminated by a null pointer, as the caller guarantees.
// [deviation: subprocess_posix.001]
if (unsafe { libc::execvp(*cmd.add(0), cmd as *const *const c_char) }) == -1 {
//|         return false;
return false;
//|     }
}
//|
//|     return true;
return true;
//| }
}

//|
//| [[nodiscard]] bool tr_spawn_async_in_parent(int pipe_fd, tr_error* error)
//| {
// [deviation: subprocess_posix.002]
fn tr_spawn_async_in_parent(pipe_fd: i32) -> Result<(), tr_error> {
//|     auto child_errno = int{};
let mut child_errno: i32 = 0;
//|     auto n_read = ssize_t{};
let mut n_read: isize = 0;
//|     for (auto done = false; !done;)
//|     {
{
let mut done: bool = false;
while !done {
//|         n_read = read(pipe_fd, &child_errno, sizeof(child_errno));
// SAFETY: child_errno is a live i32 and the byte count is its size.
n_read = unsafe { libc::read(pipe_fd, &mut child_errno as *mut i32 as *mut c_void, std::mem::size_of::<i32>()) };
//|         done = n_read != -1 || errno != EINTR;
done = n_read != -1 || shim::errno() != libc::EINTR;
//|     }
}
}
//|
//|     close(pipe_fd);
// SAFETY: pipe_fd is owned by this function and is closed once here.
unsafe { libc::close(pipe_fd) };
//|
//|     if (n_read == 0) // child successfully exec'ed
//|     {
if n_read == 0 {
//|         return true;
return Ok(());
//|     }
}
//|
//|     if (n_read > 0) // child errno was set
//|     {
if n_read > 0 {
//|         TR_ASSERT(static_cast<size_t>(n_read) == sizeof(child_errno));
TR_ASSERT!(n_read as usize == std::mem::size_of::<i32>());
//|         set_system_error(error, child_errno, "Child process setup");
let mut error = tr_error::new();
set_system_error(Some(&mut error), child_errno, b"Child process setup");
//|         return false;
return Err(error);
//|     }
}
//|
//|     // read failed (what to do?)
//|     return true;
return Ok(());
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]

//|
//| bool tr_spawn_async(
//|     char const* const* cmd,
//|     std::map<std::string_view, std::string_view> const& env,
//|     std::string_view work_dir,
//|     tr_error* error)
//| {
// [deviation: subprocess_posix.002]
pub fn tr_spawn_async(cmd: *const *const c_char, env: &BTreeMap<&[u8], &[u8]>, work_dir: &[u8]) -> Result<(), tr_error> {
//|     static bool sigchld_handler_set = false;
static sigchld_handler_set: shim::Global<bool> = shim::Global::new(|| false);
//|
// [no-equivalent: error is the Err value of the Result; see subprocess_posix.002]
let mut error = tr_error::new();
//|     if (!sigchld_handler_set)
//|     {
// SAFETY: the flag is unsynchronised in upstream too; callers do not race on it, as upstream assumes.
if !(unsafe { *sigchld_handler_set.get() }) {
//|         /* FIXME: "The effects of signal() in a multithreaded process are unspecified." © man 2 signal */
//|         if (signal(SIGCHLD, &handle_sigchld) == SIG_ERR) // NOLINT(performance-no-int-to-ptr)
//|         {
// SAFETY: handle_sigchld is an extern "C" fn with the signature of a signal handler.
if (unsafe { libc::signal(libc::SIGCHLD, handle_sigchld as *const () as libc::sighandler_t) }) == libc::SIG_ERR {
//|             set_system_error(error, errno, "Call to signal()");
set_system_error(Some(&mut error), shim::errno(), b"Call to signal()");
//|             return false;
return Err(error);
//|         }
}
//|
//|         sigchld_handler_set = true;
// SAFETY: same unsynchronised flag as above.
unsafe { *sigchld_handler_set.get() = true };
//|     }
}
//|
//|     auto pipe_fds = std::array<int, 2>{};
let mut pipe_fds = [0i32; 2];
//|
//|     if (pipe(std::data(pipe_fds)) == -1)
//|     {
// SAFETY: pipe_fds has room for the two descriptors pipe() writes.
if (unsafe { libc::pipe(pipe_fds.as_mut_ptr()) }) == -1 {
//|         set_system_error(error, errno, "Call to pipe()");
set_system_error(Some(&mut error), shim::errno(), b"Call to pipe()");
//|         return false;
return Err(error);
//|     }
}
//|
//|     if (fcntl(pipe_fds[1], F_SETFD, fcntl(pipe_fds[1], F_GETFD) | FD_CLOEXEC) == -1)
//|     {
// SAFETY: pipe_fds[1] is a descriptor created above.
if (unsafe { libc::fcntl(pipe_fds[1], libc::F_SETFD, libc::fcntl(pipe_fds[1], libc::F_GETFD) | libc::FD_CLOEXEC) }) == -1 {
//|         set_system_error(error, errno, "Call to fcntl()");
set_system_error(Some(&mut error), shim::errno(), b"Call to fcntl()");
//|         close(pipe_fds[0]);
// SAFETY: both descriptors were created above and are closed once on this path.
unsafe { libc::close(pipe_fds[0]) };
//|         close(pipe_fds[1]);
// SAFETY: both descriptors were created above and are closed once on this path.
unsafe { libc::close(pipe_fds[1]) };
//|         return false;
return Err(error);
//|     }
}
//|
//|     int const child_pid = fork();
// SAFETY: fork has no memory-safety preconditions; the child only exec's or _exit's.
let child_pid: i32 = unsafe { libc::fork() };
//|
//|     if (child_pid == -1)
//|     {
if child_pid == -1 {
//|         set_system_error(error, errno, "Call to fork()");
set_system_error(Some(&mut error), shim::errno(), b"Call to fork()");
//|         close(pipe_fds[0]);
// SAFETY: both descriptors were created above and are closed once on this path.
unsafe { libc::close(pipe_fds[0]) };
//|         close(pipe_fds[1]);
// SAFETY: both descriptors were created above and are closed once on this path.
unsafe { libc::close(pipe_fds[1]) };
//|         return false;
return Err(error);
//|     }
}
//|
//|     if (child_pid == 0)
//|     {
if child_pid == 0 {
//|         close(pipe_fds[0]);
// SAFETY: pipe_fds[0] is the read end created above and is closed once in the child.
unsafe { libc::close(pipe_fds[0]) };
//|
//|         if (!tr_spawn_async_in_child(cmd, env, work_dir))
//|         {
if !tr_spawn_async_in_child(cmd, env, work_dir) {
//|             auto const ok = write(pipe_fds[1], &errno, sizeof(errno)) != -1;
// SAFETY: the errno value is a live i32 for the duration of the write.
let ok: bool = (unsafe { libc::write(pipe_fds[1], &shim::errno() as *const i32 as *const c_void, std::mem::size_of::<i32>()) }) != -1;
//|             _exit(ok ? EXIT_SUCCESS : EXIT_FAILURE);
// SAFETY: _exit never returns and runs no destructors.
unsafe { libc::_exit(if ok { libc::EXIT_SUCCESS } else { libc::EXIT_FAILURE }) };
//|         }
}
//|     }
}
//|
//|     close(pipe_fds[1]);
// SAFETY: pipe_fds[1] is the write end created above and is closed once in the parent.
unsafe { libc::close(pipe_fds[1]) };
//|
//|     return tr_spawn_async_in_parent(pipe_fds[0], error);
return tr_spawn_async_in_parent(pipe_fds[0]);
//| }
}
