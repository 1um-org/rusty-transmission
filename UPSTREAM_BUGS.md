# Upstream bugs

Append-only list of bugs or undefined-behaviour sites found in upstream Transmission 4.1.4 while translating (RULEBOOK §3.2). They are translated faithfully and never fixed here.

## Entry format

```
## UB-<module>-<NNN>
- upstream: <path relative to upstream/>:<line>
- rust: <path of .rs file>   (anchor: `// [upstream-bug: UB-<module>-<NNN>]`)
- kind: <logic | ub-integer | ub-memory | race | leak | assertion-vacuous | other>
- what: <one or two sentences: what the code does>
- why-bug: <one or two sentences: why it is wrong or suspicious>
- translated-as: <faithful behaviour | panics>
- status: <open | confirmed-upstream | fixed-upstream>
```

## Entries

<!-- append below this line; do not reorder or edit earlier entries -->

## UB-bitfield-001
- upstream: libtransmission/bitfield.cc:153
- rust: crates/libtransmission/src/bitfield.rs (not yet translated; found while writing the rulebook)
- kind: assertion-vacuous
- what: `TR_ASSERT(ret <= (begin - end));` at the end of `tr_bitfield::count_flags(begin, end)`, where `begin < end` is asserted earlier and both are `size_t`.
- why-bug: `begin - end` wraps to a huge unsigned value, so the assertion can never fail. The intended bound is almost certainly `end - begin`.
- translated-as: faithful behaviour (`TR_ASSERT!(ret <= begin.wrapping_sub(end))`)
- status: open

## UB-tr_strbuf-001
- upstream: libtransmission/tr-strbuf.h:54
- rust: crates/libtransmission/src/tr_strbuf.rs   (anchor: `// [upstream-bug: UB-tr_strbuf-001]`)
- kind: logic
- what: The move constructor and move assignment move the fmt buffer and call ensure_sz() only on the destination.
- why-bug: The moved-from tr_strbuf is not re-terminated, so its c_str() may not be NUL-terminated and strlen(c_str()) != size().
- translated-as: faithful behaviour (Rust move; the moved-from value is unusable)
- status: open

## UB-tr_arc4-001
- upstream: libtransmission/tr-arc4.h:45
- rust: crates/libtransmission/src/tr_arc4.rs   (anchor: `// [upstream-bug: UB-tr_arc4-001]`)
- kind: ub-integer
- what: `init()` computes `i % key_length` with no check that key_length is non-zero, and reads `key` through a byte pointer at that index.
- why-bug: With key_length == 0 the modulo is a division by zero (undefined behaviour in C++); with a too-short key the read is out of bounds. Callers are not checked here.
- translated-as: panics
- status: open

## UB-crypto_utils-001
- upstream: libtransmission/crypto-utils.h:267
- rust: crates/libtransmission/src/crypto_utils.rs   (anchor: `// [upstream-bug: UB-crypto_utils-001]`)
- kind: logic
- what: tr_rand_int(0) computes upper_bound - 1 on an unsigned type, wrapping to T::MAX, and returns a value over the whole range.
- why-bug: The documented range [0...upper_bound) is empty for 0; callers such as peer-mgr.cc:2184 may pass 0.
- translated-as: faithful behaviour
- status: open

## UB-log-001
- upstream: libtransmission/log.cc:165
- rust: crates/libtransmission/src/log.rs   (anchor: `// [upstream-bug: UB-log-001]`)
- kind: race
- what: tr_logGetLevel, tr_logSetLevel and tr_logSetQueueEnabled read and write log_state.level and log_state.queue_enabled_ without taking message_mutex_, while logAddImpl reads queue_enabled_ under the lock.
- why-bug: Plain (non-atomic) accesses from several threads to the same variables are a data race, undefined behaviour in C++.
- translated-as: faithful behaviour
- status: open

## UB-log-002
- upstream: libtransmission/log.cc:211
- rust: crates/libtransmission/src/log.rs   (anchor: `// [upstream-bug: UB-log-002]`)
- kind: ub-memory
- what: tr_logGetTimeStr dereferences the result of std::localtime without a null check.
- why-bug: localtime returns null for times it cannot represent (null dereference), and its static result buffer is shared between threads.
- translated-as: faithful behaviour
- status: open

## UB-benc-001
- upstream: libtransmission/benc.h:218
- rust: crates/libtransmission/src/benc.rs   (anchor: `// [upstream-bug: UB-benc-001]`)
- kind: logic
- what: `ParserStack::current() const` returns `Node&` (non-const) from `stack[depth]`, where `stack` is a const member inside a const method.
- why-bug: This does not compile if the const overload is ever instantiated (binding `Node&` to a const element); it is never used in 4.1.4.
- translated-as: faithful behaviour (returns `&ParserStack__Node`, a shared reference, since safe Rust cannot return `&mut` from `&self`)
- status: open

## UB-utils-001
- upstream: libtransmission/utils.h:97
- rust: crates/libtransmission/src/utils.rs   (anchor: `// [upstream-bug: UB-utils-001]`)
- kind: ub-integer
- what: `tr_strlower`/`tr_strupper` pass a `char` straight to `std::tolower`/`std::toupper`, which take an int that must be representable as unsigned char or EOF.
- why-bug: on platforms where `char` is signed, bytes above 127 give negative values, which is undefined behaviour.
- translated-as: faithful behaviour (char is u8, so values are 0..=255)
- status: open

## UB-utils-002
- upstream: libtransmission/utils.cc:572
- rust: crates/libtransmission/src/utils.rs   (not anchored; see tr_strratio)
- kind: logic
- what: `tr_strratio` tests `(int)ratio == TR_RATIO_NA` / `TR_RATIO_INF` on a truncated double.
- why-bug: any ratio in (-2, 0) truncates to -1 and (-3, -2] to -2, so values that are not the sentinels are reported as none/infinity.
- translated-as: faithful behaviour
- status: open

## UB-variant_benc-001
- upstream: libtransmission/variant-benc.cc:365
- rust: crates/libtransmission/src/variant_benc.rs   (anchor: `// [upstream-bug: UB-variant_benc-001]`)
- kind: ub-memory
- what: `write_real` formats a double with `fmt::format_to` into a 64-byte stack array with no bound.
- why-bug: `{:f}` of a large double (for example 1e300) writes more than 64 characters, overflowing the array.
- translated-as: faithful behaviour for outputs up to 64 bytes; longer output is truncated by shim::format_to_n instead of overflowing
- status: open
CORRECTION UB-tr_arc4-001 | translated-as: panics only when key_length == 0 (division by zero in `i % key_length`); a too-short key is an unchecked raw read of key[i % key_length] (in bounds for any key_length > 0 whose buffer is at least key_length bytes, so the 'out of bounds' reading in why-bug applies only to a caller passing a wrong length)
CORRECTION UB-bitfield-001 | rust: crates/libtransmission/src/bitfield.rs (anchor: `// [upstream-bug: UB-bitfield-001]`)
CORRECTION UB-utils-002 | upstream: libtransmission/utils.cc:572; rust: crates/libtransmission/src/utils.rs (anchor: `// [upstream-bug: UB-utils-002]` above the `(int)ratio == TR_RATIO_NA` test in tr_strratio)
CORRECTION UB-tr_strbuf-001 | translated-as: faithful behaviour; the moved-from buffer is left as an empty Vec by mem::take (new_move / operator_move_assign), not re-terminated, as upstream does not re-terminate it

## UB-quark-001
- upstream: libtransmission/quark.cc:796
- rust: crates/libtransmission/src/quark.rs   (anchor: `// [upstream-bug: UB-quark-001]`)
- kind: ub-memory
- what: `tr_quark_get_string_view(q)` indexes `my_runtime[q - TR_N_KEYS]` for any `q >= TR_N_KEYS` with no bounds check.
- why-bug: a quark that was never returned by tr_quark_new reads past the end of the runtime vector.
- translated-as: panics (Vec indexing out of range)
- status: open

## UB-crypto_utils_openssl-001
- upstream: libtransmission/crypto-utils-openssl.cc:46
- rust: crates/libtransmission/src/crypto_utils_openssl.rs   (anchor: `// [upstream-bug: UB-crypto_utils_openssl-001]`)
- kind: race
- what: `log_openssl_error` checks and sets the function-local `static bool strings_loaded` with no synchronisation.
- why-bug: two threads logging an OpenSSL error concurrently race on the plain bool (undefined behaviour in C++); the effect is a repeated, idempotent OPENSSL_init_crypto.
- translated-as: faithful behaviour
- status: open
CORRECTION UB-variant_benc-001 | translated-as: panics (write_real asserts that the formatted double fits the 64-byte buffer; RULEBOOK 3.1: an out-of-bounds write is translated to the operation that panics)

## UB-tr_strbuf-002
- upstream: libtransmission/tr-strbuf.h:95-113
- rust: crates/libtransmission/src/tr_strbuf.rs   (anchor: `// [upstream-bug: UB-tr_strbuf-002]`)
- kind: ub-memory
- what: `at()` and `operator[]` index `buffer_` unchecked, so a position past size() but within capacity reads buffer contents that are unspecified (uninitialised beyond size()).
- why-bug: reading past size() reads unspecified memory; in Rust that cannot be done soundly.
- translated-as: panics (at()/operator[] assert pos <= size(); COORD ruling per RULEBOOK 3.1 and R4.24)
- status: open

## UB-file_piece_map-001

- upstream: libtransmission/file-piece-map.cc:145

- rust: crates/libtransmission/src/file_piece_map.rs   (anchor: `// [upstream-bug: UB-file_piece_map-001]`)

- kind: ub-memory

- what: file_offset() dereferences it->begin after std::lower_bound, which returns end() when offset is at or past the total size of the torrent.

- why-bug: dereferencing the past-the-end iterator is undefined behaviour; no caller check guards it.

- translated-as: panics (the index into file_bytes_ is out of bounds, RULEBOOK 3.1 and R4.24)

- status: open

## UB-file_posix-001

- upstream: libtransmission/file-posix.cc:397-400

- rust: crates/libtransmission/src/file_posix.rs   (anchor: `// [upstream-bug: UB-file_posix-001]`)

- kind: logic

- what: in tr_sys_path_copy, after copy_file_range fails with an errno other than EXDEV, error->set_from_errno(errno) records that errno; the user-space fallback can then succeed and the function still returns true with the error set.

- why-bug: the recorded error is stale once the fallback succeeds, so the caller sees a failure report for a successful copy (or a non-empty error on success).

- translated-as: faithful behaviour (the same set_from_errno call is made before the fallback)

- status: open

## UB-file_posix-002

- upstream: libtransmission/file-posix.cc:474

- rust: crates/libtransmission/src/file_posix.rs   (anchor: `// [upstream-bug: UB-file_posix-002]`)

- kind: logic

- what: the user-space fallback runs only when errno_cpy is 0, EXDEV or EINVAL; any other errno (ENOSYS, EOPNOTSUPP) skips the fallback and the copy fails.

- why-bug: the comment above the check says the fallback should run when certain errors were seen earlier; ENOSYS and EOPNOTSUPP from copy_file_range are the usual "not supported" results and should also fall back.

- translated-as: faithful behaviour (the same condition)

- status: open

## UB-file_posix-003

- upstream: libtransmission/file-posix.cc:933-935

- rust: crates/libtransmission/src/file_posix.rs   (anchor: `// [upstream-bug: UB-file_posix-003]`)

- kind: logic

- what: in the lock-operation switch of tr_sys_file_lock, the default case sets errno = EINVAL and breaks, but fl.l_type is still 0 (F_RDLCK on Linux) and the code goes on to fcntl().

- why-bug: an invalid operation takes a shared lock instead of failing cleanly, and errno can be overwritten by the fcntl() call.

- translated-as: faithful behaviour (the arm sets EINVAL and continues to fcntl() with l_type 0)

- status: open

## UB-file_posix-004

- upstream: libtransmission/file-posix.cc:692

- rust: crates/libtransmission/src/file_posix.rs   (anchor: `// [upstream-bug: UB-file_posix-004]`)

- kind: logic

- what: in tr_sys_file_read_at, the error branch is taken when my_bytes_read == -1; a read that hits end of file returns false with no errno set, and the caller then reports whatever stale errno it finds.

- why-bug: end of file is not an error, but no error is recorded either, so the caller can report an unrelated stale errno.

- translated-as: faithful behaviour

- status: open

## UB-observable-001

- status: Fixed in audit (BUG-46, D-1300): the rewrite of observable.rs deletes operator_move_assign (the anchor no longer exists); DEV observable.007. The rust anchor `// [upstream-bug: UB-observable-001]` was removed with operator_move_assign.

- upstream: libtransmission/observable.h:40

- rust: crates/libtransmission/src/observable.rs   (anchor: `// [upstream-bug: UB-observable-001]`)

- kind: logic

- what: ObserverTag::operator=(ObserverTag&&) assigns on_destroy_ = std::move(that.on_destroy_) without first running or removing the callback it currently holds.

- why-bug: the previous subscription is overwritten without being unsubscribed, so its observer stays registered in its SimpleObservable and is never removed.

- translated-as: faithful behaviour (std::mem::take of the callback, without unsubscribing the previous one)

- status: open

## UB-getopt_test-001

- upstream: tests/libtransmission/getopt-test.cc:52-53 (runTest: expected_c[n] and expected_args[n] read after EXPECT_LT(n, expected_n))

- rust: crates/libtransmission/src/tests/getopt_test.rs   (anchor: `// [upstream-bug: UB-getopt_test-001]`)

- kind: ub-memory

- what: runTest reads expected_c[n] and expected_args[n] after a soft EXPECT_LT(n, expected_n); gtest does not stop the function, so the read goes past the expected arrays when the expectation has already failed.

- why-bug: an out-of-bounds read is undefined behaviour; it can only happen in a test that is already failing, but the failure is then hidden by the crash or garbage value.

- translated-as: faithful behaviour (the read is kept as upstream; the SAFETY note says it is in bounds only while the earlier expectation holds; RULEBOOK 1.1 D-047g)

- status: open

## UB-announce_list-001

- upstream: libtransmission/announce-list.cc:168

- rust: crates/libtransmission/src/announce_list.rs   (anchor: `// [upstream-bug: UB-announce_list-001]`)

- kind: race

- what: tr_announce_list::next_unique_id() keeps the tracker id in an unguarded function-local static and does a read-modify-write (`id++`) on it.

- why-bug: two threads that create announce lists at the same time can read the same value, so two trackers can get the same unique id that later lookups rely on.

- translated-as: faithful behaviour (an unguarded shim::Global accessed with unsafe, the same discipline as upstream)

- status: open

## UB-announce_list-002

- upstream: libtransmission/announce-list.cc:205

- rust: crates/libtransmission/src/announce_list.rs   (anchor: `// [upstream-bug: UB-announce_list-002]`)

- kind: ub-memory

- what: tr_announce_list::get_tier() dereferences the std::optional returned by tr_urlParse() (`candidate->host`, `candidate->path`) without checking it.

- why-bug: dereferencing an empty std::optional is undefined behaviour; it is only unreachable because every stored announce URL was already accepted by tr_urlParseTracker(), an invariant that later callers must keep.

- translated-as: panics (`unwrap()` on the empty Option)

- status: open

## UB-announce_list-003

- upstream: libtransmission/announce-list.cc:228

- rust: crates/libtransmission/src/announce_list.rs   (anchor: `// [upstream-bug: UB-announce_list-003]`)

- kind: ub-memory

- what: tr_announce_list::can_add() dereferences the std::optional returned by tr_urlParse() (`tracker_parsed->scheme`, `->host`, `->port`, `->path`, `->query`) without checking it.

- why-bug: dereferencing an empty std::optional is undefined behaviour; it is only unreachable because every stored announce URL was already accepted by tr_urlParseTracker(), an invariant that later callers must keep.

- translated-as: panics (`unwrap()` on the empty Option)

- status: open

## UB-torrent_metainfo-001

- upstream: libtransmission/torrent-metainfo.cc:739-748 (tr_torrent_metainfo::migrate_file)

- rust: crates/libtransmission/src/torrent_metainfo.rs   (anchor: `// [upstream-bug: UB-torrent_metainfo-001]`)

- kind: logic

- what: when tr_sys_path_rename fails (!renamed), the code logs the message "Migrated torrent file from '{old_path}' to '{path}'" at error level and returns true.

- why-bug: the success-sounding message is logged on failure and the failure is reported to the caller as success; the log/return logic looks inverted.

- translated-as: faithful behaviour

- status: open

## UB-torrent_metainfo-002

- upstream: libtransmission/torrent-metainfo.cc:234 (MetainfoHandler::Int64, piece_size_ = static_cast<uint32_t>(value))

- rust: crates/libtransmission/src/torrent_metainfo.rs   (anchor: `// [upstream-bug: UB-torrent_metainfo-002]`)

- kind: logic

- what: the 'piece length' int64 from the torrent file is narrowed to uint32_t without a range check.

- why-bug: a piece length of 2^32 or more (or a negative value) wraps silently, e.g. 2^32 becomes 0 and a bogus size is accepted or rejected for the wrong reason.

- translated-as: faithful behaviour (value as u32 truncates the same way)

- status: open

## UB-web_utils-001
- upstream: libtransmission/web-utils.cc:272
- rust: crates/libtransmission/src/web_utils.rs   (anchor: `// [upstream-bug: UB-web_utils-001]`)
- kind: logic
- what: In `getSiteName`, the `else if` branch lowercases the host with `psl_str_to_utf8lower` and takes the registrable-domain offset `top - lower` in that lowercased copy, then applies it with `host.remove_prefix(...)` to the original, un-lowercased `host`.
- why-bug: If lowercasing changes the byte length of a character before the registrable domain, the offset points at the wrong position in `host`, so the site name is cut at the wrong place. The offset should be taken in the same buffer it is applied to.
- translated-as: faithful behaviour
- status: open

## UB-makemeta-001

- upstream: libtransmission/makemeta.cc:205 (blocking_make_checksums, inner read loop at lines 200-205)

- rust: crates/libtransmission/src/makemeta.rs   (anchor: `// [upstream-bug: UB-makemeta-001]`)

- kind: logic

- what: the inner loop calls tr_sys_file_read and ignores its result; n_read stays 0 on a read error or at end of file, so left_in_piece and off never advance and the loop repeats the same read.

- why-bug: a file that is shorter on disk than the size recorded when the torrent was scanned (or that becomes unreadable) makes the checksum worker spin forever instead of reporting an error.

- translated-as: faithful behaviour (the loop and the ignored result are kept as upstream)

- status: open

## UB-makemeta-002

- upstream: libtransmission/makemeta.cc:108 (walkTree, files.emplace), with the comparison at makemeta.cc:53-55

- rust: crates/libtransmission/src/makemeta.rs   (anchor: `// [upstream-bug: UB-makemeta-002]`)

- kind: logic

- what: TorrentFile orders by the lowercase name only, and std::set keeps one element per equivalent key, so two files in one folder whose names differ only by case collide and the later one is silently dropped from the torrent.

- why-bug: the torrent silently loses a file; the comparison should separate names that differ in case, or the collision should be reported.

- translated-as: faithful behaviour (BTreeSet keeps the first inserted element, as std::set::emplace does)

- status: open

## UB-clients-001
- upstream: libtransmission/clients.cc:142
- rust: crates/libtransmission/src/clients.rs   (anchor: `// [upstream-bug: UB-clients-001]`)
- kind: ub-memory
- what: `decodeShad0wClient` takes nine bytes from `in` with `std::string_view{ std::data(in), 9 }` without checking that `in` has nine bytes.
- why-bug: if `in` is shorter, the view reads past the end of the caller's data. The only caller passes the 20-byte peer id, so this is latent.
- translated-as: panics (`&in[..9]` panics on a shorter slice)
- status: open

## UB-clients-002
- upstream: libtransmission/clients.cc:165
- rust: crates/libtransmission/src/clients.rs   (anchor: `// [upstream-bug: UB-clients-002]`)
- kind: ub-memory
- what: `switch (peer_id.front())` reads the first byte of a view that is empty when all nine bytes of the id are '-' (the trailing-dash loop empties it).
- why-bug: `front()` on an empty `std::string_view` is undefined behaviour. It reads `data()[0]`, which is still inside the peer id.
- translated-as: faithful behaviour (the Rust `match` reads `in[0]`, the byte that `data()[0]` names, so typical builds give the same result)
- status: open

## UB-clients-003
- upstream: libtransmission/clients.cc:231
- rust: crates/libtransmission/src/clients.rs   (anchor: `// [upstream-bug: UB-clients-003]`)
- kind: ub-memory
- what: `decodeBitCometClient` checks only the first four bytes of the view, then reads bytes 4 and 5 and the four bytes at offset 6.
- why-bug: a view of length 4 to 9 makes these reads go past the end of the view. The only caller passes 20 bytes, so this is latent.
- translated-as: panics (indexing and slicing past the end of the view)
- status: open

## UB-clients-004
- upstream: libtransmission/clients.cc:641
- rust: crates/libtransmission/src/clients.rs   (anchor: `// [upstream-bug: UB-clients-004]`)
- kind: ub-memory
- what: `tr_clientForId` writes a NUL to `buf[0]` before any check on `buflen`.
- why-bug: with `buflen == 0` the write is outside the caller's buffer, and the formatters then compute `buflen - 1`, which wraps around.
- translated-as: panics (the Rust adds `assert!(buflen > 0)` before the first write; this assert is not in upstream)
- status: open

## UB-api_compat-001
- upstream: libtransmission/api-compat.cc:540
- rust: crates/libtransmission/src/api_compat.rs   (anchor: `// [upstream-bug: UB-api_compat-001]`)
- kind: logic
- what: in the `total_size` crazy case of `convert_key` the return expression is `state.style == Style::Tr5 || state.is_free_space_response ? TR_KEY_total_size : TR_KEY_total_size_camel_APICOMPAT`, inside an `if` that already requires `state.is_free_space_response`.
- why-bug: the condition is always true there, so the camel-case branch is dead code; the comment says Tr4 torrent-get uses `totalSize`, which suggests the intended test was `!state.is_free_space_response`.
- translated-as: faithful behaviour
- status: open

## UB-torrent_files-001
- upstream: libtransmission/torrent-files.cc:228
- rust: crates/libtransmission/src/torrent_files.rs   (anchor: `// [upstream-bug: UB-torrent_files-001]`)
- kind: logic
- what: tr_torrent_files::move() logs "Moving file #{:d} to '{:s}'" with arguments `i, old_path, path`. The format has two placeholders, so the log line says "to" but prints the source path; the destination `path` is passed and never printed.
- why-bug: the message names the wrong file for the operation it describes, and the destination argument is silently ignored.
- translated-as: faithful behaviour (same message with the source path; the unused argument is not passed, since the Rust format macros reject unused arguments)
- status: open

## UB-torrent_files-002
- upstream: libtransmission/torrent-files.cc:501
- rust: crates/libtransmission/src/torrent_files.rs   (anchor: `// [upstream-bug: UB-torrent_files-002]`)
- kind: logic
- what: tr_torrent_files::sanitize_subpath() removes the last byte of append_me after its loop whenever append_me is non-empty, even if the loop appended nothing. tr_strv_sep() returns false at once for an empty path (utils.h:170-177), so the loop does not run.
- why-bug: the trailing-slash removal is meant only for the '/' that the loop appended; with an empty path and a non-empty append_me it truncates caller data (e.g. "abc" becomes "ab").
- translated-as: faithful behaviour
- status: open

## UB-magnet_metainfo-001

- upstream: libtransmission/magnet-metainfo.cc:70

- rust: crates/libtransmission/src/magnet_metainfo.rs   (anchor: `// [upstream-bug: UB-magnet_metainfo-001]`)

- kind: ub-memory

- what: bitzi::base32_to_sha1() indexes Base32Lookup (80 entries) with `in[i] - '0'` and checks only that the index is not negative.

- why-bug: for a byte of 0x80 or more on a platform where char is unsigned (arm64 Linux), the index is 80 or more, an out-of-bounds read; parseBase32Hash() validates the characters first, so the only caller never reaches it.

- translated-as: panics (Rust indexing panics on the out-of-bounds index)

- status: open

## UB-magnet_metainfo-002

- upstream: libtransmission/magnet-metainfo.cc:273

- rust: crates/libtransmission/src/magnet_metainfo.rs   (anchor: `// [upstream-bug: UB-magnet_metainfo-002]`)

- kind: logic

- what: parseMagnet() stores a `urn:btmh:1220` (v2) info-hash in info_hash2_ but does not set got_hash, which is the only value it returns.

- why-bug: a magnet link that carries only a v2 info-hash is reported as failed (return false) even though its hash was parsed; it may be intentional, but nothing in the code says so.

- translated-as: faithful behaviour (got_hash is left unchanged, so the function still returns false for a v2-only link)

- status: open

CORRECTION UB-web_utils-001 | translated-as is faithful behaviour only when the offset lies inside host; when lowercasing lengthens the host the offset can exceed host.len() and the slice panics (translated-as: panics for that subcase). status stays open.

CORRECTION UB-announce_list-001 | latent, not reachable in 4.1.4: no upstream caller reaches next_unique_id from a second thread (verify.cc, web.cc, makemeta checksums, port-forwarding-upnp and announcer-udp DNS async were checked); the unsynchronised read-modify-write is real. status stays open.
CORRECTION UB-magnet_metainfo-001 | the Rust translation follows the arm64 behaviour (char is unsigned, RULEBOOK R4.1 maps char to u8); on x86_64 the same byte is skipped, not read out of bounds.
CORRECTION UB-magnet_metainfo-002 | the consumer is torrents.cc:50, which returns nullptr when parseMagnet returns false, so a v2-only magnet link is rejected.

## UB-torrent_metainfo-003
- upstream: libtransmission/torrent-metainfo.cc:215 (also :316-322)
- rust: crates/libtransmission/src/torrent_metainfo.rs   (anchor: `// [upstream-bug: UB-torrent_metainfo-003]`)
- kind: logic
- what: the per-file branches (mtime, md5, md5sum, crc32, ed2k, filehash, sha1) compare the array-element key slot with `""sv`, as the path element.
- why-bug: an array element's key is std::nullopt (benc.h pathIs), and `std::optional<string_view>{nullopt} == ""sv` is false, so these branches never match and the keys fall through to the "unexpected:" warning.
- translated-as: faithful behaviour
- status: open

## UB-makemeta-003
- upstream: libtransmission/makemeta.cc:191 (read by checksum_status(), makemeta.h:56-58)
- rust: crates/libtransmission/src/makemeta.rs   (anchor: `// [upstream-bug: UB-makemeta-003]`)
- kind: race
- what: the worker thread writes checksum_piece_ while checksum_status() reads it from the calling thread; cancel_ is written by cancel_checksums() and polled by the worker, with the same lack of synchronisation.
- why-bug: a plain non-atomic field shared between threads is a data race, which is undefined behaviour in C++.
- translated-as: faithful behaviour
- status: open

## UB-makemeta-004
- upstream: libtransmission/makemeta.cc:100-103
- rust: crates/libtransmission/src/makemeta.rs   (anchor: `// [upstream-bug: UB-makemeta-004]`)
- kind: logic
- what: the else branch of walkTree calls walkTree(top, name, files) when subpath is empty.
- why-bug: subpath is non-empty on every entry (early return at makemeta.cc:68-71 and the assertion at :66, and the recursive calls always append a name), so the branch is dead code and suggests a missed case.
- translated-as: faithful behaviour
- status: open

## UB-blocklist-001
- upstream: libtransmission/blocklist.cc:211 (parseCidrLine, reached from parseFile via parseLine)
- rust: crates/libtransmission/src/blocklist.rs   (anchor: `// [upstream-bug: UB-blocklist-001]`)
- kind: logic
- what: the CIDR mask is computed as `~(~uint32_t{ 0 } >> *pflen)`, where *pflen is the prefix length parsed from the line without an upper bound.
- why-bug: a prefix length of 32 or more shifts a 32-bit value by its full width or more, which is undefined behaviour in C++; a prefix length above 32 is also not a valid CIDR mask.
- translated-as: panics
- status: open

## UB-blocklist-002
- upstream: libtransmission/blocklist.cc:388 (ensureLoaded) and libtransmission/blocklist.cc:477 (saveNew)
- rust: crates/libtransmission/src/blocklist.rs   (anchor: `// [upstream-bug: UB-blocklist-002]`)
- kind: ub-integer
- what: the source name is taken as the bin file name minus the four bytes of the ".bin" suffix, computed as `std::size(bin_file) - std::size(BinFileSuffix)` with no length check.
- why-bug: the subtraction is unsigned, so a bin file name shorter than four bytes wraps to a huge length passed to std::string, which is undefined behaviour.
- translated-as: panics
- status: open

## UB-tr_dht-001
- upstream: libtransmission/tr-dht.cc:373
- rust: crates/libtransmission/src/tr_dht.rs   (anchor: `// [upstream-bug: UB-tr_dht-001]`)
- kind: ub-memory
- what: TR_ASSERT_MSG reads msg[msglen] when msglen is non-zero; the buffer passed by the caller has msglen bytes, so the read is one byte past the end.
- why-bug: an out-of-bounds read is undefined behaviour in C++; the assertion expression itself performs it.
- translated-as: faithful behaviour
- status: open

## UB-tr_dht-002
- upstream: libtransmission/tr-dht.cc:551
- rust: crates/libtransmission/src/tr_dht.rs   (anchor: `// [upstream-bug: UB-tr_dht-002]`)
- kind: logic
- what: the bootstrap-file loop tests `line_stream.bad()` (badbit only) after `line_stream >> addrstr >> hport`. A failed port read sets failbit, which this check does not test.
- why-bug: the check is almost certainly meant to be `fail()`. As written, a line with a malformed or missing port is added with port 0 and no warning, where the intent was to reject it.
- translated-as: faithful behaviour (the port-parse failure is ignored as upstream does, and the port stays 0)
- status: open

## UB-port_forwarding_upnp-001
- upstream: libtransmission/port-forwarding-upnp.cc:349 (tr_upnpPulse WillMap branch, debug log)
- rust: crates/libtransmission/src/port_forwarding_upnp.rs   (anchor: `// [upstream-bug: UB-port_forwarding_upnp-001]`)
- kind: ub-memory
- what: the WillMap debug log passes handle->urls.controlURL to fmt::arg even when that pointer is nullptr (the preceding branch only skips the mapping).
- why-bug: fmt reads a char const* argument as a NUL-terminated string; a nullptr argument is undefined behaviour in C++.
- translated-as: null read as the empty string (shim::cstr_to_sv); no crash is reproduced, so the upstream undefined behaviour is not reproduced
- status: open

## UB-port_forwarding_natpmp-001
- upstream: libtransmission/port-forwarding-natpmp.cc:132-137
- rust: crates/libtransmission/src/port_forwarding_natpmp.rs   (anchor: `// [upstream-bug: UB-port_forwarding_natpmp-001]`)
- kind: logic
- what: after a successful unmap reply the state moves to Idle only when local_port_ equals the unmapped port; otherwise it stays RecvUnmap with is_mapped_ still true, so the next pulse reads a stale reply and moves to Err.
- why-bug: the unmapped port is not checked against the reply before the state change is skipped, so the success branch can leave the state machine in RecvUnmap.
- translated-as: faithful behaviour
- status: open

## UB-port_forwarding_upnp-002
- upstream: libtransmission/port-forwarding-upnp.cc:120, 283
- rust: crates/libtransmission/src/port_forwarding_upnp.rs   (anchor: `// [upstream-bug: UB-port_forwarding_upnp-002]`)
- kind: logic
- what: after upnpDiscover or UPNP_GetValidIGD fails, the log prints tr_strerror(errno), but miniupnpc reports the failure through its return code and does not set errno, so the printed text can be a stale errno.
- why-bug: the message describes errno, which the failed call did not set.
- translated-as: faithful behaviour (the same errno value is read at the same point)
- status: open

## UB-web-001
- upstream: libtransmission/web.cc:583, 670
- rust: crates/libtransmission/src/web.rs | 1530   (anchor: `// [upstream-bug: UB-web-001]`)
- kind: abi
- what: curl_easy_setopt (variadic, reads long) is given an int (CURL_IPRESOLVE_* from ipProtocol(), CURL_HTTP_VERSION_1_1).
- why-bug: variadic argument type mismatch is undefined behaviour.
- translated-as: faithful behaviour (value passed as i64)
- status: open

## UB-web-002
- upstream: libtransmission/web.cc:259-262, 736
- rust: crates/libtransmission/src/web.rs | 886   (anchor: none)
- kind: race
- what: is_idle() and the running_tasks_ test at curlThreadFunc read the task lists without tasks_mutex_ while other threads modify them.
- why-bug: unsynchronised concurrent access is a data race.
- translated-as: faithful behaviour
- status: fixed in audit (BUG-15a)

CORRECTION UB-web-001 | rust path is crates/libtransmission/src/web.rs (parts reassembled, D-059); anchor is unchanged. status stays open.
CORRECTION UB-web-002 | rust path is crates/libtransmission/src/web.rs (parts reassembled, D-059). anchors are now `// [upstream-bug: UB-web-002]` above the is_idle return in impl tr_web__Impl (web.cc:259-262) and above the running-task test in curlThreadFunc's deadline loop (web.cc:736). status stays open.

## UB-ip_cache-001
- upstream: libtransmission/ip-cache.cc:389
- rust: crates/libtransmission/src/ip_cache.rs (anchor: `// [upstream-bug: UB-ip_cache-001]`)
- kind: other
- what: unset_addr holds source_addr_mutex_ and then takes global_addr_mutex_ through unset_global_addr.
- why-bug: the destructor (ip-cache.cc:165-168) takes the global locks before the source locks, so the two paths take the same locks in opposite order; a deadlock is possible in principle, confidence low (the destructor runs only when no owner remains).
- translated-as: faithful behaviour
- status: open

## UB-ip_cache-002
- upstream: libtransmission/ip-cache.cc:351-353 (retry over the family's URL list), libtransmission/ip-cache.cc:39-40 (one URL per family), libtransmission/session.h:1455 (ip_cache_mediator_)
- rust: crates/libtransmission/src/session.rs (closeImplPart2 take, DEV session.617; no code anchor: the case is not reachable in the port)
- kind: latent use-after-destroy
- what: upstream's `~tr_session` resets `ip_cache_` on the caller thread after `web_` is destroyed; a late ip-query done closure can then win `weak.lock()` on the still-running session thread and run `on_response_ip_query`. Its retry (`++ix_service < size(IPQueryServices[type])`) calls `update_global_addr` -> `mediator_.fetch` -> `session_.fetch` on the destroyed `web_`, through `ip_cache_mediator_`, which the caller destroys right after `ip_cache_`.
- why-bug: the retry is reachable only if a family has more than one IPQueryServices URL; 4.1.4 has one URL per family (ip-cache.cc:39-40), so the retry never runs; the residue is in the code if that list grows.
- translated-as: not reachable in the port: the cache is taken and dropped on the session thread before the deadline exit's done closures run (BUG-99, DEV session.617)
- status: latent upstream (not reachable in 4.1.4); not reachable in the port

## UB-bandwidth-001
- upstream: libtransmission/bandwidth.cc:40 (get_speed)
- rust: crates/libtransmission/src/bandwidth.rs   (anchor: `// [upstream-bug: UB-bandwidth-001]`)
- kind: logic
- what: the rate-window cutoff is computed as `now - interval_msec` on an unsigned value with no check that now is at least interval_msec.
- why-bug: when now is smaller than the interval the subtraction wraps to a huge cutoff, so get_speed reads no history and reports 0; the result is only reachable with a small explicit now.
- translated-as: faithful behaviour
- status: open

## UB-bandwidth-002
- upstream: libtransmission/bandwidth.cc:134 (set_parent)
- rust: crates/libtransmission/src/bandwidth.rs   (anchor: `// [upstream-bug: UB-bandwidth-002]`)
- kind: logic
- what: the cycle check in set_parent only rejects new_parent->parent_ == this, so a longer cycle (grandparent or deeper) is not detected.
- why-bug: a deeper cycle in the bandwidth tree makes the parent walks in clamp and allocate loop without end.
- translated-as: faithful behaviour
- status: open

## UB-inout-001
- upstream: libtransmission/inout.cc:155
- rust: crates/libtransmission/src/inout.rs (anchor: `// [upstream-bug: UB-inout-001]`, above the write_entire_buf and read_entire_buf calls)
- kind: other
- what: read_entire_buf and write_entire_buf return a bool that read_or_write_bytes discards (inout.cc:155, 160).
- why-bug: tr_sys_file_read_at (file-posix.cc:682-695) returns false with no error when it transfers 0 bytes (error is set only on -1). A short transfer at EOF is therefore not reported, and the call returns with the buffer holding stale contents for the missing bytes, silently.
- severity: minor
- translated-as: faithful behaviour
- status: open (needs confirmation)

## UB-verify-001
- upstream: libtransmission/verify.cc:202 (~tr_verify_worker; while (verify_thread_id_.has_value()))
- rust: crates/libtransmission/src/verify.rs (anchor: `// [upstream-bug: UB-verify-001]`, above the destructor wait loop)
- kind: concurrency
- what: the destructor polls verify_thread_id_ without holding verify_mutex_.
- why-bug: the verify thread writes verify_thread_id_ under the lock, so the unlocked read is a data race (undefined behaviour in C++ and Rust).
- severity: minor
- translated-as: faithful behaviour
- status: race fixed in P6 (verify.007: verify_thread_id_ read under verify_mutex_); the related port-only use-after-free (destructor never called) fixed in P6 U19 (Drop), regression test verify::p6_worker_tests::dropping_the_worker_waits_for_the_running_verify

## UB-session_alt_speeds-001
- upstream: libtransmission/session-alt-speeds.cc:82
- rust: crates/libtransmission/src/session_alt_speeds.rs   (anchor: `// [upstream-bug: UB-session_alt_speeds-001]`)
- kind: ub-memory
- what: `is_active_minute` dereferences the result of `std::localtime(&time)` with no null check.
- why-bug: `std::localtime` returns null when the time cannot be represented (for example a huge time_t); dereferencing it is undefined behaviour.
- translated-as: panics (null check with assert)
- status: open

## UB-torrent_magnet-001
- upstream: libtransmission/torrent-magnet.cc:182 (set_metadata_piece_helpers::build_metainfo_except_info_dict, webseed block; webseed_vec filled at :182-187)
- rust: crates/libtransmission/src/torrent_magnet.rs (anchor: `// [upstream-bug: UB-torrent_magnet-001]`, above `let mut webseed_vec`)
- kind: logic
- what: the webseed vector is filled from the metainfo but never added to the dict, so the synthetic torrent file built from magnet metadata has no webseeds.
- why-bug: webseed_vec goes out of scope unused; the webseed URLs of the metainfo are dropped from the saved torrent file.
- severity: minor
- translated-as: faithful behaviour
- status: open (needs confirmation)

## UB-handshake-101
- upstream: libtransmission/handshake.cc:80
- rust: crates/libtransmission/src/handshake.rs | 442 (anchor: `// [upstream-bug: UB-handshake-101]`, above `self.pad_b_len_ = ...` in read_yb)
- kind: logic
- what: `pad_b_len_` (`uint16_t`) is assigned the read-buffer size (`size_t`), so a buffer of more than 65535 bytes is truncated before the `PadbMaxlen` early-exit check.
- why-bug: the truncated count can pass the check, and the handshake then discards only the wrapped count instead of rejecting the peer.
- translated-as: faithful behaviour (`as u16`)
- status: open

## UB-handshake-102
- upstream: libtransmission/handshake.cc:386
- rust: crates/libtransmission/src/handshake.rs | 624 (anchor: `// [upstream-bug: UB-handshake-102]`, above `self.pad_a_len_ = ...` in read_ya)
- kind: logic
- what: `pad_a_len_` (`uint16_t`) is assigned the read-buffer size (`size_t`), so a buffer of more than 65535 bytes is truncated before the `PadaMaxlen` early-exit check.
- why-bug: same as UB-handshake-101: the wrapped count can pass the check and the rest of the buffer is treated as PadA.
- translated-as: faithful behaviour (`as u16`)
- status: open

## UB-peer_mgr_wishlist-001
- upstream: libtransmission/peer-mgr-wishlist.cc:199 (and :202)
- rust: crates/libtransmission/src/peer_mgr_wishlist.rs | 378 (anchor: `// [upstream-bug: UB-peer_mgr_wishlist-001]`, above `it_b_end = ...` in `requested_block_span`)
- kind: ub-memory
- what: `*std::prev(it_b_end)` and `*it_b_begin` dereference the last and first elements of `unrequested`, which is empty when every block of the candidate was already requested.
- why-bug: dereferencing an end iterator of an empty set is undefined behaviour; the loop in `requested_block_span` can reach an empty candidate on its second and later iterations.
- translated-as: panics (`unwrap()` on `last()`/`first()`)
- status: open

## UB-announcer-200
- upstream: libtransmission/announcer.cc:1262
- rust: crates/libtransmission/src/announcer.rs | 2730 (anchor: `// [upstream-bug: UB-announcer-200]`, above `tr_logAddDebugTier!` in `on_scrape_error`)
- kind: logic
- what: `on_scrape_error` formats `errmsg` in its debug log before the `errmsg != nullptr` check at line 1272 applies to the same pointer, so a null `errmsg` reaches the formatter.
- why-bug: the null check shows the parameter may be null, but the log uses it first; no caller passes null today (both callers pass a literal or a non-empty `errmsg`), so the defect is latent.
- translated-as: panics (`expect` on `errmsg` in the log arguments)
- status: open

## UB-resume-150
- upstream: libtransmission/resume.cc:663
- rust: crates/libtransmission/src/resume.rs (anchor: `// [upstream-bug: UB-resume-150]`, above `let base = ...` in `load_progress`, per-piece timestamp branch of `time_checked`)
- kind: ub-memory
- what: `(*ll)[0]` reads element 0 of the per-file `time_checked` list without checking that the list is non-empty; an empty list in a saved .resume file is read out of bounds.
- why-bug: `std::vector::operator[]` on an empty vector is undefined behaviour; the check that guards the other reads in the same loop (`i < n_ll`) does not cover index 0.
- translated-as: panics (the index `[0]` on the list panics when the list is empty)
- status: open

## UB-session-550
- upstream: libtransmission/session.cc:201
- rust: crates/libtransmission/src/session.rs | 4017 (anchor: `// [upstream-bug: UB-session-550]`, above `let val: usize` in tr_peerIdInit)
- kind: ub-memory
- what: `int const val = *it % std::size(Pool);` reads the random peer-id byte through a `char` (signed on x86 and Apple arm64); a byte >= 0x80 gives a negative index into `Pool`.
- why-bug: a negative index into `Pool` is out of bounds, so the read is undefined behaviour on signed-char targets.
- translated-as: faithful behaviour for the unsigned byte (`u8`, `as usize`); the negative-index case does not occur in the port.
- status: open

## UB-session-551
- upstream: libtransmission/session.cc:600
- rust: crates/libtransmission/src/session.rs | 4781 (anchor: `// [upstream-bug: UB-session-551]`, above `let val = settings_map.unwrap().value_if::<bool>(TR_KEY_message_level)` in tr_sessionInit)
- kind: logic (suspected)
- what: `value_if<bool>(TR_KEY_message_level)` reads the integer message level with the bool accessor, so the stored level probably never applies.
- why-bug: a bool read of an integer key yields no value for a level stored as an integer, so the configured log level is ignored at start-up.
- translated-as: faithful behaviour (same accessor, same result)
- status: open (needs confirmation)

## UB-rename_test-200
- upstream: tests/libtransmission/rename-test.cc:122
- rust: crates/libtransmission/src/tests/rename_test.rs | 225, 247 (anchor: `// [upstream-bug: UB-rename_test-200]`, above the SAFETY note and the write in torrentRenameAndWait; repeated above the read at 247)
- kind: ub-memory
- what: the callback of torrentRenameAndWait writes the local `error` through user_data; the wait is not aborted on timeout (`EXPECT_TRUE(waitFor(...))`), so the function can return while the rename is still pending and the callback then writes through a dangling pointer.
- why-bug: after the function returns, `error` no longer exists, so the late write is use-after-scope; it is reached only on the failure path (the test has already failed).
- translated-as: faithful behaviour (same capture and wait; the failing path is unchanged)
- status: open

## UB-handshake_test-250
- upstream: tests/libtransmission/handshake-test.cc:217
- rust: crates/libtransmission/src/tests/handshake_test.rs | 444 (anchor: `// [upstream-bug: UB-handshake_test-250]`, above the SAFETY note of the callback in startHandshake)
- kind: ub-memory
- what: the callback of startHandshake writes the caller's local `res` through result__p when the handshake finishes; the tests read the result after a wait whose outcome is not checked, so a failed test returns while the handshake and its io callbacks can still be pending.
- why-bug: a callback that fires after the test function returned writes a dead local (use-after-scope); it is reached only when the test has already failed.
- translated-as: faithful behaviour (same capture; the failing path is unchanged)
- status: open

## UB-move_test-200
- upstream: tests/libtransmission/move-test.cc:171 (`tr_torrentSetLocation(tor, target_dir, true, &state)` with the local `state`; the wait at :176)
- rust: crates/libtransmission/src/tests/move_test.rs | 362 and 370 (anchors: `// [upstream-bug: UB-move_test-200]`, above the SAFETY notes of the setLocation wait closure and of the post-wait read)
- kind: ub-memory
- what: the session thread writes the caller's local `state` through the setme_state pointer; the test checks the wait's outcome only through EXPECT, so a timed-out wait lets the test body return while the move can still write `state`.
- why-bug: the late write goes to a local that no longer exists (use-after-scope); it is reached only on the timed-out path, where the test has already failed.
- translated-as: faithful behaviour (same capture and wait; the failing path is unchanged)
- status: open

## UB-move_test-201
- upstream: tests/libtransmission/move-test.cc:90-95 (threadfunc writing `data->done`) and :117 (the wait on `data.done`)
- rust: crates/libtransmission/src/tests/move_test.rs | 197, 201, 205 and 249 (anchors: `// [upstream-bug: UB-move_test-201]`, above the SAFETY notes of the threadfunc and of the wait closure)
- kind: ub-memory
- what: the session thread writes the test's local `TestIncompleteDirData` (`done`, and the block buffer it takes) through the pointer it was given; after a timed-out wait the loop ends and the local is dropped while the thread may still run.
- why-bug: a late write to the dropped local is use-after-scope; it is reached only when the wait timed out and the test has already failed.
- translated-as: faithful behaviour (same capture and wait; the failing path is unchanged)
- status: open

## UB-move_test-202
- upstream: tests/libtransmission/move-test.cc:73-78 (completeness callback writing `*static_cast<tr_completeness*>(vc)`) and :124-129 (the wait on `completeness`)
- rust: crates/libtransmission/src/tests/move_test.rs | 160, 272 and 280 (anchors: `// [upstream-bug: UB-move_test-202]`, above the SAFETY notes of the callback, of the wait closure and of the post-wait read)
- kind: ub-memory
- what: the session keeps the callback and its pointer to the test's local `completeness` after the body returns, so a completeness change delivered late (after a timed-out wait, or while a verify is still pending at the end of the body) writes a dead local.
- why-bug: the write is use-after-scope; it is reached only when torrent activity outlives the test body, which happens on the failing path.
- translated-as: faithful behaviour (same capture and wait; the failing path is unchanged)
- status: open

## UB-utils-003
- upstream: utils/show.cc:368
- rust: crates/utils/src/show.rs   (anchor: `// [upstream-bug: UB-utils-003]`, the `if otop.is_some()` line of doScrape)
- kind: ub-optional
- what: `if (!!otop)` tests whether the benc parse of the scrape response SUCCEEDED (`!!` of a std::optional is true when it holds a value), so a successful parse prints "error parsing scrape response" and continues; the `auto& top = *otop;` after it then dereferences an empty optional when the parse FAILED.
- why-bug: the success path never reaches the match code (the scrape always reports "no match" or the error line), and the failure path dereferences an empty std::optional, which is undefined behaviour.
- translated-as: faithful behaviour for the test (`if otop.is_some()` prints the error and continues); the empty-optional dereference becomes `otop.unwrap()` (panic), DEV show.187
- status: open

## UB-edit-300
- upstream: utils/edit.cc:159 (use of `announce_list` after `removeURL` erased it at :151)
- rust: crates/utils/src/edit.rs | anchor `// [upstream-bug: UB-edit-300]`, above the SAFETY note and `tr_variantListChild(announce_list.as_mut(), 0)` in removeURL
- kind: ub-memory
- what: when `-d` removes the last tier, `tr_variantDictRemove(metainfo, TR_KEY_announce_list)` erases the announce-list child; if the `announce` key was also removed, the "use the next tracker as announce" block calls `tr_variantListChild(announce_list, 0)` on the erased variant. The same read also happens when the torrent has no `announce-list` key at all: upstream declares `announce_list` uninitialised (edit.cc:104) and reads it at edit.cc:159 after `-d` of the only `announce` URL, so the pointer is indeterminate.
- why-bug: `announce_list` points at an erased map entry (use-after-erase), or, with no `announce-list` key, at an uninitialised pointer (uninitialised read).
- translated-as: the access form is kept for the erased-entry path. For the no-key path the translation initialises `announce_list` to null and passes it as `announce_list.as_mut()`, so tr_variantListChild gets `None` and returns null, and the block is skipped; the SAFETY note states both conditions
- status: open

## UB-edit-301
- upstream: utils/edit.cc:389 (`changed = addURL(...)`) and :399 (`changed = setSource(...)`)
- rust: crates/utils/src/edit.rs | anchors `// [upstream-bug: UB-edit-301]` above both assignments in tr_main
- kind: logic
- what: `changed = addURL(...)` and `changed = setSource(...)` assign instead of `|=`, so the result of an earlier `changed |= removeURL(...)` or `replaceURL(...)` is overwritten; a `-d` change is lost (not saved) when `-a` or `-s` is also given and makes no change, and an `-r` change is lost only when `-s` is also given and makes no change (`-a` runs before `replaceURL`, so it does not drop `-r`).
- why-bug: the file is not written although a modification was applied, and the "Changed N files" count is wrong.
- translated-as: faithful behaviour (same assignments)
- status: open

## UB-show-300
- upstream: utils/show.cc:175 (compareSecondField) and :300 (std::sort with it)
- rust: crates/utils/src/show.rs | anchor `// [upstream-bug: UB-show-300]`, above the `std::sort` line in the `show_bytesize` branch
- kind: ub-library
- what: `compareSecondField` is a `<=` predicate passed to `std::sort`: for two names with the same second field both `cmp(l, r)` and `cmp(r, l)` are true, which violates the strict weak ordering the standard requires.
- why-bug: std::sort with a non-strict predicate has undefined behaviour for ties (it can read out of bounds in the introsort partition).
- translated-as: rulebook `std::sort(b, e, cmp)` mapping (sort_unstable_by with the Less/Greater/Equal comparator built from the predicate), DEV show.183; for ties Rust may order differently or panic where upstream is UB
- status: open

## UB-remote-350
- upstream: utils/remote.cc:2375, 2376, 2377, 2378, 2402, 2405 (curl_easy_setopt in tr_curl_easy_init: CURLOPT_POST `1`, CURLOPT_NETRC `CURL_NETRC_OPTIONAL`, CURLOPT_HTTPAUTH `CURLAUTH_ANY`, CURLOPT_VERBOSE `config.debug` (bool), CURLOPT_SSL_VERIFYHOST `0`, CURLOPT_SSL_VERIFYPEER `0`)
- rust: crates/utils/src/remote.rs | anchors `// [upstream-bug: UB-remote-350]` above each affected curl_easy_setopt in tr_curl_easy_init
- kind: ub-library
- what: the variadic curl_easy_setopt is given int, bool or enum arguments where libcurl reads a `long` for these options.
- why-bug: passing an int where the callee's va_arg reads long is undefined behaviour in C; on common ABIs the upper 32 bits are whatever the register holds (usually zero-extended, so it works in practice).
- translated-as: each argument is passed as an i64 (`1i64`, `CURL_NETRC_OPTIONAL as i64`, `!0i64`, `cfg.debug as i64`, `0i64`), the width libcurl reads; the values are unchanged (DEV remote.361 for the unbound CURLAUTH_ANY).
- status: open

## UB-remote-100
- upstream: utils/remote.cc:982 (`*std::localtime(&now)` in format_date)
- rust: crates/utils/src/remote.rs | anchor `// [upstream-bug: UB-remote-100]`, above the SAFETY note and the `shim::format_to_n` line in format_date
- kind: ub-memory
- what: `format_date` dereferences the result of `std::localtime(&now)` with no null check (`*std::localtime(&now)`); `now` is a server-supplied time (addedDate, doneDate, startDate, activityDate, dateCreated).
- why-bug: `std::localtime` returns null when the time cannot be represented (for example a huge time_t), so the dereference is undefined behaviour; the result also lives in a static buffer shared between threads.
- translated-as: `shim::fmt_strftime` converts with `localtime_r` into a zeroed `tm` and never dereferences a null, so an unrepresentable time formats the zeroed `tm` where upstream is undefined (DEV remote.104)
- status: open

## UB-rpc-400
- upstream: libtransmission/rpcimpl.cc:2127 (`alt_speed_time_end` cast to `size_t`) and libtransmission/session-alt-speeds.cc:40 (loop `i < end` with `end = minute_end + 1440`)
- rust: crates/libtransmission/src/rpcimpl.rs, session_alt_speeds.rs (reproduced in Rust (P4 U3, D-165); no code anchor, found by the RPC differential)
- kind: logic
- what: `session_set alt_speed_time_end` with a negative value is cast to `size_t` and the alt-speed minute loop then runs `i < end` with `end` near 2^64, so the session event loop never returns.
- why-bug: any negative `alt_speed_time_end` sent by an RPC client hangs the daemon permanently (no later request is answered; only SIGKILL stops it); the value is not range-checked.
- translated-as: faithful behaviour (reproduced in Rust (P4 U3, D-165): both daemons hang; docs/phase4/U3-rpc.md 6.4, groups `hang-alt_speed_time_end-1`, `-60`)
- status: open

## UB-rpc-401
- upstream: libtransmission/rpcimpl.cc:2927 (`tr_rpc_request_exec_batch`)
- rust: crates/libtransmission/src/rpcimpl.rs (tr_rpc_request_exec_batch; reproduced in Rust (P4 U3, D-165); no code anchor, found by the RPC differential)
- kind: logic
- what: the batch executor invokes the response callback once per request in the batch array, so an empty JSON-RPC batch `[]` never calls it.
- why-bug: the HTTP request for `[]` stays open until the client times out (JSON-RPC 2.0 requires an `Invalid Request` error response); the daemon keeps working.
- translated-as: faithful behaviour (reproduced in Rust (P4 U3, D-165); docs/phase4/U3-rpc.md 6.4, group `protocol`, `batch-empty`)
- status: open

## UB-rpc-402
- upstream: libtransmission/variant-json.cc:334-336 (`writer.Double(val)` for a non-finite double; the rapidjson writer rejects it and the key is left without a value) reached from libtransmission/rpcimpl.cc:750 and :905 (seed_ratio_limit in torrent_get/torrent_set); see docs/phase4/U3-rpc.md 6.4
- rust: crates/libtransmission/src/rpcimpl.rs, variant_json.rs (reproduced in Rust (P4 U3, D-165); no code anchor, found by the RPC differential)
- kind: logic
- what: `torrent_set seed_ratio_limit` of a huge value (1e100) narrows to a `float` infinity; `torrent_get` then serialises it and the JSON writer prints nothing for a non-finite real, producing `"seed_ratio_limit":,`.
- why-bug: the response is invalid JSON, so any client parsing `torrent_get` for that torrent fails; the per-torrent limit is not validated.
- translated-as: faithful behaviour (reproduced in Rust (P4 U3, D-165): same bytes on both daemons; docs/phase4/U3-rpc.md 6.4)
- status: open

## UB-session-552
- upstream: libtransmission/session.cc:96-134 (bandwidthGroupRead: `value_if<int64_t>` for `upload_limit`/`download_limit`) against :143-148 (bandwidthGroupWrite: `limits.down_limit.count(Speed::Units::KByps)`, a `double`, libtransmission/values.h:136)
- rust: crates/libtransmission/src/session.rs | bandwidthGroupRead (`value_if::<i64>(TR_KEY_upload_limit)`, `...download_limit`) and bandwidthGroupWrite (found by the P4 U4 disk-compat run; no code anchor)
- kind: logic
- what: the group limits are written to `bandwidth-groups.json` as doubles (`"download_limit": 77.0`) and read back with `value_if<int64_t>`, which does not accept a real variant.
- why-bug: after a daemon restart every bandwidth group keeps its name, the `*_limited` flags and `honors_session_limits`, but its speed limits are 0 (and the next save writes the zeros back), so group speed limits are lost on restart.
- translated-as: faithful behaviour (reproduced in Rust: reference and Rust both lose the limits, `group_get` after restart shows `speed_limit_down` 0; docs/phase4/U4-disk.md)
- status: open

## UB-utils-004
- upstream: libtransmission/utils.cc:526
- rust: crates/libtransmission/src/utils.rs   (anchor: `// [upstream-bug: UB-utils-004]`, the `let mut i = range.low;` line of tr_num_parse_range)
- kind: ub-integer
- what: `tr_num_parse_range` expands each parsed range with `for (auto i = range.low; i <= range.high; ++i) values.emplace_back(i);` where `i` is an `int`.
- why-bug: when `range.high` is `INT_MAX` (e.g. the argument `2147483647` or `1-2147483647`) the condition `i <= INT_MAX` is always true, `++i` overflows (undefined behaviour, wraps in practice) and the vector grows until the process is killed; reachable through `transmission-remote -t 2147483647` style range arguments.
- translated-as: faithful behaviour (reproduced in Rust (P4 U9a, D-170): both the C++ reference and the Rust driver never terminate on `tr_num_parse_range("2147483647")`; repro tools/difftest/repro/lib-range-int-max.range.cases, docs/phase4/U9a-replaced-libs.md section 1)
- status: open

## UB-peer_io-001
- upstream: libtransmission/peer-io.cc:755 (the only `utp_read_drained()` call, at the end of the UTP_ON_READ callback, :743-756), :358 (`can_read_wrapper`), :437 (`try_read`)
- rust: crates/libtransmission/src/peer_io.rs   (no anchor: direct translation; `utp_on_read` in `utp_init`, `try_read`)
- kind: logic
- what: Incoming µTP data is pushed into `inbuf_` by the UTP_ON_READ callback. When a download limit is on (speed-limit-down or alt-speed) it is consumed later by the 500 ms bandwidth pulse (`flush` -> `try_read` -> `can_read_wrapper`), which never calls `utp_read_drained()`.
- why-bug: while `inbuf_` holds data libutp advertises a shrinking receive window; at zero the sender stops, so no UTP_ON_READ fires again and libutp is never told that the buffer drained (it only re-opens the window at once from `utp_read_drained()` when the last advertised window was 0, utp_internal.cpp:3232-3235). The sender then waits for its own zero-window timer, 15 s (`zerowindow_time = now + 15000`, utp_internal.cpp:2156-2158). A limited µTP download therefore alternates bursts at the limit with silences of 15 s and more (96 MiB at 6000 KB/s: 45 to 520 s instead of 27 s), requests time out after 25 s, are re-issued, and the seeders send duplicate blocks that are counted as piece data but not as progress.
- translated-as: faithful behaviour (reproduced: the C++ 4.1.4 reference and the Rust daemon show the same stalls, same tail, P4 U11a, docs/phase4/U11-stall.md; the soak's single failure, rs2 L05, was the tail of this)
- status: confirmed-upstream

## Fixed in Phase 6

Append-only notes from the P6 unit commits (the status lines of the entries above are not edited). Each fix has a regression test that fails before the fix.

- UB-blocklist-001: fixed in P6 (U-A, 92b19b8). A prefix over 32 is rejected and /32 is a single address. Test `BlocklistTest.p6CidrPrefix32IsASingleAddress`. DEV blocklist.101.
- UB-resume-150: fixed in P6 (U-A, 92b19b8). An empty time_checked list loads with base 0. Test `ResumeTest.p6TimeCheckedEmptyListLoads`. DEV resume.501.
- UB-session-552: fixed in P6 (U-A, 92b19b8). Group speed limits are also read as doubles, so they survive a restart; this supersedes the `status: open` above. Test `SessionTest.p6BandwidthGroupLimitsSurviveRestart`. DEV session.555.
- UB-session-551: not fixed: the triage premise is wrong. `initImpl` re-applies `message-level` through `settings_.log_level` (session.rs:5232), so the early read of the level has no observable effect and no test can fail before the fix (P6 U-A, see docs/phase6/ua.md). Optional one-line change, if wanted later: session.rs:4814 `value_if::<i64>(TR_KEY_message_level)` with `tr_logSetLevel`.
- UB-inout-001: fixed in P6 (U-C, c7ac65f). A 0-byte read sets EIO, so `tr_ioRead` reports the failure. Test `inout::p6_uc_tests::P6UcInoutTest_truncated_file_read_reports_error`. DEV inout.007. The root UB-file_posix-004 is left unchanged by the triage decision.
- UB-file_posix-001: fixed in P6 (U-C, c7ac65f). The error from a failed copy_file_range is cleared once the user-space fallback succeeds. Test `file_posix::p6_uc_tests::uc_copy_fallback_success_leaves_no_error`. DEV file_posix.104.
- UB-file_posix-002: fixed in P6 (U-C, c7ac65f). The fallback also covers ENOSYS, EOPNOTSUPP and EPERM. Test `file_posix::p6_uc_tests::uc_copy_fallback_errno_predicate`. DEV file_posix.103.
- UB-log-001, UB-log-002: not fixed (kept as LEAVE in the triage). The P6 U1 refactor (atomics for level and queue_enabled, removal of the unused localtime dereference) makes both no longer reproducible as a side effect; the anchors are kept. DEV log.002 and log.009 corrected.
- UB-peer_io-001: fixed in P6 (U5, 62f1311, c1ee533). `utp_read_drained()` is also called after the pulse-path `can_read_wrapper` in `try_read`, so a limited uTP download no longer stalls on libutp's 15 s zero-window timer. Residual slow tail (request timeout 25 s, 2000-deep request queue under a limit) not addressed. Tests `peer_io::p6_utp_drained_tests`. DEV peer_io.121.
- UB-edit-300: fixed in P6 (U-D, 526ddde). `announce-list` is looked up again before the block that reads it, so a `-d` removal cannot leave a stale pointer. The uninitialised-pointer path is covered too (re-lookup gives null). Test `edit_remove_last_tracker_does_not_read_erased_announce_list` in `crates/utils/src/tests/p6_ud_edit.rs`. DEV edit.270.
- UB-edit-301: fixed in P6 (U-D, 526ddde). The `changed` assignments for `addURL` and `setSource` are `|=`, so an earlier removal is not lost to a no-op add. Tests `edit_remove_then_noop_add_still_saves` and `edit_remove_then_noop_source_still_saves` in `crates/utils/src/tests/p6_ud_edit.rs`. DEV edit.271, edit.272.
- UB-utils-004: fixed in P6 (U-D, 526ddde). The `tr_num_parse_range` loop stops at `range.high`, so a range ending at INT_MAX terminates. Test `utils::p6_ud_tests::num_parse_range_int_max_terminates`. DEV utils.020.
- UB-rpc-400: fixed in P6 (U-B, b83f944, 4d4ae8c). `update_minutes` clamps begin and end into [0, 1440]. Test `p6_alt_speed_time_end_out_of_range_does_not_hang`. DEV session_alt_speeds.005. rpc-diff groups hang-alt_speed_time_end-1/-60 now differ from the reference (Part B).
- UB-rpc-401: fixed in P6 (U-B, b83f944). An empty batch is answered with one -32600 Invalid Request. Test `P6RpcRegress_empty_batch_calls_back_once_with_invalid_request`. DEV rpcimpl.502. rpc-diff protocol batch-empty / batch-empty-again now differ from the reference (Part B).
- UB-rpc-402: fixed in P6 (U-B, b83f944). A non-finite double is written as null. Test `p6_json_non_finite_double_is_valid_json`. DEV variant_json.011. rpc-diff torrent_get of seed_ratio_limit after 1e57/1e100/1e308 now differs from the reference (Part B).
- UB-makemeta-001: fixed in P6 (U-E, 478b0ef, 3075c39). `blocking_make_checksums` reports EIO and returns false when a non-empty read makes no progress (EINTR is retried). Test `makemeta_checksums_of_truncated_file_report_error_instead_of_hanging`. DEV makemeta.300.
- UB-makemeta-002: fixed in P6 (U-E, 478b0ef). The `TorrentFile` ordering uses the exact subpath as tie-breaker, so case-colliding names are both kept. Test `makemeta_keeps_files_whose_names_differ_only_by_case`. DEV makemeta.301.
- UB-web_utils-001: not reachable (triage premise checked in P6 U-E, 478b0ef): `getSiteName`'s only caller rejects non-ASCII hosts, and the ASCII path of `psl_str_to_utf8lower` keeps the length. Left as upstream (LEAVE). Pinned by `web_utils_sitename_of_mixed_case_hosts_matches_lowercase_host`.
- UB-completion-001: fixed in P6 (U6b, 0d45e35, 3aedfa2). The verify worker's set_has_piece() wrote blocks_, size_now_ and the lazy caches without a lock while the session thread read them (a data race upstream). One lock now owns blocks_, size_now_ and the caches (generation counter epoch_ keeps a racing lazy cache store out). Test `p6_completion_state_tests::concurrent_mutation_keeps_blocks_and_size_now_consistent`. DEV completion.005.

## Found in Phase 6

Append-only notes from P6 investigations that found an upstream behaviour with no Rust defect (no fix; status as stated).

## UB-announcer_udp-001
- upstream: libtransmission/announcer-udp.cc:425 (on_connection_response ERROR path -> fail_all, called from timeout_requests :540)
- rust: crates/libtransmission/src/announcer_udp.rs (tau_tracker::on_connection_response / fail_all; no anchor, behaviour kept)
- kind: logic
- what: a timed-out connect attempt of one IP family calls fail_all, which fails every pending announce and scrape of the tracker, also those of the other family that are in flight or whose connection id is valid.
- why-bug: on a dual-stack tracker name where IPv6 datagrams are dropped (no IPv6 source address) the IPv6 connect always times out at +30 s and fails a working IPv4 announce with "IPv6 connection failed".
- translated-as: faithful behaviour
- status: LEAVE (D-606); confirmed on the C++ reference and the Rust daemon with tools/swarm/ut_udp.sh slow-announce:35 (docs/phase6/ut.md)
- UB-torrent_metainfo-002: fixed in P6 (U-F): piece length outside 1..=u32::MAX rejected with EINVAL; regression test TorrentMetainfoTest.p6PieceLengthOutOfRangeIsRejected; DEV torrent_metainfo.013. Not in 4.1.x (checked: 5b2c079f4 does not touch this block).
- UB-torrent_magnet-001: fixed in P6 (U-F): webseeds saved as url-list in the synthetic metainfo; regression test TorrentMagnetTest.p6WebseedsAreSavedAsUrlList; DEV torrent_magnet.108. Not in 4.1.x (checked: 5b2c079f4 does not touch this block).
- UB-verify-001 (U19): see the status line of the entry above (use-after-free fixed by Drop, DEV verify.101).
- UB-announce_list-001, UB-crypto_utils_openssl-001, quark runtime table (U15): no longer data races in the port (atomics, LazyLock, OnceLock, leaf Mutex). The quark lookup-then-push race remains as upstream and stays open (UB-quark-001 is the unchecked index only).

## Fixed in Phase 6 (continued)

Append-only notes for the U-F fixes (the status line of the entry above is not edited).

- UB-torrent_metainfo-002: fixed in P6 (U-F, 8025356, 52b7326). A piece length outside 1..=u32::MAX is rejected with EINVAL "invalid 'piece length': <value>". Test `TorrentMetainfoTest.p6PieceLengthOutOfRangeIsRejected`. DEV torrent_metainfo.013.
- UB-torrent_magnet-001: fixed in P6 (U-F, 8025356, 52b7326). The webseed list is saved as `url-list` in the synthetic metainfo. Test `TorrentMagnetTest.p6WebseedsAreSavedAsUrlList`. DEV torrent_magnet.108.
- UB-tr_strbuf-001: fixed in audit (BUG-50a). The move constructor and move assignment re-terminate the moved-from buffer (ensure_sz on the source). Test `StrbufTest.movedFromStaysNulTerminated`. DEV tr_strbuf.021, tr_strbuf.022.
- UB-getopt_test-001: fixed in audit (BUG-50a). runTest reads expected_c/expected_args with `get(n)` (bounds-checked), so a failed `EXPECT_LT(n, expected_n)` no longer reads past the arrays; the C string arguments are `&CStr`/`Option<&CStr>` end to end. Covered by the getopt tests in tests/getopt_test.rs.

## Fixed in audit (BUG-45)
- UB-crypto_utils-001: fixed in audit (BUG-45, D-1661). tr_rand_int(0) returns 0 (the upstream upper_bound - 1 wrap is avoided). Test `Crypto.bug45_rand_int_zero_is_zero`.
- UB-clients-003: fixed in audit (BUG-45, D-1662). decodeBitCometClient returns false for views shorter than 10 bytes instead of reading past the end. Not reachable from tr_clientForId (20-byte ids); guard only.
- UB-clients-001, UB-clients-004: unchanged in behaviour (panic by design, as already translated: slice indexing and the buflen > 0 assert). Listed here for the record only.
## Fixed in audit (BUG-39, C10)

- UB-rename_test-200: fixed in audit (BUG-39, D-1650). The rename callback writes an Arc<AtomicI32> clone (ManuallyDrop, so a late write after a timed-out wait never dangles); the wait result is still EXPECTed, not ASSERTed. Test RenameTest.multifileTorrent / singleFilenameTorrent.
- UB-move_test-200: fixed in audit (BUG-39, D-1650). setLocation's state is a leaked Box<i32> with volatile reads (never freed, so a late write is harmless). Test MoveTest.setLocation.
- UB-move_test-202: fixed in audit (BUG-39, D-1650). The completeness callback writes an Arc<AtomicI32> clone and is unregistered before the test body returns.
- UB-move_test-201: fixed in audit (BUG-39, D-1651). IncompleteDirTest data is leaked (never freed) and done is an Arc<AtomicBool>; the three waits in move_test are ASSERT_TRUE (fatal). Test IncompleteDirTest.incompleteDir.
## Fixed in audit
- UB-magnet_metainfo-001: fixed in audit B03 BUG-27. base32_to_sha1 looks the lookup up with .get() and skips out-of-table bytes, so bytes >= 0x80 on unsigned-char targets no longer index past Base32Lookup. Test `base32_out_of_table_tests::base32_to_sha1_skips_out_of_table_bytes`. DEV magnet_metainfo.005.
- UB-rpcimpl-blocklist-001 (BUG-20, A05-B5): the blocklist gzip decompression had no output cap and reallocated the decompressor per iteration. Fixed: output capped at BLOCKLIST_MAX_DECOMPRESSED_SIZE (256 MiB), decompressor hoisted, error "blocklist too large". Tests `blocklist_gzip_bomb_over_cap_is_rejected` and siblings in `tests/rpc_test.rs`. DEV rpcimpl.255.

- A12-B12: fixed in B03 BUG-05 (branch B03-BUG-05). A zero-bit bitfield no longer reports has_all() from an empty BITFIELD. Test `Bitfield.invariantsBug05`. DEV bitfield.001.
- A12-B13: fixed in B03 BUG-05 (branch B03-BUG-05). count(begin, end) clamps and returns 0 for empty or reversed ranges; amount_done with more tabs than blocks gives finite bins. Tests `Bitfield.invariantsBug05`, `CompletionTest.amountDoneMoreTabsThanBlocksBug05`. DEV bitfield.003, completion.008.
- A12-B14: fixed in B03 BUG-05 (branch B03-BUG-05). set()/set_span() ignore bits past bit_count_; set_raw truncates an over-long buffer before masking. Test `Bitfield.invariantsBug05`. DEV bitfield.002, bitfield.004.
- UB-bitfield-001: fixed in B03 BUG-05 (branch B03-BUG-05). The count-range assert is kept, and count() can no longer return more than end-begin. DEV bitfield.003.
- A07-B6 (bitfield half): fixed in B03 BUG-05 (branch B03-BUG-05). set_raw no longer keeps excess bytes from a longer resume blob in flags_; the resume-side half stays in BUG-28. DEV bitfield.004.
- A07-B1/A07-B3: fixed in audit (B03-BUG-26). Negative `length`, a u64-overflowing size sum and more than u32::MAX blocks are rejected with EINVAL; piece length below 16 KiB is rejected. Tests `TorrentMetainfoTest.parseRejects*`. DEV torrent_metainfo.014/.015, torrent_files.008, block_info.001.
- UB-torrent_metainfo-001/-003: fixed in audit (B03-BUG-26). migrate_file returns the rename result; per-file ignored keys match the list slot. DEV torrent_metainfo.016.
- A07-B4 (BUG-28, resume side): fixed in audit B03 BUG-28. A legacy time_checked list shorter than the piece count leaves the uncovered pieces unchecked (was: base-only list counted them checked), and base + offset uses checked_add (was: overflow panic in debug). Tests `ResumeTest.legacyTimeCheckedShortListUnchecked`, `ResumeTest.legacyTimeCheckedBaseOverflowUnchecked`. DEV resume.503.
- A07-B5 (BUG-28): fixed in audit B03 BUG-28. Ten narrowing resume loads (file priority, ratio mode, idle minutes and mode, corrupt, downloaded, uploaded, max peers, bandwidth priority, sequential piece) are range-checked and skipped when out of range (was: silent wrap). Test `ResumeTest.outOfRangeNarrowingFieldsSkipped`. DEV resume.502.
- A07-B6 (BUG-28, resume side): fixed in audit B03 BUG-28. A progress blob whose length is not (block_count + 7) / 8 is not trusted and the torrent is sent to verify (was: excess bytes marked blocks complete). Test `ResumeTest.oversizedBlocksBlobNeedsVerify`. DEV resume.504.

- UB-cache-BUG-35: upstream Cache::read_block ignores loc.block_offset and serves spanning requests from the first block only (DISKIO-B1); fixed in audit (BUG-35, D-1209): DEV cache.006. Tests SessionTest.cacheReadUnalignedWithinBlock, SessionTest.cacheReadSpanningBlocks.
- UB-cache-BUG-35b: upstream write_contiguous returns EINVAL for a removed torrent and close_torrent_files drops the flush result (DISKIO-B2); fixed in audit (BUG-35, D-1209): DEV cache.007, cache.008, session.459. Test SessionTest.cacheTrimSurvivesMissingTorrent.
- UB-announcer-200: fixed in B03 (BUG-23, unit commit on B03-BUG-23). The scrape error log uses `errmsg.unwrap_or(b"")`, no panic on a null errmsg; the change is covered by the pre-existing DEV announcer.200 (tag announcer.200 in announcer.rs).
- ANNOUNCER-B1 (BUG-23): upstream drops the tracker callback when resetTorrent replaces the announcer, so tracker events stop after a tracker-list edit. Fixed by DEV announcer.654.
- UB-peer_msgs-bounds-001 (BUG-04, PW-B1, PW-B2): fixed in audit B03 BUG-04 (branch B03-BUG-04). A 9-byte Have without metainfo grows have_ to 2^32 bits, and a length prefix is buffered in full before any id/length check. DEV peer_msgs.463-465.
- UB-peer_msgs-bounds-002 (BUG-04, PW-B5, PW-B6, PW-B8): fixed in audit B03 BUG-04. Metadata piece arithmetic overflows signed i64, request end wraps u32, and piece indices are not range-checked before piece_loc. DEV peer_msgs.466, .467, .471, .472.
- UB-peer_msgs-ltep-001 (BUG-04, PW-B7): fixed in audit B03 BUG-04. LTEP port and extension ids are narrowed without a range check. DEV peer_msgs.468-.470.
- UB-handshake-101: fixed in audit (BUG-06, D-1810). The PadB length is saturated to u16::MAX before the PadbMaxlen check, so a buffer of 65536 + n bytes is rejected instead of wrapping to n. Helper tr_handshake::pad_len_from_buffer_size (handshake.rs), test HandshakeTest.padLenFromBufferSizeNoWrap.
- UB-handshake-102: fixed in audit (BUG-06, D-1810). Same saturation for the PadA length (handshake.rs:624). Same helper and test.
- UB-handshake_test-250: fixed in audit (BUG-06, D-1810). startHandshake hands the result back through Arc<Mutex<Option<Result>>> and every wait in the six result tests is ASSERT_TRUE.
## Fixed in audit (BUG-51b, C12)
- A14-B3 (no UB id filed; the UB-remote-350 tag is not this bug): fixed in audit (BUG-51b, D-1820). Upstream `--ssl` sets CURLOPT_SSL_VERIFYHOST and CURLOPT_SSL_VERIFYPEER to 0 (utils/remote.cc:2402, 2405). Verification is now on by default; TR_REMOTE_SSL_NO_VERIFY=1 restores the old options. Test `ssl_verify_opt_out_only_for_exact_one`. DEV remote.1615.
- A14-B4: fixed in audit (BUG-51b). Upstream recurses into flush() on every 409 with no cap (utils/remote.cc:2488-2491). Now one retry, then an error and EXIT_FAILURE. Test `flush_conflict_retries_at_most_once`. DEV remote.1616.
- A14-B5: fixed in audit (BUG-51b). Upstream adds server i64 values unchecked (utils/remote.cc:1100, 1345) and passes negative int64 ratio operands to tr_getRatio (utils/remote.cc:179-181). Negatives clamp to 0, add/sub saturate, the priority index wraps. Test `server_integers_do_not_overflow_or_go_negative`. DEV remote.1617.
- A14-B6: fixed in audit (BUG-51b). Upstream indexes priorities and wanted with at(i) (utils/remote.cc:1392-1393), which throws on a short array. Now get(i) skips the row. Test `file_list_tolerates_short_priority_and_wanted_arrays`. DEV remote.1618.
- A14-B7: fixed in audit (BUG-51b). Upstream parses the -F r: value with std::stof (utils/remote.cc:2192), which throws. Now str::parse::<f32>, error and exit 1. Test `ratio_filter_parses_or_rejects`. DEV remote.1619.
- A14-B8: fixed in audit (BUG-51b). Upstream exit(0) when TR_AUTH is missing with -ne (utils/remote.cc:2645-2646). Now EXIT_FAILURE. Test `missing_tr_auth_exits_with_failure`. DEV remote.1620.
- A14-B9: fixed in audit (BUG-51b). Upstream getopt default arm prints usage and leaves status at success (utils/remote.cc:3519-3521). Now sets EXIT_FAILURE. Test `unknown_option_code_fails`. DEV remote.1621.
- A14-B10: fixed in audit (BUG-51b). Upstream keeps a bracketed `[::1]:9091` as the whole host (utils/remote.cc:3597, 3607-3608) and silently keeps the default host when the port does not parse (utils/remote.cc:3600-3604). Now split at `]`, and a bad port is an error. Test `host_and_port_parsing_handles_brackets_and_bad_ports`. DEV remote.1622.
- DHT-UDP-B10 (BUG-16a): fixed in audit (BUG-16a). The event_new result is checked (null is handle_alloc_error), the event_del/event_add results are checked and logged, and is_running_ is set only when event_add succeeds. DEV timer_ev.001.
- A05-B7 (BUG-16a): fixed in audit (BUG-16a). The retry timer is stopped instead of dropped when start_server succeeds inside its own callback, so the running closure is not freed. DEV rpc_server.260.
- A05-B6 (BUG-21): fixed in audit (BUG-21). Async reply closures check a liveness flag (Rc<Cell<bool>>) cleared by stop_server, so a reply that finishes after the server is dropped touches neither the request nor the server. DEV rpc_server.265.
- A05-B10 (BUG-21): fixed in audit (BUG-21). Simple responses HTML-escape their text (the 404 request URI) and are added without a format string. DEV rpc_server.261.
- A05-B11 (BUG-21): fixed in audit (BUG-21). set_password no longer logs the salted password hash. DEV rpc_server.263.
- A05-B12 (BUG-21): fixed in audit (BUG-21). An over-long unix socket path is rejected with a warning instead of being truncated. DEV rpc_server.264.
- A05-B1 (BUG-19): fixed in audit (BUG-19, D-1903). getTorrents and the other torrent-id handlers narrow an i64 id to i32, so id 2^32+1 acted on torrent 1 (including torrent_remove with delete_local_data). An out-of-i32 id now matches no torrent. DEV rpcimpl.503.
- A05-B2 (BUG-19): fixed in audit (BUG-19, D-1903). tracker_remove / tracker_replace narrow the tracker id to u32, so [4294967296] removed tracker 0. An out-of-range id is INVALID_TRACKER_LIST and the list is unchanged. DEV rpcimpl.503.
- A05-B3 (BUG-19, X-DEBUG-ASSERTS): fixed in audit (BUG-19, D-1903). torrent_set, torrent_add and the session setters narrow numeric arguments with `as` (priority i8 made 257 HIGH; negative speed limits became about 2^64; the mode and threshold setters assert or wrap). Every such value is range-checked and returns INVALID_PARAMS naming the key. DEV rpcimpl.503, api_compat.006.
- A05-B4 (BUG-19): fixed in audit (BUG-19, D-1903). torrent_set shares one error variable across the torrent loop, so a later successful tracker edit overwrote an earlier labels or files error. The first error per torrent is kept. DEV rpcimpl.504.
- A05-B14 (BUG-19): fixed in audit (BUG-19, D-1903). Rows whose source is the tr4 fixture in api_compat_test are labelled "tr4 -> tr4" (was "tr5 -> tr4", duplicated); canConvertRpc asserts the labels are unique. No assertion changed.
- A05-B15 (BUG-19): fixed in audit (BUG-19, D-1903). A None response callback panics on three public paths (`callback.unwrap()`) and is a no-op on the others. All paths are now the no-op. DEV rpcimpl.505.
- SER-B10 (BUG-19): fixed in audit (BUG-19, D-1903). Settings integer converters narrow with `as` (-1 became usize::MAX, port 65537 became 1, preallocation 256 transmuted). Out-of-range values are rejected and the old value is kept. DEV serializer.013.
- UB-torrent_files-001: fixed in audit (BUG-30, D-1904). The move trace prints the source and the destination ("Moving file #N from '<old>' to '<new>'"). DEV torrent_files.009. Test `tests::torrent_files_test::bug30_move_trace_names_destination`.
- UB-torrent_files-002: fixed in audit (BUG-30, D-1904). sanitize_subpath strips the trailing byte only when it is '/', so an empty path with a non-empty append_me keeps caller data. DEV torrent_files.010. Test `tests::torrent_files_test::bug30_sanitize_subpath_empty_path_keeps_append_me`.
- UB-file_piece_map-001: fixed in audit (BUG-30, D-1904). file_offset at or past the total size maps to the last file and measures the offset past its end (no panic). DEV file_piece_map.003. Test `tests::file_piece_map_test::bug30_file_offset_past_end_does_not_panic`.
- SESSION-B1 (BUG-14, D-2101): fixed in audit (BUG-14, D-2101). The listener rebind keeps the emplace order, so the old IPv4 or IPv6 socket is dropped before the new one binds on the same port (EADDRINUSE upstream). DEV session.564. Test `session::bug14_tests::rebind_same_port_drops_old_listener_first`.
- SESSION-B14 (BUG-14, D-2101): fixed in audit (BUG-14, D-2101). A wall clock that steps backwards gives secondsActive 0 (upstream wraps to about 1.8e19 and persists it). DEV stats.001. Test `stats::bug14_tests::backwards_clock_gives_zero_seconds_active`.
- SESSION-B15 (BUG-14, D-2101): fixed in audit (BUG-14, D-2101). A default-trackers string that does not parse keeps the old string and logs a warning. DEV session.567. Test `session::bug14_tests::invalid_default_trackers_keeps_old_string_and_warns`.
- SESSION-B16 (BUG-14, D-2101): fixed in audit (BUG-14, D-2101). A directory that cannot be created is logged (config, resume, torrents, blocklists). DEV session.568. Test `session::bug14_tests::dir_create_failure_is_logged`.
- SESSION-B19 (BUG-14, D-2101): fixed in audit (BUG-14, D-2101). A null event_new result logs an error and gives the inert BoundSocket instead of event_add(NULL). DEV session.563. Not tested: the failure cannot be injected.
- SESSION-B20 (BUG-14, D-2101): fixed in audit (BUG-14, D-2101). An unparsable settings.json is logged on load and renamed to settings.json.bad before the defaults are saved. DEV session.565, session.566. Test `session::bug14_tests::corrupt_settings_json_is_logged_and_kept_as_bad`.
- SESSION-B21 (BUG-14, D-2101): fixed in audit (BUG-14, D-2101). An unparsable stats.json or stats.benc logs a warning before the zero fallback. DEV stats.002. Test `stats::bug14_tests::corrupt_stats_file_warns_and_gives_zeros`.
- UB-test_fixtures-001: fixed in audit (BUG-63, D-2102). zeroTorrentInit writes the fixture files byte by byte and then creates the torrent; if the clock ticks between the last write and date_added, is_new_torrent_a_seed() skips the verify and the verify-done wait times out. The same race exists upstream (tests/libtransmission/test-fixtures.h:438 and libtransmission/torrent.cc:876, unchanged). Only the test harness is changed here (DEV test_fixtures.014); the upstream library behaviour is unchanged.
## Fixed in audit

- UB-peer_mgr_wishlist-001: fixed in audit (BUG-03). requested_block_span no longer unwraps an empty unrequested set; a match falls back to the absent-bound case. Test `PeerMgrWishlistTest.requestOverFullyRequestedPieceDoesNotUnwrapEmptySet`. DEV peer_mgr_wishlist.113.
- UB-tr_dht-002: fixed in audit (BUG-43c). A bootstrap line whose port is missing or overflows is skipped with a warning instead of pinged on port 0 or 65535; the bootstrap split also treats \x0B as whitespace. Test `DhtTest.skipsBadBootstrapPorts`. DEV tr_dht.023.
- UB-port_forwarding_upnp-002: fixed in audit (BUG-43d). The upnpDiscover, UPNP_AddPortMapping and UPNP_GetValidIGD failure logs name the miniupnpc code (strupnperror text and code, or the IGD status), not errno. Tests `tests_bug43d::discover_failure_names_miniupnpc_code_not_errno` and `valid_igd_failure_names_status_not_errno`. DEV port_forwarding_upnp.013.
- UB-port_forwarding_natpmp-001: fixed in audit (BUG-43d). A successful unmap reply for another port resends our unmap instead of waiting in RecvUnmap. Tests `tests_bug43d::unmap_reply_for_other_port_resends_unmap` and `unmap_reply_for_our_port_finishes_unmap`. DEV port_forwarding_natpmp.009.
- UB-session_alt_speeds-001: fixed in audit (BUG-16c). is_active_minute uses localtime_r into a local tm and checks the result (null panics with the UB id), no unchecked dereference of the localtime pointer. Test `scheduler_change_is_pure_decision`. DEV session_alt_speeds.006.

## Fixed in audit (BUG-29)
- UB-makemeta-003: fixed in audit (BUG-29, D-1713). The checksum worker no longer reads the builder through a raw pointer: piece index and cancel flag are atomics in a shared Progress owned by an Arc, and the hashes go into 20-byte chunks of an owned buffer.

## Fixed in audit (UNS-26)
- UB-port_forwarding_natpmp-002: fixed in audit (UNS-26). libnatpmp (vendored C library) parsed a reply shorter than 16 bytes from an uninitialised stack buffer. The safe client parses from a zero-filled buffer. Test `natpmp_client_matches_libnatpmp` (short-reply cases, compared with libnatpmp as oracle). DEV port_forwarding_natpmp.011.
- UB-tr_arc4-001: fixed in audit (BUG-08). `tr_arc4` rejects an empty key (`init` and `new__2` return false/None) instead of dividing by zero; the cipher takes slices, so the raw-pointer key contract is gone. Tests `bug08_regress::bug08_arc4_rejects_empty_key` and `bug08_arc4_process_slices_match_vector`. DEV tr_arc4.001.
- UB-peer_io-001 (residual tail): fixed in audit (BUG-09). Under a download limit the request timeout scales with the time the queue needs at the allowed rate (25 s base, capped at 600 s), so late blocks are no longer cancelled and re-requested. Tests `bug09_regress::bug09_no_limit_keeps_base_timeout`, `bug09_limit_scales_timeout_with_queue_drain_time`, `bug09_fast_limit_adds_at_most_a_second_and_is_capped`. DEV peer_msgs.475.
- UB-tr_udp-001: fixed in audit (BUG-43b, D-2502). A failed event_add (or null event_new) on the UDP sockets is ignored, leaving a bound socket that is never polled. The Rust port warns, frees the event and closes the socket. Test `bug43b_event_add_failure_closes_and_resets_the_socket`. DEV tr_udp.116.
- UB-tr_udp-002: fixed in audit (BUG-43b, D-2502). The sendto failure warning reads errno after display_name() has allocated, so the logged errno may be clobbered. The Rust port captures errno right after the failing call. Test `bug43b_sendto_failed_message_names_the_given_errno`. DEV tr_udp.117.
- UB-tr_utp-001: fixed in audit (BUG-43b, D-2502). The return value of utp_getpeername is ignored, so a failure is reported as "Unknown socket family" on zeroed storage. The Rust port logs "couldn't get peer name" and closes the socket. DEV tr_utp.010.
## Fixed in audit (BUG-36)
- UB-file_posix-003: fixed in audit (BUG-36). tr_sys_file_lock with an invalid operation reached the debug asserts and fcntl; it now returns false with EINVAL first. Test `bug36_invalid_lock_operation_is_einval`. DEV file_posix.108.
- UB-file_posix-004: fixed in audit (BUG-36). tr_sys_file_read_at at EOF with size > 0 returned success with 0 bytes; it now sets EIO. Test `bug36_read_at_eof_sets_error`. DEV file_posix.107.
- UB-inout-001: follow-up in audit (BUG-36). The EOF failure in read_entire_buf now comes from the fixed tr_sys_file_read_at (UB-file_posix-004); the P6 guard inout.007 stays as is. No new DEV row.
## Fixed in audit (BUG-10)
- TORRENT-XTHREAD: partly fixed in audit (BUG-10, D-2301). The verify worker no longer writes the piece bookkeeping (has_piece, dirty, checked_pieces_, date_changed_, verify_progress_) directly; on_piece_checked posts it to the session thread. Still open: on_verify_started and on_verify_done set verify_state_ on the worker thread (outside BUG-10). Tests SessionTest_tb17Bug10PieceCheckedIsAppliedOnSessionThread and SessionTest_tb17Bug10RecheckWhileStatIsPolled. DEV torrent.580.
- A03-B10: fixed in audit (BUG-10, D-2301). completion status() reads has_metainfo, has_all and size_now_ from one guard. DEV completion.020.
- A07-B11: fixed in audit (BUG-10, D-2301). torrent_magnet_test reads the torrent state on the session thread. DEV torrent_magnet_test.020.

## Fixed in audit (BUG-64)
- BUG-64 (found by BUG-62, swarm step 9): fixed in audit (BUG-64, D-2302). A verify aborted by the completion move (verify_remove in set_location_in_session_thread) never restarted a torrent it had stopped; the move now queues the verify again on the new location, so the verify-done step restarts it. Test SessionTest_tb17Bug64VerifyAbortedByMoveRestartsTorrent. DEV torrent.581.

## Fixed in audit (BUG-41)
- UB-blocklist-002: fixed in audit (BUG-41, D-2900). saveNew sliced the file name at ".bin" without checking the suffix (out of range); strip_suffix now returns None in saveNew, and ensureLoaded does not rebuild. Test BlocklistTest_bug41SaveNewRejectsBinFileWithoutSuffix. DEV blocklist.106.
- NW-B4: fixed in audit (BUG-41, D-2900). The mime table was sorted with localeCompare, so .x32, .x3d* and .x_b/.x_t fell back to application/octet-stream under the bytewise lookup; the table is now sorted bytewise. Tests Utils_bug41_mime_table_is_sorted_bytewise and Utils_bug41_every_mime_suffix_maps_to_its_type. DEV mime_types.001.
- NW-B5: fixed in audit (BUG-41, D-2900). A .bin file was re-read on every contains() when it was empty, unsupported or unreadable; the loaded_ flag loads it once. Test BlocklistTest_bug41BinFileIsLoadedOnce. DEV blocklist.103.
- NW-B6: fixed in audit (BUG-41, D-2900). Read errors were treated as end of file or as an unsupported file; they are now logged, and only end of file stops quietly. Test BlocklistTest_bug41ReadErrorIsNotEndOfFile (read helper, type-level GR). DEV blocklist.105.
- NW-B7: fixed in audit (BUG-41, D-2900). if_nametoindex() returning 0 was used as a valid interface index; it now gives None with a log line. Test NetTest_bug41_nametoindex_zero_is_none (mapping helper, type-level GR). DEV net.027.

## Fixed in audit (BUG-07)
- UB-bandwidth-001: fixed in audit (BUG-07, D-3220). The rate-window cutoff used `now - interval` on an unsigned value; it is now `saturating_sub`, so a small now counts the recent bytes instead of wrapping. Test Bug07Regress_speed_window_with_small_now_counts_recent_bytes. DEV bandwidth.008.
- UB-bandwidth-002: fixed in audit (BUG-07, D-3220). set_parent walks the whole parent chain and refuses a link that would form a cycle of any depth, in release builds too. Test Bug07Regress_set_parent_refuses_a_cycle_deeper_than_one_level. DEV bandwidth.009.
## Fixed in audit (BUG-15a, BUG-40, BUG-54)
- UB-web-002: fixed in audit (BUG-15a, D-3210). is_idle takes tasks_mutex_ (is_idle_locked for the callers that hold it); the running-task test in the curl thread's deadline loop stays as is (only the curl thread mutates running_tasks_). DEV web.028.
- NW-B2: fixed in audit (BUG-40, D-3211). A task with no easy handle (unparsable URL, failed curl_easy_init) was queued forever; it now completes at once with status 0. A null curl_multi_init fails the queued tasks. Test bug40_regress::bug40_unparsable_url_completes_at_once_with_status_0. DEV web.027.
- NW-B3: fixed in audit (BUG-15a, D-3210). fetch reads the proxy and bind addresses from the mediator before tasks_mutex_, so the curl thread no longer calls into the session. DEV web.028.
- UB-session-553: fixed in audit (BUG-54, D-3212). WebMediator::now() used tr_time(), a cached counter that closeImplPart1 stops (now_timer_.reset()). The web shutdown deadline (startShutdown 10 s) was then never reached and tr_sessionClose waited the full 15 s with a silent tracker. Now the wall clock. Test SessionTest_bug54SessionCloseReturnsAtWebDeadlineWithSilentTracker. DEV session.601.

## Fixed in audit (BUG-16b)
- UB-session-551: fixed in audit (BUG-16b, D-3610). The early `message-level` read used the bool accessor, so integer levels 2-6 were never applied at start-up; it now reads an i64 through apply_early_log_level. Tests SessionTest_bug16bEarlyLogLevelAcceptsAllLevels (fails before, passes after) and SessionTest_bug16bInitWithMessageLevel5. The anchor `[upstream-bug: UB-session-551]` stays in tr_sessionInit. Supersedes the "not fixed" note above (line 880).
## Fixed in audit (BUG-12)
- A03-B5: fixed in audit (BUG-12, D-3620). The session-thread closures of start, stop, remove, set_location and rename_path captured the raw torrent pointer; a queued closure could run after an inline remove freed it. They now capture (id, session) and re-resolve on the session thread, and drop the task when the torrent is gone or deleting. Test SessionTest_c30Bug12QueuedRenameAfterRemoveIsDropped. DEV torrent.582.
- A03-B6: fixed in audit (BUG-12, D-3620). The verify-done debug line divided by 1 + duration_secs from the wall clock; a clock step back could panic or wrap. The duration is clamped at 0. Test c30Bug12VerifyRateSurvivesClockStepBack. DEV torrent.583.
- A03-B7: fixed in audit (BUG-12, D-3620). buildTrackersString tested i < n, always true, so TR_TORRENT_TRACKERS ended with a stray comma. Test SessionTest_c30Bug12TrackersStringHasNoTrailingComma. DEV torrent.584.
- A03-B8: fixed in audit (BUG-12, D-3620). Session idle-seeding and peer limits above 65535 were narrowed to u16 with `as` (70000 became 4464). They are clamped to u16::MAX. Test SessionTest_c30Bug12LimitsAboveU16AreClamped. DEV torrent.585, torrent_ctor.105.
- A03-B9: fixed in audit (BUG-12, D-3620). tr_torrentAmountFinished with a negative n_tabs wrote out of bounds, and tabs above the block count were 0/0 NaN. amount_done now writes exact bins, and n_tabs < 1 writes nothing. Tests c30Bug12AmountDoneBinsCoverAllBlocks, SessionTest_c30Bug12AmountFinishedNegativeTabsWritesNothing. DEV torrent.586, completion.021.
- A03-B12: fixed in audit (BUG-12, D-3620). create_empty_files discarded the results of directory create, open and close; a failure now logs a warning naming the path. Test SessionTest_c30Bug12CreateEmptyFilesLogsFailure. DEV torrent.587.

## Fixed in audit (BUG-10 rest)
- TORRENT-XTHREAD (residual after D-2301): fixed in audit (BUG-10 rest, D-3621). on_verify_started and on_verify_done set verify_state_ on the verify worker thread; the write is now posted to the session thread (post_verify_state, FIFO with the on_piece_checked post). Test SessionTest_c30Bug10VerifyStateIsWrittenOnSessionThread. DEV torrent.589.
## Fixed in audit (BUG-44)
- A12-B2: fixed in audit (BUG-44, D-3710). tr_truncd formatted into a 128-byte stack buffer and overflowed on huge values; it now builds a String cut at 127 characters, as before, with no stack write. DEV utils.104.
- A12-B5: fixed in audit (BUG-44, D-3710). tr_file_save set umask(0) and fchmod'ed a temp file, and left it behind on failure; the temp file is now created with create_new and mode 0666 and removed on failure. DEV utils.106.
- A12-B6: fixed in audit (BUG-44, D-3710). tr_file_read failed on a stale error in the caller's tr_error and truncated large sizes; it now decides from the stat result and returns EFBIG. DEV utils.105.
- A12-B7: fixed in audit (BUG-44, D-3710). tr_num_parse_range kept the values parsed before a malformed fragment and had no bound; a malformed fragment now gives an empty result and a cap of max values is enforced. DEV utils.107, remote.1623.
- A12-B16: fixed in audit (BUG-44, D-3710). tr_strerror used the non-thread-safe strerror; it now returns owned text from strerror_r. DEV utils.103.
- UB-utils-002: fixed in audit (BUG-44, D-3710). tr_strratio compared the (int)-truncated ratio with the sentinels, so -1.5 read as None and -2.5 as Inf; the compare is now exact. DEV utils.108.
## Fixed in audit (BUG-25)
- UB-announcer_udp-001: fixed in audit (BUG-25, D-3930). A connect ERROR in one IP family called fail_all and failed the other family's announces and scrapes; now only the failed family's requests fail (plus UNSPEC requests when no other family is up). DEV announcer_udp.601.
## Fixed in audit (BUG-34)
- QUARK-RACE: fixed in audit (BUG-34, D-3730). tr_quark_new searched, computed the id and pushed without one lock; one lock now covers all three (quark_new_locked). Test bug34_concurrent_new_quark_is_consistent. DEV quark.002.
- QUARK-GROWTH: fixed in audit (BUG-34, D-3730, reworked D-3732). Parsers interned every unknown dict key forever. They now never intern: a parsed key is looked up and otherwise kept as owned bytes in the map entry (lazily interned only when a caller asks for its quark); no cap, no key dropped. Residual: iter()/tr_variantDictChild intern on demand, so a caller iterating an untrusted dict still grows the table (see the BUG-34 fixer note). Tests bug34_parsed_dict_keys_do_not_grow_table_unboundedly, bug34_unknown_key_kept_and_round_trips, bug34_late_interned_key_matches_parsed_entry, bug34_info_hash_comes_from_raw_info_bytes_with_unknown_key. DEV quark.003, variant.009, variant_benc.010, variant_json.016.
- INTERNED-B11: fixed in audit (BUG-34, D-3730, reworked D-3732). The static quark table held strings that were not NUL-terminated; now c"" literals, and interned strings keep the NUL-inclusive slice (c_str() reads inside it). Test bug34_interned_c_str_is_nul_terminated. DEV quark.002.
- A14-B2 (NUL part): partially fixed in audit (BUG-34, D-3730). quark strings were truncated at an embedded NUL; the view now keeps the bytes. Test bug34_nul_in_key_is_not_truncated_and_interned_once. DEV quark.002. The show.rs:752 comparison is deferred (other track).

## Fixed in audit (BUG-32)
- BENC-B5: fixed in audit (BUG-32, D-3731). Empty or truncated benc input left tr_error unset; it is now set. Test bug32_benc_empty_and_truncated_input_set_error. DEV benc.003.
- BENC-B6: partially fixed in audit (BUG-32, D-3731). A fresh Context returns an empty token span instead of offset_from on null (soundness). The Context<'a> lifetime redesign is not in this note. DEV benc.003.
- JSON-B7: fixed in audit (BUG-32, D-3731). A u64 above i64::MAX wrapped negative; JSON now stores a double and Val saturates. Tests bug32_json_u64_above_i64_max_is_positive_double, bug32_val_u64_saturates. DEV variant_json.017, variant.008.
- UB-variant_benc-001: fixed in audit (BUG-32, D-3731). write_real asserted that a double fits 64 bytes; it now formats into a heap buffer. Test bug32_benc_write_huge_and_nonfinite_doubles. DEV variant_benc.011.
- X-DEBUG-ASSERTS: fixed in audit (BUG-32, D-3731). The JSON empty-key TR_ASSERT is removed; the duplicate-key assert is relaxed (BUG-34). Test bug32_json_duplicate_and_empty_keys_do_not_assert. DEV variant_json.018, variant_json.016.

## Fixed in audit (BUG-51a)
- A14-B1: fixed in audit (BUG-51a). An empty `-r` needle looped forever; it is now rejected in parseCommandLine, and replaceSubstr returns the input for an empty needle. Test bug51a_edit_empty_needle_is_rejected. DEV edit.301.
- A14-B2 (rest): fixed in audit (BUG-51a). The scrape wait had no predicate and the callback wrote through raw pointers; the response now travels over mpsc, and the inverted `otop` check is fixed. The NUL part is BUG-34 (DEV quark.002); the hash compare is raw. Tests bug51a_scrape_valid_body_with_nul_hash_prints_counts, bug51a_scrape_bad_body_prints_error_without_panic. DEV show.252, show.253, show.254.
- A14-B11: fixed in audit (BUG-51a). The -s scaling wrapped modulo 2^32; it is now checked. Test bug51a_create_piece_size_overflow_is_rejected. DEV create.251.
- UB-utils-003: fixed in audit (BUG-51a). Inverted parse check and condvar without predicate. DEV show.252, show.253.
- UB-show-300: fixed in audit (BUG-51a) by inspection: `<` instead of `<=` in compareSecondField. The tie test bug51a_show_bytes_sort_with_ties_is_deterministic passes before and after; it is a guard only. DEV show.255.

## Status check (A44, D-5040)
- UB-quark-001: not a bug in the port (checked A44 HH, D-5040; ledger-bugs.md:99). `tr_quark_get_string_view` (quark.rs:3094) indexes with bounds checks, so an unknown id panics and there is no out-of-bounds read; every id comes from `tr_quark_new`, which computes it and pushes under one lock. No test needed; the QUARK-RACE stress tests `bug34_concurrent_new_quark_is_consistent` and the BUG-70 test cover the mapping.
- UB-session-552: fixed in P6 (U-A, 92b19b8), re-checked on port 0fb5bae0 (A44 HH, D-5040): `session.rs:3930,3940`; test `SessionTest.p6BandwidthGroupLimitsSurviveRestart` passes (ci-logs/ub-A44-HH-tests.log).
- UB-utils-004: fixed in P6 (U-D, 526ddde), re-checked on port 0fb5bae0 (A44 HH, D-5040): `utils.rs:1412-1414`; test `utils::p6_ud_tests::num_parse_range_int_max_terminates` passes (ci-logs/ub-A44-HH-tests.log).
- UB-announce_list-001: fixed in P6 (u15, f4c00e4): `next_unique_id` is an `AtomicU32::fetch_add` (announce_list.rs:584). Stress test added in A44 (D-5040): `tests::a44_ub_regress::a44_ub_announce_list_001_concurrent_lists_get_unique_tracker_ids` (8 threads x 200 trackers, ids unique); it cannot fail before the fix on safe Rust.
- UB-crypto_utils_openssl-001: fixed in P6 (u15, f4c00e4): `log_openssl_error` uses `openssl::init()` (std::sync::Once) instead of the unsynchronised flag (crypto_utils_openssl.rs:82-101). Stress test added in A44 (D-5040): `tests::a44_ub_regress::a44_ub_crypto_utils_openssl_001_concurrent_first_use_is_correct` (8 threads, public SHA-1/SHA-256/RAND paths, exact digests); it does not reach the private `log_openssl_error`, and it cannot fail before the fix on safe Rust.

## Fixed in audit (BUG-43b)
- UB-announcer_udp-002: fixed in audit (BUG-43b, D-5220). Upstream handle_message ignored fromlen and read the sender from the buffer regardless of its size; the Rust port takes the sender's address only when fromlen covers the sockaddr of its family. Test bug43b_handle_message_drops_a_sender_whose_fromlen_is_too_short. DEV: none yet (clamp anchor missing, see D-5220).
- BUG-15a rest (SESSION-B4 settings getters): fixed in audit (B54, D-6011). allowsUTP, useIncompleteDir and shouldPauseAddedTorrents, and the useIncompleteDir setter, read or write settings_ without the session lock in upstream as well (libtransmission/session.cc), so an unlocked read raced setSettings on the session thread; they now take the session lock. Test bug15aRestGettersTakeSessionLock. DEV session.605.
- BUG-72 (B64, D-7020): upstream `~tr_webseed_impl` (libtransmission/webseed.cc) runs `stop()` and frees the webseed without `tr_session::session_mutex_`, while `on_data_received` holds that lock and calls `publish(this)` from the curl thread; a free during that publish is a use-after-free window. Fixed in audit (BUG-72, D-7020): the port's Drop takes the session lock. DEV webseed.013. Test `bug72WebseedDropWaitsForACallbackThatIsPublishing`. (port: no longer, since BUG-94 S10; the publish runs on the session thread.)
- daemon.cc ~1059-1062 and :839/:395: ev_base_ is freed before tr_sessionClose, but the RPC session-close callback (session thread) still calls event_base_loopexit(ev_base_) on it: use-after-free if a client sends session-close during shutdown. Fixed in the port (daemon.257, RW-25, D-6730); a cross-thread loopexit racing the free is not narrowed further.

## Fixed in audit (BUG-73)
- bitfield set_from_bools (libtransmission/bitfield.cc:308): with more flags than bit_count_, upstream trips the count assert in debug builds; in NDEBUG builds it keeps a bitfield whose count is above its size (invalid state). On a has_all bitfield it also keeps the stale has_all hint and ORs the flags into the rebuilt all-ones array, leaving an invalid count (assert in debug). Fixed in audit (BUG-73, D-6910): the port ignores flags past bit_count_ and resets the count and hint before the rebuild. Test Bitfield.setFromBoolsKeepsInvariantsA63BF. DEV bitfield.005.
- bitfield set (libtransmission/bitfield.cc:327): set(n, false) on a zero-size bitfield holding the has_all hint with count 0 wraps the count to 2^64-1 (assert in debug builds, kept in NDEBUG builds). Fixed in audit (BUG-73, D-6910): the port makes that call a no-op; set(n, true) growth is unchanged. Tests Bitfield.setUnsetOutOfRangeKeepsCountsA63BF2 and zeroSizeGrowthDuplicateHaveA63BF3. DEV bitfield.006.
- Found as the GPe debug vs release difference in bitfield mode (912 of 3029, then 6 of 3029 after bitfield.005; 0 of 3029 after bitfield.006).

## Fixed in audit (BUG-84)
- session-thread.cc:189-192 and :241-243 (`~tr_session_thread_impl`, `ToggleLooping`): the destructor holds `is_looping_mutex_` (unique_lock, :189) across the second `event_base_loopexit` (:191) and `thread_.join()` (:192), while the session thread's final `ToggleLooping` (:241-243) locks the same mutex. When the 5 s Deadline (:300) passes with the loop still busy, the join never returns: shutdown deadlock. Fixed in audit (BUG-84, C77, D-8305): the port releases the lock before the loopexit and the join. Test SessionThreadTest_bug84DropDoesNotDeadlockPastDeadline. DEV session_thread.013.

## UB-rpc_server-001
- upstream: libtransmission/session.cc:1901-1996 (tr_sessionSetRPCEnabled, tr_sessionSetRPCPort and the other tr_sessionSetRPC* setters call rpc-server.cc set_enabled/set_port/... on the caller's thread, which write `settings_`, rpc-server.cc:889-936) and libtransmission/rpc-server.cc:443 (`isHostnameAllowed` reads `settings_` on the session thread)
- rust: crates/libtransmission/src/rpc_server.rs (no code anchor; the port guards `Config` with a Mutex, see BUG-80, D-7910)
- kind: race
- what: the RPC setters write the server settings on the calling thread with no lock while the session thread reads them in the request handlers and start_server.
- why-bug: an unsynchronised write and read of the same settings from two threads is a data race (undefined behaviour in C++).
- translated-as: faithful behaviour (the threading is kept; the Rust port serialises access with a Mutex, BUG-80, D-7910; the race itself is not reproduced in Rust)
- status: open

## UB-rpcimpl-groupset-001
- upstream: libtransmission/rpcimpl.cc:1936 (groupSet)
- rust: crates/libtransmission/src/rpcimpl.rs (groupSet; golden tests::bug85_regress)
- kind: logic
- what: RPC group-set stores speed-limit-down and speed-limit-up with no range check; -1 is accepted and group-get reads it back as 18446744073709552 (the value wrapped through the unsigned bandwidth limit), in the reference 4.1.4 and in Rust.
- why-bug: a negative speed limit is meaningless and should be rejected as an invalid argument; instead it becomes a huge limit.
- translated-as: faithful behaviour (parity kept, BUG-85, D-19014). Above i64::MAX the Rust port reads back 0 where the reference reads 18446744073709552, by DEV variant_json.017 (kept). Evidence: ci-logs/A78-BUG85-reference.log.
- status: confirmed-upstream

## UB-torrent-001
- upstream: libtransmission/torrent.cc:488, :1857ff; libtransmission/peer-mgr.cc:2215, 2565-2569
- rust: crates/libtransmission/src/torrent.rs (stop_if_seed_limit_reached, recheck_completeness_queued and callers; tests::bug86_regress); crates/libtransmission/src/peer_mgr.rs (rechoke_pulse, bandwidth_pulse, RW-15e)
- kind: memory
- what: a ratio-limit, idle-limit or completeness callback that calls tr_torrentRemove frees the torrent synchronously (run_in_session_thread runs inline on the session thread, session-thread.cc:214-222); torrent.cc then reads is_stopping_ and sets dirty on the freed torrent, and peer-mgr.cc reads tor->is_running() and keeps iterating torrents_ whose by_hash_ vector was erased from (torrents.cc:86-87).
- why-bug: use after free and iterator invalidation.
- translated-as: the port re-resolves the torrent by id after each callback and returns when it is gone (RW-15e peer_mgr part with an id snapshot, D-8820; BUG-86 torrent part, D-8910). Differs from upstream only in the UB case.
- status: fixed in port (BUG-86) for the torrent part; peer_mgr part fixed in RW-15e; open remainder: rpcimpl.rs set_files_wanted_queued callers (BUG-86b proposed, D-8911)

## UB-rpcimpl-remove-001
- upstream: libtransmission/rpcimpl.cc:409-413 (torrentRemove; the same loop shape in torrentStart, torrentStop, torrentVerify, torrentReannounce, torrentSetLocation and the queue-move notifications, rpcimpl.cc:307-342 with notifyBatchQueueChange :292-297, :351, :370, :389, :425, :442, set-location :1423; torrentSet :1261 is UB-torrent-001 / BUG-86b)
- rust: crates/libtransmission/src/rpcimpl.rs (torrentRemove and the walkers; golden tests::bug86_regress bug86c_*)
- kind: memory
- what: getTorrents returns raw torrent pointers with no dedupe and no id snapshot. torrent-remove with a repeated id (`[3,3]`), or the same torrent named by id and by hash string, calls tr_torrentRemove twice; the first call frees the torrent synchronously on the session thread (run_in_session_thread runs inline, session-thread.cc:214-222), the second reads the freed torrent (tr_isTorrent). A client rpc callback that removes the torrent from a notification does the same to the later turns of every list walker, and to tr_torrentRemove right after the REMOVING notification.
- why-bug: use after free reachable by any RPC client with a duplicate id (no client callback needed).
- translated-as: the port turns the list into ids and looks each id up at the start of its turn; an id that no longer resolves is skipped, result stays success (DEV rpcimpl.509, BUG-86c, D-9150). Differs from upstream only in the UB case.
- status: fixed in port (BUG-86c)

## UB-daemon-001
- upstream: daemon/daemon.cc:395-397 (on_rpc_callback -> stop), libtransmission/rpcimpl.cc:2767-2773 (sessionClose notifies before the reply exists), libtransmission/session.cc:1438 (closeImplPart1: rpc_server_.reset())
- rust: crates/daemon/src/daemon.rs   (anchor: `// [upstream-bug: UB-daemon-001]`)
- kind: race
- what: the RPC session-close notifies the daemon's stop (rpcNotify, synchronous, session thread) before its own reply is built and handed to evhttp_send_reply, which only buffers it; the bytes reach the socket in a later pass of the session loop. The daemon's shutdown then runs tr_sessionClose, whose closeImplPart1 frees the RPC server (evhttp_free -> evhttp_connection_free for every connection).
- why-bug: nothing orders the reply's write before evhttp_free: if closeImplPart1 runs before the session loop's next write pass, the buffered 200 is discarded and the client gets 0 bytes (RemoteDisconnected). Upstream hides it only because its daemon base is not notifiable, so main sees the loopexit only at its next status tick, 0-1 s by phase (measured: 40/40 200, RPC port closed 947-1005 ms after the request); a reply not yet written when that tick's teardown reaches closeImplPart1 is still lost.
- translated-as: the port keeps the reference timing (RW-31e session_close fix, DEV daemon.259): the RPC stop is applied at the daemon's next status tick, so the reply is flushed first, as upstream; the residual (a reply not yet written when the next status tick's teardown runs, 0-1 s by phase) is upstream's and is not made worse. A guarantee needs libtransmission: closeImplPart1 should stop accepting and let pending replies flush before evhttp_free (later unit, not RW-31e).
- status: open

## UB-peer_io-002
- upstream: libtransmission/peer-io.cc:204-205 (the events get the raw `this`), :463-479 (`event_read_cb` writes `pending_events_` before any lock), :219-223 (`close()`: `socket_.close()` before the events are freed), :358-368 (`can_read_wrapper` takes the session lock); tests/libtransmission/handshake-test.cc (ios made and destroyed on the test thread while the session loop runs)
- rust: crates/libtransmission/src/peer_io.rs   (anchor: `// [deviation: peer_io.127]`, `io_closure_call` and the set_socket closures)
- kind: race
- what: a tr_peerIo destroyed off the event thread while its libevent callback runs. In the handshake_test shape (callbacks cleared, READ re-armed by the bandwidth pulse every 500 ms, peer end closed) `event_read_cb` writes `pending_events_` without the session lock while the destructor's `event_disable` reads and writes it under the lock; when the callback already cleared the READ bit, `close()` closes the fd before the event is freed (the first call that waits for the callback), so the test thread closes the socket while the loop thread's `try_read` reads `socket_` and the fd; the destructor's `clear_callbacks()` writes `can_read_`/`got_error_`, which the callback reads. With the callbacks still set the base deadlocks: the callback waits for the session lock in `can_read_wrapper` while the destroying thread holds it and waits in libevent's blocking `event_del`/`event_free`.
- why-bug: unsynchronised reads and writes of the same fields from two threads (data race) and a possible fd-number reuse under a running read; a deadlock when the callbacks are set. Production drops the last reference only on the loop thread (RW-31c design sec. 3.3.5), so only tests reach it (handshake_test, as upstream's handshake-test.cc).
- translated-as: fixed for TCP by construction in RW-31c W3 (B94, DEV peer_io.127): the bridge io closures capture the weak self-handle and upgrade it before any deref, holding the strong reference across the callback; a failed upgrade returns without touching the io, so Drop and a running callback never overlap, and a Drop on another thread waits in `remove_io` only for a short lock-free closure (RW-31c design r4 sec. 3.3.3). The goldens (`rw31c_peer_io_cross_thread_drop_read_armed_peer_closes`, `rw31c_peer_io_cross_thread_drop_with_callbacks_set_no_deadlock`, `rw31c_peer_io_drop_in_closure_on_loop_thread`) catch only a deadlock or a use after free on the new code: ASan cannot see a data race and the repo has no TSan (D-3210). The fix covers Drop against a running callback only. Residual, not fixed: test-thread `set_callbacks` / `set_enabled` on a live io that the loop thread also touches (handshake_test's `startHandshake` arms the io on the test thread while the pulse calls `set_enabled` on the loop thread), home HK-32 (left unfixed under D-697; upstream has the same race). uTP ios are not covered (libutp userdata is raw), but no test creates one and production drops them on the loop thread that runs their callbacks.
- status: fixed in port (TCP, RW-31c W3); residual test-thread arming open (HK-32)

## UB-daemon-002
- upstream: daemon/daemon.cc:888 (tr_sessionInit), daemon/daemon.cc:904 (tr_sessionSetRPCCallback, later), libtransmission/session.cc:2286 (the constructor's rpc_server_ initialiser starts the server), libtransmission/session.h:1094-1096 (rpcNotify), libtransmission/session.h:1380-1381, libtransmission/session.cc:1936-1937 (plain fields)
- rust: crates/libtransmission/src/session.rs, crates/daemon/src/daemon.rs   (anchors: `// [deviation: session.613]`, `// [deviation: daemon.260]`)
- kind: race
- what: the RPC server is created inside the tr_session constructor and its start is queued on the session thread, so it can bind and answer before tr_sessionInit returns; the daemon registers its RPC callback only after tr_sessionInit returned (and after the config-dir check). A session-close answered in that gap reaches rpcNotify with no callback: 200, ignored, the daemon keeps running. rpc_func_ / rpc_func_user_data_ are plain fields written by tr_sessionSetRPCCallback on main and read by rpcNotify on the session thread with no synchronisation.
- why-bug: a client's acknowledged session-close is silently lost during start-up (found in the C87 gate, ci-logs/hang-C87h-daemon-fail-parallel-1.log); unsynchronised cross-thread read and write of the callback pair (data race).
- translated-as: BUG-89 (B95): the pair is one Mutex field; the callback is passed to tr_sessionInitWithRPCCallback and set in the session constructor before the RPC server start is queued; rpcNotify copies it out and calls without the lock (DEV session.613, daemon.260). Regression test crates/daemon/tests/bug89_daemon.rs (debug-build hook TR_DAEMON_BUG89_GAP_MS).
- status: fixed in port (BUG-89)
- translated-as: fixed for TCP by construction in RW-31c W3 (B94, DEV peer_io.127): the bridge io closures capture the weak self-handle and upgrade it before any deref, holding the strong reference across the callback; a failed upgrade returns without touching the io, so Drop and a running callback never overlap, and a Drop on another thread waits in `remove_io` only for a short lock-free closure (RW-31c design r4 sec. 3.3.3). The goldens (`rw31c_peer_io_cross_thread_drop_read_armed_peer_closes`, `rw31c_peer_io_cross_thread_drop_with_callbacks_set_no_deadlock`, `rw31c_peer_io_drop_in_closure_on_loop_thread`) catch only a deadlock or a use after free on the new code: ASan cannot see a data race and the repo has no TSan (D-3210). The fix covers Drop against a running callback only. Residual, fixed in the test by HK-32 (D-10230, B95-H32): handshake_test's `startHandshake`, `rw12_start` and the direct `tr_handshake::new` of `rw12_timeout_fires_on_done_once_with_failure` arm the io (set_callbacks, READ/WRITE) on the session thread through `run_in_session_thread`, so the pulse's `set_enabled` no longer races it; upstream's handshake-test.cc keeps the race. Still on the test thread by design: the ios' construction, the peer-end socket closes (separate fd, not the io's) and the final drop of the io (RW-31c W3 covers it). uTP ios are not covered (libutp userdata is raw), but no test creates one and production drops them on the loop thread that runs their callbacks.
- status: fixed in port (TCP, RW-31c W3); residual test-thread arming fixed on B95-H32 (HK-32, lands with B95)
Append-only note (HK-32, D-10230, B95-H32; the entry above is not edited):

- UB-peer_io-002 (HK-32): the residual test-thread arming is fixed in the test on B95-H32 (lands with B95): handshake_test's `startHandshake`, `rw12_start` and the direct `tr_handshake::new` of `rw12_timeout_fires_on_done_once_with_failure` arm the io (set_callbacks, READ/WRITE) on the session thread through `run_in_session_thread`, so the pulse's `set_enabled` no longer races it; upstream's handshake-test.cc keeps the race. Still on the test thread by design: io construction (under the session lock), peer-end socket closes (sockpair[1], not the io's fd) and the final io drop (RW-31c W3). Not covered by HK-32: test-thread `set_callbacks` on live ios in tests/rs03_peer_wire_golden.rs and tests/rw31c_peer_io.rs. Status now: fixed in port (TCP, RW-31c W3); handshake_test arming fixed (HK-32).

Append-only note (HK-32b, D-10231, B95-H32b; the entries above are not edited):

- UB-peer_io-002 (HK-32b): rw31c_peer_io's `rw31c_peer_io_cross_thread_drop_read_armed_peer_closes` and `armed_io_with_callbacks` arm the io on the session thread (local `rw32_on_loop`, same as HK-32); tests/rs03_peer_wire_golden.rs already armed inside `run_in_session_thread` closures. Io creation and the final drop stay on the test thread by design (RW-31c W3). Accepted edge as in HK-32: after a 20 s timeout the queued closure may still run. Status now: fixed in port (TCP, RW-31c W3); test-thread arming fixed in the tests (HK-32, HK-32b).

## UB-inout-002
- upstream: libtransmission/inout.cc:93-96 (get_fd found-branch), :146-149 (read_or_write_bytes); libtransmission/open-files.cc:190-198 (tr_open_files::get logs "Couldn't open" and returns {})
- rust: crates/libtransmission/src/inout.rs   (anchor: `// [upstream-bug: UB-inout-002]`, get_fd found-branch)
- kind: logic
- what: a write (or read) to an existing file that cannot be opened is dropped with only a log line. get_fd returns the failed open as {} with `error` unset, read_or_write_bytes returns on `!fd`, tr_ioWrite returns 0 and the torrent gets no local error. Only the create branch (file not found) sets "Couldn't get '{path}'".
- why-bug: the data is lost silently and the torrent keeps running with no error shown; the Cache counts the span as written and drops it.
- severity: moderate
- translated-as: fixed in port (BUG-88, A95, DEV inout.014): the found-branch sets the same "Couldn't get '{path}': {error} ({error_code})" error as the create branch, so tr_ioWrite returns nonzero and tr_ioWrite_failed gives the torrent its local error. The same branch serves the read path: tr_ioRead and Cache::read return the open errno instead of 0 with the buffer unfilled (no local error, torrent not stopped), tr_ioTestPiece fails instead of hashing a stale buffer (an all-zero piece no longer passes without readable data), and a peer request gets a reject or no reply instead of stale or zero data; same direction as DEV inout.007. Test `tests::bug88_regress::Bug88Test_write_to_existing_unopenable_path_reports_error`.
- status: fixed in port (BUG-88, A95)

## UB-peer_io-003
- upstream: libtransmission/peer-io.cc:278 (`auto& [n_bytes_left, is_piece_data] = outbuf_info_.front()` binds references into the deque element), :287 (the did_write_ callback), :292 (`n_bytes_left -= payload`), :295 (`outbuf_info_.pop_front()`)
- rust: crates/libtransmission/src/peer_io.rs   (anchor: `// [deviation: peer_io.130]`, did_write_wrapper loop)
- kind: ub-memory
- what: did_write_ runs while a reference to the front entry of outbuf_info_ is held. A callback that clears or pops outbuf_info_ (through close(), clear() or reconnect()) leaves n_bytes_left and the later pop using a destroyed deque element.
- why-bug: use of a destroyed element is undefined behaviour in C++. Not reachable upstream either today: the only did_write_ registrant (peer-msgs.cc did_write, which publishes SentPieceData; the peer-mgr handler only updates counters) does not touch the io's queue.
- translated-as: not faithful: the port ends the loop when the callback has emptied the queue (DEV peer_io.130); the clear-then-push case is not handled and gives wrong accounting. The port has no UB, but the panic on the base (`front().unwrap()`) is removed only for the emptied case.
- status: open

## UB-rpcimpl-start-001
- upstream: libtransmission/rpcimpl.cc:357-358 (torrentStart), :376-377 (torrentStartNow); libtransmission/session.cc:723-729 (tr_session::on_queue_timer)
- rust: crates/libtransmission/src/rpcimpl.rs (start_torrents, DEV rpcimpl.510), crates/libtransmission/src/session.rs (on_queue_timer, DEV session.614); tests tests::bug86_regress bug92_*
- kind: memory
- what: on the session thread tr_torrentStart / tr_torrentStartNow run start_in_session_thread inline (run_in_session_thread, session-thread.cc:214-222); its recheck_completeness runs the completeness callback, which may call tr_torrentRemove and free the torrent at once. torrentStart and torrentStartNow then pass the same pointer to rpcNotify(TR_RPC_TORRENT_STARTED, tor), and on_queue_timer passes it to queue_start_callback_(this, tor, ..) and keeps iterating raw candidate pointers that an earlier candidate's callback may have freed.
- why-bug: use after free in the client's callback (any client that reads the notified torrent) and in the later turns of the queue loop.
- translated-as: fixed in port (BUG-92, A95 RW-19b S7d): the torrent is looked up by id after the start (rpcimpl `find_live_torrent`, on_queue_timer `torrents_.get(id)` before and after each start); a torrent that is gone gets no STARTED notify and no queue-start callback. Differs from upstream only in the UB case.
- status: fixed in port (BUG-92, A95)

## RW-01 notes (B99)
- UB-tr_strbuf-001: RW-01 (B99, D-10520): move is std::mem::take; the moved-from buffer is new() (empty, NUL inside the Vec), so the fix of BUG-50a holds without ensure_sz. Tests `StrbufTest.movedFromStaysNulTerminated`, `StrBuf.phase6_moved_from_nul_slot_no_panic`, `StrBuf.rw01_move_leaves_empty_terminated_source`. DEV tr_strbuf.021, .022 (CORRECTION).
- UB-tr_strbuf-002: RW-01 (B99): the NUL slot at size() is inside the Vec; at()/operator[] keep the bound pos <= size(). A terminator overwritten at size() no longer makes c_str() read past the buffer: c_str() returns "" (DEV tr_strbuf.023, test `StrBuf.rw01_overwritten_terminator_cstr_empty`).
## UB-webseed-001
- upstream: libtransmission/webseed.cc:410
- rust: crates/libtransmission/src/webseed.rs   (anchor: `// [upstream-bug: UB-webseed-001]`, in `on_data_received`)
- kind: race
- what: `tr_webseed_task::on_data_received` reads `dead` (a plain bool that `stop()` writes at :240 on the session thread) on the curl thread before it takes the session lock (:415).
- why-bug: this is a data race on `dead`. It also leaves a check-then-lock window: `~tr_webseed_impl` can run `stop()` and free the webseed between :410 and :415, and :416 `webseed_->got_piece_data` then uses freed memory. A locking destructor (BUG-72) does not close the window, because the check is not repeated under the lock.
- translated-as: not affected: liveness is checked under the session lock, the lock `stop` and `Drop` clear `live` under (test `ub_webseed_001_data_received_checks_liveness_under_the_session_lock`, F3). Differs from upstream only in the race case.
- status: open
- see also: BUG-72

## UB-peer_mgr-001
- upstream: libtransmission/peer-mgr.cc:924
- rust: crates/libtransmission/src/webseed.rs   (anchor: `// [upstream-bug: UB-peer_mgr-001]`)
- kind: race
- what: a webseed's data callback runs on the curl thread (webseed.cc:408-416) and publishes ClientGotPieceData; peer_callback_webseed (peer-mgr.cc:869-873) then writes tor->bytes_downloaded_, tor->date_active_/date_changed_/is_dirty_ and the session stats (peer-mgr.cc:922-927) under the session mutex. Also connection_limiter.got_data() runs there, against slots_available() in on_idle on the session thread (plain fields).
- why-bug: the session thread reads and writes the same fields without that mutex (tr_session::on_save_timer session.cc:738-751 -> save_resume_file torrent.cc:1730-1740, stats().save_if_dirty(); count_queue_free_slots session.cc:691 -> idle_seconds), so the accesses race; a dirty mark set by the curl thread can be lost by set_dirty(false).
- translated-as: not faithful: the event and got_data run on the session thread (DEV webseed.015)
- status: fixed in port (BUG-94, S10)

## UB-rpc_server-002
- upstream: libtransmission/rpc-server.cc:783 (`evhttp_new(base)`; no evhttp_set_max_headers_size, evhttp_set_max_body_size or evhttp_set_max_connections anywhere in libtransmission); third-party/libevent/http.c:3678-3679 (defaults EV_SIZE_MAX), :4260-4261 (copied to each connection)
- rust: crates/libtransmission/src/rpc_http.rs:7477-7478   (`MAX_HEADERS_SIZE = usize::MAX`, `MAX_BODY_SIZE = u64::MAX`)
- kind: other
- what: the RPC server accepts requests of any size: libevent's default header and body limits are unlimited and the server sets none.
- why-bug: a client can send an arbitrarily large header block or body (up to memory), so a request can exhaust memory.
- translated-as: faithful behaviour (the libevent defaults are copied 1:1; no limit)
- status: open
## UB-timer_ev-001
- upstream: libtransmission/timer-ev.cc:70, :148
- rust: crates/libtransmission/src/timer_ev.rs   (anchor: `// [upstream-bug: UB-timer_ev-001]` at handleTimer)
- kind: race
- what: EvTimer's plain members (is_running_, is_repeating_, interval_, callback_) are written by start/stop/the setters on the caller thread and by handleTimer on the loop thread. Timers are started off the session thread by the tr_session constructor (session.cc:2291-2293 on the tr_sessionInit thread, :607), ip-cache.cc:153, announcer.cc:129, peer-mgr.cc:1190-1192, and webseed.cc:184 via tr_torrentNew
- why-bug: a data race, because libevent's lock covers only the event, not the members. A start racing a fire also loses the wake-up (is_running_ stored after evtimer_add, timer-ev.cc:68-70, so a single shot that fires in between stays marked running and every later start is a no-op)
- translated-as: not faithful (DEV timer_ev.010, timer_ev.011, timer_ev.012)
- status: fixed in port (BUG-98)

## UB-session-555
- upstream: libtransmission/session.cc:665-690 (`count_queue_free_slots`: `for (auto const* const tor : torrents())`), :710-735 (`on_queue_timer`: `get_next_queued_torrents(torrents(), ...)`), :738-751 (`on_save_timer`: `for (auto* const tor : torrents())`, `torrent_queue().to_file()`); torrents_ writer: session.cc `tr_session::addTorrent` (torrents().add(tor)) under `tr_torrent::init`'s `unique_lock`
- rust: crates/libtransmission/src/session.rs   (anchor: `// [upstream-bug: UB-session-555]`, above `let _lock = self.session_lock()` in count_queue_free_slots)
- kind: race
- what: the queue and save timers run on the session thread and walk the torrent table without taking the session lock; the watch-dir add (daemon main thread) and any other off-thread `tr_torrentNew` push to the table under that lock.
- why-bug: a push that reallocates the table's vector frees the buffer the timer's iterator reads (C++: iterator invalidation of a `std::vector`), so the walk reads freed memory.
- translated-as: not faithful: the five reads (the queue walk, the candidate vector, the two by-id lookups, the save snapshot, `to_file`) hold the session lock (DEV session.627)
- status: fixed in port (BUG-103, A106)

## UB-session-554
- upstream: libtransmission/session.cc:1533 (tr_sessionClose `delete session`), libtransmission/web.cc:227-231 (~Impl: startShutdown(0), join), libtransmission/web.cc:733-741 (the curl thread's last turn ends every running task and runs its done function through the mediator)
- rust: crates/libtransmission/src/session.rs (closeImplPart2 web_ drop and the queued promise, DEV session.621; no code anchor)
- kind: concurrency
- what: on the close deadline exit (and for a done function posted just before web went idle), ~tr_web's last curl turn posts every running task's done function to the still-running session thread, which runs them while ~tr_session destroys the remaining members on the closer: onBlocklistFetched writes the blocklists member during its destruction; a torrent-add-by-URL done (200) calls tr_torrentNew with announcer_ reset (null dereference, see UB-torrent-002); a client done function that fetches again reads web_ during or after its reset. Note (RD100 X1): libstdc++'s ~unique_ptr stores nullptr, so even the announcer closures' read of announcer_ races its destruction.
- why-bug: data race and use after destroy on the session's members; no happens-before edge between the session thread and the closer.
- translated-as: fixed in port (BUG-102, DEV session.621): web_ is dropped on the session thread in closeImplPart2 and the promise is set by a closure queued behind the late done functions, so they run before the first member drop. The promise's closure is the final post the session loop accepts (session_thread.017): work a late callback queues after it is refused and dropped unrun on the session thread, where upstream runs it during ~tr_session; tr_sessionLoadTorrents then returns 0 without waiting (session.626)
- status: fixed in port (BUG-102, A106)

## UB-torrent-002
- upstream: libtransmission/rpcimpl.cc:1705-1708 (onMetadataFetched -> add_torrent_impl, :1652 tr_torrentNew), libtransmission/torrent.cc:1029 (tr_torrent::init `session->announcer_->addTorrent`), libtransmission/session.cc:1505 (closeImplPart2 `announcer_.reset()`), libtransmission/session.cc:1464 (closeImplPart1 frees the torrents)
- rust: crates/libtransmission/src/torrent.rs (tr_torrentNew, DEV session.622; anchor `[deviation: session.622]`)
- kind: memory
- what: a torrent-add by URL whose metainfo response (200) is handled on the session thread after the close began runs tr_torrentNew on a closing session: after closeImplPart2's tail, tr_torrent::init dereferences the reset announcer_ (null dereference); between closeImplPart1 and that tail it adds a torrent that closeImplPart1's free loop has already passed, which is never freed and whose timers and session-thread work outlive the close. The same holds for a client done callback that adds a torrent during the close.
- why-bug: crash (null dereference) or a torrent that outlives the session (use after free of the session by its timers).
- translated-as: fixed in port (F-102a, DEV session.622): tr_torrentNew returns null once is_closing_ is set; the rpc caller gets the corrupt-torrent error
- status: fixed in port (F-102a, A106)

## UB-torrent-003
- upstream: daemon/daemon.cc:242 (`tr_torrentNew` on the daemon main thread from the watch-dir handler), libtransmission/torrent.cc:1067-1094 (`tr_torrentNew`; the duplicate check `session->torrents().get(...)` at :1081 unlocked), :900-904 (`tr_torrent::init` takes the session lock on the caller's thread, then `session->addTorrent`: `torrents().add`, `torrent_queue_.add`, `tr_peerMgrAddTorrent` -> `swarms_` insert); readers on the session thread without the lock: session.cc:213 (DhtMediator::torrents_allowing_dht and the lookups beside it), :280 (LpdMediator::onPeerFound / torrents), onAdvertisedPeerPortChanged, torrent.cc:1099ff (set_location_in_session_thread)
- rust: crates/libtransmission/src/torrent.rs (tr_torrentNew, DEV torrent.596; anchor `[deviation: torrent.596]`)
- kind: race
- what: an add from a thread other than the session thread (the daemon's watch dir; a client's own thread) writes the torrent table, the queue and the peer manager's swarm map under the session lock, while the session thread walks or looks them up without it (DHT, LPD, port change, queue/save timers, verify and set-location closures).
- why-bug: a push that reallocates the table's vector (or a rehash of the swarm map) frees the buffer the session thread's iterator reads: use after free (C++: iterator invalidation of a `std::vector`, concurrent `std::unordered_map` insert and lookup).
- translated-as: not faithful: tr_torrentNew posts the upstream body to the session thread and waits when called off it (inline on it, without a registered loop, or when the caller holds the session lock); a refused or dropped post returns null (DEV torrent.596). Test `tests::bug106_regress` (ASan heap-use-after-free at the port, DHT and LPD walks before the fix).
- status: fixed in port (BUG-106, A106)

## UB-daemon-003
- upstream: daemon/daemon.cc:831 (SIGHUP: tr_sessionReloadBlocklists on the main thread; the contention check is at 893, the start-up save at 906, the shutdown save at 1061), libtransmission/session.cc:1835-1838 (blocklists_.load, no lock), libtransmission/session.cc:529 (tr_sessionSaveSettings reads settings_ and the bandwidth groups, no lock), daemon/daemon.cc:200 (watch dir) and 982 (start-up load; tr_sessionLoadTorrents at 989) (tr_ctorNew on the main thread), libtransmission/torrent-ctor.cc:77-79 (ctor reads session settings), libtransmission/session.cc:1012 (tr_sessionConfigDirIsContended on the main thread)
- rust: crates/daemon/src/daemon.rs (anchors `[deviation: daemon.261]`, `[deviation: daemon.262]`)
- kind: race
- what: the daemon's main thread calls into the running session directly: the SIGHUP blocklist reload replaces `blocklists_` (and runs the blocklist observers) with no lock while the session thread reads the rules for every peer; the settings save reads `settings_` and the bandwidth groups with no lock while RPC session-set and group-set write them on the session thread; the watch-dir add and the start-up load make a `tr_ctor` that reads the session settings (download dir, pause default) on the main thread; the config-dir contention check reads through the session.
- why-bug: a Vec replaced under a reader is a use after free (reload); a copy of a freed buffer (save, download dir); in Rust the daemon thread also held a protected `&tr_session` while the session thread wrote.
- translated-as: fixed in port (BUG-107, DEV daemon.261, daemon.262): each entry runs in a closure posted to the session thread, the daemon waits; no library signature changes. Residual: if a closure on the session thread panics (panic=unwind), the thread dies but its registry entry stays open, so later posts queue and never run and the daemon thread blocks in `recv` (SIGHUP reload, a watch-dir add, the shutdown save; SIGTERM is then no longer dispatched); tr_sessionSet and tr_sessionClose already had this exposure, the watch-dir add is new. Under BUG-109 a panic on the session thread now aborts the process, so the hang cannot occur. No `recv_timeout`: for the save it would be unsound (the closure reads the caller's settings after the caller returned). Cost: the blocklist reload (list parse, .bin rewrite) and the settings save (settings.json and the bandwidth groups file) now run on the session thread, so peer I/O and RPC wait for that file I/O (upstream runs them on main beside the session thread; RPC blocklist-update already does its I/O on the session thread).
- status: fixed in port (BUG-107, A106; run in the swa container by 110-R107b: base fail, head pass; integrated on A106, not gated, not landed)

## UB-session-556
- upstream: libtransmission/session.cc:607-613 (`tr_sessionInit`: `bandwidthGroupRead` and the other post-construction writes), :2275-2289 (constructor: `session_thread_` starts at 2281 as a member initialiser; `peer_mgr_` 2285, `rpc_server_` 2286, the timers 2287-2289 follow)
- rust: crates/libtransmission/src/session.rs   (tr_session::new_with_rpc_func and tr_sessionInit; anchors `[deviation: session.639]` for the fixed part)
- kind: race
- what: the session thread starts (and its loop can run posted work and timers) while the constructing thread still writes and reads session members: `bandwidthGroupRead` (a whole-session write in the port), the `announcer_`, `peer_mgr_` and `rpc_server_` stores after their timers are armed or their start is posted. Upstream relies on the timer intervals (first expiry after the writes); no lock or ordering protects it.
- why-bug: in C++ a late write against a running reader is a data race on the member (latent, window of microseconds); in the port the same pattern is also a whole-object `&mut tr_session` against the session thread's `&`.
- translated-as: BUG-101 H1 (DEV session.639): `bandwidthGroupRead` runs in the init closure on the session thread under the session lock. The remaining post-spawn writes are BUG-111 (next cell); the `rpc_server_` order is BUG-112 (latent, DEV session.640, no separate row).
- status: partly fixed in port (BUG-101 H1, A106, integrated, not gated, not landed); the rest is BUG-111 (next cell)

## UB-utils-114
- upstream: libtransmission/utils.cc:170 (tr_file_read: one tr_sys_file_read of info->size bytes), libtransmission/file-posix.cc:629 (tr_sys_file_read: one read(2)); also file-posix.cc:503-508 (tr_sys_file_copy fallback assumes a full write)
- rust: crates/libtransmission/src/utils.rs, file_posix.rs, crates/daemon/src/daemon.rs   (anchors `[deviation: utils.130]`, `[deviation: file_posix.130]`, `[deviation: daemon.280]`)
- kind: logic
- what: tr_file_read reads once and returns true with the buffer sized to the file even when read(2) returned fewer bytes; the copy fallback and the daemon pid write likewise assume a write is complete.
- why-bug: read(2) and write(2) may transfer fewer bytes than asked (pipes, signals, some filesystems); the caller then holds a buffer part zeros (a state file or torrent read partly, e.g. 94 of 188 bytes of dht.dat under Miri seed 1003) with no error.
- translated-as: fixed in port (BUG-114, DEV utils.130, file_posix.130, daemon.280): loops until size/EOF, short writes continued.
- status: fixed in port (BUG-114, C115; Miri base timeout, head pass on seeds 1001/1003/1005, ci-logs/C115-W2b-*)
