use crate::*;
//@ upstream: libtransmission/tr-strbuf.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::B;
use std::fmt;
use std::ffi::CStr;
//|
//| /**
//|  * A memory buffer which uses a builtin array of N bytes, using heap
//|  * memory only if its string gets too big. Its main use case is building
//|  * temporary strings in stack memory.
//|  *
//|  * It is a convenience wrapper around `fmt::basic_memory_buffer`.
//|  */
//| template<typename Char, size_t N>
//| class tr_strbuf
//| {
//| private:
// [no-equivalent: access specifier]
//|     fmt::basic_memory_buffer<Char, N> buffer_;
// [no-equivalent: field; see struct tr_strbuf below]
//|
//| public:
// [no-equivalent: access specifier]
//|     using value_type = Char;
// [rewritten: RW-01] no Char parameter: `tr_strbuf<char, N>` is the only upstream instantiation, the element type is u8
//|     using const_reference = Char const&;
// [rewritten: RW-01] as value_type: the element type is u8
//|
//|     tr_strbuf()
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn new() -> Self {
        let mut this = Self { buf: Vec::new() };
//|         ensure_sz();
        // [rewritten: RW-01] the invariant buf == content ++ [0] starts here: the NUL is stored inside the Vec.
        this.grow_to(1);
        this.buf.push(0);
//|     }
        this
    }
}
//|
//|     tr_strbuf(tr_strbuf const& other)
//|     {
impl<const N: usize> Clone for tr_strbuf<N> {
    fn clone(&self) -> Self {
//|         if (this != &other)
//|         {
        // [rewritten: RW-01] a new object is never `other`: the self-check has no Rust counterpart.
//|             assign(other.sv());
        return Self::from_parts(&[self]);
//|         }
//|     }
    }
//|
//|     tr_strbuf& operator=(tr_strbuf const& other)
//|     {
//|         if (this != &other)
//|         {
//|             assign(other.sv());
//|         }
//|
//|         return *this;
//|     }
    // [rewritten: RW-01] copy assignment is Clone::clone_from's default (clone, then move); `x.clone_from(&x)` cannot be written in Rust.
}
//|
//|     tr_strbuf(tr_strbuf&& other) noexcept
//|         : buffer_{ std::move(other.buffer_) }
//|     {
impl<const N: usize> tr_strbuf<N> {
    // [upstream-bug: UB-tr_strbuf-001]
    pub fn new_move(other: &mut Self) -> Self {
//|         ensure_sz();
        // [deviation: tr_strbuf.021] UB-tr_strbuf-001 fix: the moved-from buffer is left as new(): empty and NUL-terminated (std::mem::take).
        return std::mem::take(other);
//|     }
    }
}
//|
//|     ~tr_strbuf() = default;
// [no-equivalent: destructor is implicit]
//|
//|     tr_strbuf& operator=(tr_strbuf&& other) noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn operator_move_assign(&mut self, other: &mut Self) {
//|         buffer_ = std::move(other.buffer_);
        // [upstream-bug: UB-tr_strbuf-001]
//|         ensure_sz();
        // [deviation: tr_strbuf.022] UB-tr_strbuf-001 fix: the moved-from buffer is left as new(): empty and NUL-terminated (std::mem::take).
        *self = std::mem::take(other);
//|         return *this;
        // [no-equivalent: return *this; operator_move_assign returns ()]
//|     }
    }
}
//|
//|     template<typename... Args>
//|     explicit tr_strbuf(Args const&... args)
//|     {
impl<const N: usize> tr_strbuf<N> {
    // [deviation: tr_strbuf.024] the variadic constructor takes its parts as one slice of byte slices.
    pub fn from_parts(parts: &[&[u8]]) -> Self {
        let mut this = Self::new();
//|         append(args...);
        this.append_all(parts);
//|     }
        this
    }
}
//|
//|     [[nodiscard]] constexpr auto begin() noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn begin(&mut self) -> usize {
//|         return buffer_.begin();
        // [deviation: tr_strbuf.001]
        return 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto end() noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn end(&mut self) -> usize {
//|         return buffer_.end();
        // [deviation: tr_strbuf.002]
        return self.size();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto begin() const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn begin__2(&self) -> usize {
//|         return buffer_.begin();
        // [deviation: tr_strbuf.003]
        return 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto end() const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn end__2(&self) -> usize {
//|         return buffer_.end();
        // [deviation: tr_strbuf.004]
        return self.size();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Char& at(size_t pos) noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    // [upstream-bug: UB-tr_strbuf-002]
    pub fn at(&mut self, pos: usize) -> &mut u8 {
//|         return buffer_[pos];
        // [deviation: tr_strbuf.005]
        // pos == size() is the NUL slot stored inside buf; upstream indexes the fmt buffer unchecked.
        assert!(pos <= self.size());
        return &mut self.buf[pos];
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Char at(size_t pos) const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn at__2(&self, pos: usize) -> u8 {
//|         return buffer_[pos];
        // [deviation: tr_strbuf.006]
        // pos == size() is the NUL slot stored inside buf; upstream indexes the fmt buffer unchecked.
        assert!(pos <= self.size());
        return self.buf[pos];
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Char& operator[](size_t pos) noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn operator_index(&mut self, pos: usize) -> &mut u8 {
//|         return buffer_[pos];
        // [deviation: tr_strbuf.007]
        // pos == size() is the NUL slot stored inside buf; upstream indexes the fmt buffer unchecked.
        assert!(pos <= self.size());
        return &mut self.buf[pos];
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Char operator[](size_t pos) const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn operator_index__2(&self, pos: usize) -> u8 {
//|         return buffer_[pos];
        // [deviation: tr_strbuf.008]
        // pos == size() is the NUL slot stored inside buf; upstream indexes the fmt buffer unchecked.
        assert!(pos <= self.size());
        return self.buf[pos];
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto size() const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn size(&self) -> usize {
//|         return buffer_.size();
        // [deviation: tr_strbuf.009]
        return self.buf.len() - 1;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool empty() const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn empty(&self) -> bool {
//|         return size() == 0;
        return self.size() == 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto* data() noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn data(&mut self) -> *mut u8 {
//|         return buffer_.data();
        // [deviation: tr_strbuf.010]
        return self.buf.as_mut_ptr();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const* data() const noexcept
//|     {
//|         return buffer_.data();
//|     }
// [rewritten: RW-01] the const raw pointer is c_str().as_ptr() (covers the NUL) or sv().as_ptr()
//|
//|     [[nodiscard]] constexpr auto const* c_str() const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn c_str(&self) -> &CStr {
//|         return data();
        // [deviation: tr_strbuf.023] the NUL is stored inside buf, so the C view is safe std code over owned bytes: it
        // ends at the first NUL, as a C reader of upstream's pointer sees it. Only a terminator overwritten through
        // at(size()) or data() leaves no NUL in buf; that reads as "" instead of running past the buffer.
        return CStr::from_bytes_until_nul(&self.buf).unwrap_or_default();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto sv() const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn sv(&self) -> &[u8] {
//|         return std::basic_string_view<Char>{ data(), size() };
        return &self.buf[..self.size()];
//|     }
    }
}
//|
//|     template<typename ContiguousRange>
//|     [[nodiscard]] constexpr bool operator==(ContiguousRange const& x) const noexcept
//|     {
//|         return sv() == x;
//|     }
// [rewritten: RW-01] callers write `x.sv() == y`
//|
//|     ///
//|
//|     [[nodiscard]] constexpr bool ends_with(Char const& x) const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn ends_with(&self, x: &u8) -> bool {
//|         auto const n = size();
        let n = self.size();
//|         return n != 0 && data()[n - 1] == x;
        return n != 0 && self.buf[n - 1] == *x;
//|     }
    }
}
//|
//|     template<typename ContiguousRange>
//|     [[nodiscard]] constexpr bool ends_with(ContiguousRange const& x) const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn ends_with__2<ContiguousRange: AsRef<[u8]>>(&self, x: &ContiguousRange) -> bool {
//|         auto const x_len = std::size(x);
        let x_len = x.as_ref().len();
//|         auto const len = size();
        let len = self.size();
//|         return len >= x_len && this->sv().substr(len - x_len) == x;
        return len >= x_len && &self.sv()[len - x_len..] == x.as_ref();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool ends_with(Char const* x) const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn ends_with__3(&self, x: &CStr) -> bool {
//|         return x != nullptr && ends_with(std::basic_string_view<Char>(x));
        return self.ends_with__2(&x.to_bytes());
//|     }
    }
}
//|
//|     ///
//|
//|     [[nodiscard]] constexpr bool starts_with(Char const& x) const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn starts_with(&self, x: &u8) -> bool {
//|         return !empty() && *data() == x;
        return !self.empty() && self.buf[0] == *x;
//|     }
    }
}
//|
//|     template<typename ContiguousRange>
//|     [[nodiscard]] constexpr bool starts_with(ContiguousRange const& x) const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn starts_with__2<ContiguousRange: AsRef<[u8]>>(&self, x: &ContiguousRange) -> bool {
//|         auto const x_len = std::size(x);
        let x_len = x.as_ref().len();
//|         return size() >= x_len && this->sv().substr(0, x_len) == x;
        return self.size() >= x_len && &self.sv()[0..x_len] == x.as_ref();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool starts_with(Char const* x) const noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn starts_with__3(&self, x: &CStr) -> bool {
//|         return x != nullptr && starts_with(std::basic_string_view<Char>(x));
        return self.starts_with__2(&x.to_bytes());
//|     }
    }
}
//|
//|     ///
//|
//|     void clear()
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn clear(&mut self) {
//|         buffer_.clear();
        // [deviation: tr_strbuf.012]
        self.buf.clear();
//|         ensure_sz();
        self.buf.push(0);
//|     }
    }
}
//|
//|     void resize(size_t n)
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn resize(&mut self, n: usize) {
//|         buffer_.resize(n);
        // [deviation: tr_strbuf.013]
        // [deviation: tr_strbuf.019]
        self.grow_to(n + 1);
        self.buf.pop();
        self.buf.resize(n, 0);
//|         ensure_sz();
        self.buf.push(0);
//|     }
    }
}
//|
//|     ///
//|
//|     void append(Char const& value)
//|     {
//|         buffer_.push_back(value);
//|         ensure_sz();
//|     }
// [deviation: tr_strbuf.014] a single byte is appended as a one-byte range: `append([c])` (see append below)
//|
//|     template<typename ContiguousRange>
//|     void append(ContiguousRange const& args)
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn append<ContiguousRange: AsRef<[u8]>>(&mut self, args: ContiguousRange) {
        let args: &[u8] = args.as_ref();
//|         buffer_.append(std::data(args), std::data(args) + std::size(args));
        // [deviation: tr_strbuf.019]
        self.grow_to(self.buf.len() + args.len());
        // [deviation: tr_strbuf.015]
        self.buf.pop();
        self.buf.extend_from_slice(args);
//|         ensure_sz();
        self.buf.push(0);
//|     }
    }
}
//|
//|     void append(Char const* sz_value)
//|     {
//|         if (sz_value != nullptr)
//|         {
//|             append(std::basic_string_view<Char>{ sz_value });
//|         }
//|     }
// [rewritten: RW-01] callers pass `sz_value.to_bytes()` to append
//|
//|     template<typename... Args>
//|     void append(Args const&... args)
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn append_all(&mut self, parts: &[&[u8]]) {
//|         (append(args), ...);
        for part in parts {
            self.append(part);
        }
//|     }
    }
}
//|
//|     template<typename Arg>
//|     auto& operator+=(Arg const& arg)
//|     {
//|         append(arg);
//|         return *this;
//|     }
// [rewritten: RW-01] callers write `x.append(arg)`
//|
//|     ///
//|
//|     template<typename... Args>
//|     void assign(Args const&... args)
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn assign(&mut self, parts: &[&[u8]]) {
//|         clear();
        self.clear();
//|         append(args...);
        self.append_all(parts);
//|     }
    }
}
//|
//|     template<typename Arg>
//|     auto& operator=(Arg const& arg)
//|     {
//|         assign(arg);
//|         return *this;
//|     }
// [rewritten: RW-01] callers write `x.assign(&[arg])`
//|
//|     void push_back(Char const& value)
//|     {
//|         append(value);
//|     }
// [rewritten: RW-01] callers write `x.append([c])`
//|
//|     ///
//|
//|     // NOLINTNEXTLINE(google-explicit-constructor)
//|     [[nodiscard]] constexpr operator std::basic_string_view<Char>() const noexcept
//|     {
//|         return sv();
//|     }
// [rewritten: RW-01] callers write `x.sv()`
//|
//|     // NOLINTNEXTLINE(google-explicit-constructor)
//|     [[nodiscard]] constexpr operator auto() const noexcept
//|     {
//|         return c_str();
//|     }
// [rewritten: RW-01] callers write `x.c_str().as_ptr()`
//|
//|     bool popdir() noexcept
//|     {
impl<const N: usize> tr_strbuf<N> {
    pub fn popdir(&mut self) -> bool {
//|         // NOLINTNEXTLINE(readability-redundant-declaration): P.S. This looks like some dark magic
//|         std::string_view tr_sys_path_dirname(std::string_view path);
// [no-equivalent: forward declaration]
//|         auto const parent = tr_sys_path_dirname(sv());
        let parent = crate::file::tr_sys_path_dirname(self.sv());
        // [deviation: tr_strbuf.016]
        let parent_is_in_place: bool = parent.as_ptr() == self.buf.as_ptr();
        let parent: Vec<u8> = parent.to_vec();
        let parent: &[u8] = &parent;
//|         auto const changed = parent != sv();
        let changed = parent != self.sv();
//|
//|         if (changed)
//|         {
        if changed {
//|             if (std::data(parent) == std::data(*this))
//|             {
            if parent_is_in_place {
//|                 resize(std::size(parent));
                self.resize(parent.len());
//|             }
            }
//|             else
//|             {
            else {
//|                 assign(parent);
                self.assign(&[parent]);
//|             }
            }
//|         }
        }
//|
//|         return changed;
        return changed;
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     /**
//|      * Ensure that the buffer's string is zero-terminated, e.g. for
//|      * external APIs that require `char*` strings.
//|      *
//|      * Note that the added trailing '\0' does not increment `size()`.
//|      * This is to ensure that `strlen(buf.c_str()) == buf.size()`.
//|      */
//|     void ensure_sz()
//|     {
impl<const N: usize> tr_strbuf<N> {
    // [deviation: tr_strbuf.019]
    // Emulates fmt's inline capacity N: growing past it moves the elements to a new heap block, as upstream does.
    // `total` counts the NUL, which buf stores (upstream: reserve(n + 1)).
    fn grow_to(&mut self, total: usize) {
        if total > N && self.buf.len() <= N && self.buf.capacity() <= N {
            let mut heap = Vec::with_capacity(total.max(2 * N));
            heap.extend_from_slice(&self.buf);
            self.buf = heap;
        } else {
            self.buf.reserve(total.saturating_sub(self.buf.len()));
        }
    }
//|         auto const n = size();
//|         buffer_.reserve(n + 1);
        // [deviation: tr_strbuf.017] no ensure_sz: every mutator keeps buf == content ++ [0] (pop the NUL, edit, push it back).
//|         buffer_[n] = '\0';
//|     }
}
//| };
// [deviation: tr_strbuf.024] one element type (u8), no #[repr(C)] (no raw pointer to a strbuf exists); the NUL lives inside buf.
#[derive(Debug)]
pub struct tr_strbuf<const N: usize> {
    // Invariant: buf == content ++ [0] (buf.len() == size() + 1), also after std::mem::take (Default is new()).
    buf: Vec<u8>,
}
impl<const N: usize> Default for tr_strbuf<N> {
    fn default() -> Self { Self::new() }
}
impl<const N: usize> AsRef<[u8]> for tr_strbuf<N> {
    fn as_ref(&self) -> &[u8] { self.sv() }
}
/// The content without the NUL. Do not hand `as_ptr()` of this slice to C: it does not cover the terminator
/// (use `c_str().as_ptr()`). The inherent test-only `starts_with(&u8)`/`ends_with(&u8)` shadow the slice
/// methods of the same name: for a byte-string prefix write `buf.sv().starts_with(..)`.
impl<const N: usize> std::ops::Deref for tr_strbuf<N> {
    type Target = [u8];
    fn deref(&self) -> &[u8] { self.sv() }
}
//|
//| template<typename Char, size_t N>
//| struct fmt::formatter<tr_strbuf<Char, N>> : formatter<std::basic_string_view<Char>, Char>
//| {
// [deviation: tr_strbuf.018]
impl<const N: usize> fmt::Display for tr_strbuf<N> {
//|     template<typename FormatContext>
//|     constexpr auto format(tr_strbuf<Char, N> const& strbuf, FormatContext& ctx) const
//|     {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//|         return formatter<std::basic_string_view<Char>, Char>::format(strbuf.sv(), ctx);
        return write!(f, "{}", B(self.sv()));
//|     }
    }
//| };
}
//|
//| /**
//|  * Good for building short-term URLs.
//|  * The initial size is big enough to avoid heap allocs in most cases,
//|  * but that also makes it a poor choice for longer-term storage.
//|  * https://stackoverflow.com/a/417184
//|  */
//| using tr_urlbuf = tr_strbuf<char, 2000>;
pub type tr_urlbuf = tr_strbuf<2000>;
//|
//| /**
//|  * Good for building short-term filenames.
//|  * The initial size is big enough to avoid heap allocs in most cases,
//|  * but that also makes it a poor choice for longer-term storage.
//|  * https://stackoverflow.com/a/65174437
//|  */
//| using tr_pathbuf = tr_strbuf<char, 4096>;
pub type tr_pathbuf = tr_strbuf<4096>;

// glue (RULEBOOK 11, HasCStr): generic `T: HasCStr` callers (tr_sys_path_*, tr_sys_dir_*) accept a tr_pathbuf.
impl<const N: usize> crate::shim::HasCStr for tr_strbuf<N> {
    fn c_str(&self) -> crate::shim::CStrTemp {
        crate::shim::c_str(self.as_ref())
    }
}

// glue (R4.21, PartialEq): EXPECT_EQ on tr_pathbuf values compares the byte views.
impl<const N: usize> PartialEq for tr_strbuf<N> {
    fn eq(&self, other: &Self) -> bool {
        self.sv() == other.sv()
    }
}
