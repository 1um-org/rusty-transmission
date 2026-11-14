# strings-containers.md

Rule IDs detailed here: R4.15. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

### R4.15 Strings and containers

**Strings are bytes.** Transmission strings may hold non-UTF-8 (see `tests/libtransmission/assets/bad-utf8-path.torrent` and `tr_strv_replace_invalid`, `utils.h:197`).

| C++ | Rust |
|---|---|
| `std::string` | `Vec<u8>` |
| `std::string_view` | `&[u8]` (field: `&'static [u8]` only when upstream stores a view of static or process-lifetime data; otherwise `*const [u8]`, tagged `// [gap: stored string_view]`) |
| `std::string const&`, `std::string_view const&` | `&Vec<u8>` / `&[u8]` |
| `std::span<T>` / `std::span<T const>` | `&mut [T]` / `&[T]` |
| `char const*` (C string) | `*const c_char`; literal `"x"` is `c"x".as_ptr()` |
| `"literal"` (as `char const[]` in an expression) | `b"literal"` (type `&[u8; N]`, which coerces to `&[u8]`) |
| `"literal"sv`, `"literal"s` | `sv!("literal")` (a `&'static [u8]`) / `b"literal".to_vec()`. `sv!` is const-evaluable (it expands to `"…".as_bytes()`), so it is also used in `const`/`static` tables. |
| `std::string_view{ "literal" }` | `b"literal"` (the literal row wins over the C-string row below) |
| `std::string_view{ptr, len}`, `assign(p, p + n)`, any slice from a pointer-and-length pair | `shim::slice_from_raw_parts(ptr, len)` / `slice_from_raw_parts_mut` (null-safe: an empty slice when `len == 0`); never `std::slice::from_raw_parts` directly |
| stored or returned `std::string_view` that points into a caller buffer | `*const [u8]` (no `'static` lies) |
| `std::string_view{c_str}` (not a literal) | `shim::cstr_to_sv(ptr)` (`unsafe`; SAFETY: NUL-terminated) |
| `s.c_str()` / `s.data()` | `shim::c_str(&s)` (copies and appends NUL; the returned guard must outlive the use) / `s.as_ptr()` |
| `s.size()`, `std::size(s)`, `s.empty()`, `std::empty(s)` | `s.len()`, `s.len()`, `s.is_empty()`, `s.is_empty()` |
| `s[i]`, `s.at(i)` | `s[i as usize]` (panics on OOB, §4.24) |
| `s.assign(sv)` / `s = sv` | `s = sv.to_vec()` |
| `s += sv`, `s.append(sv)`, `s.push_back(c)` | `s.extend_from_slice(sv)`, same, `s.push(c)` |
| `s.insert(std::begin(s), std::begin(p), std::end(p))` (`error.h:64`) | `s.splice(0..0, p.iter().copied()).for_each(drop);` |
| `s.substr(pos, n)`, `sv.substr(…)` | `sv[pos..pos + n]` with C++ clamping spelled by the code (`std::min`) |
| `sv.find(x)`, `sv.starts_with`, `sv.ends_with`, `sv.remove_prefix(n)` | `shim::sv_find`, `shim::sv_starts_with`, `shim::sv_ends_with`, `sv = &sv[n..]` |
| `sv == other` | `sv == other` (`[u8]` equality); against a literal `sv == b"x"[..]` |
| `std::string::npos`, `SIZE_MAX` | `usize::MAX` |
| string concatenation `a + b` | `[a, b].concat()` |
| `std::to_string(n)` | `n.to_string().into_bytes()` |
| `std::wstring`, `std::wstring_view`, `wchar_t` | not translated (Windows only); the declarations are inactive-platform lines (R4.27) |

**Containers.** Iterators into `Vec`, arrays and `VecDeque` are `usize` positions with `end()` equal to `len()`. Iterators into maps and sets are expressed with the key and the map operations below.

| C++ | Rust |
|---|---|
| `std::vector<T>` | `Vec<T>` |
| `v.push_back(x)`, `v.emplace_back(a, b)` | `v.push(x)`, `v.push(T::new…(a, b))` |
| `v.back()`, `v.front()`, `v.pop_back()` | `v.last().unwrap()` / `v.last_mut().unwrap()`, `v.first().unwrap()`, `v.pop()` |
| `v[i]`, `v.at(i)`, `v.size()`, `v.empty()`, `v.clear()`, `v.reserve(n)`, `v.resize(n)`, `v.resize(n, x)` | `v[i as usize]`, same, `v.len()`, `v.is_empty()`, `v.clear()`, `v.reserve(n)`, `v.resize(n, Default::default())`, `v.resize(n, x)` |
| `std::data(v)` / `v.data()` | `v.as_ptr()` (`as_mut_ptr()` when mutated) |
| `v.erase(it)`, `v.erase(first, last)`, `v.insert(it, x)` | `v.remove(it)`, `v.drain(first..last)`, `v.insert(it, x)` |
| `std::array<T, N>` | `[T; N]` (`std::size(a)` is `a.len()`; `a.fill(x)`; `std::data(a)` is `a.as_ptr()`) |
| `std::deque<T>` | `std::collections::VecDeque<T>` |
| `std::list<T>` | `std::collections::LinkedList<T>` |
| `std::ostringstream`, `std::stringstream` | `Vec<u8>` written with `bwrite!` (§5.1) |
| `std::map<K, V[, Cmp]>` | `BTreeMap<K, V>` (a non-default `Cmp` such as `std::less<>` on transparent keys is the default; `std::greater<>` wraps keys in `std::cmp::Reverse`) |
| `std::set<K[, Cmp]>` | `BTreeSet<K>` |
| `std::unordered_map<K, V>` / `std::unordered_set<K>` | `HashMap<K, V>` / `HashSet<K>` (iteration order is unspecified in both; code relying on it gets `// [gap: unordered iteration order]`) |
| `m.find(k)`, `it != m.end()` | `m.get(&k)` is `Some`; `m.find(k) == m.end()` is `m.get(&k).is_none()`. `it->first`, `it->second` are the tuple parts of `m.get_key_value(&k)`. |
| `m[k]` | `m.entry(k).or_default()` (mutable) / `m[&k]` (read of known key) |
| `m.insert({k, v})`, `m.emplace(k, v)`, `m.try_emplace(k, args)` (`announcer.cc:170`) | `m.insert(k, v)` returning the old value; `try_emplace` is `match m.entry(k) { Vacant(e) => { e.insert(v); true } Occupied(_) => false }` |
| `m.insert_or_assign(k, v)` (`move-test.cc:42`) | `m.insert(k, v);` |
| `m.erase(k)`, `m.size()`, `m.empty()`, `m.clear()`, `m.count(k)`, `m.contains(k)` | `m.remove(&k)`, `m.len()`, `m.is_empty()`, `m.clear()`, `m.contains_key(&k) as usize`, `m.contains_key(&k)` |
| `std::find(b, e, x)` | `v.iter().position(\|e\| *e == x).unwrap_or(v.len())` |
| `std::find_if(b, e, f)` | `v.iter().position(f).unwrap_or(v.len())` |
| `std::remove_if` + `erase` idiom | `v.retain(\|e\| !f(e))` |
| `std::sort(b, e)`, `std::sort(b, e, cmp)` | `v.sort_by(\|a, b\| …)` with `Ordering` built from `cmp` (`cmp(a, b)` true is `Less`, else false-and-reverse-false is `Equal`/`Greater`); C++ `std::sort` is unstable, so Rust uses `sort_unstable_by` |
| `std::stable_sort` | `sort_by` |
| `std::lower_bound` / `std::upper_bound` / `std::binary_search` | `v.partition_point(\|e\| …)` positions; `binary_search` is `partition_point` plus equality check |
| `std::min`, `std::max` | integers: `std::cmp::min`, `std::cmp::max`; floats: `if b < a { b } else { a }` / `if a < b { b } else { a }` (C++ semantics for NaN and ties) |
| `std::fill_n(p, n, x)` (`bitfield.cc:42`) | `unsafe { for i in 0..n { *p.add(i) = x; } }` (the `for` over a range is permitted here, see the note under the table) |
| `std::copy(b, e, out)`, `std::copy_n` | `ptr::copy_nonoverlapping` for pointers, `extend_from_slice`/index loop for `Vec` |
| `std::accumulate`, `std::any_of`, `std::all_of`, `std::count_if`, `std::equal` | `.iter().fold(…)`, `.iter().any(…)`, `.iter().all(…)`, `.iter().filter(…).count()`, slice `==` |
| `std::count(b, e, x)` | `c.iter().filter(\|e\| **e == x).count()` |
| `std::begin(c)`, `std::end(c)` | `0` and `c.len()` for sequence iterators |
| `std::transform(b, e, out, f)` | `for i in b..e { out[i - b] = f(&v[i]); }` (index loop) |
| `std::copy_if(b, e, out, f)` | `out.extend(v[b..e].iter().filter(\|e\| f(e)).cloned())` |
| `std::for_each(b, e, f)` | `v[b..e].iter().for_each(f)` |
| `std::find_first_of(b, e, fb, fe)` | `v[b..e].iter().position(\|e\| s[fb..fe].contains(e)).map_or(e, \|i\| b + i)` |
| `std::find_if_not(b, e, f)` | `v[b..e].iter().position(\|e\| !f(e)).map_or(e, \|i\| b + i)` |
| `std::unique(b, e)` | `v.dedup()` (then the new end is `v.len()`) |
| `sv.rfind(x)` | `sv.iter().rposition(\|c\| *c == x)` (`usize::MAX` when `None`) |
| `memcmp`, `memcpy`, `strlen` | `libc::memcmp`, `libc::memcpy`, `libc::strlen` |
| `std::from_chars` (integers) | `shim::from_chars_int` (replaced std library, deviation) |
| `std::locale` | `shim::locale` |
| `<random>` (`std::mt19937`, `std::random_device`, `std::uniform_int_distribution`) | `shim::random::{mt19937, random_device, uniform_int_distribution}` with libstdc++ algorithms (deviation `replaced-library`) |
| `small::*` | §5.2 |
| `std::iota(b, e, v)` | loop assigning `v`, `v+1`, … (wrapping for unsigned) |
| `std::fill(b, e, x)` / `v.assign(n, x)` | `.fill(x)` / `v.clear(); v.resize(n, x)` |
| `std::min_element` / `std::max_element` | index loop keeping the first minimum / maximum (C++ tie rule: first) |
| `std::distance(a, b)` | index difference `b - a` as `isize` |
| `std::equal_range` / `std::lower_bound` / `std::upper_bound` on sorted ranges | `partition_point` with the C++ comparator: `lower_bound` `\|e\| comp(e, value)`, `upper_bound` `\|e\| !comp(value, e)`; `equal_range` gives both |
| `std::search` | window search returning the first match index, or `len` when none |
| `std::advance(it, n)` | index `+= n` |
| `sv.find_first_of`, `sv.find_first_not_of`, `sv.find_last_of`, `sv.find_last_not_of` | `shim::sv_find_first_of`, `sv_find_first_not_of`, `sv_find_last_of`, `sv_find_last_not_of` (return `usize`, `npos` is `usize::MAX`; §11) |
| `sv.remove_suffix(n)` | `sv = &sv[..sv.len() - n]` |
| `std::string(n, ch)` | `vec![ch; n]` |
| `rbegin()` / `rend()` iteration | `.iter().rev()` |
| `set.reserve(n)` on a `BTreeSet` | no Rust, tagged `[no-equivalent: BTreeSet has no capacity]` |
| initializer-list `insert({a, b})` | one `insert` per element, in order |
| any algorithm or container call not listed | `// [gap: stl <name>]` |

(The `for` loop spelled by the `fill_n` row is the one place where a plain `for i in 0..n` is allowed instead of R4.10's `while`: it is a mapping of a library call, not of a C++ loop.)


## 1.3 additions (D-056)

**Item 2 (R4.6/R4.15): output iterators.** A template parameter used as an output iterator (`OutputIt`, back-insert iterator) becomes a generic `<O: shim::OutputIt<T>>`. Each algorithm returns the advanced iterator. Raw `T*` destinations implement `OutputIt` by advancing the pointer.
```rust
// C++: std::copy(first, last, out);  std::transform(first, last, out, f);
let out = shim::copy(slice, out);
let out = shim::transform(slice, out, f);
// C++: std::copy_n(src, n, out);  std::back_inserter(c)
let out = shim::copy_n(src, n, out);
let ins = shim::back_inserter(&mut c);
```

**Item 7 (R4.15): free std functions on translated classes.** `std::begin/end/size/empty/data(x)` on a translated class call its members (`x.begin()`, `x.end()`, `x.size()`, `x.empty()`, `x.data()`). `std::equal` over two translated ranges → `a.iter().eq(b.iter())`. No output change (already done).

**Item 9 (R4.15): literals and copies.** Adjacent literals become one literal on the statement's Rust line: `"a" "b"` → `b"ab"` (or `sv!("ab")`). A `"…"sv` literal containing `\xNN` ≥ 0x80 → byte literal `b"…"` with the same escapes (`&[u8]`). `std::copy` into a `std::array` → `arr[i..j].copy_from_slice(src)`. In tests, remove the `[gap: adjacent string literal concatenation]` tags.

**Item 14 (R4.15): position from `find()`.** `iter->first` / `iter->second` on a translated map's `find()` result → `m.entry_at(iter).0` / `.1`; `entry_at_mut` where the entry is mutated. Both are container glue on `tr_variant::Map`, added once in `variant.rs`, not per call site.

**Item 16 (R4.15): algorithms and functions.**
- `std::none_of(f)` → `!iter().any(f)`; `std::any_of` → `iter().any(f)`; `std::all_of` → `iter().all(f)`.
- `s.replace(pos, n, t)` → `s.splice(pos..pos + n, t.iter().copied())`.
- `std::clamp(v, lo, hi)` → `if v < lo { lo } else if hi < v { hi } else { v }` (C++ order, so ties and NaN match).
- `std::log2` → `f64::log2`; `std::lround(x)` → `x.round() as i64`.
- `std::async(std::launch::async, f)` → `shim::async_launch(f)`, returning `shim::AsyncFuture<T>` (D-058; `std::thread::spawn` is not used, because a dropped `JoinHandle` detaches where a C++ future blocks). `.get()` → `.get()`: it joins and returns the value. `Drop` of an unjoined `AsyncFuture` joins the task, as the C++ future's destructor does, so the task cannot outlive what it borrows. The form is the same for any `std::async(std::launch::async, f)`.
- `std::initializer_list<T>` parameter → `&[T]`.

## 1.4 additions (D-064)

**Item 9 (R4.15): static member taking an iterator.** The static member takes the container too; callers pass `self`. The iterator is the `usize` position.
```rust
impl Cache { fn block_at(c: &Cache, it: usize) -> u32 { c.blocks[it] } }
let b = Cache::block_at(self, i);
```

**Item 10 (R4.15): stored `string_view`.** A stored `string_view` that refers to a literal or static is `&'static [u8]`. Otherwise it is `*const [u8]`, read as `unsafe { &*p }` with one SAFETY line per function. The gap tag is not used.
```rust
static NAME: &[u8] = b"text";
let s: &[u8] = unsafe { &*self.sv };   // SAFETY: the buffer outlives the object, as upstream
```

**Item 17 (R4.15): mapped constructs.** `find`, `lower_bound`, `equal_range`, `remove_if`, sort with a bool comparator and `std::list` (→ `LinkedList`) use their mapped forms. Gap tags on them are removed.

**Item 28 (R4.15): literal into a generic parameter.** A literal passed to a generic `T` whose `std::size` is taken keeps its NUL. A generic contiguous-container parameter is `T: AsRef<[u8]>`.
```rust
fn check<T: AsRef<[u8]>>(t: T) -> usize { t.as_ref().len() }
check(b"Hello!\0");   // 7 bytes, as std::size
```

**Item 31 (R4.15): container operations.** `map.emplace(k, v)` does not overwrite an existing key. `std::stack` is a `Vec` (`push`, `pop`, `last`). `erase(iterator)` reads the key first and calls `remove(&key)`.
```rust
if !m.contains_key(&k) { m.insert(k, v); }   // emplace
let mut st: Vec<T> = Vec::new(); st.push(x); let top = st.last();
let key = it.key.clone(); m.remove(&key);    // erase(it)
```
