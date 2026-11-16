# A15 tools-sys-infra — area review

Reviewer A15 (read-only), branch `port` (HEAD `6d78d2e` at review time). The area covers `crates/tr-*-sys/**`, `tools/**`, `docker/**`, `scripts/**` and `ci-logs/u10c/*`. Paths are repo-relative. The C/FFI dependency replacement table is another reviewer's job and is not repeated here. The sys crates appear below only for their build scripts and link tests.

## Summary

- **Confirmed bugs: 28** (critical 0, high 0, medium 2, low 26). One is upstream-inherited (B18).
  - The two medium items: the RPC password is visible in argv during container start (B1), and `scripts/u11.sh` validates a `PROJ` name that then feeds `rm -rf` with only a prefix check (B2).
  - Most low items are harness gates that exit 0 on failure or swallow errors: `asan.sh test`, `miri.sh`, `rpc-diff.sh`, `smoke-webui.sh` build, and the difftest input and fd handling.
  - B16 is ledger item SWARM-GLOB (`review/ledger-bugs.md`), with a corrected scope.
- **Rejected haiku claims: 50** (last section).
- **`unsafe` in the area today: 76.**
  - 33 are in the sys-crate link tests (`crates/tr-*-sys/tests/link.rs`), all FFI-required.
  - 43 are in `tools/difftest`: `session_modes.rs` 30, `difftest-peer.rs` 6, `lib_dht.rs` 5, `difftest-lib.rs` 1, `main.rs` 1.
  - Not counted: `tr-libutp-sys/src/lib.rs:11-13` holds one hand-declared `extern` static (D-080), whose readers need `unsafe`.
- **Estimated removable: about 6 inside the area now, about 16 with dependencies.**
  - The 6 are in `session_modes.rs`: socket calls to std, the pointer smuggled as `usize` to `Arc`, and the `Send` impl.
  - Up to about 10 more need other work:
    - 5 in `difftest-peer.rs` need slice-returning compact APIs from A10/A01.
    - 3 fd-redirect sites need std plus one `dup2` (see Unsafe removal).
    - 1-2 in `lib_dht.rs` need the A11 `tr_dht__API` out-param change.
  - The 33 link-test `unsafe` stay as long as their sys crate exists.
- **Rewrite candidates: 2** (R1 `scripts/soak-long.sh`, R2 the plumbing of `session_modes.rs`).
- **Module-level findings missed by the per-file pass:**
  - **Coverage gap.** About 15k lines of Python, about 2.2k lines of C++ drivers, and the shell under `tools/` have no finding file:
    - `tools/{swarm,soak,rpcdiff,diskcompat,realtorrent,devcheck,depgraph,overloads,gen-mods,pass-compare,u10c,u11}`
    - `tools/difftest/{*.py,cpp/*,*.sh,timeshim.c}`
    - See HK13.
  - **Test-sandbox litter.** The `transmission-test-*` litter mainly comes from Miri runs, not from rare aborts (HK2).
  - **Tracked bytecode.** `tools/depgraph/__pycache__/depgraph.cpython-314.pyc` is tracked in git (HK3).
  - **Image staleness check.** The docker-ci check ignores inputs that are compiled into or shipped in the image (B8).
  - **Root-owned files.** The dev container runs as root, and GitHub CI (`.github/workflows/ci.yml`) runs it on a Linux host (B17).

## Confirmed bugs

| id | severity | where | what | fix sketch | regression-test idea | upstream-inherited |
|---|---|---|---|---|---|---|
| A15-B1 | medium | `docker/daemon/entrypoint.sh:63-64`, called with the secret at `:108` | `set_key` passes the value as `jq --arg v "$2"`. While jq runs, the RPC password is in `/proc/<pid>/cmdline`, which the host's `ps` can read. | Pass the value through the environment: `V="$2" jq '... $ENV.V ...'`. `/proc/<pid>/environ` is mode 0400. | Put a stub `jq` on `PATH` that logs `"$@"`. Run the entrypoint with `TRANSMISSION_RPC_PASSWORD=s3cret`. The log must not contain `s3cret`. | n |
| A15-B2 | medium | `scripts/u11.sh:11,20` | `PROJ` only has to start with `u11`. With `PROJ=u11/../../..`, the `rm -rf "$root/target/u11/$PROJ"` resolves to the repo root once `target/u11/u11` exists, which happens after any run with `PROJ=u11`. The `rm` runs before compose can reject the name. | `[[ $PROJ =~ ^u11[a-z0-9_-]*$ ]] \|\| exit 2` (the compose project-name charset). | `scripts/u11.sh up 'u11/../x' /tmp` exits 2 and deletes nothing. | n |
| A15-B3 | low | `docker/daemon/entrypoint.sh:94-99` (fallback `:62`) | Only `boolean` and `number` keys are type-checked. A malformed array or object value, e.g. `TR_SETTING_PREFERRED_TRANSPORTS='[utp'`, is written as a string through the `fromjson` fallback, and the daemon ignores it silently. | Add `array\|object) [ "$vt" = "$type" ] \|\| die ...`. | `TR_SETTING_PREFERRED_TRANSPORTS='[utp'` makes the entrypoint exit with an error. | n |
| A15-B4 | low | `scripts/asan.sh:75-83,102` and `:41-42` | `run_group` returns the status of `printf\|tee`, so `asan.sh test` exits 0 on ASAN-ERROR, LEAK or timeout. `build()` ignores a failed `cargo` (no `-e`, pipeline status unused), so stale binaries run. | `run_group` returns 1 unless `kind=clean`, and xargs then exits 123. Check `${PIPESTATUS[0]}` after each build pipeline. | Inject a group with a failing test: the script exits non-zero. | n |
| A15-B5 | low | `scripts/miri.sh:64-65` | Always exits 0. UB, test failures and `other` results are only visible by reading the log. | Count this run's rows (not the appended history) and exit 1 if any is UB, `test-failed` or `other`. | `MIRI_ONLY=AnnouncerUdpTest scripts/miri.sh announcer_udp_test` (known SB failure, ledger MIRI-M-02) exits 1. | n |
| A15-B6 | low | `scripts/rpc-diff.sh:171,174` | A harness failure in a group only prints a line, and the script ends with `exit 0`. | Set `hfail=1` there, and `exit $((hfail \|\| report_rc))`. | A group with a broken request file makes the script exit non-zero. | n |
| A15-B7 | low | `scripts/smoke-webui.sh:20-21`, `:74` | `cargo build ... \|\| true` swallows build failures, so the smoke test runs stale binaries. Line 74 puts `$out` inside single quotes in a `bash -c` string; line 69 does it correctly through `$0`. | Fail on a build error. Pass `"$out"` as `$0`, as line 69 does. | Break the build: the script reports FAIL. | n |
| A15-B8 | low | `scripts/docker-build.sh:54`, `scripts/docker-ci.sh:44-57`, `docker/daemon/Dockerfile:17-25,59-63` | The git-dirty flag and the source hash that "proves the image's commit" (D-607) cover only `Cargo.toml Cargo.lock crates (tools)`. The image also compiles `upstream/third-party` and ships `upstream/web/public_html`, `docker/daemon/{entrypoint,healthcheck}.sh` and `COPYING`. `git diff` also misses untracked files and uncommitted changes inside the `upstream` submodule. | Use one file list for the Dockerfile hash and `host_hash` that includes every COPY source. Check dirtiness with `git status --porcelain -- <list>` plus `git -C upstream status --porcelain`. | Edit `entrypoint.sh`: `DOCKER_CI_CHECK_ONLY=1` reports a stale image. | n |
| A15-B9 | low | `scripts/disk-compat.sh:163-165` | The orphan-resume and truncated-resume cases use hard-coded info-hash file names with no existence check. If the A-ref names change, `rm -f` does nothing and `head` writes an empty resume, so the cases silently test something else. | Assert that both files exist (or derive the names from `A-ref/cfg`) and fail otherwise. | Rename the A-ref resume file: the stage fails. | n |
| A15-B10 | low | `scripts/soak-long.sh:38` | When no soak is running, `start` runs `rm -rf "$BIN_DIR" "$SOAK_DIR"` without checking that the previous run was collected. That deletes evidence (the housekeeping audit marks `target/soak-long` keep). | Refuse unless a `collected` marker that `collect` writes is present, or `FORCE=1`. | Run start, then stop without collect, then start again: it refuses. | n |
| A15-B11 | low | `scripts/soak.sh:50,54,58,60`; the same lines in the fork `scripts/soak-long.sh:51-69` | BSD-only `date -r <epoch>`, `stat -f` and `shasum` fail on Linux hosts (GitHub's `ubuntu-latest` included). | Write the stamps with the `python3` the script already uses, or with `sha256sum` and GNU `date -d @`. | `bash -n` plus a dry `start` on a Linux runner. | n |
| A15-B12 | low | `scripts/count-unsafe.sh:34` | The raw-string branch rejects `br"…"` and `br#"…"#`, because the `b` before the `r` trips the alnum guard. The string is then scanned as a normal string with backslash escapes, and the lexer can desynchronise. Instances exist at `crates/libtransmission/src/shim/rapidjson.rs:1959,2091-2092`. That can hide or invent an `unsafe` in the CI gate. | Allow an optional `b`/`c` prefix: test the character before the prefix, not before the `r`. | Fixture `let _ = br"\"; unsafe {}`: the gate must report MISSING. | n |
| A15-B13 | low | `scripts/asan-leaks.py:52` (unused regex `:11`) | `and False` disables the documented `intentional-static` class (docstring `:6`). Leaks of process-lifetime statics fall into `rust-project` ("candidate real leak"). | Match the static/OnceLock/thread_local markers on any project frame and remove `and False`, or remove the class from the docstring. Delete the unused `FR`. | An LSan record allocated under `OnceLock::get_or_init` classifies as `intentional-static`. | n |
| A15-B14 | low | `scripts/miri-native/shims.c:19-27`, `:34,35,38` | `dlopen`/`dlsym` results are not NULL-checked. On glibc a NULL handle means `RTLD_DEFAULT` and can resolve to the shim itself (infinite recursion), and a missing symbol is called through NULL. The lazy `static real` is racy. The `curl_version`, `curl_version_info` and `curl_easy_strerror` shims return native pointers that Rust dereferences, which the header (`:8-10`) says cannot work. | `abort()` with a message on NULL, and initialise with `pthread_once`. Drop the three pointer-returning shims, so Miri reports a clean `ffi:` class instead of a confusing failure. | Build the shim with a bogus SONAME: the Miri run prints the message and does not hang. | n |
| A15-B15 | low | `scripts/u10c.sh:15-16` | `up` runs `drv baseline` even when `compose up` failed (the status is hidden by `\| tail`). | `"${C[@]}" up ... 2>&1 \| tail -3; [ "${PIPESTATUS[0]}" -eq 0 ] \|\| exit 1`. | With Docker stopped, `up` exits 1 without running the driver. | n |
| A15-B16 | low | `scripts/swarm.sh:61` (comment `:25-27`) | = SWARM-GLOB in `review/ledger-bugs.md`. Corrected scope: besides `u7-dht-*`, `u7-lpd-*` and `u7-transport-*`, the four `u7-trk-*` scenarios use `udp://tracker:6969` (`tools/swarm/scen_u7.py:116-120,663-678`). That makes 15 of the 30 `u7-*` scenarios, and Phase 4 ran all of them with route=1. | Add `u7-*` to the route=1 arm, as in Phase 4, and update the comment. | `scripts/swarm.sh u7-trk-ref-to-rs` with no `SWARM_ROUTE` logs `udp-route=1`. | n |
| A15-B17 | low | `scripts/dev.sh:15-21` | The container runs as root. On Linux hosts (GitHub CI included), `target/`, `ci-logs/` and test litter written to the bind mount are root-owned. | `--user "$(id -u):$(id -g)" -e HOME=/tmp`, with a cargo-registry volume writable by that uid. | `scripts/ci.sh` on Linux leaves no root-owned files (`find . -user 0`). | n |
| A15-B18 | low | `crates/tr-libpsl-sys/build.rs:11-12,57` | `VERSION` "0.21.1" and `0x001501` do not match the vendored sources (`upstream/third-party/libpsl/version.txt` = 0.21.5), so `PSL_VERSION*` and `psl_get_version()` are wrong. Upstream's embedded `CMakeLists.txt:8,11` has the same stale values. | Read `version.txt` in `build.rs` and derive the string and number from it. Record as DEV. | A link test asserting `psl_get_version() == "0.21.5"`. | y |
| A15-B19 | low | `crates/tr-miniupnpc-sys/build.rs:19-24` | Targets other than Linux, macOS and Windows get Cargo's lowercase OS name ("freebsd"), where CMake's `CMAKE_SYSTEM_NAME` gives "FreeBSD", "OpenBSD", "NetBSD", "DragonFly", "SunOS" or "Android". The value ends up in miniupnpc's `OS_STRING` (User-Agent on the wire). | Complete the map. | A unit test of the mapping function after it is extracted. | n |
| A15-B20 | low | `crates/tr-libevent-sys/build.rs:116-118` | Static libevent on Windows needs `ws2_32 shell32 advapi32 iphlpapi`. Only `ws2_32` arrives, and only implicitly from sibling sys crates (`tr-libnatpmp-sys/build.rs:33`, `tr-miniupnpc-sys/build.rs:58`). | Emit those link libs under `CARGO_CFG_WINDOWS`. | `cargo test -p tr-libevent-sys` on a Windows target. | n |
| A15-B21 | low | `crates/tr-libb64-sys/tests/link.rs:24` | `assert!(elen >= text.len())` compares the encoder length, which counts newlines, against the newline-stripped text. It never checks the returned length. | `assert_eq!(elen, <unfiltered encoded>.len())`, which is stronger. | — (the test is the fix) | n |
| A15-B22 | low | `crates/tr-libdeflate-sys/tests/link.rs:21-22` | The gzip output buffer is sized with `libdeflate_deflate_compress_bound`. Gzip needs `libdeflate_gzip_compress_bound`, which is 18 bytes more (`gzip_compress.c:85-90`). The test passes only because its input compresses well. The production use in `rpc_server.rs:1115` is not a bug (rejected list). | Allowlist and use `libdeflate_gzip_compress_bound`. | Add incompressible input to the round trip. | n |
| A15-B23 | low | `tools/difftest/src/bin/difftest-lib.rs:158-160` | `buflen` from the case file goes to `tr_clientForId` (a safe fn over a raw pointer, A12-B1) with a 128-byte buffer. Any `buflen > 128` writes out of bounds. This is latent: the generated cases use 80. | `buflen.min(buf.len())` now, then the slice API after A12-B1. | Case line `<id> 1000`: one record and a clean ASan run. | n |
| A15-B24 | low | `tools/difftest/src/bin/difftest-lib.rs:414-419`, `difftest-peer.rs:464-469`, `src/main.rs:253-258` | `dup(1)` and `dup2(2,1)` are unchecked, so `-1` can reach `File::from_raw_fd`, which violates its contract. | `io::stdout().as_fd().try_clone_to_owned()` (std), and check `dup2`. Exit 2 on error. | Run with fd 1 closed (`>&-`): exit 2 with a message. | n |
| A15-B25 | low | `difftest-lib.rs:423`, `difftest-peer.rs:483`, `main.rs:266`; `difftest-lib.rs:56-64` | `unwrap_or_default()` turns a missing or unreadable input into empty input with exit 0. `unhex` accepts non-hex bytes and odd lengths silently (wrapping arithmetic in release builds). | Exit 2 with the path and error. Validate hex with `u8::from_str_radix` per pair. | A nonexistent case file and a `zz` hex field both give exit 2. | n |
| A15-B26 | low | `tools/difftest/src/bin/difftest_peer/session_modes.rs:47-65`; `:134-136`, `:151-164`, `:168-176`, `:183-199` | Every wait ignores its timeout. After `on_session` gives up, its closure can still run on the session thread and use state the caller has already freed (pointers smuggled as `usize`: `:150,351,359-360,620`, freed `:486-487,749`), which is a use-after-free in the harness. The verify wait, `remove_torrent`, `socketpair`/`fcntl` and `send_all` give up silently, so later records describe a broken setup. | On any timeout or syscall failure, print `STATUS HARNESS <what>` and `process::abort()`; never continue. Socket and lifetime changes as in R2. | A debug env var that makes one session closure sleep past `MAX_WAIT_SECS`: the driver aborts with the HARNESS record. | n |
| A15-B27 | low | `tools/difftest/tests/lib_regress.rs:50-51,58-63` | The rows with empty expected output (`"[::1] 5"` and the comment-only file) pass for any output, because `got[..0]` always matches. | For empty-expected rows, assert that no pinged entry comes from the file (no `:5` port and no `[::1]`). This is stronger. | — (the test is the fix) | n |
| A15-B28 | low | `tools/u10d/src/main.rs:70,105-106,112,116` | An unknown or missing subcommand exits 0. Unparsable numbers silently become the defaults. `bench 0` divides by zero (NaN). `Rng(seed \| 1)` gives seeds 0 and 1 the same stream. | Exit 2 on usage and parse errors, reject `n == 0`, seed with `2*seed+1`. | `u10d-wide foo` and `u10d-wide emit abc` exit 2. | n |

## Unsafe removal

Choices follow the user's order: (1) std, (2) an established crate, (3) port or adopt.

- **`session_modes.rs:171,186,209,658` (4): socketpair, fcntl, send, recv and poll.**
  - Use (1) std: `UnixStream::pair()`, `set_nonblocking`, `Read`/`Write`, and a nonblocking `TcpListener::accept` loop with a deadline instead of `poll`.
  - It depends on nothing else, but the code still hands raw fds to `tr_peer_socket`, so `into_raw_fd()` stays at that one hand-off.
- **`session_modes.rs:432` (1).** Move an `Arc<Ctx>` clone into the closure instead of passing `ctx_p` as `usize`. (1) std.
- **`session_modes.rs:495` (1).** Drop `unsafe impl Send for HsBox` by keeping the handshake owned on the session thread, in a session-side slot reached through `on_session`. (1) std.
- **`session_modes.rs:246` FIONREAD (1).** Stays FFI. Alternatively, R2 makes `settle` loop on `recv` quiet rounds only, which the second loop already does, and drops the ioctl. The C++ driver must change the same way so that records stay identical.
- **The rest of `session_modes.rs` (~23)** dereferences C++-shaped session, torrent and io objects. These go only as the library APIs become safe (A03/A04/A02). No in-area work.
- **`difftest-peer.rs:90,92,163,169,175` (5).** `offset_from` on pointers returned by `to_compact__2`, `tr_pex::from_compact_*` and `tr_port/tr_address::from_compact`. They go when those APIs take and return slices and lengths (A10 net, A01 peer). (1) std.
- **fd split in `difftest-lib.rs:414`, `difftest-peer.rs:464`, `main.rs:255` (3).**
  - (1) std covers `dup` (`try_clone_to_owned`); std has no `dup2`.
  - First check whether the drivers can route libtransmission logging away from stdout through the library's own log API (e.g. the message queue), which needs no fd change at all. The C++ drivers would need the same change.
  - Otherwise use (2) `rustix::stdio::dup2_stdout`. rustix is a Bytecode Alliance crate used by tempfile and others; its past advisories are fixed, and its unsafe is internal behind a safe API.
  - Recommendation: try the log-API route first, then rustix, otherwise keep one documented `libc::dup2`.
- **`lib_dht.rs:39-45,62` (1-2).** They go when the port's `tr_dht__API` returns values instead of writing through out-pointers (A11). The libevent calls at `:168,178,183` stay as long as `tr-libevent-sys` exists.
- **Sys-crate link tests (33).** These are FFI-required by design. They disappear only with their crate (separate replacement table).

## Rewrite candidates

- **R1 `scripts/soak-long.sh` (175 lines).**
  - Why rewrite: it is a sed-renamed fork of `scripts/soak.sh`. The status heredoc, the BIN_DIR copies, the start-info block and the container names are duplicated (`soak-long.sh:39-69,114-143` vs `soak.sh:33-64,80-109`). Its fixes (B10, B11) would have to be made twice.
  - Target design: `soak.sh` takes `PROJ`, the data root, the image tags and the default `SOAK_TIMEOUT` from the environment.
  - `soak-long.sh` becomes a 10-line wrapper that sets those and snapshots the images, binary and tools (the only real difference). The compose file stays parametrised by env, so it no longer has to be rewritten with sed.
  - Risk: low-medium. A 72 h soak is the evidence, so the output paths (`target/soak-long`, `ci-logs/soak-long`) and container names must stay identical.
  - Behaviour check: a short run (`SOAK_TIMEOUT=600`) through both entry points. Diff the generated `compose.yml`, `info` and the `status` output against the current scripts.
- **R2 the plumbing of `tools/difftest/src/bin/difftest_peer/session_modes.rs`.** The protocol logic stays.
  - Why rewrite: B26 and 6 removable `unsafe` share one cause. Raw fds use `-1` sentinels (`:588-613,669`), pointers are smuggled as `usize` (`:150,351,359-360,620`), and every wait drops its timeout.
  - Patching each site keeps the pattern; a small owned-handle layer removes it.
  - Target design:
    - `on_session` returns `Result<(), Timeout>`, and the callers abort with a HARNESS record.
    - Sockets are `UnixStream`/`TcpStream` (an `Option` instead of the sentinels).
    - Shared state is `Arc`.
    - One helper replaces the five copies of `Arc<Mutex<Option<..>>>` plus write-back (`:419-422,479-484,623-649,706-709,742-747`).
  - Risk: medium. The record stream must stay byte-identical to the C++ driver (`tools/difftest/cpp/driver_peer_session.inc`).
  - Behaviour check: `scripts/difftest-peer.sh --modes msgs,handshake` on the existing corpus with 100 % agreement, before and after.

## Rustification

- **Panic message (`difftest-lib.rs:389-396`, `difftest-peer.rs:446-453`, `main.rs:237-244`).** Replace the global `PANIC_MSG` plus hook with `catch_unwind`'s payload: `downcast_ref::<&str>()`/`::<String>()`. (std)
- **Byte copies.**
  - `unhex` (`difftest-lib.rs:56-64`) should use `u8::from_str_radix`; see B25.
  - `Reader::bytes` (`difftest-peer.rs:201-209`) and the id copy (`:325-330`) should be slice copies.
- **`difftest/src/main.rs:32-84`.** It matches `v.index()` against magic 0..7. Match the typed variant once A08 exposes it.
- **`session_modes.rs`.**
  - `:493-495`: replace the tuple plus `#[allow(dead_code)]` with a named owner.
  - `:505-516`: replace the manual find loop with `values().find(..).copied()`.
  - `:548-553`: keep the table, because it mirrors the C++ `Modes[]`, but name the index (`flags & 3`).
- **`lib_dht.rs`.**
  - `:85-113`: make the inner timer of `MockTimer` non-optional; that removes seven `unwrap`s.
  - `:124`: `pub fn new(evb: *mut event_base)` is a safe fn over a raw pointer. Make it `unsafe fn` or take a small owned `EventBase` wrapper.
- **`tools/line-check`.**
  - `src/lib.rs:252`: `scaffold` should return a small error enum instead of `Result<String, String>`.
  - `src/main.rs:45`: borrow instead of `arg.clone()`.
  - `tests/cli.rs:16`: take `&Path` instead of `&PathBuf`.
- **`tr-crcany-sys/build.rs:22-28` and `tr-wildmat-sys/build.rs:22`.** Use `bindgen::Builder::header(path)` instead of building a wrapper with a quoted absolute path.
- **`tr-dht-sys/tests/link.rs:8-17,86-88`.** Use `libc::sendto` and `libc::AF_INET` through a `libc` dev-dependency instead of hand-written declarations.

## Simplification (DRY/YAGNI/KISS, complexity)

- **Sys build scripts.**
  - Derive each define once:
    - `tr-libnatpmp-sys/build.rs:21-22,41-42`
    - `tr-miniupnpc-sys/build.rs:52,90`
    - `tr-libutp-sys/build.rs:32-35,51`
    - `tr-libpsl-sys/build.rs:57,59,71`
  - Replace the one-element loops in `tr-crcany-sys/build.rs:12-28` and `tr-wildmat-sys/build.rs:12-22` with direct calls.
  - Delete the `EV_ET`/`EV_CLEAR`/`EV_SIGNAL` allowlist entries (`tr-libevent-sys/build.rs:90-92`); nothing in the repo uses them.
  - Do not add a shared build-helper crate (YAGNI): the scripts differ per library, and several crates may be retired by the replacement table.
- **Dockerfiles.**
  - Merge the three apt layers in `docker/dev/Dockerfile:4-27`.
  - The locale block is duplicated (`docker/dev/Dockerfile:11-14`, `docker/reference/Dockerfile:28-31`). That is acceptable across two images; leave it.
  - Remove `upstream/.git` in `docker/reference/Dockerfile.dockerignore:3`, which is redundant with `**/.git`.
- **Compose files.** Use YAML anchors for the repeated mounts and env:
  - `docker/swarm/compose.yml:49-82`
  - `compose.u8.yml:13-26`
  - `docker/soak/compose.yml:48-92`
  - `docker/u11/compose.yml:28-50`
  - Also drop the second `/cfg/<daemon>` mount in `compose.u8.yml:27-32`, since `compose.yml:121-124` already mounts the volumes at `/cfgs/<daemon>`; point `scen_u8.py` at `/cfgs`.
  - Move `cap_add: [NET_ADMIN]` from `x-common` to the daemon services in `docker/u11/compose.yml:7` (least privilege).
- **Entry scripts.** Fold `docker/swarm/daemon-entry.u8.sh` into `daemon-entry.sh` with an `if [ -f /cfg/u8-overrides.json ]` block, and drop the u8 mount override.
- **Shell helpers.** Create one `scripts/lib.sh` for:
  - `bounded()`: `docker-ci.sh:27`, `docker-smoke.sh:214`, plus the inline copy at `:274`.
  - The six-fold "run detached, wait_healthy, logs, die" sequence (`docker-smoke.sh:148-334`).
  - The argument and root setup of the three difftest scripts (`difftest-lib.sh:7-24`, `difftest-parsers.sh:10-30`, `difftest-peer.sh:7-39`).
  - Also add `command -v perl` to the docker-ci preflight (`:43`).
- **Small script fixes.**
  - `difftest-parsers.sh:50,58` defines `bs()` twice and hard-codes `/w/target/difftest` at `:52-61`; use `$work`.
  - `disk-compat.sh:87-149`: one Python helper for the three JSON-edit heredocs. Delete the dead `cleanup()` at `:71`.
  - `soak.sh:16` (`SVCS` unused) and `:45` (a no-op `.keep` probe): delete.
  - `swarm.sh:30,35` builds the compose array twice, and `:82,86` lists the services twice.
  - `asan.sh:77`: use `$tgt`.
  - `count-stubs.sh:12` and `count-unsafe.sh:13-17` walk the crates the same way; share it.
  - `rpc-diff.sh:136-144`: one `docker create` function.
  - `real-torrent.sh:200-267`: one seeder/leecher start helper.
- **`scripts/upstream-watch.py`.**
  - `main` (`:257-484`, about 35 branches): split out the Markdown and CSV writers.
  - `hunk_range_old/new` (`:220-235`): one helper.
- **tools/difftest.** Add one `src/common.rs` used by the three bins and `lib_regress.rs` for:
  - `esc` (4 copies: `main.rs:14-26`, `lib_dht.rs:193-205`, `difftest-lib.rs:31-43`, `difftest-peer.rs:24-36`)
  - `hex` (3)
  - the panic-message capture and fd split (3)
  - the `STATUS ERR` record (`main.rs:110-195`, 3)
  - the DH setup (`difftest-lib.rs:265-278`, `difftest-peer.rs:354-358`)
  - `difftest-lib.rs:124-146` also writes the `mem/sto/spd` block twice.
- **Complexity.**
  - `session_modes.rs:541 do_handshake` (~210 lines, ~20 branches): split into setup, exchange and collect (R2).
  - `difftest-peer.rs:245 do_bitfield` (~18 branches): use a table of ops.
  - `tools/line-check/src/main.rs:25 run` (~18 branches): split argument parsing from per-file checking.
  - `tools/line-check/src/lib.rs:133,147,164`: write the `first.get_or_insert_with` triple once.
  - `lib.rs:292` and `tests/cli.rs:12`: one `upstream_dir`.

## TEST-ONLY candidates

These are for the plan's final dead-code unit only. Each binding is allowlisted in a sys `build.rs` and referenced only by that crate's own `tests/link.rs` (grep over `crates/` and `tools/`):

- `libdeflate_crc32`: `tr-libdeflate-sys/build.rs:66`, used only in `tests/link.rs`.
- `psl_is_public_suffix`: `tr-libpsl-sys/build.rs:78` ("smoke test only").
- `strupnperror`: `tr-miniupnpc-sys/build.rs:99`, used at `tests/link.rs:7,9`.
- `evbuffer_remove`: `tr-libevent-sys/build.rs:28`, used at `tests/link.rs:17`.

In the final unit, retarget each link smoke test to a binding production code uses, and keep the test:

| test-only binding | retarget the link test to |
|---|---|
| `libdeflate_crc32` | `libdeflate_gzip_compress` |
| `psl_is_public_suffix` | `psl_registrable_domain` |
| `strupnperror` | `upnpDiscover` (already called) |
| `evbuffer_remove` | `evbuffer_get_length` / `evbuffer_drain` |

Then drop the allowlist entry. Nothing else in the area qualifies. See the rejected list for `evutil_socketpair`, `ping_list`/`repo_file` and the dht stubs.

## Rejected haiku claims

**ci-logs and sys crates**

- `ci-logs/u10c/bench-rust-main.rs.md` BUG 10-26: `DH::new` only copies 20 bytes (`peer_mse.rs:79-83`), which is negligible next to `powm`, and the file is frozen evidence of the T178 bundle.
- `tr-crcany-sys/build.rs.md` BUG 27: a `"` in the build path fails the build loudly; nothing misbehaves silently. Moved to Rustification (`.header()`).
- `tr-curl-sys/tests/link.rs.md` BUG 17: the "OpenSSL" assertion pins the supported configuration (D-009: Debian libcurl via pkg-config; the dev image ships `libcurl4-openssl-dev`).
- `tr-libdeflate-sys/tests/link.rs.md` BUG, production half (`rpc_server.rs:1115`): this is upstream-identical. It is safe because `iov_len` bounds the write and 0 falls back to plain output. Gzip output larger than the deflate bound is larger than the input, so it would never be used anyway. The test half is B22.
- `tr-dht-sys/tests/link.rs.md` TEST-ONLY stubs: these are link scaffolding that `dht.c` requires, not production API.
- `tr-libevent-sys/build.rs.md` TEST-ONLY `evutil_socketpair`: `handshake_test.rs` uses it, and that test is upstream-derived and tests production code. Keep it.

**docker**

- `docker/soak/compose.yml.md` BUG 39-98 (no defaults): the file is only driven by `soak.sh:18-21` and `soak-long.sh:21-24`, which export all three variables.
- `docker/soak/daemon-entry.sh.md` BUG 16 (30000 s): this safety net is consistent with the default soak (28800 + 600 s).
- `docker/soak/daemon-entry.sh.md` BUG 16 (log level): the soak uses `info` by design. Not a defect.
- `docker/swarm/daemon-entry.u8.sh.md` BUG 8: regenerating from the base settings plus the overrides is intended (header `:2-5`), and the restart settings come from the overrides (`scen_u8.py:816-866`).
- `docker/u11/compose.yml.md` BUG 7 (NET_ADMIN on tracker and driver): this is an internal-network harness with no wrong result. Moved to Simplification (least privilege).
- `docker/u11/compose.yml.md` BUG 28-81 (no defaults): `scripts/u11.sh:12-13` always exports them.
- `docker/{soak,swarm}/settings.json.md` DRY merge: two static 67-line files that differ in 3 keys are simpler than a merge step (KISS).

**scripts**

- `scripts/asan.sh.md` BUG 77: same value as `$tgt`, so DRY only.
- `scripts/count-unsafe.sh.md` BUG 59: it needs a multi-line string line that starts with `// SAFETY:` right above an `unsafe`. There is none, and the effect would only be a count.
- `scripts/disk-compat.sh.md` BUG 25: the work dir `target/disk-compat` is fixed too, so concurrent runs are unsupported by design.
- `scripts/docker-ci.sh.md` BUG 62: it fails closed with an explicit unbound-variable error and a non-zero exit.
- `scripts/docker-ci.sh.md` BUG 26-27 (perl): fails closed. The preflight is moved to Simplification.
- `scripts/miri.sh.md` BUG 37,65: appending across runs is documented (`:37`, "rm it for a fresh pass"). The exit status is B5.
- `scripts/smoke-webui.sh.md` BUG 27: the script runs inside the `--rm` dev container (`:8-9`), so the temp dir and the daemon go away with it.
- `scripts/soak-long.sh.md` BUG 13: the only run from the copy (`:78`) sets `SOAK_ROOT`.
- `scripts/soak-long.sh.md` BUG 32: `SRC_BIN` is documented as repo-relative (`:11`) and fails closed with a clear message.
- `scripts/soak.sh.md` BUG 20: not a defect.
- `scripts/soak.sh.md` BUG 45: a no-op, not a bug. Moved to Simplification.
- `scripts/swarm.sh.md` BUG 93-96: `swarm.py` returns 1 when any scenario FAILs (`tools/swarm/swarm.py:578`), so `rc` reflects the status.
- `scripts/swarm.sh.md` BUG 89-92: a zero exit always comes with a RESULT line (`swarm.py:546`), and unknown names return 2.
- `scripts/upstream-watch.py.md` BUG 190-191: by the marker format, a section runs to the next `//@` (the same rule as `tools/line-check/src/lib.rs:96-102`).
- `scripts/upstream-watch.py.md` BUG 248-251: `\...` renders as `...` in Markdown. Cosmetic.
- `scripts/upstream-watch.py.md` BUG 433: notes are fixed strings and git paths; none contains `|`.

**tools/difftest**

- `tools/difftest/src/bin/difftest-lib.rs.md` BUG 451-452: the comparators index records by case number (`compare_lib.py:90,118`), so a truncated stream shows up as differences.
- `difftest-peer.rs.md` BUG 155-157: this mirrors the C++ driver (`cpp/driver_peer.cc:205-214`: `nullptr` with the size) and is an intended input to the callee.
- `difftest-peer.rs.md` BUG 172-177: this mirrors `driver_peer.cc:229-230`. The probe is differential, not semantic.
- `difftest-peer.rs.md` BUG 481: inputs come from one generated corpus directory per mode (`difftest-peer.sh:35-36`), so basenames are unique.
- `difftest-peer.rs.md` BUG 500-502: same as difftest-lib 451-452 (`compare_peer.py` counts per input).
- `session_modes.rs.md` BUG 589-590,669: this mirrors the C++ driver (`driver_peer_session.inc:434,190`), and the second `settle` loop does the waiting.
- `session_modes.rs.md` BUG 525-529: this mirrors the C++ `pad` (`driver_peer_session.inc:383`). The handshake offers far more than 10 bytes.
- `session_modes.rs.md` BUG 548-553: this mirrors the C++ `Modes[]` (`driver_peer_session.inc:417`). `flags & 3 == 3` meaning clear-preferred is intended corpus coverage.
- `session_modes.rs.md` BUG 658-659: the record is the same as the C++ driver's NOACCEPT (`driver_peer_session.inc:477`). Diagnostic only.
- `session_modes.rs.md` BUG 667: the panic becomes a PANIC record through `catch_unwind` (`difftest-peer.rs:485`); it does not abort the driver.
- `lib_dht.rs.md` BUG 96-98: forcing a 5 ms interval is the mock's deliberate speed-up.
- `lib_dht.rs.md` BUG 113: `EvTimerMaker::create` always returns `Some`.
- `lib_dht.rs.md` BUG 168-171: `event_base_new` fails only on OOM, and the crash is loud.
- `lib_dht.rs.md` BUG 174-180 (timing): the budget mirrors the C++ driver and no flake is on record. Any change must be made in both drivers.
- `tools/difftest/tests/lib_regress.rs.md` BUG 177-181: duplicate of A12-B1 (`tr_clientForId` is a safe fn over a raw pointer).
- `lib_regress.rs.md` TEST-ONLY `ping_list`/`repo_file`: these are test helpers inside a test file, not production API.

**tools/line-check**

- `tools/line-check/src/lib.rs.md` BUG 216: markers are written and reviewed in the repo, and the file is only read. No trust boundary.
- `tools/line-check/src/lib.rs.md` BUG 88: the malformed marker is itself reported as a problem (`:88-94`), so the check fails with the real cause.
- `tools/line-check/src/main.rs.md` BUG 55: the panic happens only on a closed pipe after the reader has stopped, and the exit is non-zero anyway.
- `tools/line-check/src/main.rs.md` BUG 44: the repo has no source files whose names start with `-`.
- `tools/line-check/tests/cli.rs.md` BUG 16: a style point (CI clippy passes). Moved to Rustification.

## Housekeeping and tooling

This section verifies `docs/audit/housekeeping.md` (snapshot `94a713a`; HEAD is now `6d78d2e`).

**1. `transmission-test-*` litter: count confirmed, cause corrected.**

- **Count.** 193 directories, all in `crates/libtransmission/`.
  - 156 hold `Downloads/ blocklists/ lock`, and 1 also holds `Downloads/Complete`.
  - 36 are empty.
  - `git status` shows 157.
- **Mechanism, as the housekeeping audit says.** `test_fixtures.rs:314-329` falls back to the cwd when `TMPDIR` is unset. `scripts/dev.sh` and `docker/dev/Dockerfile` set no `TMPDIR`, and cargo runs tests with cwd = `crates/libtransmission`.
- **Correction: the main producer is `scripts/miri.sh`, not rare aborts.**
  - Session init creates `Downloads/`, `blocklists/` and the config-dir `lock`, then locks it with `fcntl(F_OFD_SETLK)` (`file_posix.rs:1495`, cmd 37 = 0x25).
  - Miri does not support that command and halts the interpreter. `Drop for Sandbox` never runs, and that leaves exactly the `Downloads blocklists lock` state.
- **Evidence.**
  - `target/linux-nightly/miri-results.tsv`: of the last 300 rows, 102 are `unsupported: fcntl: unsupported command 0x25` (session, rpc, resume, torrent, torrent_metainfo, open_files, ... tests) and 37 are `timeout` (SIGTERM from `timeout`, which also skips Drop).
  - The litter clusters line up with the Miri runs (local time is UTC-3):

    | Miri run | log finished (local) | run window | litter |
    |---|---|---|---|
    | `miri-p6-I1b.log` | 11:02 | — | 10:58-11:00 |
    | `miri-p6-I3.log` | 13:31 | — | 13:27-13:28 |
    | `miri-p6-VR.log` | — | 17:41Z-17:48Z = 14:41-14:48 | 14:42-14:51 |
    | Phase 4 final Miri/ASan | 02:18 | — | 01:48-02:07 |

  - The 36 empty dirs fit tests stopped by Miri or `timeout` before session init.
- **The upstream fallback is the same** (`upstream/tests/libtransmission/test-fixtures.h:165-170`), so this is upstream-inherited in the test fixture (A13's file).

**2. `.gitignore`.**

- **Rules.** Confirmed: no rule covers `transmission-test-*`.
- **Correction: tracked bytecode.** `tools/depgraph/__pycache__/depgraph.cpython-314.pyc` is tracked (added in `0b77476` Phase 0, before the `__pycache__/` rule), so the ignore rule does not apply to it.
- **Resolved: `.claude/settings.local.json`.** It is ignored by the user's global `~/.config/git/ignore:1` (`git check-ignore -v`), not by the repo.
- **Correction: `docs/audit/`.** It is no longer untracked (it is committed).
- **Logs.** The 17 modified and 22 untracked `ci-logs` are still accurate.

**3. Scratch files.**

- **`target/` loose files.** Confirmed: the 10 files exist, and none is cited (grep of `handover/ docs/ ci-logs/ scripts/ tools/ DECISIONS.md`, excluding `docs/audit`).
- **Correction: `target/soak`.** It is cited as evidence (`docs/phase4/U6-soak.md`, `U6-soak-results.md`, `U11-stall.md`). Keep it.
- **Correction: `artifacts/reference-4.1.4.tar.gz`.** It is not unused. It is the documented backup of the reference image (`handover/phase-0.md:29` "reload it with `docker load`", `handover/phase-3.md:22`).

**4. `scripts/swarm.sh` `u7-*` glob.** Confirmed (`:61`, D-611, ledger SWARM-GLOB). Scope correction, see B16:
- `u7-trk-*` also need the route.
- 71 of the 81 `u7` logs ran with `udp-route=1`. The 10 with route=0 are the I3 and u10e runs.

**5. devcheck not in CI.** Confirmed.
- `scripts/ci-inner.sh` steps `[a]-[f]` do not call it, and `.github/workflows/ci.yml` only runs `scripts/ci.sh`.
- `tools/devcheck/devcheck.py:140` exits 1 on findings.
- `python3` is in the dev image (`docker/dev/Dockerfile:7`).
- Baseline `ci-logs/devcheck-p6-VR.log`: 0 for all checks.

**6. The rest of the audit.**
- `docs/phase6/shutdown-timing.md` is still missing.
- The D-014 "exclude tools/depgraph" text is stale; the explicit `members` are in `Cargo.toml:3-4` (D-173).

**Units** (ordered by risk; none removes a test or cited evidence)

- **HK1. Remove the 193 sandboxes.**
  - Path: `crates/libtransmission/transmission-test-*/`.
  - Gate: no dev container running (`docker ps`), then `ls -d crates/libtransmission/transmission-test-* \| wc -l` = 0.
- **HK2. Stop new litter.** Two parts:
  - (a) Add `-e TMPDIR=/tmp` to `scripts/dev.sh:15-21`. This covers `ci.sh`, `miri.sh`, `asan.sh` and `smoke-webui.sh`, because the sandboxes then die with the `--rm` container.
  - (b) In `crates/libtransmission/src/tests/test_fixtures.rs:314-329`, fall back to `std::env::temp_dir()` instead of the cwd (Linux hosts without `TMPDIR`). Record it as a DEV row; it is upstream-inherited.
  - Gate: `scripts/miri.sh session_test` and `scripts/ci.sh` leave 0 new `transmission-test-*` in the crate dir.
- **HK3. `.gitignore` and tracked bytecode.**
  - Add `transmission-test-*/`.
  - Run `git rm --cached tools/depgraph/__pycache__/depgraph.cpython-314.pyc`.
  - Gate: `git ls-files \| grep -c pycache` = 0, and `git status` shows no sandboxes.
- **HK4. `ci-logs` state.** Unchanged from H4: commit with the phase-6 work or ask the owner. Do not check out the modified logs.
- **HK5. Delete the 10 `target/` loose files.** Pre-step done: none is cited.
- **HK6. `__pycache__` dirs.** As H6, plus HK3 for the tracked one.
- **HK7. Trim per-unit build dirs.** As H7, but keep `target/soak` (cited) as well as `target/linux`, `target/soak-long` and `target/wt`.
- **HK8. `target/debug` (874 MB).** Removable. Keep `artifacts/reference-4.1.4.tar.gz` unless the owner accepts rebuilding the reference from `docker/reference/Dockerfile`.
- **HK9. Swarm route (B16).**
  - Change `scripts/swarm.sh:61` to `tracker-smoke*\|utp*\|udp*\|dht*\|lpd*\|u7-*`, and update the comment at `:25-27`.
  - Needs owner sign-off, because D-611 kept `scripts/` with the upstream-watch track.
  - Gate: `u7-lpd-ref-to-rs` and `u7-trk-ref-to-rs` log `udp-route=1` and pass.
- **HK10. devcheck in CI.**
  - Add `step "[g] devcheck"; python3 -I tools/devcheck/devcheck.py /w` to `scripts/ci-inner.sh` before "CI PASSED".
  - Gate: the step exits 0 and `scripts/ci.sh` passes.
- **HK11. Harness exit codes.** Covers B4 `asan.sh`, B5 `miri.sh`, B6 `rpc-diff.sh` and B7 `smoke-webui.sh`. Gate: each script exits non-zero on an injected failure and 0 on the current tree.
- **HK12. Docker image staleness inputs (B8).** Use one file list shared by `docker/daemon/Dockerfile:22-25`, `docker-ci.sh:44-57` and `docker-build.sh:54`. Gate: `DOCKER_CI_CHECK_ONLY=1` flags an image after an `entrypoint.sh` edit.
- **HK13. Audit coverage gap.** Add per-file audit tasks for the area files that have no finding file.
  - Python: `tools/swarm/*`, `tools/soak/*`, `tools/rpcdiff/*.py`, `tools/diskcompat/*.py`, `tools/realtorrent/*.py`, `tools/devcheck/devcheck.py`, `tools/depgraph`, `tools/overloads`, `tools/gen-mods`, `tools/pass-compare`, `tools/u10c`, `tools/u11`, `tools/u10d/check.py`, `tools/difftest/*.py`. That is about 15k lines; the largest are `rpcdiff/gen_corpus.py` (1103), `swarm/scen_u8.py` (1041), `swarm/scen_u7.py` (955), `soak/driver.py` (850), `difftest/gen_corpus.py` (746) and `depgraph.py` (717).
  - C++ and C: `tools/difftest/cpp/*` (about 2.2k) and `tools/difftest/timeshim.c`.
  - Shell: `tools/difftest/*.sh` and `tools/swarm/ut_udp.sh`.
  - Data: the `Cargo.toml` files and the `ci-logs/u10c` data files.
  - Risk: none (read-only).
- **HK14. `docs/phase6/shutdown-timing.md`.** The owner decides (H11 stands).

## Coverage

Finding files read (98):

- docs/audit/files/ci-logs/u10c/bench-rust-main.rs.md
- docs/audit/files/crates/tr-crcany-sys/build.rs.md
- docs/audit/files/crates/tr-crcany-sys/src/lib.rs.md
- docs/audit/files/crates/tr-crcany-sys/tests/link.rs.md
- docs/audit/files/crates/tr-curl-sys/build.rs.md
- docs/audit/files/crates/tr-curl-sys/src/lib.rs.md
- docs/audit/files/crates/tr-curl-sys/tests/link.rs.md
- docs/audit/files/crates/tr-dht-sys/build.rs.md
- docs/audit/files/crates/tr-dht-sys/src/lib.rs.md
- docs/audit/files/crates/tr-dht-sys/tests/link.rs.md
- docs/audit/files/crates/tr-libb64-sys/build.rs.md
- docs/audit/files/crates/tr-libb64-sys/src/lib.rs.md
- docs/audit/files/crates/tr-libb64-sys/tests/link.rs.md
- docs/audit/files/crates/tr-libdeflate-sys/build.rs.md
- docs/audit/files/crates/tr-libdeflate-sys/src/lib.rs.md
- docs/audit/files/crates/tr-libdeflate-sys/tests/link.rs.md
- docs/audit/files/crates/tr-libevent-sys/build.rs.md
- docs/audit/files/crates/tr-libevent-sys/src/lib.rs.md
- docs/audit/files/crates/tr-libevent-sys/tests/link.rs.md
- docs/audit/files/crates/tr-libnatpmp-sys/build.rs.md
- docs/audit/files/crates/tr-libnatpmp-sys/src/lib.rs.md
- docs/audit/files/crates/tr-libnatpmp-sys/tests/link.rs.md
- docs/audit/files/crates/tr-libpsl-sys/build.rs.md
- docs/audit/files/crates/tr-libpsl-sys/src/lib.rs.md
- docs/audit/files/crates/tr-libpsl-sys/tests/link.rs.md
- docs/audit/files/crates/tr-libutp-sys/build.rs.md
- docs/audit/files/crates/tr-libutp-sys/src/lib.rs.md
- docs/audit/files/crates/tr-libutp-sys/tests/link.rs.md
- docs/audit/files/crates/tr-miniupnpc-sys/build.rs.md
- docs/audit/files/crates/tr-miniupnpc-sys/src/lib.rs.md
- docs/audit/files/crates/tr-miniupnpc-sys/tests/link.rs.md
- docs/audit/files/crates/tr-openssl-sys/build.rs.md
- docs/audit/files/crates/tr-openssl-sys/src/lib.rs.md
- docs/audit/files/crates/tr-openssl-sys/tests/link.rs.md
- docs/audit/files/crates/tr-wildmat-sys/build.rs.md
- docs/audit/files/crates/tr-wildmat-sys/src/lib.rs.md
- docs/audit/files/crates/tr-wildmat-sys/tests/link.rs.md
- docs/audit/files/docker/daemon/Dockerfile.dockerignore.md
- docs/audit/files/docker/daemon/Dockerfile.md
- docs/audit/files/docker/daemon/compose.yaml.md
- docs/audit/files/docker/daemon/entrypoint.sh.md
- docs/audit/files/docker/daemon/healthcheck.sh.md
- docs/audit/files/docker/dev/Dockerfile.dockerignore.md
- docs/audit/files/docker/dev/Dockerfile.md
- docs/audit/files/docker/reference/Dockerfile.dockerignore.md
- docs/audit/files/docker/reference/Dockerfile.md
- docs/audit/files/docker/soak/compose.yml.md
- docs/audit/files/docker/soak/daemon-entry.sh.md
- docs/audit/files/docker/soak/settings.json.md
- docs/audit/files/docker/swarm/compose.u8.yml.md
- docs/audit/files/docker/swarm/compose.yml.md
- docs/audit/files/docker/swarm/daemon-entry.sh.md
- docs/audit/files/docker/swarm/daemon-entry.u8.sh.md
- docs/audit/files/docker/swarm/settings.json.md
- docs/audit/files/docker/u10c/Dockerfile.prof.md
- docs/audit/files/docker/u11/compose.yml.md
- docs/audit/files/docker/u11/daemon-entry.sh.md
- docs/audit/files/scripts/asan-leaks.py.md
- docs/audit/files/scripts/asan.sh.md
- docs/audit/files/scripts/ci-inner.sh.md
- docs/audit/files/scripts/ci.sh.md
- docs/audit/files/scripts/count-stubs.sh.md
- docs/audit/files/scripts/count-unsafe.sh.md
- docs/audit/files/scripts/dev.sh.md
- docs/audit/files/scripts/difftest-lib.sh.md
- docs/audit/files/scripts/difftest-parsers.sh.md
- docs/audit/files/scripts/difftest-peer.sh.md
- docs/audit/files/scripts/disk-compat.sh.md
- docs/audit/files/scripts/docker-build.sh.md
- docs/audit/files/scripts/docker-ci.sh.md
- docs/audit/files/scripts/docker-smoke.sh.md
- docs/audit/files/scripts/miri-native/shims.c.md
- docs/audit/files/scripts/miri.sh.md
- docs/audit/files/scripts/real-torrent.sh.md
- docs/audit/files/scripts/rpc-diff.sh.md
- docs/audit/files/scripts/smoke-webui.sh.md
- docs/audit/files/scripts/soak-long.sh.md
- docs/audit/files/scripts/soak.sh.md
- docs/audit/files/scripts/swarm.sh.md
- docs/audit/files/scripts/u10c.sh.md
- docs/audit/files/scripts/u11.sh.md
- docs/audit/files/scripts/upstream-watch.py.md
- docs/audit/files/tools/difftest/src/bin/difftest-lib.rs.md
- docs/audit/files/tools/difftest/src/bin/difftest-peer.rs.md
- docs/audit/files/tools/difftest/src/bin/difftest_peer/session_modes.rs.md
- docs/audit/files/tools/difftest/src/lib_dht.rs.md
- docs/audit/files/tools/difftest/src/main.rs.md
- docs/audit/files/tools/difftest/tests/lib_regress.rs.md
- docs/audit/files/tools/line-check/samples/altered.rs.md
- docs/audit/files/tools/line-check/samples/extra.rs.md
- docs/audit/files/tools/line-check/samples/good.rs.md
- docs/audit/files/tools/line-check/samples/missing.rs.md
- docs/audit/files/tools/line-check/samples/no_section.rs.md
- docs/audit/files/tools/line-check/samples/reordered.rs.md
- docs/audit/files/tools/line-check/src/lib.rs.md
- docs/audit/files/tools/line-check/src/main.rs.md
- docs/audit/files/tools/line-check/tests/cli.rs.md
- docs/audit/files/tools/u10d/src/main.rs.md
