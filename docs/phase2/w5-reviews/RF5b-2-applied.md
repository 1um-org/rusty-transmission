# RF5b-2 applied (fixes for the two cosmetic rejections of VR5b, per D-096 and D-108)

## Changes
- (1) resume.rs, remainder of R5b-1 F2 (VR5b V1): the 22 Rust lines VR5b lists are dedented by four spaces to column 0 (no other change): 844, 854, 883, 885, 900, 917, 936, 941, 950, 953, 955, 972, 973, 989, 997, 1009 (save_name..load_filenames), and 1025, 1033, 1049, 1056, 1063, 1088 (bitfield_to_raw, save_progress). Line numbers unchanged; mirror lines untouched.
- (2) DEVIATIONS.md, stale BF5b locators (VR5b V2), re-pointed to the `// [deviation: <id>]` tag lines in stubs/torrent.rs: torrent.002 569 -> 582; torrent.003 534 -> 547; torrent.004 547 -> 560; torrent.005 27, 578, 607, 616 -> 28, 591, 620, 629; torrent.006 19-23 -> 20-23 (first line of range carries the tag); torrent.007 725-738 -> 738. No other row text changed.

## Checks
- DEV locator check of every resume., torrent. and session. row (27 rows; locator = tag line, ranges by first line, plus reverse check for tags outside all listed locators): before the fix 16 mismatches in torrent.002-.007; after the fix **0 mismatches left**.
- `target/host/debug/line-check --upstream upstream crates/libtransmission/src/resume.rs`: `OK crates/libtransmission/src/resume.rs (2 sections, 1182 lines)`, rc 0.
- CI equivalent `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` (under the D-064 cargo lock, foreground, log ci-logs/ci-run-p2w5-RF5b-2.log): **CI PASSED**; TOTAL unsafe=2713 SAFETY=2702.

## Not changed
Stub code, DEV ids and rows other than the six locators; resume.500, C1-C4 carries of VR5b; no test run beyond CI.
