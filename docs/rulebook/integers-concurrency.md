# integers-concurrency.md

Rule IDs detailed here: R4.18 R4.19 R4.20. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

### R4.18 Integer conversions and overflow

C++ wraps unsigned arithmetic, truncates on narrowing, converts silently between signed and unsigned, and promotes small types to `int`. Rust panics or refuses. Use exactly these operations. They are mechanical and never depend on whether you think the case can occur.

**Step 1: classify the operand types after C++ promotion.**

- `bool`, `char`, `u8`, `i8`, `u16`, `i16`, enum-with-small-underlying-type values are promoted to `int` (`i32`) before any arithmetic, bit or shift operation. Spell the promotion: `(x as i32)`.
- `u32` stays `u32`. `i32`, `i64`, `u64`, `usize`, `isize` stay.

**Step 2: usual arithmetic conversions** for a binary operation or comparison between two promoted operands of different types: if the types are equal, no change. If both are signed or both unsigned, convert to the wider. If the unsigned type is at least as wide as the signed, convert to the unsigned (this is the dangerous case: `i32` with `u32` is `u32`; `i32` or `i64` with `u64`/`usize` is `u64`/`usize`). Otherwise (signed strictly wider) convert to the signed. Write both operands cast with `as` to that common type, then the operator. A literal adapts to the other operand (R4.19's literal rule) and needs no cast.

**Step 3: pick the operator form by the common type.**

| C++ operation on the common type | Rust |
|---|---|
| `+ - *` on `u32`, `u64`, `usize` | `wrapping_add`, `wrapping_sub`, `wrapping_mul` |
| unary `-x` on unsigned | `x.wrapping_neg()` |
| `++x`, `x++`, `--x`, `x--` on unsigned | `x = x.wrapping_add(1)`, `x = x.wrapping_sub(1)` (for the postfix value used, keep the old value in a temporary) |
| `+= -= *=` on unsigned `x` of type `T` | `x = x.wrapping_add(y as T)`, `wrapping_sub`, `wrapping_mul` (the result modulo 2^bits of `T` equals C++'s compute-in-common-type-then-convert) |
| `+ - *`, unary `-`, `++`, `--` on signed `i32`, `i64`, `isize` | plain `+ - *`, `-x`, `x += 1` (signed overflow is undefined upstream: Rust panics in debug, which is the desired detection) |
| `/` and `%` | plain `/`, `%` (division by zero and `MIN / -1` are undefined upstream: Rust panics) |
| `<<` on a promoted type | `x << n` (n is any integer type; shifting bits out is fine in Rust; shift amount at or above the bit width is undefined upstream and panics in debug) |
| `>>` on an unsigned type | `x >> n` |
| `>>` on a signed type | `x >> n` (arithmetic shift in both) |
| `&`, `\|`, `^` | `&`, `\|`, `^` |
| `~x` | `!x` |
| `== != < > <= >=` | same, after the common-type cast |
| `&&`, `\|\|`, `!` | same on booleans |

**Narrow types** (`u8`, `u16`, `i8`, `i16`): compute in `i32` (Step 1), then convert the result back with `as` on assignment:

- `val <<= i;` where `val: u8` (`bitfield.cc:105`) is `val = ((val as i32) << i) as u8;`
- `val >>= i;` (`bitfield.cc:107`) is `val = ((val as i32) >> i) as u8;`
- `byte ^= 0x80 >> (nth & 7U);` (`bitfield.cc:349`) is `byte = ((byte as i32) ^ (0x80i32 >> (nth & 7))) as u8;`
- `array[n - 1] = Val << shift;` with `uint8_t constexpr Val = 0xFF;` and `uint32_t shift` (`bitfield.cc:48`) is `array[n.wrapping_sub(1)] = ((Val as i32) << shift) as u8;` (here `array` is a `*mut u8`, so the store is `*array.add(n.wrapping_sub(1)) = …` inside `unsafe`).

**Step 4: conversions** (`static_cast<T>(x)`, C-style casts, implicit conversions in assignment, argument passing, initialisation, `return`, and the usual conversion in a condition):

- Integer to integer, `bool`/`char` to integer, enum to integer, integer to enum (underlying value): always `x as T`. Rust's `as` truncates and sign-extends exactly as C++ does for the targets used.
- Integer to `float`/`double`: `x as f32` / `x as f64`.
- `float`/`double` to integer: `x as T` (Rust saturates and maps NaN to 0; C++ is undefined when out of range, so this is a defined subset).
- Between `float` and `double`: `as`.
- **Write the cast at every place where the two types differ, including implicit widening** (`size_t const n = getBytesNeededSafe(bit_count);` needs none because the types match; `uint32_t const shift = ((~bit_count) + 1) & 7U;` at `bitfield.cc:47` is `let shift: u32 = (((!bit_count).wrapping_add(1)) & 7) as u32;`).
- `bool` from integer in a condition: `x != 0`. Integer from `bool`: `b as usize`.
- Arguments: cast to the parameter type when the argument expression's type differs.
- Index expressions `v[i]`: `v[i as usize]` unless `i` is already `usize`.
- `std::size(c)` and similar `size_t` results keep `usize`.
- `std::numeric_limits<T>::max()`/`min()`/`lowest()` are `T::MAX`/`T::MIN`/`f64::MIN`; for a newtype `E(pub U)`, `numeric_limits<E>::max()` is `E(U::MAX)` and `min()` is `E(U::MIN)`.
- `sizeof` results are `usize`.

**Literals:** a literal takes the type of the other operand or the declared type (Rust infers). Write a suffix only when there is nothing to infer from: `U`/`u` → `u32`, `UL`/`ULL` → `u64`, `L`/`LL` → `i64`, none → `i32`, `f` → `f32`, none with a dot → `f64`. `7U` against a `size_t` operand is plain `7`.

**Examples, line by line** (`bitfield.cc`):

| C++ | Rust |
|---|---|
| `size_t const last_byte = (end - 1) >> 3U;` (line 85) | `let last_byte: usize = (end.wrapping_sub(1)) >> 3;` |
| `i = (begin - end) & 7U;` (line 106; `begin`, `end`, `i` are `size_t`) | `i = (begin.wrapping_sub(end)) & 7;` |
| `return (bit_count >> 3) + ((bit_count & 7) != 0 ? 1 : 0);` (line 24) | `return (bit_count >> 3).wrapping_add(if (bit_count & 7) != 0 { 1 } else { 0 });` |
| `return ((bit_count + 7) >> 3);` (line 31) | `return (bit_count.wrapping_add(7)) >> 3;` |
| `ret += doPopcount(*flags);` with `ret: size_t`, `doPopcount: uint32_t` (line 63) | `ret = ret.wrapping_add(doPopcount(*flags) as usize);` |
| `static_cast<float>(count()) / size()` (`bitfield.h:112`) | `(self.count() as f32) / (self.size() as f32)` |

Wrapping on index arithmetic (`n - 1`) is deliberate: it keeps C++ semantics; an out-of-bounds index afterwards panics.

### R4.19 Mutexes, atomics, threads, chrono

| C++ | Rust |
|---|---|
| `std::mutex m;` | `shim::Mutex` (field); `auto lock = std::unique_lock(m);` / `std::lock_guard{ m }` / `std::scoped_lock{ m }` is `let lock = m.lock();` (a guard; released at the end of the block; poison ignored) |
| `std::recursive_mutex m;` (`session.h:1403`, `log.cc:65`) | `shim::RecursiveMutex`; `std::unique_lock(session_mutex_)` (`session.h:618`) is `self.session_mutex_.lock()`, returning `shim::RecursiveGuard` |
| `std::unique_lock<std::recursive_mutex>` as a return type (`transmission.h:163`, `session.cc:464`) | `shim::RecursiveGuard` |
| `std::shared_mutex` + `std::shared_lock` / `std::scoped_lock` on it (`ip-cache.h:130,164`) | `shim::SharedMutex`; `std::shared_lock{ m }` is `m.lock_shared()`; `std::scoped_lock{ m }` (exclusive) is `m.lock()`; `std::scoped_lock{ m1, m2 }` is `shim::lock_all(&m1, &m2)` |
| `std::condition_variable cv; cv.wait(lock, pred)`, `wait_for`, `notify_one`, `notify_all` | `shim::Condvar` with `cv.wait(&mut lock, pred)`, `cv.wait_for(&mut lock, dur, pred)`, `cv.notify_one()`, `cv.notify_all()` |
| `std::atomic<T>` (`peer-msgs.h:177`, `verify.h:102`) | `AtomicBool`/`AtomicUsize`/`AtomicU64`… with `Ordering::SeqCst` on every operation. `x.load()` is `x.load(SeqCst)`, `x.store(v)`, `x.fetch_add`, `++x` is `x.fetch_add(1, SeqCst)` |
| `std::thread` | `std::thread` (`std::thread::spawn` with the closure; `join()` is `join().unwrap()`) |
| `std::thread::id`, `std::this_thread::get_id()` | `std::thread::ThreadId`, `std::thread::current().id()` |
| `std::this_thread::sleep_for(d)` | `std::thread::sleep(Duration::from_millis(d.count() as u64))` via `shim::sleep_for(d)` |
| `std::promise<void>` / `std::future<void>` (`session.h:1245`) | `shim::Promise<()>` / `shim::Future<()>` (mpsc based) |
| `std::once_flag`, `std::call_once` | R4.17 |
| A lambda or object that crosses to another thread and captures raw pointers | wrap the captures in `shim::AssertSend(…)`; SAFETY: "same as upstream: the pointee outlives the thread / is guarded by <mutex>" |

**chrono.** `std::chrono::duration` types are the shim's `seconds`, `milliseconds`, `microseconds`, `nanoseconds`, `minutes`, `hours` (`#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)] pub struct milliseconds(pub i64)`). `d.count()` is `d.count()`. Literals: `100ms` is `milliseconds(100)`, `1s` is `seconds(1)`, `10ms` in `std::this_thread::sleep_for(10ms)` (`test-fixtures.h:89`) is `milliseconds(10)`. `std::chrono::seconds{ 45 }` (`announcer-common.h:180`) is `seconds(45)`. `duration_cast<To>(d)` is `shim::duration_cast::<To>(d)`. Implicit lossless widening conversions (`seconds` to `milliseconds` argument) are spelled `milliseconds::from(d)`. `std::chrono::system_clock::now()`, `steady_clock::now()` are `shim::system_clock::now()`, `shim::steady_clock::now()` returning `shim::time_point<Clock>` with `time_since_epoch()`, `+`/`-` by durations, comparison. `time_t` is `i64`; `time(nullptr)` is `shim::time_now()`. `std::chrono::duration<double>` and other non-integer periods are `// [gap: chrono duration<double>]`.

### R4.20 `constexpr`, `static_assert`, `TR_CONSTEXPR*`

- `constexpr` on a **variable**: `const` (module level or associated) when the initialiser is a const expression that Rust can evaluate; otherwise `static … Global<T>` (R4.17); local `constexpr` variables are `const` items inside the function, or `let` when the initialiser calls a non-const function.
- `constexpr` on a **function**, member or lambda: plain `fn`/closure, except a function called from a `static_assert` or from a `const` initialiser: that is written `const fn` when Rust accepts it (rule-mandated, no deviation). Otherwise do not write `const fn`; a later `compile` deviation converts a function only when a const context requires it (log it).
- `TR_CONSTEXPR20`, `TR_CONSTEXPR23` (`tr-macros.h:12-24`): dropped. The macro definitions are tagged `[no-equivalent: C++ language-version macro]`. A use as a specifier (`[[nodiscard]] TR_CONSTEXPR20 bool test(size_t bit) const`, `bitfield.h:76`) is simply ignored.
- `static_assert(cond, msg)` / `static_assert(cond)` (`handshake.h:122`, `tr-popcount.h:30`): `const _: () = assert!(cond, msg);` if `cond` is evaluable in Rust const context (arithmetic on constants, `size_of`, calls to a `const fn` as above). Only if `const fn` is impossible (inside templates, non-const callees, type traits), tag `[no-equivalent: static_assert]`.
- `consteval`, `constinit`: treated as `constexpr`.
- Functions used in a `static_assert` must be `const fn` (`quarks_are_sorted`, `quark.h`).

## 1.4 additions (D-064)

**Item 14 (R4.18): enumerator values on a narrow newtype.** The enum form applies (R4.23), not `i32` arithmetic.
```rust
pub const B: Kind = Kind(Kind::A.0 + 1);   // enum A = 0, B (implicit +1)
```

**Item 19 (R4.18): `numeric_limits<E>::max()` of a newtype.** For `E(pub U)`, `numeric_limits<E>::max()` is `E(U::MAX)` and `min()` is `E(U::MIN)`. Line 52 is corrected accordingly.
```rust
let prio = tr_priority_t(i8::MAX);     // numeric_limits<tr_priority_t>::max()
```

**Item 25 (R4.19): concurrency shim names.** `condition_variable_any` → `shim::CondvarAny`; a mutex locked or unlocked by C callbacks uses `Mutex::lock_raw`/`unlock_raw`/`try_lock_raw`; `packaged_task` → `shim::Promise` plus a spawned thread. Gap tags at those sites are replaced by the mapped form once the shim provides them.

**Item 33 (R4.19): default-constructed handles.** A default-constructed `std::thread` or `thread::id` member is `Option<…>` (`None` = default). The wrapper is a DEV `compile` entry.
```rust
pub struct Session { thread: Option<std::thread::JoinHandle<()>>, thread_id: Option<std::thread::ThreadId> }
```

**Item 38 (R4.19): thread body.** The thread body receives `*mut Self`, or a `shim::AssertSend` wrapper of it, never `&mut Self`; it makes no `&mut` to the whole object. Shared fields sit behind `shim::Mutex` or atomics. The spawner writes its fields before `spawn`.
```rust
self.started = true;                                  // fields written before spawn
let p = shim::AssertSend(self as *mut Self);
std::thread::spawn(move || { let p = p; unsafe { Web::curl_thread(p.0) } });   // SAFETY: Web outlives the thread (joined in Drop)
```
