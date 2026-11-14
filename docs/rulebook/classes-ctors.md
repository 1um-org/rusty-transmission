# classes-ctors.md

Rule IDs detailed here: R4.1 R4.2 R4.3 R4.4 R4.5 R4.6 R4.7 R4.8 R4.9. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

### R4.1 Fundamental types

| C++ | Rust |
|---|---|
| `bool` | `bool` |
| `int8_t` `uint8_t` `int16_t` `uint16_t` `int32_t` `uint32_t` `int64_t` `uint64_t` | `i8` `u8` `i16` `u16` `i32` `u32` `i64` `u64` |
| `short` `unsigned short` `int` `unsigned` / `unsigned int` | `i16` `u16` `i32` `u32` |
| `long` `unsigned long` `long long` `unsigned long long` (LP64) | `i64` `u64` `i64` `u64` |
| `size_t` `uintptr_t` / `ssize_t` `ptrdiff_t` `intptr_t` | `usize` / `isize` |
| `time_t` `off_t` `pid_t`-width system types | `i64` (`time_t`, `off_t`); `i32` (`pid_t`) |
| `float` `double` `long double` | `f32` `f64` `f64` (`long double` is `f64` and tagged `// [gap: long double]`) |
| `char` | `u8` (always; deliberate, see below) |
| `signed char` `unsigned char` | `i8` `u8` |
| `std::byte` | `u8` |
| `char const*` / `char*` (a C string) | `*const c_char` / `*mut c_char` (`std::ffi::c_char`) |
| `void*` `void const*` | `*mut c_void` `*const c_void` |
| `std::nullptr_t`, `nullptr` | `()` marker type is never needed; `nullptr` is written `std::ptr::null_mut()` or `std::ptr::null()` per pointer type, or `None` for `Option` types |

`char` is `u8` because it is used as a byte (`tr_peer_id_t = std::array<char, 20>`, `tr-macros.h:66`) and is unsigned on arm64 Linux. At the FFI boundary only, spell the C type `c_char`.

`char const*` / `char*` in C-string positions is `std::ffi::c_char`, never `i8`/`u8`. `std::os::raw::c_char` is the same type; write `std::ffi`. A `char*` or `char const*` that is a byte buffer passed with a length (not NUL-terminated) is `*mut u8` / `*const u8`.

Type aliases keep their names: `using tr_sha1_digest_t = std::array<std::byte, 20>;` (`tr-macros.h:68`) is `pub type tr_sha1_digest_t = [u8; 20];`.

### R4.2 Classes and structs: data and layout

There is no difference between `class` and `struct` except default access (§2.3).

1. **A class or struct becomes `#[repr(C)] pub struct <Name> { <fields> }`**, emitted immediately after the `//| };` line that closes the class (after the line holding the final `}` and `;`). Fields appear in declaration order. Field types follow R4.1 and the rules of this section. Visibility follows §2.3.
2. Each data member's `//|` lines (declaration and its comments) are tagged `[no-equivalent: field; see struct <Name> below]`.
3. Derives: `#[derive(Clone)]` iff the class is copyable in C++ (no deleted copy constructor, no `unique_ptr`, mutex, `std::function` or atomic member). Add `Copy` iff additionally every field is `Copy`. Add `Debug` iff every field type implements `Debug` (raw pointers do; `dyn`, closures and `Box<dyn …>` do not). `PartialEq`/`Eq`/`PartialOrd`/`Hash` are never derived implicitly. They come only from translated C++ operators (R4.21).
4. **Default member initialisers** and constructor mem-init lists are used by constructors (R4.8). The struct itself has no initialisers.
5. **Fields with reference type** (`Mediator& mediator_;` `ip-cache.h:118`, `tr_session& session_`, `session.h:134`) are raw pointers: `mediator_: *mut (dyn Mediator + 'static)` for abstract classes (R4.5), `session_: *mut tr_session` otherwise. Using such a field is `unsafe { (*self.session_).foo() }` with a `// SAFETY:` note (§7).
6. **Empty structs** (`struct X {};`) become `pub struct X;`.
7. **Struct with a nested type** (§2.3): nested types are emitted at their own closing line, before the outer struct. Nesting does not affect layout.
8. **Inheritance without virtual functions** (`struct tr_torrent_metainfo : public tr_magnet_metainfo`, `torrent-metainfo.h:23`; `struct FoundFile : public tr_sys_path_info`, `torrent-files.h:123`): the base is the **first field**, named `base`. `pub base: tr_magnet_metainfo`. With `repr(C)` a pointer to the derived object is also a pointer to the base. Access to an inherited member through the derived type is written through the field: `self.base.field`, `self.base.method()`. `static_cast<Derived*>(base_ptr)` is `base_ptr as *mut Derived`, with a SAFETY note.
9. **Inheritance with virtual functions** is R4.5.
10. **Unions** are `#[repr(C)] pub union`. Uses are `unsafe`.
11. **Bitfields** (`int x : 3;`) are tagged `// [gap: bitfield]`. (None found in 4.1.4 libtransmission.)

Example (`bitfield.h:150-158`, written at the `};` of `tr_bitfield`):

```rust
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_bitfield {
    flags_: Vec<u8>,
    bit_count_: usize,
    true_count_: usize,
    have_all_hint_: bool,
    have_none_hint_: bool,
}
```

### R4.3 Member functions

**Every member function becomes a separate `impl` block holding exactly that function.** The `impl` block opens and closes at the lines given by §1.2: `impl <Name> {` plus the signature after the `//| {` line, and `} }` after `//| }`. Templates use `impl<T> <Name><T>`.

- Function declarations in a class that are defined in the `.cc` produce no Rust in the header section (tag `[no-equivalent: declaration; definition in source section]`). The definition in the `.cc` (`size_t tr_bitfield::count_flags() const noexcept`, `bitfield.cc:76`) produces the `impl` block in the source section. `Class::` qualifiers on definitions are dropped.
- Receiver: non-`const` member: `&mut self`; `const` member: `&self`; `static` member: no receiver. `this` is `self` (R4.4).
- Parameters and return types follow the rules of this section. Return type `auto` is written explicitly (deduce it from the `return` expressions). `void` returns nothing.
- Members of the class named without qualification (`code_`, `set(…)`) are written `self.code_`, `self.set(…)`.
- Virtual functions in a class that has a trait: see R4.5.
- A function that Rust cannot define as a method because its class is an interface trait (provided methods) is written inside the `trait` (R4.5).

Static data members are R4.17, not R4.3.

Example (`error.h:25`): `[[nodiscard]] constexpr auto code() const noexcept { return code_; }` becomes `pub fn code(&self) -> i32 { self.code_ }` inside its own `impl tr_error { … }` (see §10 for the exact placement).

### R4.4 `this`, `*this`, `self`

- Inside methods (non-constructors): `this` is `self`; `*this` is `self` or `*self` as the context needs; `this->x` is `self.x`; `return *this;` in a method returning `X&` is `return self;` for `&mut self` receivers.
- Inside constructors the object under construction is named `this` (a local, `let mut this = Self {…};`, R4.8). `this->x` there is `this.x`.
- A `this` pointer stored or passed on (`&EvTimer::onTimer, this` `timer-ev.cc:165`; `BoundSocket::onCanRead, this` `session.cc:414`) is `self as *mut Self as *mut c_void`, or `this as *mut Self …` inside a constructor (see R4.8 for objects that pass `this` while being built).

### R4.5 Interfaces, inheritance, virtual functions, Mediators

**Abstract interface classes** (no data members, all non-static members virtual or inline helpers, even when other classes derive from them, which then implement the trait per parts 1 and 2 below; e.g. every `Mediator`, `Timer`, `TimerMaker`, `tr_port_forwarding`, `tr_announcer_udp`, `benc::Handler`) become a **trait** with the class's own name (nested: `A__B`, §2.3).

| C++ member | Rust trait item |
|---|---|
| pure virtual (`= 0`) | required method, no body |
| virtual with a body (`ip-cache.h:44` `virtual void fetch(…) {}`) | provided method with that body |
| non-virtual inline member (`Timer::start(std::chrono::milliseconds)`, `timer.h:36`) | provided method with its body (R4.3 rules for the receiver) |
| `const` member | `&self`; non-`const`: `&mut self` |
| `static` member (`static std::unique_ptr<Foo> create(Mediator&)`, `port-forwarding.h:38`) | not in the trait. `impl dyn Foo { pub fn create(…) { … } }`. Call sites write `<dyn Foo>::create(…)`. |
| virtual destructor | nothing; tag `[no-equivalent: destructor is implicit]`. Dropping a `Box<dyn Trait>` runs the implementor's `Drop`. |
| `enum`, alias, nested class | module-level `Name__X` (§2.3), not in the trait |

A reference or pointer to an interface class is a trait object: parameter `Mediator& m` is `m: &mut dyn tr_port_forwarding__Mediator` (or `&dyn …` for `const&`); a stored reference is `*mut (dyn … + 'static)` (R4.2.5); `std::unique_ptr<Mediator>` is `Option<Box<dyn …>>`; `std::shared_ptr<I>` is `SharedPtr<dyn I>` (R4.14).

**Concrete implementations** (`class tr_port_forwarding_impl final : public tr_port_forwarding`, `port-forwarding.cc:28`; `class AltSpeedMediator final : public tr_session_alt_speeds::Mediator`, `session.h:119`; `MockMediator`, `session-alt-speeds-test.cc:22`) are structs (R4.2). Rust allows only one `impl Trait for Struct` block, but the C++ overrides are spread over the class body and over the `.cc`. So the override mapping has two parts, and both are mandatory:

1. **Every override is translated as an ordinary inherent method** of the struct (R4.3), under the **same name as the interface method** and at the position of its own lines: inline in the class body, or out of line in the `.cc` (`tr_session::AltSpeedMediator::is_active_changed`, `session.cc:1206`). Inherent methods take precedence in `Struct::name(…)` paths, so there is no clash with the trait method.
2. At the class's closing `};` (right after the struct, R4.2) emit **one** `impl <Trait> for <Struct> { … }` containing, for each override declared in the class, a forwarding method `fn name(&mut self, args…) -> R { <Struct>::name(self, args…) }` (receiver `&self` for `const` members). If the class has several interface bases, one forwarding block per base trait. Forwarding blocks carry no `//|` lines and are not deviations.

Non-overriding members of the concrete class follow R4.3. The override name for an overloaded interface method is the interface's ordinal name (§2.2), which is also the trait method name.

**Mediator example.** C++ (`port-forwarding.h:25-36`):

```cpp
    class Mediator
    {
    public:
        virtual ~Mediator() = default;

        [[nodiscard]] virtual tr_port advertised_peer_port() const = 0;
        [[nodiscard]] virtual tr_port local_peer_port() const = 0;
        [[nodiscard]] virtual tr_address incoming_peer_address() const = 0;
        [[nodiscard]] virtual libtransmission::TimerMaker& timer_maker() = 0;
        virtual void on_port_forwarded(tr_port advertised_port) = 0;
    };
```

Rust (the trait, emitted after the `//| };` line of the nested class; `//|` lines omitted for brevity, they follow §1.2):

```rust
pub trait tr_port_forwarding__Mediator {
    fn advertised_peer_port(&self) -> tr_port;
    fn local_peer_port(&self) -> tr_port;
    fn incoming_peer_address(&self) -> tr_address;
    fn timer_maker(&mut self) -> &mut dyn TimerMaker;
    fn on_port_forwarded(&mut self, advertised_port: tr_port);
}
```

How a test injects through it (`session-alt-speeds-test.cc:22`, `class MockMediator final : public tr_session_alt_speeds::Mediator`, nested in the fixture `SessionAltSpeedsTest`):

```rust
pub struct SessionAltSpeedsTest__MockMediator {
    pub current_time_: i64,
    pub changelog_: Vec<SessionAltSpeedsTest__MockMediator__Change>,
}
impl SessionAltSpeedsTest__MockMediator {            // R4.5 part 1: the override, as an inherent method
    pub fn is_active_changed(&mut self, is_active: bool, reason: SessionAltSpeedsTest__ChangeReason) {
        self.changelog_.push(SessionAltSpeedsTest__MockMediator__Change::new__2(is_active, reason, self.time()));
    }
}
impl SessionAltSpeedsTest__MockMediator {
    pub fn time(&mut self) -> i64 { self.current_time_ }
}
impl tr_session_alt_speeds__Mediator for SessionAltSpeedsTest__MockMediator {   // R4.5 part 2, at the class's `};`
    fn is_active_changed(&mut self, is_active: bool, reason: SessionAltSpeedsTest__ChangeReason) {
        SessionAltSpeedsTest__MockMediator::is_active_changed(self, is_active, reason)
    }
    fn time(&mut self) -> i64 { SessionAltSpeedsTest__MockMediator::time(self) }
}
// in the test body (auto mediator = MockMediator{}; … tr_session_alt_speeds alt_speeds{ mediator };)
let mut mediator = SessionAltSpeedsTest__MockMediator::new();
let mut alt_speeds = tr_session_alt_speeds::new(&mut mediator);   // ctor takes `&mut dyn tr_session_alt_speeds__Mediator`
```

(The nested struct `Change` is `SessionAltSpeedsTest__MockMediator__Change` with its own constructors `new`, `new__2`.)

The test then reads `mediator.changelog_` while `alt_speeds` holds `*mut dyn Mediator` to it. This is faithful (and aliasing-sensitive), so the holder keeps a raw pointer (R4.2.5). Each use of the pointer is `unsafe { (*self.mediator_).time() }` with a SAFETY note ("the mediator outlives the object, as in upstream").

Other Mediators: `tr_announcer_udp::Mediator` (`announcer.h:138`), `tr_handshake::Mediator` (`handshake.h:58`), `tr_ip_cache::Mediator` (`ip-cache.h:40`), `Wishlist::Mediator` (`peer-mgr-wishlist.h:31`), `tr_dht::Mediator` (`tr-dht.h:89`), `tr_session_alt_speeds::Mediator` (`session-alt-speeds.h:84`), `tr_verify_worker::Mediator` (`verify.h:30`), `tr_web::Mediator` (`web.h:121`), `tr_torrent_queue::Mediator`, `tr_lpd::Mediator`. Test mocks: `announcer-udp-test.cc:62` `MockMediator`, `dht-test.cc:333`, `handshake-test.cc:55` `MediatorMock`. Pass-by-pointer variants (`Mediator* mediator`, `handshake.h:85`) are `*mut dyn …`.

A type alias or nested type referenced as `Mediator::TorrentInfo` (`handshake-test.cc:150`) is `tr_handshake__Mediator__TorrentInfo` (nested in a nested type).

**Concrete (data-bearing) polymorphic base classes** (the `X__virtual` + `base` field pattern is only for classes with data members; `struct tr_peer` with virtual functions and data, `peer-common.h:204`; `tr_peerMsgs`, `tr_webseed`, `BaseWatchdir`):

- Data and non-virtual members: a struct `tr_peer` (R4.2, R4.3).
- Virtual members: a trait named `tr_peer__virtual`, with a required `fn base(&self) -> &tr_peer;` and `fn base_mut(&mut self) -> &mut tr_peer;`, then the virtual functions (pure: required; with body: provided).
- A derived class `D : public tr_peer` is a struct whose **first field is `base: tr_peer`** (R4.2.8) with `impl tr_peer__virtual for D`.
- Pointers and references to `tr_peer` are `*mut dyn tr_peer__virtual` / `&mut dyn tr_peer__virtual`. Non-virtual members called through such a pointer go through `base()`/`base_mut()` (`p->has_piece(i)` is `(*p).base().has_piece(i)`); virtual members are called directly on the trait object.
- `static_cast<Derived*>(basep)` on a `*mut dyn X__virtual` is `basep as *mut Derived` (fat-to-thin cast keeps the data pointer; SAFETY note: the object is a `Derived`, as upstream assumes). `dynamic_cast` is a trait method `fn as_any(&self) -> &dyn Any` (plus `as_any_mut`) added to the `X__virtual` trait only where upstream uses `dynamic_cast` (§12 Q6).

### R4.6 Templates

- `template<typename T>` is `<T>` on the item. `template<size_t N>` / `template<std::size_t MaxDepth>` (`benc.h:79`) is a const generic `<const MaxDepth: usize>`. `template<typename SizeType, std::size_t Seconds = 60>` (`history.h:23`) is `<SizeType, const Seconds: usize = 60>` for a class template (Rust allows const-generic defaults on types). Function templates cannot have defaults in Rust: spell the default value at each use site that relied on it.
- Class templates: `impl<T> Name<T>` per member function (R4.3). Struct fields keep generics.
- A template member declared in a header and used only with a closed set of types is still generic. Do not instantiate it per type.
- **Constraints.** Add only the trait bounds the Rust compiler requires. Numeric templates (`tr_popcnt<T>`, `tr_num_parse<T>` `utils.h:211`, `history<SizeType,…>`) use the `shim::CInt` bound (§11), so that casts and wrapping arithmetic are spelled by method (R4.18): `x.cast::<u32>()` replaces `as` and `a.wrapping_add(b)` works generically.
- `typename std::make_unsigned_t<T>` (`tr-popcount.h:36`) is `<T as shim::CInt>::Unsigned`.
- **`template<…> operator()`/functor classes** (`tr_salt_shaker<T, N>`, `crypto-utils.h:205`) are generic structs with `operator_call` (R4.21).
- **SFINAE and `enable_if`** (`file.h:173`, `utils.h:210`): drop the constraint; keep the plain generic with the bound that rustc requires. `decltype(&T::c_str)` constraints (`file.h:173,205,259`) become a trait bound `T: shim::HasCStr` (§11).
- **`if constexpr`** becomes a plain `if` when the condition does not depend on a template parameter. When it does, the template becomes a trait with one `impl` per instantiation actually used (search the repo for the call sites), and each `impl` holds the corresponding branch. Add the tag `// [gap: if constexpr on type]` when the instantiation set is open.
- **Variadic function/constructor templates that do not just forward** (`tr_strbuf` constructors and `append`, `tr-strbuf.h`) take one tuple parameter `args: Args` with `Args: <Class>__Args`, a glue trait implemented for the tuple arities used, plus an element glue trait `<Class>__Arg` for the accepted argument types. Call site: `tr_pathbuf::new__2((&a, &b'/', &c))`. These glue traits are rule-mandated, not deviations. Callers of any variadic function use the tuple form too (`tr_sha1::digest((a, b))`); test translators as well.
- **Reference or pointer non-type template parameters** (`Config::Units<E> const& units_`, `values.h`; pointer-to-member `&T::field`, `serializer.h`) become a marker type per instantiation implementing a glue trait that returns the referenced object or member (rule-mandated).
- **`if constexpr` on a type:** one glue trait with one impl per instantiation (impls may sit inside fn bodies).
- **Variable templates** (`template<class T> constexpr bool X_v`) are a glue trait with an associated const.
- **`std::apply`** over a tuple is a glue trait implemented for the tuple arities used (up to 16).
- **Generic static data members** (one per instantiation) use `shim::TypeMap` keyed by `TypeId` (not a hand-rolled map; R4.17, §11).
- **Other variadic templates** (`template<typename... Args>`, `observable.h:69`, `peer-mgr.h:282`) become a `macro_rules!` with the same name when they forward arguments, or a generic over a tuple type `Args` when they store them (`SimpleObservable<Args...>` is `SimpleObservable<Args>` where `Args` is the tuple of the pack, and the callback type is `Box<dyn FnMut(Args)>`).
- **Explicit specialisation** `template<> struct fmt::formatter<tr_interned_string>` (`interned-string.h:171`) is `impl fmt::Display for tr_interned_string` (§5.1).
- `static_assert(std::is_integral_v<T> …)` in a template: R4.20.
- A base class from a replaced C++ library (`rapidjson::BaseReaderHandler<>`) becomes the shim's trait (a `replaced-library` deviation).
- A `static_assert(std::is_base_of_v<…>)` that guards an unsafe cast becomes a trait bound when Rust can express it; otherwise the cast site's SAFETY note names the `static_assert` it relies on.

### R4.7 Destructors and RAII

- A user-defined destructor `~X() { body }` becomes `impl Drop for X { fn drop(&mut self) { body } }`, opening after the destructor's `//| {` and closing after its `//| }` (same placement as R4.3). For `~X() = default;` / `virtual ~X() = default;`: no Rust, tag `[no-equivalent: destructor is implicit]`.
- **Drop order.** C++ destroys members in reverse declaration order after the destructor body. Rust drops fields in declaration order. Therefore: if a class has any member whose destruction order matters (a member that other members use in their destructors, or the `event_unique_ptr`/mutex/`unique_ptr` members of a class that registers `this` anywhere), declare the **struct fields in reverse of the C++ order** only when upstream's destructor, or a member destructor, reads another member. Tag it `// [gap: drop order]` on the struct and ask the orchestrator. Otherwise use declaration order.
- **RAII locals** (`auto const lock = std::unique_lock{…}`, R4.19; `tr_sys_file_t` guards) become guard values whose `Drop` releases. A guard local's lifetime ends at the end of its Rust block, which equals the C++ scope.
- `std::unique_ptr<T, Deleter>` with a custom deleter (`evbase_unique_ptr`, `utils-ev.h:26`; `libdeflate_compressor` with function-pointer deleter, `rpc-server.h:182`): a struct holding the raw pointer, with `impl Drop` calling the translated deleter (`EventBaseDeleter::operator_call`, `utils-ev.cc:14`).
- `std::unique_ptr<T>` is `Option<Box<T>>` (R4.14). Dropping the `Option` runs `T`'s destructor, equal to C++.
- Do not add `Drop` for types that C++ leaves with a trivial destructor.

### R4.8 Constructors, initialisation

A constructor is `pub fn new…(…) -> Self` (names §2.2), as the sole function in its own `impl` block (R4.3). It is built exactly like this:

1. After the `//| {` of the constructor: `let mut this = Self { <every field> };` listing **all fields in declaration order**. Each value is, in order of priority: the constructor's mem-initialiser; the field's default member initialiser (translated in place; copy the expression); value-initialisation (`0`, `false`, `Vec::new()`, `Default::default()`, `std::ptr::null_mut()`).
2. The constructor body's statements follow, using `this.field`.
3. At the closing `}`: `this` is the last expression.

Delegating constructors (`: tr_interned_string{ std::string_view{…} }`, `interned-string.h:33`) call the other `new…` and bind it: `let mut this = Self::new__N(…);` and the body continues.

- **`= default` default constructor** (`tr_error() = default;`, `error.h:17`) and the **implicit default constructor** of a class that upstream default-constructs (§2.2): `pub fn new() -> Self { Self {…defaults…} }` (`new()` holds the struct literal), plus a glue `impl Default for X { fn default() -> Self { Self::new() } }` (`Default` delegates to `new()`, never the reverse); the implicit one is emitted at the class's `};` after the struct. Glue impls have no `//|` line of their own and are not deviations.
- **Constructors with no body and no mem-inits** are still emitted.
- **Aggregate/brace initialisation** `auto x = Foo{ a, b };` of a struct without `new()` (no explicit or implicit default constructor, D-047c) is a struct literal `Foo { first_field: a, second_field: b }` in declaration order. Omitted trailing members take their default member initialiser or zero. `Foo{}` or `Foo x = {};` is the all-defaults literal when `Foo` has no `new()`; when it has one, `Foo{}` is `Foo::new()` (D-047c). "Upstream default-constructs" (§2.2) means that some in-scope upstream file writes `Foo{}`, `Foo x;`, `Foo x{}`, `std::vector<Foo>(n)` or `resize`, or a container default-inserts `Foo`. `auto x = size_t{};` is `0usize`; `auto x = std::string{};` is `Vec::new()`; `auto x = std::vector<T>{};` is `Vec::new()`.
- **Copy and move constructors** without a body (`= default`) are not translated as functions: a copyable class derives `Clone` (R4.2.3); copy is `.clone()` (R4.9). `= delete` ones are tagged and ignored. A user-defined copy constructor with a body is `impl Clone for X { fn clone(&self) -> Self { … } }` holding the translated body, at the constructor's position (R4.9 for assignment and move).
- An empty class template whose parameter is unused gets the field `_phantom: std::marker::PhantomData<T>` (glue).
- **`explicit`/converting constructors** are plain `new…`. The implicit conversion at use sites is written as an explicit call. A C++ call that implicitly converts through a converting constructor spells out `X::new…(arg)`.
- **Objects whose `this` is handed out during construction** (`event_new(…, this)` in the member initialiser `timer-ev.cc:165`, `BoundSocket` `session.cc:414`): every constructor of such a class returns `Box<Self>`, built as `let this_ptr: *mut Self = Box::into_raw(Box::new(Self { … }));` (D-046). The field(s) whose initialiser mentions `this` are set to a null/empty placeholder in that literal. Every placeholder assignment and every constructor-body statement goes through `this_ptr` (`(*this_ptr).field`, in one `unsafe` block with one SAFETY note), and the constructor ends with `unsafe { Box::from_raw(this_ptr) }`. No `[gap: this escapes in constructor]` tag is written (§12 Q3).
- `std::make_unique<X>(…)` of such a class is `X::new…(…)` (already a `Box`), never `Box::new(X::new…(…))`.
- **A default member initialiser that refers to another member** (`queue_tail_ = &queue_`, `log.cc`): a placeholder (null) in the struct literal, then the assignment as the first statement after construction (`this.queue_tail_ = &mut this.queue_`), with `Box<Self>` if the object must not move (escape rule above). A mem-initialiser that reads an earlier member reads `this.<member>` after the literal in the same way.
- A member initialiser that throws is not translatable (no exceptions, R4.24).

### R4.9 Copy and move semantics

- **Copy** of a class object: `.clone()` (the type derives `Clone`, R4.2.3). Copy of a `Copy` type is plain assignment. Copy of a `std::string`/`std::vector`: `.clone()`.
- **Pass by value** of a class type is a by-value Rust parameter. A caller that keeps using its variable passes `x.clone()`.
- **`std::move(x)`** on a field or through a reference/pointer (anything Rust cannot move out of): `std::mem::take(&mut x)` (the type has a default value; every class with a default constructor has `Default` glue, R4.8). **`std::move(x)`** on a local variable or by-value parameter: plain `x`. `std::move` on a temporary: drop `std::move`. If rustc reports use-after-move after plain `x`, switch to `std::mem::take(&mut x)` and log a `compile` deviation. `std::forward<T>(x)` is `x`.
- **User-defined copy assignment** with a body is `fn clone_from(&mut self, source: &Self)` in the class's `impl Clone`.
- **User-defined move constructor / move assignment** with a body are inherent methods `new_move(other: &mut Self) -> Self` / `operator_move_assign(&mut self, other: &mut Self)`, called explicitly at the C++ sites that invoke them (`std::move` of an lvalue into a new object or an assignment). Where the invocation is implicit and cannot be spotted, tag `// [gap: implicit move]`.
- **Move-only** classes (`ObserverTag`, `observable.h:26`; `tr_variant`, `variant.h:216`) derive nothing; Rust move is the default.
- `std::swap(a, b)` is `std::mem::swap(&mut a, &mut b)`; `std::exchange(a, v)` is `std::mem::replace(&mut a, v)`.
- **A moved-from C++ object stays usable. A Rust one stays usable only via `take`.** Upstream relies on this in places (`move-assign to ensure the reserve memory is cleared`, `bitfield.h:138`: `flags_ = std::vector<uint8_t>{};` is `self.flags_ = Vec::new();`).
- `const` has no mapping: it is dropped, and `const` locals are non-`mut` `let` bindings.


## 1.3 additions (D-056)

**Item 3 (R4.6): explicit `std::hash` specialisation.** The specialisation becomes a unit struct with `operator_call` translated line by line, plus glue (no `//|`, not a deviation):
```rust
// C++: template<> struct std::hash<T> { size_t operator()(T const& x) const { ... } };
pub struct std__hash__T;
impl std__hash__T {
    pub fn operator_call(&self, x: &T) -> usize { /* line by line */ }
}
impl std::hash::Hash for T {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write_usize(std__hash__T.operator_call(self));
    }
}
```

**Item 8 (R4.1): `char*` buffers.** A `char*` buffer that receives a NUL-terminated C string (e.g. `tr_clientForId`, log.rs:599 in the wave 2 reports) → `*mut c_char`. A byte buffer with a length that is not a C string → `*mut u8`. Decide from the C contract, not from the variable name.

**Item 10 (R4.2): class declared inside a function body.** The struct is a local item emitted right after its `//| };` line, inside the function. Its field lines are tagged as usual and its members go in local `impl` blocks, also inside the function body.

**Item 19 (R4.7): local `unique_ptr` with custom deleter.** Becomes a local guard struct with `Drop`, as for members (R4.7):
```rust
// C++: std::unique_ptr<T, Deleter> p(make(), deleter);
struct PGuard { p: *mut T }
impl Drop for PGuard {
    fn drop(&mut self) {
        // SAFETY: p was returned by make() and is released exactly once, by this guard
        unsafe { /* deleter body */ }
    }
}
let p = PGuard { p: make() };
```

## 1.4 additions (D-064)

**Item 1 (R4.13): `mutable` members.** A `mutable` field is `Cell<T>` (Copy scalars) or `RefCell<T>`; `&self` methods use `get/set/borrow_mut`. Never cast `&self` to `*mut Self` to make a `&mut` (UB). Add a DEV `compile` entry for the wrapper.
```rust
pub struct Bandwidth { used: Cell<u64>, rules: RefCell<Vec<Rule>> }
impl Bandwidth { pub fn note(&self, n: u64) { self.used.set(self.used.get() + n); } }
```

**Item 3 (R4.8): from-box constructor.** A class whose `this` escapes its constructor is used only through its `Box<Self>`. A `shared_ptr` is built from the box (`shim::SharedPtr::from_box`), never by dereferencing it. A base or field of such a class is `Box<Base>`.
```rust
let this: Box<Self> = Self::new(args);
let shared = shim::SharedPtr::from_box(this);   // not (*this)
```

**Item 4 (R4.5, R4.6): generic provided methods.** A generic provided method of an interface trait gets `where Self: Sized`; the trait stays usable as `dyn`, and the method is callable on concrete types only.
```rust
pub trait BufferReader {
    fn data(&self) -> &[u8];
    fn read_into<W: Write>(&self, w: &mut W) where Self: Sized { w.write_all(self.data()).unwrap(); }
}
```

**Item 5 (R4.5): inherited pure virtual.** When a pure virtual is implemented only by a base, the forwarding `impl Trait for Derived` at the class `};` calls the base's method. It is glue (no `//|`, not a deviation).
```rust
impl Watchdir for WatchdirGeneric { fn scan(&mut self) { self.base.scan() } }
```

**Item 6 (R4.5): placement of non-virtual members of a polymorphic base.** A non-virtual member whose body calls a trait method is emitted as `impl dyn X__virtual { … }` at its own position. One that only touches fields uses `base()`.

**Item 15 (R4.13 row 1): move parameters.** A move constructor or assignment takes `other: &mut Self` (R4.9), not `T`; row 1 excepts them.

**Item 20 (R4.5): interface held by value.** A data member of interface type by value is `Box<dyn Trait>`, built in the constructor; no gap tag.
```rust
pub struct TrDht { api: Box<dyn Api> }   // new(): api: Box::new(TrApi::new(..))
```

**Item 23 (R4.2): reference fields.** Every reference field, including `const T&`, is a raw `*mut T`. There is no const variant; the translator changes a `*const` answer to `*mut`.

**Item 27 (R4.6): enum-typed non-type parameter.** `template<E ip>` becomes `const P: U` with `U` the enum's underlying integer; uses write `E(P)`.
```rust
pub struct Lpd<const P: u8>;   // template<tr_address_type ip_protocol>; uses: E(P)
```

**Item 30 (R4.7, R4.14): `shared_ptr` with a deleter.** It is a `shim::SharedPtr<T>` built with the deleter as a closure (R4.7 guard form for the owner).

**Item 32 (R4.2): anonymous union with a declarator.** The member is a named union `<Owner>__<name>`; the field `name` has that type and is initialised from `= {}` in the constructor.
```rust
#[repr(C)] pub union Peer__handle { fd: i32, sock: usize }
pub struct Peer { handle: Peer__handle }   // new(): handle: Peer__handle { fd: 0 }
```

**Item 34 (R4.7): drop order.** Any field read in the destructor body, directly or through a method on `self`, triggers reverse field order plus `// [gap: drop order]`. A destructor that only calls methods of other objects does not.
