# GB runs kept from ea48bceb: diff conditions (D-10706)

Command: `git diff ea48bceb 9cfddafc -- crates scripts tools vendor Cargo.toml Cargo.lock` (-U0: 38 hunks, 5 files; scripts, tools, vendor, Cargo.toml, Cargo.lock unchanged).

Result: 0 hunks of class "other".

## (b) comment-only: `[DEV id]` -> `[deviation: id]` tag form (8 hunks)
- crates/libtransmission/src/session.rs:554 (session.615), :2123 (session.556), :2636 (session.559), :3505 (session.557), :4670 (session.558)
- crates/libtransmission/src/stats.rs:156 (stats.003)
- crates/libtransmission/src/transmission.rs:1007 (transmission.001)
- crates/libtransmission/src/web.rs:740 (web.612; trailing `//` comment on the `fetch` line, code part unchanged)

## (c) the `let p = path();` split (2 hunks of one change)
- crates/libtransmission/src/session.rs:6614 (added `let p = path();`) and :6616 (`&path()` -> `&p`).

## (a) rustfmt of crates/libtransmission/src/tests/rw19c_regress.rs (26 hunks)
New-side starts: 50, 165, 221, 229, 245, 247, 350, 395, 409, 418, 479, 482, 501, 539, 580, 586, 598, 618, 625, 632, 652, 660, 712, 771, plus the two below (hunks 123 and 208 mix rustfmt with the moved SAFETY lines).
Proof: `git show ea48bceb:<file>` run through `rustfmt --edition 2021` and diffed against `git show 9cfddafc:<file>` differs ONLY in the two SAFETY lines below (9cfddafc's file is itself `rustfmt --check` clean). So every other change is pure rustfmt output.

## (b) the two moved `// SAFETY:` lines of 9cfddafc (2 hunks, in rw19c_regress.rs)
- hunk at new :123 (old :117): `// SAFETY: tor is the live torrent of the test; the code runs on the session thread.` moved down one line to sit directly above its `unsafe` block, +8 indent.
- hunk at new :208 (old :192): `// SAFETY: t is non-null here and live.` moved down to sit directly above its `unsafe` block, +16 indent.
Comment-only, no token changes.

## Totals
(a) 26 hunks, (b) 10 hunks (8 tag + 2 SAFETY), (c) 2 hunks (one change), other 0. 26+10+2 = 38.
