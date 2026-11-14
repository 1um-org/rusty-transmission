# history.md

Rule IDs detailed here: §12 (Q1-Q16), §13 change log.

### Resolved questions (Phase 1)

1. **Q1 block tags: resolved.** Allowed, optional (D-028; RULEBOOK 0.2/0.3).
2. **Q2 bytes vs `String`: resolved.** Bytes kept; byte-exact formatting through lossless `B` and the `bformat!` family (D-031). Evidence: benc/json round-trip tests pass (variant-test 32/32).
3. **Q3 `this` escaping in constructors: resolved (Wave 1, D-046).** Form in R4.8 (`Box::into_raw`, `this_ptr`); first exercised by `timer_ev`. Whether later moves of the returned `Box` retag the heap allocation is listed below (Phase 4 Miri).
4. **Q4 pointer-and-length pairs: resolved.** Kept raw at signatures (design fidelity). Pilot count: 318 `unsafe` over about 10.7k source lines plus 2.4k test lines, all with SAFETY notes; slices are formed only through the null-safe `shim::slice_from_raw_parts`, which removed the one latent UB found (bitfield `set_raw`). Revisit in Phase 6.
5. **Q5 `std::function` copies and `Send`: resolved.** Not exercised (no threads crossed in pilot modules except test_fixtures' verify callback, handled with raw `this_ptr` and a SAFETY note). Rule kept; open item for waves 3 and 4 (session thread, web).
6. **Q6 downcasts of polymorphic bases: resolved.** R4.5 form (`as *mut Derived`; `as_any` only where upstream uses `dynamic_cast`). Not exercised in the pilot.
7. **Q7 struct emission at class end: resolved.** Confirmed workable on `tr_variant` (`variant.h`, about 580 lines with nested classes) and `tr_strbuf`; no readability complaints from reviewers.
8. **Q8 config macros: resolved.** `docs/config-macros.md` (D-032).
9. **Q9 sys crate names: resolved.** Confirmed, 12 `tr-*-sys` crates; `tr-openssl-sys` extended with libssl/X509 symbols (6de7e28).
10. **Q10 locale formatting: resolved.** Tests run in the C locale (Docker); `shim::fmt_locale_*` follow the process locale set via `tr_locale_set_global` (`shim::locale`). Locale-specific tests (json-test, da_DK etc. installed in the reference image) are Phase 2 wave-2 evidence.
11. **Q11 drop order: resolved.** No pilot class needed reversed fields; rule kept.
12. **Q12 `OVERLOADS.tsv` / `count-unsafe.sh`: resolved.** Both exist (4890a3a); `OVERLOADS.tsv` must be regenerated to include explicit-template-argument overloads (`get_if__3`/`__4`), listed below.
13. **Q13 `const fn`: resolved.** 0 `compile` deviations from the plain-`fn` policy in the pilot; the one const need (`quarks_are_sorted` for a `static_assert`) is rule-mandated by R4.20 (0.2).
14. **Q14 `std::sort` ordering: resolved.** No pilot test depended on it; rule kept.
15. **Q15 `TEST_P` registry: resolved.** Confirmed (crypto-test `CryptoRandBufferTest` x4 pass; names map by count in pass-compare).
16. **Q16 `static mut`: resolved.** 0 occurrences in translated code; `Global<T>` covers all globals (grep evidence).

### Open items for Phase 2

- Q5, Q6 first real cases (session thread, peer classes).
- `const_cast` this sites (R4.13) for Phase 4 Miri.
- `OVERLOADS.tsv` template-argument overloads (tool fix).
- Box retag: whether later moves of a `Box<Self>` returned by a constructor (R4.8, D-046) retag the heap allocation (Phase 4 Miri).
- `TR_ASSERT` is active in Rust tests but compiled out in the oracle (NDEBUG): classify assertion-only failures.
**Change log:** 0.1 (Phase 0, 2026-11-14): initial version from PLAN §3 and D-005, D-008, D-012.
0.2 (Phase 1, 2026-11-14): pilot batch A translator findings. Touched: §1.1, §1.2, §1.3, §2.2, §2.3, R4.6, R4.8, R4.9, R4.15, R4.20, R4.22, R4.23, R4.26, R4.27, §9.2, §10.1.
0.3 (Phase 1, 2026-11-14): batch B translation, build-fix and review findings; D-029, D-030, D-031 folded in
Touched: §1.1, §1.3, §2.2, §2.3, R4.3, R4.5, R4.6, R4.8, R4.11, R4.13, R4.14, R4.15, R4.17, R4.20, R4.21, R4.22, R4.23, R4.24, R4.26, R4.27, §5.1, §5.3, §5.5, §8, §9.1, §9.3, §9.4, §9.5, §10.1, §10.3, §11, §12.
1.0 (Phase 1 exit, 2026-11-14): pilot complete; §12 resolved; rules 1–13 of the 1.0 list
1.1 (Phase 2 W1, 2026-11-14): D-038..D-047 and W1 findings. Touched: §1.1, §1.3, §1.4, R4.1, R4.7, R4.8, R4.10, R4.13, R4.15, R4.16, R4.21, R4.22, R4.23, R4.26, §5.1, §6.2, §9.1, §11, §12.

1.2 (2026-11-14): 1.1 rules, reorganised (OWNER directive, D-050); no rule changed. Core RULEBOOK.md reduced to a terse rule list; detail moved to docs/rulebook/*.md; verbatim 1.1 kept as docs/rulebook/RULEBOOK-1.1-full.md.

1.3 (2026-11-14, D-056): 19 amendments from the Wave 2 translator reports and reviews R01–R12 (`docs/phase2/rulebook-1.3-changes.md`). One terse core line per item; detail in the topic files (section "1.3 additions"). Items by number and rule ID: 1 §5.1 (`char` through fmt → `shim::B(&[c])`); 2 R4.15 (output iterators, `shim::OutputIt`, `copy_n`/`copy`/`transform`); 3 R4.6 (`std::hash` specialisation form); 4 §3.1 (`[gap]` still translated; no `unimplemented!`/`todo!`/`panic!` placeholders); 5 R4.10 (labelled continue-wrap); 6 R4.10 (`else if (init; cond)`); 7 R4.15 (free `std::begin/end/size/empty/data` on translated classes); 8 R4.1 (`char*` C string vs byte buffer); 9 R4.15 (adjacent literals, `\xNN` byte literals, `std::copy` into array); 10 R4.2 (class declared in a function body); 11 §2.3 (every top-level namespace flattened); 12 R4.16 (index loop when mutating through a raw pointer); 13 R4.11 (enum → `tr_variant` glue, lambda → visitor struct); 14 R4.15 (`entry_at`/`entry_at_mut` for map position); 15 R4.22 (string value macro → `pub const NAME: &[u8]`); 16 R4.15 (`none_of`/`any_of`/`all_of`, `replace`, `clamp`, `log2`, `lround`, `async`, `initializer_list`); 17 R4.26 (repeated `use` → `[no-equivalent: already imported]`); 18 R4.23 (enumerator consts in their own `impl` block); 19 R4.7 (local `unique_ptr` with custom deleter → guard struct with `Drop`). Output-changing items are applied to Wave 2 files separately (review-fix pass), not by this entry.
1.3 note (2026-11-14, D-058): item 16 `std::async` mapping amended to `std::async(std::launch::async, f)` → `shim::async_launch(f)` returning `shim::AsyncFuture<T>` (`get()` joins; `Drop` joins an unjoined task), replacing `std::thread::spawn` (a dropped `JoinHandle` detaches; VR2 makemeta.rs). Same version; RULEBOOK.md item 16 and strings-containers.md amended.
1.4 (2026-11-14, D-064): 38 amendments from the RL1 candidates (`docs/phase2/rulebook-1.4-changes.md`). One terse core line per item; detail in the topic files (section "1.4 additions"). Items by number and rule: 1 R4.13 (`mutable` → `Cell`/`RefCell`); 2 R4.17 (`static thread_local` → `thread_local!`); 3 R4.8 (`from_box`, `Box<Self>` only); 4 R4.5/R4.6 (`where Self: Sized`); 5 R4.5 (forwarding glue for inherited pure virtuals); 6 R4.5 (non-virtual member placement in polymorphic base); 7 §1.1 (three tag rows); 8 R4.26 (member defined in another module's `.cc`); 9 R4.15 (static member taking an iterator takes the container); 10 R4.15 (stored `string_view` read); 11 R4.10 (bare condition declaration); 12 §5 (file streams, DEV per use); 13 §8 (replaced library: DEV always, gap only without mapping); 14 R4.18 (enumerator values use the enum form); 15 R4.13 (move ctor/assignment exception); 16 §1.3 (test-tree `int main` → `pub fn main()`); 17 R4.15 (mapped constructs, no gap tags); 18 §5.1 (positional `fmt::runtime`); 19 R4.18 (`numeric_limits<E>::max()` of a newtype; integers-concurrency.md:52 corrected); 20 R4.5 (by-value interface member `Box<dyn>`); 21 R4.13 (C-facing `T*` stays raw); 22 R4.13 (local `T&` alias uses the place expression); 23 R4.2 (reference fields `*mut T`, no const variant); 24 R4.20 (local `constexpr`); 25 R4.19 (`CondvarAny`, `lock_raw`, `packaged_task`); 26 R4.16 (consumed `std::function` → `FnOnce`); 27 R4.6 (enum-typed non-type parameter); 28 R4.15 (literal NUL into generic `T`, `AsRef<[u8]>`); 29 §9.1 (`#[ignore]` on `TEST_P` instances; EXPECT on helper thread); 30 R4.14/R4.20 (shared_ptr deleter; static_assert tag); 31 R4.15 (`emplace` does not overwrite; `stack` → `Vec`; `erase(iterator)`); 32 R4.2 (anonymous union with a declarator); 33 R4.19 (default-constructed handles `Option<…>`); 34 R4.7 (drop-order trigger); 35 R4.10 (switch labels that are enumerators); 36 §7/§8 (order: deviation tag, SAFETY, code; `unsafe` in macro arguments hoisted); 37 §1.1 (tag after the last line of a multi-line declaration); 38 R4.19 (thread body receives `*mut Self`, never `&mut Self`). Decisions: D-064.
