# A52 PORT-01 fixer note (free rows)

Sites changed (crates/libtransmission/src/):
- crates/libtransmission/src/file_posix.rs:218:    // SAFETY: posix_fallocate64() on a descriptor value; failure
- crates/libtransmission/src/file_posix.rs:219:    return unsafe { libc::posix_fallocate64(fd, 0, size as libc::
- crates/libtransmission/src/file_capacity.rs:415:// SAFETY: an all-zero statvfs64 is the value-initialised C st
- crates/libtransmission/src/file_capacity.rs:416:let mut buf: libc::statvfs64 = unsafe { std::mem::zeroed() };
- crates/libtransmission/src/file_capacity.rs:420:// SAFETY: path is a NUL-terminated string and buf is a live s
- crates/libtransmission/src/file_capacity.rs:421:return if unsafe { libc::statvfs64(path, &mut buf) } != 0 {
- crates/libtransmission/src/torrent_files.rs:363:    pub fn new(path: &[u8], size: u64) -> Self {
- crates/libtransmission/src/torrent_files.rs:364:        let mut this = Self { path_: path.to_vec(), size_: siz
- crates/libtransmission/src/torrent_files.rs:677:        let mut size_per_mime_type = shim::small::UnorderedMap
- crates/libtransmission/src/makemeta.rs:494:    pub fn new(subpath: &[u8], size: u64) -> Self {
- crates/libtransmission/src/makemeta.rs:495:        let mut this = Self { subpath_: subpath.to_vec(), lowercase
- crates/libtransmission/src/makemeta.rs:653:            files.insert(TorrentFile::new(subpath, info.as_ref().un

- file_posix.rs posix_fallocate_fd: posix_fallocate64 / off64_t (sibling fallocate_fd is already Linux-only without cfg, so no cfg change).
- file_capacity.rs: statvfs64 type and call (no cfg existed; module is Linux-only like file_posix).
- torrent_files.rs primary_mime_type: map values u64, no `as usize`; consumer is only the max scan in the same function.
- makemeta.rs: TorrentFile::new takes u64; walkTree passes info.size directly (UB-makemeta-002 tag sites kept). No fmt_runtime statement touched. crates/utils/src/create.rs does not call TorrentFile::new; unchanged.
- Out of scope, untouched: web.rs, remote.rs, blocklist.rs, shim/fmt.rs.

Tests (Linux dev container, ci-logs/cargo-A52-PORT01-*.log): new port01_primary_mime_type_sums_above_4gib (tests/torrent_files_test.rs), port01_builder_keeps_5gib_file_size (sparse file, tests/makemeta_test.rs). Filters: file_posix 2, file_capacity 9, torrent_files 11, makemeta 18 (all pass; counts include the new tests). build --workspace --all-targets, clippy -D warnings, fmt check: pass. line-check OK on file_posix, torrent_files, makemeta and both test files (file_capacity.rs has no //@ marker, not checked by ci).

Unsafe per module before -> after: unchanged (file_posix, file_capacity, torrent_files, makemeta: in-place replacements, no unsafe added or removed). 64-bit behaviour unchanged; no DEV row needed. 32-bit check waived (D-672).
