# BUG-88 note (A95, worker 95-B88)

## Upstream reading (libtransmission/inout.cc)
- `get_fd` :93-96: `if (auto const found = tor.find_file(file_index); found) { return open_files.get(..., found->filename(), prealloc, file_size); }`. The result of a failed open is `{}`; `error` is not touched. open-files.cc:190-198 only logs "Couldn't open '<path>'" and returns `{}`.
- `read_or_write_bytes` :146-149: `if (!fd || error) { return; }` returns without error. `read_or_write_piece` loops on `!error`, so it ends normally; `tr_ioWrite` (:256-269) returns `error.code()` = 0 and `error` is empty, so the torrent gets no local error. Only the create branch (file not found) sets "Couldn't get '{path}'".
- Verdict: (b). Upstream drops the write too. Fix sets the error; UB-inout-002 (UPSTREAM_BUGS.md) and DEV inout.014 filed; LEDGER row BUG-88.

## Fix (crates/libtransmission/src/inout.rs, get_fd)
Found-branch: on a failed `get__2`, `err = errno()` (EIO if 0), `open_failed = true`, the create branch is skipped, and the common `error.set("Couldn't get '{path}': ...")` runs. `tr_ioWrite` returns nonzero and `tr_ioWrite_failed` sets the local error and stops the torrent. Reads get the error too (rc nonzero from `tr_ioRead`). torrent.rs, cache.rs, session.rs unchanged.

## Test (tests/bug88_regress.rs, 1 line in tests/mod.rs)
`Bug88Test_write_to_existing_unopenable_path_reports_error`: Complete zero torrent, verified, fd pool closed, data file 0 replaced by a directory (find_file still finds it; open for write gives EISDIR even as root), `tr_ioWrite` of block 0. Asserts rc != 0 and `error().error_type() == TR_STAT_LOCAL_ERROR`. Before the fix: FAILED (rc 0, error type 0). After: ok. Filter `bug88`: 0 passed 1 failed -> 1 passed 0 failed.
Module filters before/after (lib tests): inout 1, cache 23, bug38c 1, move 60, all passed both times. No existing test line changed.
