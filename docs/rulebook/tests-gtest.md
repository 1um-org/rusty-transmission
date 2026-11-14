# tests-gtest.md

Rule IDs detailed here: §9.1 §9.2 §9.3 §9.4 §9.5 §9.6 §9.7. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

Tests are translated in the same line format into `crates/<crate>/src/tests/<name>.rs` (§1.3). They are `#[cfg(test)]` modules inside the crate (D-012). A **different agent instance** than the module's translator translates the test file.

### 9.1 Test macros (summary of the §11 contract)

The shim module `crate::shim::gtest` (re-exported in `tests/mod.rs`) provides macros and functions named after gtest. All names are as in gtest.

| gtest | Rust |
|---|---|
| `TEST(Suite, name) { body }` | `TEST!(Suite, name, { body });` expanding to `#[test] fn Suite_name() { shim::gtest::run_test("Suite", "name", \|\| { body }) }` |
| `TEST_F(Fixture, name) { body }` | `TEST_F!(Fixture, name, \|this\| { body });` expanding to `#[test] fn Fixture_name()` that runs `Fixture`'s lifecycle (§9.3) and then the body with `this: &mut Fixture` |
| `TEST_P(Suite, name) { body }` + `INSTANTIATE_TEST_SUITE_P(Prefix, Suite, values…)` | §9.4 |
| `class X : public ::testing::Test` | §9.3 |
| `EXPECT_*`, `ASSERT_*` | §9.2 |
| `GTEST_SKIP()` / `GTEST_SKIP() << msg` | `GTEST_SKIP!()` / `GTEST_SKIP!(; msg)`: prints a skip notice to stderr and `return`s from the body; the test counts as passed |
| `ADD_FAILURE() << msg` | `ADD_FAILURE!(; msg)`: a non-fatal failure |
| `SCOPED_TRACE(name)` (`resume-test.cc:247`) | `let _trace = SCOPED_TRACE!(name);` (adds the message to every failure while alive) |
| `::testing::TempDir()` (`announce-list-test.cc:365`) | `shim::gtest::TempDir()` returning `Vec<u8>` (`/tmp/` with trailing slash, as gtest on Linux) |
| `::testing::UnitTest::GetInstance()->current_test_info()` (`test-fixtures.h:204`) | `shim::gtest::current_test_info()` with `.test_suite_name()` and `.name()`, which return `*const c_char` |

**Disabled tests (D-038).** A gtest `DISABLED_` test is translated in full and marked ignored, as gtest compiles but does not run it: `TEST!(#[ignore] Suite, DISABLED_name, { … });` and `TEST_F!(#[ignore] Fixture, DISABLED_name, |this| { … });`. The `TEST!`/`TEST_F!`/`TEST_P!` shim macros accept leading attributes.

**Mixed-width operands.** In `EXPECT_EQ` the narrower operand is cast to the wider type with `as` (R4.18).

**Soft-guarded raw reads (D-047g).** A raw read in a test that is guarded only by a preceding soft `EXPECT` is translated as upstream, with a SAFETY note saying so. It is logged in `UPSTREAM_BUGS.md` as `kind: ub-memory`, `translated-as: faithful behaviour`.

**Test names.** The Rust function name is `<Suite>_<name>` with the exact gtest spelling. Parameterised: `<Prefix>_<Suite>_<name>_<index>` (index `0` upward in value order). `TEST(Bitfield, count)` (`bitfield-test.cc:18`) is `fn Bitfield_count()`; `TEST_F(AnnouncerTest, parseHttpAnnounceResponseNoPeers)` (`announcer-test.cc:26`) is `fn AnnouncerTest_parseHttpAnnounceResponseNoPeers()`.

A test body is placed after the `//| {` line of the `TEST(…)` and closes after `//| }` with `});`, so the §1.2 positions apply: the macro invocation opens after `//| {` and closes after `//| }`.

### 9.2 Assertions: soft (EXPECT) vs fatal (ASSERT)

gtest `EXPECT_*` records a failure and the test **keeps running**; `ASSERT_*` records a failure and **returns from the current function** (only legal in `void` functions). The shim reproduces this:

- `shim::gtest::run_test` creates a thread-local failure list and runs the body. After the body (and after `TearDown`, which gtest runs even after a failure), if the list is non-empty it panics once with all collected messages (file, line, expression, values). The test fails at the end, not at the first `EXPECT`.
- `EXPECT_*!` macros evaluate their operands once, append a failure record on mismatch, and continue.
- `ASSERT_*!` macros do the same and then `return;` from the enclosing function or closure (`return ()`; in a closure it returns from that closure, as in C++ lambdas).
- A fatal failure in `SetUp` skips the body but still runs `TearDown` (`shim::gtest::HasFatalFailure()` is checked by the runner).

| gtest | Rust macro |
|---|---|
| `EXPECT_TRUE(c)` / `ASSERT_TRUE(c)` | `EXPECT_TRUE!(c)` / `ASSERT_TRUE!(c)` (607 / 169 uses) |
| `EXPECT_FALSE(c)` / `ASSERT_FALSE(c)` | `EXPECT_FALSE!(c)` / `ASSERT_FALSE!(c)` |
| `EXPECT_EQ(expected, actual)` / `ASSERT_EQ` | `EXPECT_EQ!(expected, actual)` using `==`; on failure prints both (Debug if available, else a placeholder) |
| `EXPECT_NE`, `ASSERT_NE` | `EXPECT_NE!(a, b)`, `ASSERT_NE!(a, b)`; on an `Option`-returning accessor compared to `nullptr`: `ASSERT_TRUE!(p.is_some())` (R4.10). A C++ `assert(x)` in test code is `debug_assert!(x)` (R4.22), not `assert!` |
| `EXPECT_LT`, `EXPECT_LE`, `EXPECT_GT`, `EXPECT_GE` | `EXPECT_LT!(a, b)`, … |
| `EXPECT_STREQ(a, b)` (`char const*`, null-safe, content equal) | `EXPECT_STREQ!(a, b)` (operands `*const c_char`) |
| `EXPECT_DOUBLE_EQ(a, b)` | `EXPECT_DOUBLE_EQ!(a, b)` (within 4 ULPs, gtest semantics) |
| `EXPECT_NEAR(a, b, abs)` | `EXPECT_NEAR!(a, b, abs)` (operands cast `as f64`, rule-mandated) |

**Streamed messages.** `EXPECT_TRUE(cond) << a << b;` (`error-test.cc:20`, `crypto-test.cc:84`) is `EXPECT_TRUE!(cond; a, b);` : after a `;`, the comma-separated values are appended to the failure message by `Display` (translated `operator<<` is `impl Display`, R4.21). `EXPECT_EQ(a, b) << m` is `EXPECT_EQ!(a, b; m)`.

Operand types: C++ implicit conversions in `EXPECT_EQ(2, error.code())` are spelled explicitly (R4.18): `EXPECT_EQ!(2, error.code())` is fine because the literal adapts; `EXPECT_EQ!(size_t, int)` needs an `as`.

`EXPECT_THAT`, matchers (`testing::` matchers), `EXPECT_THROW`, `EXPECT_DEATH`, `EXPECT_NO_THROW` and `testing::Mock*`/gmock are **not used** in 4.1.4 (grep: zero uses). If one appears, tag `// [gap: gtest <name>]`.

### 9.3 Fixtures

A fixture class is a struct implementing `shim::gtest::Fixture`:

```rust
pub trait Fixture: Sized {
    fn __new() -> Self;                  // the fixture's default constructor
    fn SetUpTestSuite() {}               // static, once per suite
    fn SetUp(&mut self) {}
    fn TearDown(&mut self) {}
}
```

- **Fixture classes in `test-fixtures.h`:** `TransmissionTest : ::testing::Test` (`test-fixtures.h:121`, `SetUpTestSuite` calls `tr_lib_init()`), `Sandbox` (a plain RAII class, line 130), `SandboxedTest : TransmissionTest` (line 194, helper statics such as `currentTestName`, `buildParentDir`), `SessionTest : SandboxedTest` (line 315, `SetUp`/`TearDown` overrides at 538/545). They are translated as ordinary structs, in the order in the file, by the usual rules. `TransmissionTest` is an empty struct that implements `Fixture` with `SetUpTestSuite() { tr_lib_init(); }`.
- **Fixture inheritance** is composition, first field `base` (R4.2.8): `SandboxedTest { pub base: TransmissionTest, sandbox_: Sandbox }`; `SessionTest { pub base: SandboxedTest, … }`. A `SetUp` override calls the base as `this.base.SetUp()` (C++ `SandboxedTest::SetUp();`, `test-fixtures.h:540`). A fixture that does not override `SetUp`/`TearDown`/`SetUpTestSuite` gets a glue impl that delegates to `self.base`.
- **Inherited members in a test body** are reached through the chain: in `TEST_F(SessionTest, …)` the unqualified `sandboxDir()` is `this.base.sandboxDir()`; `session_` is `this.session_`. The body is a closure over `this: &mut Fixture`.
- **Test-only classes defined in a test file** (`class AnnouncerTest : public SessionTest {};`) are structs with `base`.
- **Order per test:** `SetUpTestSuite` (once per fixture type per process, guarded by a `shim` registry), `Fixture::__new()`, `SetUp`, the body, `TearDown`, drop of the fixture. Panics in the body still run `TearDown` (`catch_unwind`, then resume the panic after collecting failures).
- **`using X = ::testing::TestWithParam<T>;`** is a struct `X { param: T }` implementing `Fixture` and `WithParam<T>` (`GetParam`, `set_param`) (§9.4).
- **`using MoveTest = SessionTest;`** (`move-test.cc:157`) is `pub type MoveTest = SessionTest;`. Then `TEST_F(MoveTest, …)`: the test name uses the alias spelling, the fixture is the aliased type.
- **Nested helper classes** (`MockMediator`, `session-alt-speeds-test.cc:22`): R4.5, nested name `Outer__MockMediator`.

### 9.4 Parameterised tests

`TestWithParam<T>` (`json-test.cc:23`, `crypto-test.cc:239`) and `WithParamInterface<T>` (`move-test.cc:35`, `subprocess-test.cc:45`):

- The fixture struct has a field `param: T` and implements `shim::gtest::WithParam<T>` (`GetParam(&self) -> &T`, `set_param`). `GetParam()` is `this.GetParam()`. The runner sets the parameter before `SetUp`.
- `TEST_P(Suite, name) { body }` is `TEST_P!(Suite, name, |this| { body });`, which defines `fn Suite__name_body(this: &mut Suite)` and nothing else.
- `INSTANTIATE_TEST_SUITE_P(Prefix, Suite, values[, namegen])` is `INSTANTIATE_TEST_SUITE_P!(Prefix, Suite, [name1, name2, …], [value0, value1, …]);` where the first list holds **all `TEST_P` names of that suite in file order** and the second is the translated `::testing::Values(…)`. It expands to one `#[test] fn Prefix_Suite_name_index()` per (name, value) pair. `::testing::PrintToStringParamName{}` and name generators are ignored (names always use the index). `INSTANTIATE_TEST_SUITE_P!` takes at most 128 values. `::testing::Values(32, 100, 1024, 3000)` (`crypto-test.cc:281`) is `[32usize, 100, 1024, 3000]`; element type per the fixture's `T`. `std::make_pair(a, b)` values are tuples. The instantiation line comes where it is in the file, after the tests (`crypto-test.cc:278`, `json-test.cc:301`, `move-test.cc:142`).
- A parameter-fixture with a second base (`class IncompleteDirTest : public SessionTest, public ::testing::WithParamInterface<…>`, `move-test.cc:33-36`) has `base: SessionTest` and `param`.

### 9.5 Locale and environment

Test translators call variadic functions in tuple form (R4.6). A test that reads `*end()` of a string literal expecting `'\0'` uses a NUL-terminated byte literal and trims the view (deviation `test`).

`GTEST_SKIP` for an unavailable locale (`json-test.cc:39`) is translated literally. `tr_locale_set_global` is part of the translated utils. The test machine decides.

### 9.6 Assets

Test assets are never copied. The CMake define `-DLIBTRANSMISSION_TEST_ASSETS_DIR="${CMAKE_CURRENT_SOURCE_DIR}/assets"` (`tests/libtransmission/CMakeLists.txt:73`) becomes, in `shim::gtest` (visible to tests as `LIBTRANSMISSION_TEST_ASSETS_DIR`):

```rust
pub const LIBTRANSMISSION_TEST_ASSETS_DIR: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../upstream/tests/libtransmission/assets");
```

and `UTILS_TEST_ASSETS_DIR` pointing at `upstream/tests/utils/assets`. A C++ use `LIBTRANSMISSION_TEST_ASSETS_DIR "/x.torrent"` (string-literal concatenation) is `format!("{}/x.torrent", LIBTRANSMISSION_TEST_ASSETS_DIR)`. Tests that write into the asset directory (none expected) are a `[gap:]`.

### 9.7 Example

See §10.3 for a complete test (`error-test.cc`).

## 1.4 additions (D-064)

**Item 16 (§1.3, §9): `int main` of a test-tree helper.** The helper's `int main(argc, argv)` becomes `pub fn main()` in its translated file (its ledger `rs_path`), reading `std::env::args_os()`. The build wires a binary target that calls it, as for `subprocess_test_program`. Tag: `[no-equivalent: program entry point; see fn main]`.
```rust
//@ upstream: tests/libtransmission/subprocess-test-program.cc
pub fn main() { let args: Vec<std::ffi::OsString> = std::env::args_os().collect(); /* … */ }
```

**Item 29 (§9.1, §9.4): gtest.** (a) `EXPECT_*` on a helper thread records into a shared list that the main thread asserts after join; the test body is unchanged. (b) Instantiated functions of a `DISABLED_` `TEST_P` carry `#[ignore]`; the shim must honour it.
