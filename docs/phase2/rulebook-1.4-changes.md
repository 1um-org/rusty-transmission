# RULEBOOK 1.4 change list (D-064, P2W3)

Source: `docs/phase2/rulebook-1.4-candidates.md` (RL1, 38 items + "Not rulebook" A–K). The COORD rulings below are binding. "As proposed" = the candidate's "Ruling" text is adopted verbatim (wording may be tightened by the editor, meaning unchanged). Each adopted item goes into the core `RULEBOOK.md` rule line it amends (one short clause or row) and the detailed text into the named topic file; `docs/rulebook/history.md` gets a 1.4 entry listing the items.

## Adopted

| Item | Ruling | Core rule / topic file |
|---|---|---|
| 1 | As proposed (`mutable` → `Cell`/`RefCell`; never cast `&self` to `*mut`; DEV `compile`) | R4.13 / classes-ctors.md |
| 2 | As proposed (`static thread_local` → `thread_local!` + `RefCell`; never `shim::Global`) | R4.17 / callbacks-statics.md |
| 3 | As proposed; `shim::SharedPtr::from_box` is the from-box form (shim worker adds it if missing) | R4.8 / classes-ctors.md, shim.md |
| 4 | As proposed (`where Self: Sized` on generic provided methods of interface traits) | R4.5, R4.6 / classes-ctors.md |
| 5 | As proposed (forwarding `impl Trait for Derived` glue for inherited pure virtuals) | R4.5 / classes-ctors.md |
| 6 | As proposed | R4.5 / classes-ctors.md |
| 7 | As proposed (three new §1.1 tag rows) | §1.1 / format-files.md |
| 8 | As proposed (member defined in another module's `.cc`: `impl` block in the defining module; header tag `[no-equivalent: member; definition in <file>]`) | R4.26 / format-files.md |
| 9 | As proposed | R4.15 / strings-containers.md |
| 10 | As proposed | R4.15 / strings-containers.md |
| 11 | As proposed | R4.10 / control-types.md |
| 12 | As proposed (file streams; each use site a §5 DEV, no gap) | §5 / libraries.md |
| 13 | As proposed: replaced-library use site → DEV entry always; gap tag only when no mapping exists; not exclusive | §5, §8 / bugs-deviations.md |
| 14 | As proposed | R4.18 / integers-concurrency.md |
| 15 | As proposed | R4.13 / classes-ctors.md |
| 16 | Amended: `int main` of a test-tree helper → `pub fn main()` in the translated file (its ledger `rs_path`), reading `std::env::args_os()`; the build wires a binary target that calls it (as BFA did for `subprocess_test_program`); tag `[no-equivalent: program entry point; see fn main]` | §1.3 / format-files.md, tests-gtest.md |
| 17 | As proposed (retract the gap tags; use the mapped forms) | strings-containers.md note |
| 18 | As proposed | libraries.md |
| 19 | As proposed (and correct integers-concurrency.md:52) | R4.18 / integers-concurrency.md |
| 20 | As proposed | R4.5 / classes-ctors.md |
| 21 | As proposed | R4.13 / ffi-unsafe.md |
| 22 | As proposed | control-types.md |
| 23 | As proposed (reference fields are `*mut T`, no const variant) | R4.2 / classes-ctors.md |
| 24 | As proposed | R4.20 / operators-macros-enums.md |
| 25 | As proposed; shim worker adds `shim::CondvarAny`, `Mutex::lock_raw/unlock_raw/try_lock_raw`, `shim::Promise` + `packaged_task` form; once present, the gap tags at those sites are replaced by the mapped form | integers-concurrency.md, shim.md |
| 26 | As proposed (`FnOnce` for a consumed `std::function`) | R4.16 / callbacks-statics.md |
| 27 | As proposed | R4.6 / classes-ctors.md |
| 28 | Amended: a literal passed to a generic `T` whose `std::size` is taken keeps its NUL (`b"Hello!\0"`); a generic contiguous-container parameter is `T: AsRef<[u8]>` (rule mapping, no gap tag) | strings-containers.md |
| 29 | As proposed; shim worker: (a) `INSTANTIATE_TEST_SUITE_P` instances of a `DISABLED_` `TEST_P` carry `#[ignore]`; (b) `shim::gtest` provides a thread-safe failure sink so `EXPECT_*` on a helper thread is reported by the test thread after join (the test body is unchanged) | tests-gtest.md, shim.md |
| 30 | As proposed | classes-ctors.md, operators-macros-enums.md |
| 31 | As proposed (`emplace` does not overwrite; `std::stack` → `Vec`; `erase(iterator)`) | strings-containers.md |
| 32 | As proposed | R4.2 / classes-ctors.md |
| 33 | As proposed | integers-concurrency.md |
| 34 | As proposed | R4.7 / classes-ctors.md |
| 35 | As proposed | R4.10 / control-types.md |
| 36 | As proposed (order: deviation tag, `// SAFETY:`, code line with `unsafe`; `unsafe` inside macro arguments hoisted to a `let`) | §7, §8 / ffi-unsafe.md, bugs-deviations.md |
| 37 | As proposed | §1.1 / format-files.md |
| 38 | As proposed (thread body receives `*mut Self` / `shim::AssertSend`, never `&mut Self`; no whole-object `&mut`; spawner writes fields before `spawn`) | R4.19 / integers-concurrency.md |

## Not rulebook (review-fix instructions, A–K of the candidates file)

A–K are binding instructions for the Wave 3 review-fix workers (they restate existing rules: §7 SAFETY, R4.18.3, §2.3/§2.4, §8, §1.2, R4.10, R4.26, §3.2). Correction to J: `shim::transform` (shim/iter.rs) and `shim::cstr_to_sv` (shim/strings.rs) already exist (both `unsafe fn`, see C).

## Output-changing items (applied per sub-wave in review-fix)

1, 2, 3, 4, 9, 12, 17, 22, 23, 26, 28, 29, 31, 32, 38 — each applied to the Wave 3 files of the sub-wave being closed; Phase 1/W1/W2 files only where named (item 2: `crypto_utils.rs:501`; item 19 example only).
