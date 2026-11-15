# U6c: hoist inline `unsafe` out of assertion-macro arguments (D-134 (b))

Rule: Item 36 (bugs-deviations.md, ffi-unsafe.md). Each `unsafe { .. }` inside the arguments of an `EXPECT_*!`/`ASSERT_*!`/`assert*!` statement became a `let uvN = unsafe { .. };` line directly before the macro, under its own `// SAFETY:` comment (duplicated when one statement had two blocks). Operand order is kept (blocks hoisted left to right; no earlier operand had side effects). `(unsafe {..}) as T` became `uv as T`. Done by a one-off script (single-line statements), then checked for multi-line macros (none left; handshake_test.rs was already done in 5j).

Find command (sites):
`grep -nE '^\s*(EXPECT|ASSERT)_[A-Za-z_0-9]+!\(.*unsafe|^\s*assert[a-z_]*!\(.*unsafe' crates/*/src/tests/*.rs crates/*/tests/*.rs` (plus a multi-line scan for macro statements not ending in `;` that contain `unsafe`).

Sites (before -> after): announce_list_test 25->0, web_utils_test 53->0, variant_test 18->0, net_test 7->0, torrents_test 5->0, test_fixtures 4->0, utils_test 3->0, strbuf_test 3->0, crypto_test 2->0, getopt_test 2->0, clients_test 1->0, file_test 1->0, magnet_metainfo_test 1->0, torrent_files_test 1->0, tr-libnatpmp-sys/tests/link.rs 1->0, tr-openssl-sys/tests/link.rs 1->0. Total 128 -> 0.

Checks (Docker, target/linux): fmt --check rc 0; clippy `--workspace --all-targets -D warnings` clean; `cargo test --workspace` 741 passed / 0 failed / 14 ignored (ci-logs/cargo-test-p3-U6c.log); line-check on all translated files OK; count-unsafe unsafe 4263 / SAFETY 4247 (was 4246), MISSING 0.
