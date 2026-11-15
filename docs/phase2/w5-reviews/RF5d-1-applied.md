# RF5d-1 applied (review fixes for the 5d reviews, D-115 items (b)-(h))

Scope: crates/libtransmission/src/session.rs, DEVIATIONS.md, UPSTREAM_BUGS.md. Not done (per the task): D-115(a) aliasing, D-115(i) locator re-derivation, and the R5d-4 C1-C4 / R5d-6 6 items. No `//|` or `//@` line changed; no test or assertion changed.

## Items

- (b) c_str getters (R5d-5 1, R5d-3 COORD-b, R5d-4 3, BF5d notes 1-2): APPLIED. Getters return stored NUL-terminated copies: session.rs:5538 (download_dir_c_), :5551 (config_dir_c_), :5616 (incomplete_dir_c_); fields :3609-3611. Refresh points: setDownloadDir :2087, setIncompleteDir :2137, constructor :7942-7944, setSettings__2 :5161 via `refresh_c_str_copies` (:5141; refreshes download, incomplete, blocklist_url_c_, script_c_). blocklist_url_c_ and script_c_ are refreshed in setSettings__2 (R5d-4 3 / COORD-c). DEV session.302 rewritten, session.400/401 texts updated. The `[gap]`-style comment at the old 5555 is gone.
- (c) makeResumeDir/makeTorrentDir/makeBlocklistDir (R5d-6 3, R5d-6 5): APPLIED. Byte joins `[config_dir, b"/".as_slice(), sub].concat()` (session.rs:7835, ~7850, ~7864). DEV session.450 WITHDRAWN (CORRECTION row), session.456 text corrected.
- (d) verifier_ (R5d-5 3): APPLIED. Field `Option<Box<tr_verify_worker>>` (:3665); closeImplPart1 `= None` (:6354); setSettings__2 sleep call `.as_deref_mut().unwrap()` (:5381); constructor `Some(...)`; verify_remove :7682 and verify_add :7696 use `if let Some` (rule form; the `if (verifier_)` of upstream). DEV session.350 and session.452 WITHDRAWN (CORRECTION row).
- (e) useScript__2 / script (R5d-2 2): APPLIED. Read through `&self` with the scriptEnabledFlag/scriptFilename selection, no `*mut` from `&self` (:2178-2190, :2207-2216). DEV session.552 (tags :2180, :2209). The two `[gap: const_cast this]` tags are removed.
- (f) UB rows (R5d-4 5, R5d-4 6): APPLIED. UB-session-550 (signed-char peer-id index; anchor session.rs:4017, upstream session.cc:201). UB-session-551 (value_if<bool> message_level, suspected; anchor :4781, upstream session.cc:600).
- (g) DEV rows (R5d-4 7, R5d-5 2): APPLIED. session.550 (partial_sort to full sort, tag :4888, upstream session.cc:652). session.551 (range-for snapshot in onAdvertisedPeerPortChanged, tag :5747, upstream session.cc:1118). R5d-4 8: the `[gap: stl resize]` tag is removed (truncate is the rule form).
- (h) cosmetic/text: APPLIED.
  - R5d-1 1077 (stale gap on Settings::load) and 1310 (marker structs: classes-ctors.md:184 covers pointer-to-member template args, no DEV row needed): gap tags removed.
  - R5d-1 Settings::new__2 = `Self::new()` + `load(src)` (session.rs:996-997, upstream session.h:396-398, D-093(a)).
  - R5d-1 DEV session.050 locator: 1844 (the field tag; the field is in the struct, not the initializer).
  - R5d-2 3: stale FieldsTuple gap (old 1738) removed; session.054 text corrected (locator 1674).
  - R5d-2 4: the unindented header-section block (announceIP .. stats__2, session.rs:2394-2589) re-indented to the file layout (`} }` split into `    }` and `}`); logic unchanged.
  - R5d-3 4: `[gap: drop order]` above `struct tr_session` removed (no user destructor; R4.7 default).
  - R5d-3 5: DEV session.052 text corrected (locator 1921).
  - R5d-5 6: duplicate SAFETY line in session_c_bytes_or_empty removed (:5509).

## Evidence

- `target/host/debug/line-check --upstream upstream crates/libtransmission/src/session.rs`: OK (2 sections, 3830 lines).
- `cargo build --workspace --all-targets`: Finished. `cargo clippy --workspace --all-targets -- -D warnings`: Finished (only the pre-existing `unused dependency` manifest warnings for daemon and utils).
- `cargo fmt --all --check`: exit 0.
- `cargo test --workspace`: 571 passed / 0 failed / 9 ignored (target 571/0/9).
- `scripts/count-unsafe.sh`: exit 0 (session.rs unsafe 250, SAFETY 251; the total is 3279/3271).
- `devcheck.py . session`: the rows this task touched (session.050, 052, 054, 302, 400, 401, 456, 550, 551, 552) match their tags. Rows not touched (session.051, 053, 200-255, 351-357, 402-408, 451, 453-455, 457-458, 500-501, plus session_id.005) show locator mismatches caused by the line shifts from these edits; they are for the D-115(i) re-derivation task.
- Builds ran under the D-064 lock `<scratchpad>/cargo.lock` (foreground, `timeout 1500`), released after each run.
