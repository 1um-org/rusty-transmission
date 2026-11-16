# VR-parsers: difftest-parsers metainfo 49/2579 differences

## Verdict

**(a) Expected bug-fix differences. Not a regression. No code change needed.**

- All 49 differing records are caused by the uf change (`torrent_metainfo.013`, UB-torrent_metainfo-002). Each of the 49 has a `piece length` outside `1..=u32::MAX` (the value the handler sees last), and in each the Rust result is `EINVAL "invalid 'piece length': <value>"`. No other input differs: the other 2530 records agree, including every record whose piece length is in range (the corpus has `pl_2p32m1` = u32::MAX, which agrees).
- The Rust bound does not reject anything C++ handles correctly. C++ only does `static_cast<uint32_t>(value)` (no check at all), so every value in `1..=u32::MAX` is passed through unchanged in both. Non-power-of-two and large-but-valid lengths are accepted by Rust. Values outside the range are silently wrapped in C++ (-16384 becomes 4294950912, 2^32 becomes 0, 2^63-1 becomes 4294967295). That is the recorded bug.
- uf.md and I4.md predicted only the 11 "C++ accepts, Rust rejects" records. The other 38 are ERR on both sides and differ only by which error comes first (code and/or text). They are the same family, so they are expected too, but they were not documented. Record them against `torrent_metainfo.013`.
- `difftest-parsers.sh` was not run for uf or for I4 before VR-1 (details in Q2). I3 ran before I4 (uf not yet in `port`), hence 0/2579.

## Q1. Cause of the 49 and comparison with C++

Method: parsed `target/difftest/out/metainfo.cpp.out` and `metainfo.rs.out` (written by the VR-1 run, 13:55-13:57, log `ci-logs/difftest-parsers-p6-VR.log`) against `target/difftest/corpus/metainfo/*`; extracted every `piece length` integer from each differing input. Same seed as I3 (20261115, count 3000, 2579 metainfo inputs), so the corpus is identical and only the Rust code changed.

### Code

- C++ upstream 4.1.4, `upstream/libtransmission/torrent-metainfo.cc:234`: `piece_size_ = static_cast<uint32_t>(value);`, no range check. Only `piece_size_ == 0U` is rejected afterwards, at `:552-559`, with `invalid 'piece length': 0`, and then the `'pieces' and torrent size mismatch` check at `:561-571`.
- Same line in upstream `origin/4.1.x` (`:237`) and `origin/main` (`:234`): still a bare `static_cast<uint32_t>`. So there is no later upstream behaviour to align with (uf.md "4.1.x check" agrees).
- Rust, `crates/libtransmission/src/torrent_metainfo.rs:915-927`: `if !(1..=i64::from(u32::MAX)).contains(&value)` sets `EINVAL "invalid 'piece length': {value}"` (only if no error is set) and returns false; otherwise `self.piece_size_ = value as u32`. The post-parse `piece_size_ == 0` check stays at `torrent_metainfo.rs:1525-1536`, mirroring `:552-559`.
- Regression test `TorrentMetainfoTest.p6PieceLengthOutOfRangeIsRejected`, `crates/libtransmission/src/tests/torrent_metainfo_test.rs:478` (0, -1, 2^32, 2^32+16384 rejected; u32::MAX accepted).
- Row `DEV torrent_metainfo.013`, `DEVIATIONS.md:1761`; bug entry `UPSTREAM_BUGS.md:320-334` (UB-torrent_metainfo-002; its `translated-as: faithful` / `status: open` text is the integrator's to update, per uf.md).

### Is the bound too strict?

No.
- Real torrents use powers of two from 16 KiB to a few tens of MiB (clients cap at 16 to 128 MiB; BEP 52 v2 requires a power of two >= 16 KiB). All are far below `u32::MAX` (4 GiB - 1) and all pass.
- Lengths between 1 and u32::MAX are not constrained to powers of two in either implementation, and Rust keeps that (C++ accepts them, so Rust accepts them).
- The only values Rust rejects that C++ could ever turn into a usable piece size are those whose truncation lands in range: negative values, >= 2^32, and 2^32+k. For these C++ computes a piece size unrelated to the file's intent, so a torrent that parses is a torrent that would hash against a wrong piece size or never match peers. That is the UB.

### The 49 records (all Rust `invalid 'piece length': <v>`)

Value seen by the handler (last `piece length` in the file; C++ keeps the last one):

| value | records |
|---|---|
| -16384 | 13 |
| 4294967296 (2^32) | 13 |
| 0 | 8 |
| 4294967297 | 4 |
| -2147483648 | 3 |
| -9223372036854775808 | 2 |
| -1 | 2 |
| 9223372036854775807 | 2 |
| 9007199254740992 | 1 |
| 1638400000000000 | 1 |

Class A, 11 records, C++ OK / Rust ERR (the case uf.md describes; the C++ side accepted a truncated piece size):
`00080_e_pl_neg`, `00332_mb_e_pl_neg`, `00550_mb_e_pl_neg`, `01189_ms_e_extra_keys` (-1), `01332_ms_e_path_tilde` (16384 in info, then top-level 2^63-1, the last one wins in C++ and is truncated to u32::MAX), `01841_ms_e_pl_neg`, `01859_ms_e_pl_neg`, `01867_ms_e_pl_neg`, `01945_ms_e_pl_neg`, `02405_ms_e_private0` (2^63-1), `02480_ms_e_pl_neg`. In every one the file has `length` 100 or similar and 20 bytes of `pieces`, so C++ computes one piece of 4294950912 or 4294967295 bytes and succeeds.

Class B, 38 records, ERR on both sides, Rust reports the piece length error first. C++ error (code, text) by sub-group:
- 10 records: C++ 22 `invalid 'piece length': 0` (2^32 and -2^63 wrap to 0, so C++ rejects too). Only the text value differs (`0` vs `4294967296`). Records: `00082`, `00471`, `01105`, `01115`, `01512`, `01577`, `01680`, `02153`, `02291`, `02550`.
- 7: C++ 22 `no files found` (`01689`, `01721`, `01803`, `01809`, `02017`, `02265`, `02448`).
- 5: C++ 22 `missing v1 metadata` (`00644`, `01778`, `02049`, `02223`, `02456`).
- 4: C++ 22 `'pieces' and torrent size mismatch: 100, 1` (`01071`, `01169`, `01515`, `02477`; piece length 2^32+1 truncates to 1).
- 1 each, C++ 22: `'pieces' and torrent size mismatch: 1, 2` (`00808`), `duplicate path [a]` (`01910`), `duplicate path [file1.txt]` (`01423`), `invalid 'pieces' size: 19` (`02005`), `27` (`00926`), `2` (`01852`).
- C++ 84 (`Malformed benc? ...`): 4 records (`00217`, `00623`, `00668`, `00242`). C++ 7 `Max stack depth reached`: 1 (`01616`). C++ code 0 with empty text: 1 (`00400`, a truncated input).

Why these 38 differ: the Rust check is in the `Int64` handler, which runs while the benc is still being parsed, with first-error-wins semantics (`if !err.operator_bool()`). C++ never errors at that point; it reports whatever the end-of-dict checks (`:552-571`) or later benc errors find. The input is rejected in both; the Rust error simply fires earlier and masks later errors. This is a consequence of putting the range check in the handler, as the uf.md fix and DEV row describe ("EINVAL invalid 'piece length'").

Count of inputs with a bad piece length that do NOT differ: 28 (`NODIFF oor` list from the analysis script; includes keys that are not the info/top-level piece length, e.g. `01024_ms_e_pl_2p32`, which both reject with code 0 from an earlier malformed-benc error, and `pl_0` records where C++ already hit an earlier error). Nothing else differs, so there is no collateral effect on in-range or unrelated inputs.

### Theoretical gap (not in the corpus)

A file with two `piece length` keys where the first is out of range and a later one is valid (e.g. top-level -1, then `info`/`piece length` 16384, or the reverse): C++ keeps the last (valid) value and accepts; Rust rejects at the first. Not in the 49, not a real-world .torrent, and the intent (reject out-of-range values wherever they appear) matches the fix, so it is noted only. Class A `01332` has the same keys but the bad one is last.

## Q2. Why uf.md said fewer differences

- uf.md does list expected difftest-parsers differences (section "Expected differences vs the C++ reference", `docs/phase6/uf.md:41-45`, and integrator note `:68`), but only the Class A case ("a crafted .torrent with piece length 4294983680 or -1 is accepted by the C++ reference ... and rejected by the Rust port"). It did not predict the Class B change in error code/text, because it was written from the unit tests (`ci-logs/uf-before.log`, `uf-after.log`, `ci-p6-uf.log`: ci.sh only) and not from a difftest run.
- I4.md `docs/phase6/I4.md:20` repeats the same single prediction and lists difftest-parsers as a "G3 check to run". The I4 gate (`ci-logs/ci-p6-I4.log`) is ci.sh only.
- `difftest-parsers.sh` was therefore not run with uf in the tree before VR-1. The previous runs are `ci-logs/difftest-parsers-p6-I1b.log`, `-I2.log`, `-I3.log` (I3: metainfo 0/2579, run before I4 landed on `port` at `84a83e5`). VR-1 (`ci-logs/difftest-parsers-p6-VR.log`: metainfo 49/2579) is the first run with uf; the corpus and seed are the same as I3, so the whole delta is attributable to uf (the other I4 units, u19 and u15, do not touch the metainfo path; benc 0/2531, magnet 0/2492, json unchanged from I3 at 12/2590 and 8/2590).
- Also, uf.md's example value 4294983680 (2^32 + 16384) is not in the generated corpus; the corpus uses 2^32, 2^32+1, -16384, 0, -1 etc. The 2^32+16384 case is covered by the unit test.

## Q3. Items to record as expected (for the integrator)

Record against `DEV torrent_metainfo.013` (UB-torrent_metainfo-002, difftest-parsers metainfo):

1. Piece length < 1 or > u32::MAX: C++ truncates to u32 and may accept the torrent (11 corpus records: -16384 x8, -1 x1, 2^63-1 x2); Rust rejects with `EINVAL "invalid 'piece length': <value>"`.
2. For the same inputs where C++ also rejects (38 corpus records), the error code/text can differ: Rust reports the piece length error as soon as the key is parsed (first-error-wins), C++ reports whichever later check or benc error it finds (`invalid 'piece length': 0` with a wrapped value, `no files found`, `missing v1 metadata`, `pieces ... mismatch`, `duplicate path`, `invalid 'pieces' size`, `Malformed benc`, `Max stack depth`, empty error). The accept/reject outcome of these is identical (reject).
3. Expected reproduction: `scripts/difftest-parsers.sh` with the default seed gives metainfo 49/2579, 15 classes; any future run that changes this number should be investigated.

Not recommended: changing the Rust check to match C++ error precedence (it would require deferring the range check to the end-of-dict path at `torrent_metainfo.rs:1525`, where `piece_size_` is already truncated). Rejecting early is what the recorded fix specifies.

## Not run

No Docker or reproduction needed: the existing VR-1 output files contain full C++ and Rust records for all 2579 inputs.
