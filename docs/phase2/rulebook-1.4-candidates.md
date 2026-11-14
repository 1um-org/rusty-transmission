# RULEBOOK 1.4 candidates (P2W3 RL1)

Collected from `docs/phase2/w3-notes/*.md` (T01-T15, TT01-TT05), `docs/phase2/w3-reviews/*.md` (R01-R16, R19; no R17 at collection time), and handover/phase-2-wave-2.md "Open issues" item 4. Topic files in `docs/rulebook/` were checked only to confirm coverage. "ALREADY COVERED" means the translator or reviewer misread an existing rule; the rule location is given. Ordering: most frequent/impactful first. `output-changing: yes` means adopting the ruling changes already-translated code (behaviour or code, not comments only).

## Rulebook

1. **`mutable` members written through `&self`.** Sources: T01, T02 (`blocklist.rs:212` `rules_`), R01 F2 (`bandwidth.rs:231`: `&mut` built from `&self` via `self as *const Self as *mut Self`, UB), R02 R-12, R11 (`cache.rs:170,177`, accepted as `Cell`).
   Rule now: silent (R4.13 covers only `const_cast this`). Status: REAL GAP; `Cell` already used in cache.rs without a rule.
   Ruling: a `mutable` field is `Cell<T>` (Copy scalars) or `RefCell<T>`; `&self` methods use `get/set/borrow_mut`; never cast `&self` to `*mut`; add a DEV `compile` entry. output-changing: yes (bandwidth.rs, blocklist.rs).

2. **`static thread_local` (function-local or namespace).** Sources: T01 (`bandwidth.cc:185` `urbg`, mapped to `shim::Global`), R01 F1 (`bandwidth.rs:841`, wrong behaviour: one generator shared by all threads), T01 crypto_utils precedent.
   Rule now: R4.17 covers only plain `static`; silent on thread-local. Status: REAL GAP.
   Ruling: `static thread_local` becomes `thread_local! { static NAME: RefCell<T> = … }` accessed with `NAME.with(|x| …)`; never `shim::Global`. output-changing: yes (bandwidth.rs `phase_one`; crypto_utils.rs:501 same form).

3. **Constructor that hands out `this` (D-046) whose object is moved into `shared_ptr`, or held as a base.** Sources: T04 (`ip_cache.rs` create), R12 #1 (`ip_cache.rs:531-532`, dangling `this_ptr` after `*tr_ip_cache::new(...)`), T10/T11/R07 O-1 (`watchdir_inotify.rs:407` `base: Box<BaseWatchdir>`), T10 (`watchdir_generic.rs:56`).
   Rule now: R4.8 says `Box<Self>`; silent on moving the box out or on a base by value. Status: REAL GAP.
   Ruling: such a class is only used through its `Box<Self>`; a `shared_ptr` is made from the box (`shim::SharedPtr` from-box form), never by dereferencing it; a base or field of such a class is `Box<Base>`. output-changing: yes (ip_cache.rs:531).

4. **Generic provided method on an interface trait (trait not dyn-compatible).** Sources: R06 #1 (`tr_buffer.rs:251-259`, `:543-551`), R05 #11 (`session_thread.rs:80`), T09 (`queue__2`/`run__2` of `tr_session_thread`), R06 "Rulebook notes" (R4.5 vs R4.6 conflict).
   Rule now: R4.5 (trait object for references) and R4.6 ("add only the bounds rustc needs") conflict; silent on `where Self: Sized`. Status: REAL GAP.
   Ruling: a generic provided method of an interface trait gets `where Self: Sized`, so the trait stays usable as `dyn`; the method is then callable on concrete types only. output-changing: yes (tr_buffer.rs, session_thread.rs:80).

5. **Inherited pure virtual implemented only by a base class.** Sources: T10 (`watchdir_generic.rs` ~38), R06 #12 (`watchdir_generic.rs:92-96`), R06 "Rulebook notes".
   Rule now: R4.5 covers overrides declared in the class; silent on inherited ones. Status: REAL GAP (glue, not a deviation).
   Ruling: add to R4.5 part 2: a pure virtual inherited through a base field gets the forwarding `impl Trait for Derived` at the class `};`, calling the base's inherent method (no `//|`, not a deviation). output-changing: no.

6. **Placement of non-virtual inline members of a data-bearing polymorphic base.** Sources: T06 (`tr_peer` members as `impl dyn tr_peer__virtual`), R03 (`peer_common.rs:454-480`; "RULEBOOK.md:146" ambiguity), T06 "Rulebook problems".
   Rule now: `classes-ctors.md:170` says non-virtual members go "via base()"; silent when the body calls a virtual. Status: REAL GAP (ambiguity; both reviewers accept `impl dyn`).
   Ruling: a non-virtual member whose body calls a trait method is emitted as `impl dyn <Base>__virtual { … }` at its own position; one that only touches fields uses `base()`. output-changing: no.

7. **Tag text not in the standard table.** Sources: R03 (`peer_common.rs:449,483-501`: `pure virtual declaration; see trait …`), R05 #12 (`session_thread.rs:41-50,61,72,89`), R06 #3 (`tr_buffer.rs:52-235`: `body emitted in trait BufferReader at class end` on lines that have Rust), R12 #7 (`ip_cache.rs:64-75`), R06 #8 (`watchdir_base.rs:55-62`), R07 O-2 (`watchdir.rs:54`, interface default ctor).
   Rule now: §1.1 table has no rows for trait-body relocation, pure virtual declarations, interface constructors. Status: REAL GAP (wording).
   Ruling: add rows: `[no-equivalent: trait member; body in trait <Name> at class end]` (only where no Rust is on the line), `[no-equivalent: pure virtual; implemented in <Type>]`, `[no-equivalent: interface has no constructor]`. output-changing: no (tag text).

8. **Member declared in a header, defined in another module's `.cc` (ctor or method).** Sources: T06 (`tr_peer` ctor, `peer-mgr.cc`, `peer_common.rs:445`), R03 (`RULEBOOK.md:262`), T10 (`watchdir_base.rs:163-165` `scan`/`processFile`), R06 #9.
   Rule now: R4.26 re-exports only free functions; R4.17 covers static members only. Status: REAL GAP.
   Ruling: the member's `impl <Class> { … }` is emitted in the defining module's file at its `.cc` position; the header declaration is tagged `[no-equivalent: member; definition in <file>]`; no `pub use`. output-changing: no (the tags and declarations stay; the definition site is the only move).

9. **Container iterator (`usize` position) passed to a static member function.** Sources: T03 (`cache.h:59,61`, `CIter` = `usize`), R11 (`cache.rs` static member reads `blocks_`, tags wrong).
   Rule now: R4.15 maps `Vec` iterators to `usize`; silent on static functions that dereference them. Status: REAL GAP.
   Ruling: a static member that takes an iterator also takes the container (`fn f(c: &Container, it: usize)`); callers pass `self`. output-changing: yes (cache.rs).

10. **Stored `string_view` read in tests (many `unsafe` reads).** Sources: handover/phase-2-wave-2.md:74 (item 4); T05/TT01 test code.
    Rule now: R4.15: stored → `*const [u8]` + `[gap: stored string_view]`. Status: REAL GAP (uniform read form missing).
    Ruling: a stored `string_view` that refers to a literal or static is `&'static [u8]`; otherwise `*const [u8]` read as `unsafe { &*p }` with one SAFETY line per function. output-changing: no.

11. **Condition declaration `if (T x = e)` (no `;` init form).** Sources: handover item 4 (variant.rs precedent), T09 (`tr_utp`, `if (auto addrport = …; addrport)` written with the init form).
    Rule now: R4.10 and control-types.md:10 cover `if (init; cond)`; control-types.md:92 covers `get_if`. Status: partly covered; REAL GAP for the bare condition form.
    Ruling: `if (T x = e) {…}` is `{ let x = e; if <truth of x> {…} else {…} }`, truth per R4.10, same as the init form. output-changing: no.

12. **File streams `std::ifstream`, `std::ofstream`, `std::getline`, `std::istringstream`.** Sources: T02 (`blocklist.rs:340,684,717,924`), T12 (`tr_dht.rs:1211-1230`; R08 notes the correct lines are `tr-dht.cc:544-551`), TT05, R19 (`subprocess_test_program.rs:48`).
    Rule now: silent (no row in topic files). Status: REAL GAP.
    Ruling: `ofstream` → `File::create`/`OpenOptions`, `ifstream` → `File` + `BufReader`, `getline` → `read_until(b'\n', …)`; each use site is a §5 replaced-library use (DEV entry), with no gap tag. output-changing: yes (blocklist.rs, tr_dht.rs, subprocess_test_program.rs).

13. **Gap tag vs DEV entry for a replaced C++-only library use.** Sources: R02 R-11 (`blocklist.rs:341,685,718-725,925`: §5 requires DEV per use, only gap tags exist), R19 (`subprocess_test_program.rs:48`: "a gap is not a deviation"), R02 R-12 (`rules_` RefCell, DEV required).
    Rule now: §5 (DEV per use site) and §3.1/§8 ("a gap is not a deviation") conflict. Status: REAL CONFLICT.
    Ruling: a use site that replaces a C++-only library gets a DEV entry; the gap tag is added only when no mapping exists at all; the two are not exclusive. output-changing: no (adds DEV entries only).

14. **Enumerator value on a narrow newtype (`u8`): `E(E::A.0 + 1)` vs R4.18 "narrow in i32".** Sources: R13 #3 (`open_files.rs:51,55`), R13 #5 (`peer_socket.rs:219,223`), R16 (accepts enum form).
    Rule now: `operators-macros-enums.md:66` and `:85` use the enum form; R4.18 items 1 and 4 read literally otherwise. Status: ALREADY COVERED (operators-macros-enums.md:66); the precedence is only implicit.
    Ruling: add to R4.18 item 4: "not for enumerator values: R4.23 form". output-changing: no.

15. **Move ctor/assignment parameter: `T&&` (R4.13 row 1) vs `&mut Self` (R4.9).** Sources: T05 (`RULEBOOK.md:169` vs `:195`), R13 "Rulebook problems" (same pair).
    Rule now: R4.9 (`new_move(other: &mut Self)`) and R4.13 row 1 (`T&&` → `T`). Status: ALREADY COVERED by R4.9 (classes-ctors.md move-ctor rule); R4.13 row 1 lacks the exception.
    Ruling: add to R4.13 row 1: "except move ctor/assignment (R4.9)". output-changing: no.

16. **`int main` of a test-tree helper program.** Sources: T05 (`subprocess_test_program.rs:30`), TT05, R19 (`:30`, `:129` `pub fn main` gap).
    Rule now: §1.3 covers `utils/` binaries only; silent on `tests/` helpers. Status: REAL GAP (R19 judged the gaps justified).
    Ruling: `int main(argc, argv)` in a test-tree helper becomes `pub fn main()` in `crates/<crate>/src/bin/<stem>.rs` reading `std::env::args_os()`; tag `[no-equivalent: program entry point; see fn main]`. output-changing: no.

17. **Gap tags on constructs that already have a mapping.** Sources: T01/R01 F3 (`bandwidth.rs:696,759` `std::find`), T03/R11 #3 (`cache.rs:455,492` `lower_bound`, `equal_range`), T13/R15 #8 (`tr_lpd.rs:1097` `remove_if`+`erase`), T13/R15 (`tr_lpd.rs:1111` sort with bool comparator), TT04/R10 (`serializer_tests.rs:302-305` `std::list`).
    Rule now: `strings-containers.md:58` (`find`), `:63` and `:86` (`lower_bound`, `equal_range`), `:60` (`remove_if`), `:61` (`sort`), `:48` (`list` → `LinkedList`). Status: ALREADY COVERED; the notes are wrong.
    Ruling: remove these gap tags and use the mapped form; the T01, T03, T13 and TT04 "no rule" remarks are retracted. output-changing: yes (bandwidth.rs, cache.rs, tr_lpd.rs, serializer_tests.rs).

18. **Positional `fmt::runtime(s)` (no named arguments).** Sources: handover item 4; libraries.md:16 shows only the named form.
    Rule now: libraries.md:16 (named). Status: REAL GAP (positional form not stated; `shim::fmt_runtime` exists).
    Ruling: positional runtime formats are `shim::fmt_runtime(&s, &[&a as &dyn Display, …])`. output-changing: no.

19. **`numeric_limits<E>::max()` for a newtype enum without `MAX`.** Sources: T01 (`transmission.rs:153` translated as `tr_priority_t(i8::MAX)`), R01 notes.
    Rule now: `integers-concurrency.md:52` and R4.18 item 6 say `::max()` of `tr_priority_t` is `tr_priority_t::MAX`, a constant the newtype does not define. Status: REAL GAP (rule example is unbacked).
    Ruling: for `E(pub U)`, `numeric_limits<E>::max()` is `E(U::MAX)` and `min()` is `E(U::MIN)`; the example in integers-concurrency.md:52 is corrected. output-changing: no.

20. **Abstract interface held by value as a member (`API api_`).** Sources: T12 (`tr-dht.h:111`, translated as `Box<dyn>` with gap tag).
    Rule now: R4.5 and R4.14 cover references, pointers and `unique_ptr`; silent on by-value. Status: REAL GAP.
    Ruling: a data member of interface type by value is `Box<dyn Trait>`, built in the constructor; no gap tag. output-changing: no.

21. **C-facing `T*` parameter that addresses an array.** Sources: T12 (`tr_dht` `save_state`, `get_nodes`), R08 notes.
    Rule now: R4.13 row 3 (`T*` only dereferenced/forwarded → `&mut T`) matches on paper; row 6 (indexed/advanced) is the intended one. Status: REAL GAP (overlap).
    Ruling: a `T*` parameter passed directly to a C function (libc, libevent, `*_sys`) stays raw per row 6. output-changing: no.

22. **Local `T&` alias to a field or element, with the owner mutated in between.** Sources: R09 (`ip_cache_test.rs:531-545` copied, not aliased), T04 (local `T&` to array element vs later `&mut self`, deviation ip_cache.011), R12 #7 (`ip_cache.rs:731,812` non-standard "reference alias" tags).
    Rule now: `control-types.md:86` (`T&` local → `&mut T`) covers the plain case. Status: partly covered; REAL GAP when the owner is borrowed in between.
    Ruling: use the place expression at each use (`self.x`, `v[i]`), never a copy; when the owner is `&mut`-borrowed in between, use a raw pointer with a `compile` DEV entry. output-changing: yes (ip_cache_test.rs, ip_cache.rs:731,812).

23. **`const&` reference field: `*mut` or `*const`.** Sources: T03 (`cache.h:82` `torrents_` stored `*const tr_torrents`), R11 #2 (`cache.rs:180,424`, rule-violation).
    Rule now: R4.2.5 (`RULEBOOK-1.1-full.md:295`, `classes-ctors.md` R4.2): reference fields are raw `*mut T`. Status: ALREADY COVERED (T03's question answered by R4.2.5).
    Ruling: keep `*mut T` for all reference fields (no const variant); the translator must change. output-changing: yes (cache.rs:180,424).

24. **Local `constexpr` (`const` item or `let`).** Sources: handover item 4; T01/T03 local constants.
    Rule now: R4.20 allows both forms ("local → `const` item or `let`"). Status: REAL GAP (choice not fixed).
    Ruling: a local `constexpr` with a literal initialiser is a `const` item; otherwise `let`. output-changing: no.

25. **Shim missing for `condition_variable_any`, raw lock/unlock from C callbacks, `packaged_task`.** Sources: T09 (`session_thread.rs:206,234,285` gap tags), R05 #6 (`try_lock_raw`, `lock_raw`, `unlock_raw`, `CondvarAny`), R14 (`port_forwarding_upnp.rs:559` `packaged_task`).
    Rule now: integers-concurrency.md:78 covers `condition_variable` only; shim.md Concurrency row lists none of these. Status: REAL GAP (shim contract).
    Ruling: add to shim.md: `condition_variable_any` → `shim::CondvarAny`; a mutex locked/unlocked by C callbacks uses `lock_raw/unlock_raw`; `packaged_task` → `shim::Promise` plus a spawned thread. output-changing: no (tags stay until shim lands).

26. **`std::function` consumed when called (moved out and called once).** Sources: T09 (`std::apply(std::move(func), …)`), R05 #7 (`session_thread.rs:518,536,557,653`: `Box<dyn FnOnce()>` used, rule says FnMut).
    Rule now: R4.16 `std::function` → `Box<dyn FnMut(A…) -> R>`; silent on consumed callables. Status: REAL GAP.
    Ruling: a `std::function` that is moved out and invoked once is `Box<dyn FnOnce(A…) -> R>`; otherwise `FnMut`. output-changing: yes (session_thread.rs queue/run types).

27. **Enum-typed non-type template parameter (`template<tr_address_type ip_protocol>`).** Sources: T13 (`tr_lpd.rs:678`, u8 const generic plus gap), R15 (judged justified).
    Rule now: R4.6 covers reference and pointer non-type parameters only. Status: REAL GAP.
    Ruling: an enum-typed parameter is its underlying integer as `const P: U`, uses written `E(P)`. output-changing: no.

28. **Template parameter bound to a char array or generic container (`std::size` counts the NUL; `ContiguousContainer`).** Sources: TT01 and R09 (`buffer_test.rs:65,109`: `starts_with("Hello!")` is 7 bytes upstream, translated `b"Hello!"`), T10 and R06 (`tr_buffer.rs:252,544` `ContiguousContainer`, gap).
    Rule now: strings-containers.md covers `std::size` on concrete containers only; `"lit"` → `b"lit"` drops the NUL. Status: REAL GAP.
    Ruling: a literal passed to a generic `T` whose `std::size` is taken keeps its NUL (`b"Hello!\0"`); a generic container parameter is `T: AsRef<[u8]>` (gap tag). output-changing: yes (buffer_test.rs:65,109; no outcome change).

29. **gtest: `EXPECT_*` on a non-test thread; `DISABLED_` `TEST_P` in `INSTANTIATE_TEST_SUITE_P`.** Sources: TT01 and R09 (`web-test.cc:74`, `web_test.rs:80,135`: failures lost in the thread-local list), TT03 and R10 (`watchdir_test.rs`: `#[ignore]` dropped by `shim/gtest.rs`).
    Rule now: tests-gtest.md:24 (D-038) covers `DISABLED_` `TEST!`/`TEST_F!`; §9.4 silent on the instantiation list. Status: first is REAL GAP; second is ALREADY COVERED, the shim is wrong.
    Ruling: EXPECT on a helper thread records into a shared list that the main thread asserts after join; instantiated functions of a `DISABLED_` `TEST_P` carry `#[ignore]`, and the shim must honour it. output-changing: yes (web_test.rs, watchdir_test.rs).

30. **`std::shared_ptr` with a custom deleter; `static_assert` over chrono durations.** Sources: TT03 (`event_base_free` deleter; `watchdir-test.cc:24`).
    Rule now: silent on a shared_ptr deleter; R4.20 covers evaluable `static_assert` only. Status: REAL GAP.
    Ruling: `shared_ptr<T>` with a deleter is `shim::SharedPtr<T>` built with the deleter as a closure (R4.7 guard form for the owner); a non-evaluable `static_assert` stays `[no-equivalent: static_assert]`. output-changing: no (gap tags only).

31. **Container operations: `emplace` maps to overwrite; `std::stack`, `erase(iterator)`, `list::splice`.** Sources: T15 (`web.rs` `paused_easy_handles`, `web.cc:540`: insert overwrites an existing key), R17 R-15 (`web.rs:1352`, cosmetic: unreachable by upstream invariant).
    Rule now: the map row (`strings-containers.md:55`; full text `RULEBOOK-1.1-full.md:670`) maps `m.emplace(k, v)` to `m.insert(k, v)`, which overwrites. Status: REAL GAP (mapping wrong for `emplace`); `stack`/`erase`/`splice` silent.
    Ruling: `map.emplace(k, v)` is `if !m.contains_key(&k) { m.insert(k, v); }` (no overwrite); `std::stack` is `Vec` (`push`/`pop`/`last`); `erase(iterator)` reads the key first and calls `remove(&key)`. output-changing: yes (web.rs one site; harmless today).

32. **Anonymous union with a declarator (`union {…} handle = {};`).** Sources: T05 (gap), R13 (`peer_socket.rs:198`, gap judged justified), T05 rulebook problem.
    Rule now: R4.2.10 covers named unions; silent on anonymous unions with a declarator. Status: REAL GAP.
    Ruling: the member is a `#[repr(C)] pub union <Owner>__<name>` with the field `name: <Owner>__<name>`, initialised in the constructor from the `= {}`. output-changing: yes (peer_socket.rs:198 type name, no behaviour change).

33. **Default-constructed handle fields as `Option<T>`.** Sources: R05 #8 (`session_thread.rs:423,510,700`: `Option<JoinHandle<()>>`, `Option<ThreadId>`), T09 (same, no DEV entry).
    Rule now: integers-concurrency.md:81 maps `std::thread::id` to `ThreadId`; no `Option` wrapper form. Status: REAL GAP.
    Ruling: a default-constructed `std::thread`/`thread::id` member is `Option<…>` (`None` = default); the wrapper is a DEV `compile` entry and is named in integers-concurrency.md:81. output-changing: no.

34. **R4.7 drop order: "destructor reads another member".** Sources: R04 C; R05 #10 (`session_thread.rs:417`).
    Rule now: R4.7 "reads another member" is ambiguous (method calls on `self`? reads of observably unchanged members?). Status: REAL GAP (ambiguity).
    Ruling: any field read in the destructor body (directly or through a method on `self`) triggers reverse order plus the gap tag; a destructor that only calls methods of other objects does not. output-changing: no.

35. **`switch` labels that are newtype enumerators.** Sources: R04 B (`natpmp.rs` int switch with newtype labels).
    Rule now: R4.10 says label patterns; R4.23 derives `PartialEq, Eq`, so consts are valid patterns; not stated. Status: REAL GAP (clarification).
    Ruling: `case E::A:` is the pattern `E::A` (associated const), arms in the enum's own form; no conversion to integers. output-changing: no.

36. **SAFETY line, deviation tag and macro-argument `unsafe` ordering.** Sources: R04 A and R13 #6 (`peer_socket.rs:324-326`), R17 R-14 (`web.rs:1370-1372`), R07 #5-#6 (`watchdir_inotify.rs:170-176`, `unsafe` inside `tr_logAddError!` arguments), R11 #15 (`inout.rs:254-256`).
    Rule now: `bugs-deviations.md` §8 wants the tag directly above the code; `ffi-unsafe.md` §7 wants SAFETY directly above the `unsafe` line. Status: REAL CONFLICT.
    Ruling: order is deviation tag, then `// SAFETY:` line, then the code line holding `unsafe`; an `unsafe` inside macro arguments is hoisted to a `let` line with its own SAFETY above it. output-changing: no (comment order and hoisting only).

37. **Multi-line declaration: where the tag goes.** Sources: T06 (`verify_torrent` declaration, tag on last line only), T11 (followed `torrent_metainfo.rs`), R04 "format-files" gap (`namespace {` tagging, R04 D; see also `names.md:59`).
    Rule now: format-files.md §1.1 covers single lines only. Status: REAL GAP (small).
    Ruling: the tag goes after the last line of a multi-line declaration; `namespace {` / `} // namespace` lines are tagged per names.md:59 (already covered; the reviewer's reference was wrong). output-changing: no.

38. **Thread body that is a `&mut self` method of an object the caller keeps using.** Sources: R17 R-1 (`web.rs:752`, `:1734` `curlThreadFunc(&mut self)` while the caller forms `&mut` for `fetch`/`Drop`), R17 R-2 (`web.rs:749-756`, parent writes `(*this_ptr)` after `spawn`), R17 "Rulebook problems" 1.
    Rule now: R4.19 maps `std::thread`; R4.8/D-046 covers `this` escaping a constructor; silent on the thread body's receiver. Status: REAL GAP (R17 found no mapping).
    Ruling: a thread body receives `*mut Self` (or a `shim::AssertSend` wrapper of it), never `&mut Self`, and makes no `&mut` to the whole object; shared fields go behind `shim::Mutex`/atomics; the spawner writes its fields before `spawn`. output-changing: yes (web.rs:749-756, 1734).

## Not rulebook (translation errors common to several files; one instruction each)

A. **Aliasing `&mut` across threads and across calls.** Never let two live `&mut` reach one object, including from another thread. A function run on another thread takes `*mut Self` (not `&mut self`), re-derives any pointer after each `&mut` call, and carries a `compile` DEV entry plus SAFETY. Sources: R03 `verify.rs:480,546` (thread via `&mut self`), R03 `verify.rs:326` (metainfo reborrow across `on_piece_checked`), R11 `inout.rs:291,362,369` and `:360,402,418` (`&mut tr_session` twice; `cache` held across the loop), R12 `ip_cache.rs:927-938` (guard then whole-struct `&mut`), R01 F1 `bandwidth.rs:841`, R17 R-3 `web.rs:809,822` (lock then `&mut *self`), R17 R-6 `web.rs:1639-1669` (`paused` live across `curl_easy_pause`), R17 R-7/R-8 `web.rs:1343-1361`, `:1705-1710` (`&mut Impl` nested in callbacks and `Drop`).
   R17 R-5 `web.rs:1807-1815`: `iter_mut()` held across `self.initEasy` is already excluded by R4.16 (last bullet, callbacks-statics.md); the translator must use the pop-one-at-a-time form.

B. **One `unsafe` block per statement group, with SAFETY directly above.** Every `unsafe` line has its own `// SAFETY:` line immediately above (no `{` or other line between). Do not put two `unsafe` on one line with one note (R11 `cache.rs:448`), do not split a constructor's `(*this_ptr)` statements into several blocks (R07 `watchdir_inotify.rs:96-102`, R15 `tr_lpd.rs:535-569`), and do not leave an `unsafe` in an `if` head uncovered (R14 `subprocess_posix.rs:126`). Sources also: R15 `tr_lpd.rs:550`, R12 `ip_cache.rs:378-380`, R09 `web_test.rs:80`, R08 `tr_dht.rs:1026,1031,1033,1061,1066,1068`. R17 R-10 (`web.rs:1316-1396`): C calls and raw derefs in the bodies of `pub unsafe extern "C" fn` have no inner `unsafe {}` and no per-call SAFETY; wrap each one.

C. **Call `unsafe fn` shim functions inside an `unsafe` block.** `shim::cstr_to_sv` (R08 `tr_dht.rs:1312`), `shim::transform` (R15 `tr_lpd.rs:1177`) are `pub unsafe fn`; each call needs its own block and SAFETY line (compile error E0133 otherwise).

D. **Unsigned arithmetic is `wrapping_*`.** Rule R4.18.3 applies to every `+`, `-`, `*`, `+=` on unsigned types, including indexes and lengths (R02 `blocklist.rs:372,442,476,545,617,800-838,990,1017,1154`; R15 unsigned arithmetic in `tr_lpd.rs`).

E. **Visibility and keyword names.** Private members have no modifier (R02 `blocklist.rs:879,1246`; R05 `session_thread.rs:564,626,635`); the keyword `in` is `r#in` at every declaration and use (R02 `blocklist.rs:685,709,925,949`, §2.4).

F. **Gap tags removed where the rule maps the construct.** Use the mapped form (see Rulebook item 17) and do not re-tag with a gap.

G. **Non-direct translations need a DEV entry and a `[deviation: id]` tag.** Copies instead of field addresses (R06 `tr_buffer.rs:592,598`: take the field address with `&raw const` in an `unsafe` block), `use super::*;` in an anonymous-namespace module (R05 `session_thread.rs:178`), `Option` wrappers (R05 #8), index loops with copies (R02 `blocklist.rs:794-801`), file-stream substitutions (R02 R-11). Where a DEV entry is missing, add it; do not leave the change untagged.

H. **Placement of statements relative to `//|` lines.** A Rust `let` or `if` that replaces a C++ statement goes right after its own `//|` line, not after the next C++ block (R02 `blocklist.rs:437-441,450-453,517-521,589-593`, §1.2). Also: `let mut` for a non-const `auto` (R13 `open_files.rs:416`). `if (init; cond)` keeps its outer `{ }` (R17 R-11, `web.rs:688-694`, bindings leak into function scope; control-types.md R4.10).

I. **Glob imports do not reach nested namespaces.** `use crate::watchdir_base::*;` does not bring `r#impl::BaseWatchdir`; add `use crate::watchdir_base::r#impl::*;` or write the path (R06 `watchdir_generic.rs:26`, blocks the build).

J. **Shim names the rules use but the shim lacks.** `shim::transform`, `shim::cstr_to_sv` (T13); `shim::lock_raw`/`CondvarAny`/`packaged_task` (item 25); chrono `time_point_cast` and `milliseconds(n)` call form (T06, shim.md). Shim role backlog, not rule changes.

K. **UB log entries missing or wrong.** Unlogged suspected bugs: unsigned subtraction in `blocklist.cc` `saveNew`/`ensureLoaded` (R02 R-17), `bandwidth.cc:40` cutoff (R01 F5); `UB-port_forwarding_upnp-001` anchor and `translated-as` (R14 #3-4); `<cerrno>` should add `use libc;` when `libc::` names are used (preprocessor.md; R13 `peer_socket.rs:258`). R17 R-9 (`web.rs:343,371`): `<sys/socket.h>` tagged "already imported" with no earlier `use`; R4.26 needs `use libc;` there, and `libc::setsockopt` is used at `web.rs:1387`. R17 R-12 (`web.rs:2070`, `:1749`): UB-web-002 has no `// [upstream-bug: …]` anchor above the racing code.

## Coverage notes

- Handover item 4 (1.4 candidates): positional `fmt::runtime` (item 18), `std::hash`-like specialisations (covered by R4.6 in 1.3, item 3 there), `if (auto x = opt)` (item 11), `char*`+buflen beyond item 8 (not re-collected; no new source), stored `string_view` reads (item 10), local `constexpr` (item 24), gtest `SetUp` in parameterised fixtures (not re-collected; no new source), shim naming `std_locale` vs `shim::locale` (covered: integers-concurrency/strings-containers name `shim::locale`, R4.15), `tr_strbuf` `remove_test.001` (a single DEV, not a rule).
- Reviewer errors recorded for orchestrator awareness: R01 F3, R11 #3, R15 #8, R10 (`list`), R13 #1 (`sort`) cite gaps where a mapping exists (item 17). R04 D (`namespace {` tags) is covered by names.md:59 (item 37).
- R17 appeared after the first commit and is folded in here (items 31, 36, 38; Not rulebook A, B, H, K). Its own "Rulebook problems" 1 is item 38, 2 is item 31, 3 is item 17 (stack/list/erase gaps, acceptable).
