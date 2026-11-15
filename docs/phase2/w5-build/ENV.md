# P2W5 ENV: build environment check

Question: is the W4 hung-container workaround (D-092: `target/linux2` + `cargo2.lock`) still needed, or are the original lock (`<scratchpad>/cargo.lock`, D-064) and target dir (`/w/target/linux`) free again?

Checked: 2026-11-15, branch `port`.

## 1. Containers

- `docker ps -a --no-trunc --filter id=e4f761f48c61`: no match. Container e4f761f48c61 is gone (not listed, running or stopped).
- No running container runs cargo (`docker top` over all running containers, no `cargo` process).
- Running containers are unrelated services (auth, hot-wallet, users, authz, etc.), most in `Restarting` state. None is a dev/test container.
- No host-side `cargo`, `rustc` or `dev.sh` process.

## 2. Lock paths (`<scratchpad>` = `/private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/96768dc3-05a5-40b3-a7a5-4a509df7d704/scratchpad`)

- `<scratchpad>/cargo.lock`: absent. The original D-064 lock is free.
- `<scratchpad>/cargo2.lock`: exists, but it is a 0-byte regular file (mtime Nov 14 23:12), not a directory. No cargo process runs, so it is stale. Left untouched as instructed. Note that a `mkdir`-based lock on this path would fail with EEXIST while the file exists.

## 3. Build with the original lock and target dir

- Took `<scratchpad>/cargo.lock` with atomic `mkdir`: succeeded.
- Ran in the foreground: `scripts/dev.sh timeout 900 cargo build --workspace` (default `CARGO_TARGET_DIR=/w/target/linux`, confirmed in `scripts/dev.sh`).
- Result: exit 0, `Finished dev profile [unoptimized + debuginfo]` in 7.51s, 4 crates compiled. Only `unused_dependencies` warnings.
- `Blocking waiting for file lock` printed 0 times. The build-directory lock on `/w/target/linux` is free.
- Released `<scratchpad>/cargo.lock` with `rmdir`: done.
- Build log: `<scratchpad>/ENV-build.log`. No tests run. No background jobs. No container stopped or killed.

## Verdict

original lock/target free: yes

The D-092 workaround (`target/linux2` + `cargo2.lock`) is no longer needed. Later workers can use the default `/w/target/linux` and `<scratchpad>/cargo.lock`. The `cargo2.lock` file is stale and can be removed in a later cleanup.
