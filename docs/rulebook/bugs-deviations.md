# bugs-deviations.md

Rule IDs detailed here: §3.1 §3.2 §8. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

### 3.1 Rule

Same types, same functions, same order, same control flow. Specifically:

- No reordering of statements, members or functions within a file (R4.2, R4.3 and R4.5 are the only structural relocations, and they are mandatory).
- No merging of functions, no splitting, no extraction of helpers, no inlining.
- No "while I'm here" fixes: not for bugs, not for UB, not for missing checks, not for typos in messages or comments.
- No changed algorithms, even where Rust has a better library call, unless a rule in this book maps it (e.g. `std::sort`).
- No added logging, no removed logging, no changed log text.
- An upstream bug or undefined-behaviour site is translated to the behaviour a typical Linux x86_64/arm64 build gives, as far as Rust allows, and logged (§3.2). Where the typical behaviour cannot be reproduced (an out-of-bounds read), translate to the Rust operation that panics and log it as an upstream bug with `status: panics`. An upstream buffer overflow (writing past a fixed buffer, e.g. `variant-benc.cc` `write_real`) is translated so Rust panics at the overflow; an explicit `assert!` on the length before the copy is allowed as the panicking form (`translated-as: panics`).

### 3.2 `UPSTREAM_BUGS.md`

Append-only file at the repo root. One entry per bug, format (one block per entry, blocks separated by a blank line):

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

`<module>` is the module stem (`bitfield`), `NNN` a three-digit counter per module. In the Rust file, put `// [upstream-bug: UB-<module>-<NNN>]` on its own line directly above the translated code. Anyone who finds a suspected bug while translating records it. It is never fixed in the translation.

Append-only file at the repo root (as is `UPSTREAM_BUGS.md`). A wrong or superseded entry is corrected by appending `CORRECTION <id> | <what changes>`, or `WITHDRAWN <id> | <reason, e.g. rule-mandated in RULEBOOK 0.3>`; when withdrawn, the `// [deviation: <id>]` tag is removed from the code. Line numbers in entries are informational only. Any change that is not a direct translation is recorded: a replacement of a library (§5), a change to make the code compile, a change to make a test pass, and a platform resolution. Not recorded (they are rule-mandated): everything this book prescribes, including glue trait impls, `Default` impls, `shim` calls named in a rule, and the relocation of struct emission.

Entry format, one line per entry:

```
DEV <id> | <path of .rs file> | <line> | <category> | <upstream file>:<line> | <reason>
```

- `<id>` is `<module>.<NNN>` (module stem, three-digit counter per module).
- `<line>` is the line in the `.rs` file at the time of writing (informational; the anchor is the tag below).
- `<category>` is exactly one of `compile`, `test`, `replaced-library`, `platform`.
  - `compile`: a change needed to make rustc accept the code: a lifetime-forced raw pointer, `const fn`, `mem::take` instead of a move, a borrow-checker workaround.
  - `test`: a change needed to make a test pass that is not a rulebook mapping (a test-only hook, a test-environment accommodation). Never a weakened assertion.
  - `replaced-library`: any use of a replacement for a C++ library (§5).
  - `platform`: an active branch of an `#ifdef` that needed a Rust substitute that is not a direct line translation, or a configuration macro decision outside the table in R4.27.
- `<reason>` is one sentence: what differs from a direct translation and why.
- In the Rust file, a line `// [deviation: <id>]` sits directly above the changed code.

Example:

```
DEV variant_json.001 | crates/libtransmission/src/variant_json.rs | 231 | replaced-library | libtransmission/variant-json.cc:229 | rapidjson GenericReader replaced by shim::rapidjson::Reader (serde_json streaming parse)
```


## 1.3 additions (D-056)

**Item 4 (§3.1): gaps are still translated.** A `[gap: …]` construct is translated into working code as closely as possible; the tag records the gap, it does not replace the code. `unimplemented!`, `todo!` and `panic!` placeholders are forbidden in translated code. Only forward stubs (build-fix role, §1.3) use `unimplemented!`.

## 1.4 additions (D-064)

**Item 13 (§5, §8): replaced library, DEV or gap.** A use site that replaces a C++-only library always gets a DEV entry (category `replaced-library`). The gap tag is added only when no mapping exists at all. The two are not exclusive.

**Item 36 (§7, §8): order of tags.** Above the code: the deviation tag, then `// SAFETY:`, then the code line holding `unsafe`. An `unsafe` inside macro arguments is hoisted to a `let` line with its own SAFETY above it.
```rust
// [deviation: peer_socket.009]
// SAFETY: fd is open and owned by self, as upstream
let n = unsafe { libc::recv(fd, buf, len, 0) };
// SAFETY: this is valid for the log call, as upstream
let path = unsafe { (*this).path() };
tr_logAddError!(path);
```
