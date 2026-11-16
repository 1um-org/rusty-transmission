# U0a baseline and worktree toolkit check (Phase 6)

## 1. Baseline (`scripts/ci.sh`, main tree, `target/linux` warm)

Command: `perl -e 'alarm shift; exec @ARGV or die "exec: $!"' 5400 scripts/ci.sh > ci-logs/ci-p6-u0a-baseline.log 2>&1`
(`timeout` is not installed on this macOS host; see section 3.)

Tree: `port` at fe32ab3 (Rust sources unchanged) plus the docs-only commit ae0d7be (U0b, `docs/phase6/U0-inventory.*`) which landed during the session.

| Item | Result |
|---|---|
| CI result | `CI PASSED` (exit 0), wall 240 s |
| Test binaries | 57 (every `test result:` line in the log, summed) |
| Tests | 762 passed, 0 failed, 14 ignored |
| count-unsafe (RULEBOOK §7, excludes `crates/*/src/shim/**` and `tr-*-sys`) | TOTAL unsafe=4274, SAFETY=4258, MISSING=0 |
| Shim `unsafe` keyword count (best effort, see method) | 96 lines (97 raw), in 11 of 19 `.rs` files |

Shim method: `grep -rwn unsafe crates/*/src/shim --include="*.rs"` (raw 97 lines); the 96 figure drops lines that start with `//`. Both are text matches, so they also count `unsafe` inside doc comments or strings that the checker's stripper would ignore. The shim also holds 68 `SAFETY:` comment lines. Shim files are outside the count-unsafe totals by design.

## 2. Worktree toolkit check (wip "Worker toolkit", U=u0)

Worktree `target/wt/p6-u0`, branch `p6-u0` from `port` (ae0d7be). Results:

| Step | Result | Wall time |
|---|---|---|
| `cargo build --workspace` (cold `target/linux` in the worktree; registry volume warm) | Finished, rc 0 | 42 s |
| `cargo test -p libtransmission bitfield` | 9 passed, 0 failed (rc 0) | 21 s |
| `bash /w/scripts/ci-inner.sh` (full gate G2, cold worktree target) | `CI PASSED`, rc 0, 0 MISSING; totals identical to main (unsafe 4274, SAFETY 4258); tests 762 passed / 0 failed / 14 ignored over 57 binaries | 283 s |

Log: `ci-logs/ci-p6-u0-wt.log`. The worktree and branch were removed afterwards (`git worktree remove --force`, `git branch -D p6-u0`).

## 3. Working toolkit commands (corrections in bold)

```
MAIN=/Users/amartins/Desktop/1um/rusty-transmission
U=u0
WT=$MAIN/target/wt/p6-$U
git -C $MAIN worktree add -b p6-$U $WT port        # once
run_p6() {  # shell function, not a $RUN string: a string with quoted perl code breaks on word splitting
  perl -e 'alarm shift; exec @ARGV or die "exec: $!"' 5400 docker run --rm -i --name p6-$U-build \
    -v "$WT":/w -v "$MAIN/upstream":/w/upstream:ro \
    -v rusty-transmission-cargo-registry:/usr/local/cargo/registry -w /w \
    -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=3 rusty-transmission/dev:latest "$@"
}
run_p6 cargo test -p libtransmission <filter>
run_p6 bash /w/scripts/ci-inner.sh > $MAIN/ci-logs/ci-p6-$U.log 2>&1
```

Corrections:
- **`timeout` does not exist on this host** (neither `timeout` nor `gtimeout` is on PATH). Replaced by the perl alarm wrapper above, which has the same effect: SIGALRM after N seconds kills the process (`exec` keeps the pid). Caveat: killing the `docker run` client does not necessarily stop the container; a timed-out run may leave `p6-$U-build` alive, so remove only that named container if it is left behind.
- **`$RUN` as a plain string does not work** with the perl wrapper (the quoted perl code is split on spaces when expanded). Use the function form above. The function form was re-run after the cleanup (`cargo test -p libtransmission bitfield`: 9 passed, rc 0).
- **Worktree mounts work unchanged.** The worktree's `upstream/` directory is empty (submodule not initialised), but the read-only mount from `$MAIN/upstream` supplies it; `line-check` passed inside the gate.
- **Git is not needed inside the container.** The worktree's `.git` file points outside the mount, but no step of `ci-inner.sh`, `cargo build` or `cargo test` calls git (git is used only by the soak and u11 scripts, not by the gate).
- `$RUN` with `-i` and no tty works without `-t`.
- Each worktree has its own `target/linux`, so parallel units do not contend for the cargo target dir; the registry volume is shared and safe to share.

## 4. Notes

- Cold worktree build: 42 s for `cargo build --workspace` (dev profile, registry warm). Full gate on a cold worktree target: 283 s; the warm main-tree run is 240 s.
- The soak project `soaklong` was left running throughout; no Docker resource was stopped or pruned.
