# RW-31f S3 record: wiring removal, `tr-libevent-sys` becomes a non-member crate

Worker 100-S3b (finishing the uncommitted edits of 100-S3). Branch C100-S3 on daf0d8d5 (S2 done). Spec: design r4
sec. 4 S3; D-10601 Q-A/Q-C, D-10603 Q-E, D-10611, D-10600 Q3, D-10602. Code commit: 598e9533.

Rebase (COORD 104): the S3 code commit is 1f31964c on 72608df6 (accepted S2 head, incl. text fix f1f41515). Its patch is
identical to 598e9533 on daf0d8d5 (`git diff daf0d8d5 598e9533` equals `git diff 72608df6 1f31964c`). The S3 logs in
ci-logs/ ran on the pre-rebase base daf0d8d5; the S3 checkpoint G0 covers the new base.

## 1. Changes (598e9533; `git diff --stat daf0d8d5 598e9533` in ci-logs/C100-S3-diff-proof.log)

| File | Change |
|---|---|
| Cargo.toml | `exclude = ["crates/tr-libevent-sys"]` after line 4 (with a one-line comment); `cmake = "0.1"` removed from `[workspace.dependencies]` |
| Cargo.lock | regenerated offline: entries `cmake` and `tr-libevent-sys` and the three `"tr-libevent-sys"` dependency lines removed (20 lines, nothing else) |
| crates/tr-libevent-sys/Cargo.toml | tools/u10d form: literal `edition = "2021"`, `license-file = "../../COPYING"`, `publish = false`, build-deps `bindgen = "0.72"`, `cmake = "0.1"`, own `[workspace]` with a two-line comment |
| crates/tr-libevent-sys/Cargo.lock | new, generated offline from vendor/ (`cargo generate-lockfile --offline`, ci-logs/C100-S3-locks.log); 30 packages, versions equal to the root lock's |
| crates/tr-libevent-sys/{build.rs,src/,tests/link.rs} | byte-identical: `git diff --stat daf0d8d5 598e9533 -- <them>` and against port eef63d4d both empty |
| crates/libtransmission/Cargo.toml:25, crates/daemon/Cargo.toml:15, tools/difftest/Cargo.toml:12 | `tr-libevent-sys` dependency removed |
| tools/u10d/Cargo.lock | only the `cmake` and `tr-libevent-sys` entries and the one dependency line removed (18 lines; ci-logs/C100-S3-u10d-lock.diff) |
| .cargo/config.toml:10 | comment only: new recipe `cargo vendor --locked --sync crates/tr-libevent-sys/Cargo.toml vendor` after any Cargo.lock change (root or tr-libevent-sys), same commit; plus the cargo 1.100 artefact note (D-10611). No config key changed |
| crates/README.md (tr-libevent-sys section) | one paragraph added: non-member crate, the test command, the vendor recipe |
| scripts/miri.sh 26, 42 | libevent dropped from the callback comment; the `libevent_*.a` `ls` removed |
| scripts/asan-leaks.py 27 | `tr_libevent_sys` removed from WS_CRATES |

Remaining mentions of tr-libevent-sys outside the crate are comments (ev_loop.rs, rpc_server.rs, rw31f tests) and a
docs/ file that is not built (same log). Unsafe: 0 counted (sys crates are outside count-unsafe).

## 2. D-10601 Q-A conditions

1. No libevent symbol in the release daemon (ci-logs/C100-S3-release-nm.log): `scripts/dev.sh cargo build --release
   -p daemon` rc 0; design grep `nm target/linux/release/transmission-daemon | grep -cE " [A-Za-z] (event_|evthread_|
   evutil_|evbuffer_|evhttp_|bufferevent_|evconnlistener_)"` = 0. The task grep `event_base_new|evthread|evbuffer` has
   2 hits, both Rust v0-mangled libtransmission symbols (`_RNv...rpc_http20evbuffer_readln_crlf`,
   `_RNv...ev_loop8evcompat14event_base_new`); with mangled names excluded (`grep -vE " _R| _ZN"`) it is 0.
   `cargo tree -p daemon -i tr-libevent-sys` and `cargo tree --workspace -e all -i tr-libevent-sys` / `-i cmake`:
   "package ID specification ... did not match any packages" (ci-logs/C100-S3-cargo-tree.log); `cargo tree --workspace
   -e all` has 0 lines matching libevent|cmake.
2. No build of it (ci-logs/C100-S3-build-vv.log): fresh `scripts/dev.sh cargo build --workspace -vv` rc 0 (65
   Compiling lines); `grep -cE "Compiling (tr-libevent-sys|cmake) "` = 0. The 4 case-insensitive mentions of
   libevent|cmake are libz-sys's `zng/cmake.rs` rerun line and miniupnpc's `miniupnpcstrings.h.cmake`. The G0-log form
   of this condition is the COORD's S3-head checkpoint.
3. Documented command (crates/README.md): `scripts/dev.sh cargo test --manifest-path crates/tr-libevent-sys/Cargo.toml`
   rc 0, link.rs 3/3 (evbuffer_round_trip, evhttp_new_succeeds, zero_timeout_timer_fires_once)
   (ci-logs/C100-S3-libevent-sys-tests.log).
4. Final fate DC-04: pointer written by S5.

D-10600 Q3: the two migrated link tests pass in libtransmission: `cargo test -p libtransmission --lib rw31f_migrated`
17/17 incl. `link::evbuffer_round_trip`, `link::evhttp_new_succeeds` (ci-logs/C100-S3-migrated-link-tests.log).

## 3. Tests and checks

- `scripts/dev.sh cargo test --workspace` rc 0: 2334 passed, 0 failed, 12 ignored (ci-logs/C100-S3-test-workspace.log).
  S2: 2337/0/12. Difference -3 = tr-libevent-sys/tests/link.rs (3 tests) no longer in the workspace; its unittests
  (0) and doc-tests (0) binaries also left (53 -> 51 `Running`, 68 -> 65 result lines). The 3 tests run under the
  documented command (2.3). No test changed.
- fmt `cargo fmt --all --check` rc 0; clippy `cargo clippy --workspace --all-targets -- -D warnings` rc 0; line-check
  (ci-inner.sh lines 28-60, incl. self-test) rc 0; devcheck rc 0 (ci-logs/C100-S3-{fmt,clippy,line-check,devcheck}.log).

## 4. Vendor recipe proof (D-10603 Q-E in the D-10611 form)

Run in the S3 worktree only; vendor/ restored with `git checkout -- vendor/` after each run (`git status --porcelain
vendor/` = 0 lines after). vendor/ is not refreshed in this unit.

- New recipe, head 598e9533: `scripts/dev.sh cargo vendor --locked --sync crates/tr-libevent-sys/Cargo.toml vendor`
  rc 0, 55 crates vendored (ci-logs/C100-S3-vendor-new-recipe.log; the first run of 100-S3 gave the same 32 paths,
  ci-logs/C100-S3-vendor-proof.log).
- Current recipe on port's state: Cargo.toml, Cargo.lock and the four touched Cargo.toml files checked out from
  daf0d8d5, `git diff --stat eef63d4d -- <them> vendor` empty (byte-identical to unchanged port eef63d4d):
  `scripts/dev.sh cargo vendor --locked vendor` rc 0, 55 crates (ci-logs/C100-S3-vendor-baseline-recipe.log; the
  COORD's earlier port run, ci-logs/C100-S3-vendor-baseline-port.log, vendored the same 55 crates). Files restored.
- Comparison (ci-logs/C100-S3-vendor-compare.log): `cmp` of the two `git status --porcelain vendor/` listings: equal;
  `cmp` of the per-path kind listings: equal.

Both listings (identical, 32 paths). Kind: C = only an added `"$comment"` key; C+F = `"$comment"` added and
`tests/fst/.gitignore` removed from `files` (no file added or changed, `package` checksum same); D = deleted.

| # | path (` M` unless noted) | kind |
|---|---|---|
| 1-8 | vendor/{aho-corasick,bindgen,bitflags,cc,cexpr,cfg-if,clang-sys,cmake}/.cargo-checksum.json | C |
| 9-16 | vendor/{either,find-msvc-tools,glob,itertools,libc,libloading,log,memchr}/.cargo-checksum.json | C |
| 17-24 | vendor/{minimal-lexical,nom,paste,pkg-config,prettyplease,proc-macro2,quote,regex-automata}/.cargo-checksum.json | C |
| 25-29 | vendor/{regex-syntax,regex,rustc-hash,shlex,syn}/.cargo-checksum.json | C |
| 30 | vendor/unicode-ident/.cargo-checksum.json | C+F |
| 31 | ` D` vendor/unicode-ident/tests/fst/.gitignore | D |
| 32 | vendor/windows-link/.cargo-checksum.json | C |

So: 31 `.cargo-checksum.json` (30 C + unicode-ident) + 1 deletion = 32 paths in both, path for path and kind for kind;
no crate source changes; vendor/cmake stays. This is the cargo 1.100 artefact noted at .cargo/config.toml:10.

## 5. tools/u10d/Cargo.lock note (D-10611)

S3 removes only `cmake`, `tr-libevent-sys` and the `"tr-libevent-sys"` dependency line (18 lines). The lock was stale
before S3: a full offline regeneration adds 20 packages (adler2 ... windows-sys, ci-logs/C100-S3-u10d-regen-check.log,
-full-regen.diff, -min-vs-regen.diff). The full regeneration is a final project step, not done here.

## 6. link.rs tests and their workspace counterparts

- `evbuffer_round_trip` and `evhttp_new_succeeds` (crates/tr-libevent-sys/tests/link.rs) are migrated per D-10600 Q3.
- `zero_timeout_timer_fires_once` (crates/tr-libevent-sys/tests/link.rs:26) continues as golden L9
  `l9_zero_timeout_timer_fires_once` at crates/libtransmission/src/tests/rw31f_loop_cases.rs:434 (header :425; pointer at
  crates/libtransmission/src/tests/rw31f_migrated.rs:9). Callback and body are byte-identical apart from the SAFETY lines
  (design sec. 3.4). It passes in the S3 log.
- Workspace test names S2 -> S3 differ by exactly these three (2337/0/12 -> 2334/0/12).

