# A11 BUG-29 makemeta worker (D-1713)

Base 83945db. Branch A11-BUG-29.

## What changed
- crates/libtransmission/src/makemeta.rs
  - `Progress { piece: AtomicU32, cancel: AtomicBool }` (shared via Arc) and `ChecksumJob` (owned inputs: top, file paths and sizes, total, block info, progress, hash slot). `make_checksums()` builds the job on the caller thread; the worker never sees `self`. Line ~72 and ~730-741.
  - `ChecksumJob::run() -> Result<(), tr_error>` wraps `hash()`; `hash()` writes digests into `hashes.chunks_exact_mut(20)` (no raw walk pointer). Removes two unsafe blocks and one unsafe assert (unsafe count 5 -> 2 by `grep -c unsafe`).
  - cancel and current piece go through the atomics; `checksum_status()` and `cancel_checksums()` use the Progress.
  - `save()` returns false with EINVAL when there are no piece hashes, before calling benc(), and when benc() is empty (line ~1192).
  - `piece_hashes_` is `Arc<Mutex<Vec<u8>>>`, read through `piece_hashes()` in benc().
- crates/utils/src/create.rs: unchanged (the public make_checksums()/checksum_status()/save() signatures are kept).
- crates/libtransmission/src/tests/makemeta_test.rs: two new tests at the end.

## Rows
- DEVIATIONS.md: makemeta.005, makemeta.006.
- UPSTREAM_BUGS.md: UB-makemeta-003 under "Fixed in audit (BUG-29)".
- DECISIONS.md: D-1713.

## Tests
- saveRefusesEmptyBenc: save() before make_checksums() is refused, error set, no file written. Parent: aborts in TR_ASSERT (SIGABRT, exit 101). Fixed: pass.
- cancelMidHashIsObserved: 64 MiB file, cancel_checksums() right after make_checksums(); expects ECANCELED. Parent: FAILED (cancel reset by the worker start race). Fixed: pass.
- MakemetaTest filter: 15 passed on fixed code (ci-logs/gr-A11-BUG-29-after.log).
- cargo test -p utils: ok (ci-logs/a11-BUG-29-utils-test.log).
- transmission-create: `--anonymize` (the `-x` short flag does not exist; the long flag is the only form) on a fixed tree (ci-logs/a11-BUG-29-create-cmp.log): parent and fixed .torrent byte-equal (sha256 f05f9d0e768b5957fba4b9ce619f00951b1a47966265bc3d52054592a83c0532).
- clippy -D warnings and fmt --check: rc 0 (ci-logs/a11-BUG-29-clippy.log, ci-logs/a11-BUG-29-fmt.log).
- devcheck: ci-logs/a11-BUG-29-devcheck.log.

## Logs
- ci-logs/gr-A11-BUG-29-before.log, ci-logs/gr-A11-BUG-29-after.log (in the main checkout; copies in the worktree ci-logs/).
