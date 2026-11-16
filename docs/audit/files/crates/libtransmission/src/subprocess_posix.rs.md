# crates/libtransmission/src/subprocess_posix.rs
lines: 321 | unsafe: 20

## BUG?
- crates/libtransmission/src/subprocess_posix.rs:202 — when `read` fails with an error other than EINTR the function returns `Ok(())`, so a failed read reports success and the error is lost; upstream lines 200-201 have the same "what to do?" fallthrough, so this is inherited.
- crates/libtransmission/src/subprocess_posix.rs:216 — `pub fn tr_spawn_async` is a safe function taking a raw `cmd: *const *const c_char` that execvp reads up to a NULL terminator (line 141) with no check, so safe callers can cause undefined behaviour; the caller at torrent.rs:3722 passes `cmd.as_ptr()`.
- crates/libtransmission/src/subprocess_posix.rs:130 — the chdir pointer comes from a `tr_pathbuf` temporary via `operator_auto()`; it is valid only because the temporary lives to the end of the `if` condition, so binding it to a `let` would leave a dangling pointer.
- crates/libtransmission/src/subprocess_posix.rs:248,259 — the pipe is created and then made close-on-exec by a separate fcntl; a fork in another thread between the two calls leaks the write end into that child, so the parent's read at line 168 can block until that child exits; upstream uses the same two-step (subprocess-posix.cc:256), so this is inherited.
- crates/libtransmission/src/subprocess_posix.rs:109,113,126 — the forked child allocates (`to_vec` copies and the `tr_pathbuf`) before exec; in a multithreaded process a malloc lock held by another thread at fork time can deadlock the child; upstream copies `std::string` here too, so this is inherited.
- crates/libtransmission/src/subprocess_posix.rs:302,148 — if `tr_spawn_async_in_child` ever returned true, the child would fall through (lines 309-311) and run the parent's code path; the true return at line 148 is unreachable because a successful execvp never returns, so this is latent.
- crates/libtransmission/src/subprocess_posix.rs:224,238 — the check of `sigchld_handler_set` and the later store are not atomic as a pair, so two concurrent callers can both install the handler; this is benign because it is the same handler.
- crates/libtransmission/src/subprocess_posix.rs:229 — `signal()` replaces any existing SIGCHLD disposition and the previous handler is never chained (upstream FIXME at line 75 is not ported); inherited.
- crates/libtransmission/src/subprocess_posix.rs:61-67 — `waitpid(-1, ...)` reaps every child of the process, including children owned by other code, and the FIXME at line 60 is unresolved; inherited.

## UNSAFE
- crates/libtransmission/src/subprocess_posix.rs:56 — removable-trivially — the `unsafe` on `handle_sigchld` is only a declaration; the body already has its own unsafe block at line 63.
- crates/libtransmission/src/subprocess_posix.rs:63,229 — FFI-required — waitpid and signal are process-wide libc calls with no std wrapper; line 229 goes away only if the SIGCHLD reaper is dropped.
- crates/libtransmission/src/subprocess_posix.rs:88 — removable-with-refactor (`std::io::Error::from_raw_os_error` for the message text) — `tr_strerror` and `cstr_to_sv` are needed only to obtain the strerror text.
- crates/libtransmission/src/subprocess_posix.rs:118,130,141,275,305,308 — removable-with-refactor (`std::process::Command::spawn` with `envs`, `current_dir` and its built-in exec-error pipe) — these are the child-side setenv, chdir, execvp, fork, write and _exit calls.
- crates/libtransmission/src/subprocess_posix.rs:168,177,248,259,264,267,284,287,298,316 — removable-with-refactor (`std::io::pipe()`, whose ends are close-on-exec and close on drop, with `read_exact` in place of the EINTR loop) — these are the pipe, fcntl, read and close calls.

## RUSTIFY
- crates/libtransmission/src/subprocess_posix.rs:216 — raw `cmd: *const *const c_char` argv in the public signature; `&[&CStr]` removes the NUL-terminator invariant from callers.
- crates/libtransmission/src/subprocess_posix.rs:82 — `set_system_error(error: Option<&mut tr_error>, ...)` is an out-param whose only uses are `if error.is_some()` and `.unwrap()`; a function returning `tr_error` removes both.
- crates/libtransmission/src/subprocess_posix.rs:221,231,250,261,281 — each failure fills an `error` placeholder through an out-param and then returns `Err(error)`; `Err(system_error(...))` in place does the same without the mutable placeholder.
- crates/libtransmission/src/subprocess_posix.rs:161-172 — manual EINTR loop with a `done` flag around `read` into an `i32` out-param; `read_exact` into `[u8; 4]` (which retries on Interrupted) and `i32::from_ne_bytes` express it directly.
- crates/libtransmission/src/subprocess_posix.rs:217-240 — `static AtomicBool` plus check-then-set is a hand-rolled one-time initialiser; `std::sync::Once` or `OnceLock<Result<(), i32>>` expresses it.
- crates/libtransmission/src/subprocess_posix.rs:101-115 — reused `Vec<u8>` buffers `key_sz` and `val_sz` with copies per variable and a NUL-appending helper; `CString` values built once remove the buffers.
- crates/libtransmission/src/subprocess_posix.rs:242-271 — raw `[i32; 2]` pipe descriptors closed by hand on each error path; owned descriptors (`OwnedFd`) closed on drop remove the manual pairs.

## DRY / YAGNI / KISS
- crates/libtransmission/src/subprocess_posix.rs:262-267 and 282-287 — the same close-both-pipe-descriptors block is written twice (and again at 296-298 in the child); a helper or drop guard removes the repetition.
- crates/libtransmission/src/subprocess_posix.rs:101 and 156 — the two helpers use different error conventions for the same kind of failure (`bool` at 101, `Result` at 156), which forces the mapping at line 302; one convention removes it.
- crates/libtransmission/src/subprocess_posix.rs:221 — `let mut error = tr_error::new();` is constructed on every call, including the success path where it is never used.

## COMPLEXITY
- crates/libtransmission/src/subprocess_posix.rs:216 — `tr_spawn_async`, roughly 8 branches (static check, signal, pipe, fcntl, fork, child branch, in-child check, parent result), nesting depth 3.
- crates/libtransmission/src/subprocess_posix.rs:101 — `tr_spawn_async_in_child`, roughly 6 branches (env loop, setenv check, `&&` for chdir, execvp check).
- crates/libtransmission/src/subprocess_posix.rs:156 — `tr_spawn_async_in_parent`, roughly 6 branches (read loop with `||`, zero-byte read, positive read, fallthrough).
- crates/libtransmission/src/subprocess_posix.rs:56 — `handle_sigchld`, roughly 4 branches (loop, `||`, `&&`), nesting depth 3.

## REWRITE?
yes — the spawn path is a hand-rolled fork/pipe/exec/errno protocol; `std::process::Command::spawn` covers fork, exec, env, cwd and exec-error reporting, so lines 101-320 could be replaced, and only the SIGCHLD reaper (lines 56-77 and 229) needs a separate decision.
