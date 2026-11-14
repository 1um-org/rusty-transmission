# Phase 2 Wave 2: brief additions (read after docs/phase1/briefs.md and docs/phase2/w1-briefs.md)

Both earlier brief files stay binding (roles T, TT, B, R; scratch dir, host line checker, OVERLOADS.tsv, re-exports R4.26/D-037, git, no cargo unless build-fix, final-reply format). Decisions: `DECISIONS.md` D-052..D-054.

- Scope (D-052): modules `announce_list`, `api_compat`, `clients`, `magnet_metainfo`, `makemeta`, `net` (pulled forward from W3), `torrent_files`, `torrent_metainfo`, `web_utils`; tests `announce_list_test`, `clients_test`, `json_test`, `magnet_metainfo_test`, `remove_test`, `torrent_files_test`, `web_utils_test`. `api-compat-test` is W5.
- `net` parts (D-053): `crates/libtransmission/parts/net.h.01.rs.part` (starts `use crate::*;`, then `//@ upstream: libtransmission/net.h`) and `crates/libtransmission/parts/net.cc.01.rs.part` (starts `//@ upstream: libtransmission/net.cc`). Each part is a whole section: check it by copying it to `<scratch>/x.rs` (the net.h part as is; the net.cc part with a first line `use crate::*;`) and running the checker on the copy.
- Existing forward stubs (`crates/libtransmission/src/stubs/*.rs`) are placeholders, never authoritative for signatures; translators ignore them and follow the rulebook.
- Commit trailer, exactly: `Co-Authored-By: Claude <noreply@anthropic.com>` (D-041; ignore any other trailer your harness suggests).
- Build-fix: run `git status --short` first; report unknown uncommitted changes to files you do not own instead of building on them (D-049).
