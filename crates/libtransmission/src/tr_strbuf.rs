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
use crate::shim::{B, cstr_to_sv};
use std::fmt;
use std::os::raw::c_char;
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
pub type tr_strbuf__value_type<Char> = Char;
//|     using const_reference = Char const&;
pub type tr_strbuf__const_reference<'a, Char> = &'a Char;
//|
//|     tr_strbuf()
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn new() -> Self {
        let mut this = Self { buffer_: Vec::new() };
//|         ensure_sz();
        this.ensure_sz();
//|     }
        this
    }
}
//|
//|     tr_strbuf(tr_strbuf const& other)
//|     {
impl<const N: usize> Clone for tr_strbuf<u8, N> {
    fn clone(&self) -> Self {
        let other = self;
        let mut this = Self { buffer_: Vec::new() };
//|         if (this != &other)
//|         {
        if !std::ptr::eq(&this, other) {
//|             assign(other.sv());
            this.assign((&other.sv(),));
//|         }
        }
//|     }
        this
    }
//|
//|     tr_strbuf& operator=(tr_strbuf const& other)
//|     {
    fn clone_from(&mut self, other: &Self) {
//|         if (this != &other)
//|         {
        if !std::ptr::eq(self, other) {
//|             assign(other.sv());
            self.assign((&other.sv(),));
//|         }
        }
//|
//|         return *this;
        // [no-equivalent: return *this; clone_from returns ()]
//|     }
    }
}
//|
//|     tr_strbuf(tr_strbuf&& other) noexcept
//|         : buffer_{ std::move(other.buffer_) }
//|     {
impl<const N: usize> tr_strbuf<u8, N> {
    pub fn new_move(other: &mut Self) -> Self {
        // [upstream-bug: UB-tr_strbuf-001]
        let mut this = Self { buffer_: std::mem::take(&mut other.buffer_) };
//|         ensure_sz();
        this.ensure_sz();
//|     }
        this
    }
}
//|
//|     ~tr_strbuf() = default;
// [no-equivalent: destructor is implicit]
//|
//|     tr_strbuf& operator=(tr_strbuf&& other) noexcept
//|     {
impl<const N: usize> tr_strbuf<u8, N> {
    pub fn operator_move_assign(&mut self, other: &mut Self) {
//|         buffer_ = std::move(other.buffer_);
        // [upstream-bug: UB-tr_strbuf-001]
        self.buffer_ = std::mem::take(&mut other.buffer_);
//|         ensure_sz();
        self.ensure_sz();
//|         return *this;
        // [no-equivalent: return *this; operator_move_assign returns ()]
//|     }
    }
}
//|
//|     template<typename... Args>
//|     explicit tr_strbuf(Args const&... args)
//|     {
impl<const N: usize> tr_strbuf<u8, N> {
    pub fn new__2<A: tr_strbuf__Args<N>>(args: A) -> Self {
        let mut this = Self { buffer_: Vec::new() };
//|         append(args...);
        this.append__4(args);
//|     }
        this
    }
}
//|
//|     [[nodiscard]] constexpr auto begin() noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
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
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn end(&mut self) -> usize {
//|         return buffer_.end();
        // [deviation: tr_strbuf.002]
        return self.buffer_.len();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto begin() const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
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
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn end__2(&self) -> usize {
//|         return buffer_.end();
        // [deviation: tr_strbuf.004]
        return self.buffer_.len();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Char& at(size_t pos) noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    // [upstream-bug: UB-tr_strbuf-002]
    pub fn at(&mut self, pos: usize) -> &mut Char {
//|         return buffer_[pos];
        // [deviation: tr_strbuf.005]
        assert!(pos <= self.size());
        // pos == size() is the NUL slot that ensure_sz keeps in the capacity past size(); upstream indexes the fmt buffer unchecked.
        // A moved-from buffer has no capacity past size() yet: ensure_sz makes that slot (as the upstream fmt buffer has it).
        return if pos < self.size() {
            &mut self.buffer_[pos]
        } else {
            self.ensure_sz();
            self.buffer_.spare_capacity_mut()[0].write(Char::default())
        };
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Char at(size_t pos) const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn at__2(&self, pos: usize) -> Char {
//|         return buffer_[pos];
        // [deviation: tr_strbuf.006]
        assert!(pos <= self.size());
        // pos == size() is the NUL slot that ensure_sz keeps in the capacity past size(); upstream indexes the fmt buffer unchecked.
        // With no slot past size() (moved-from buffer, UB-tr_strbuf-001) it reads as 0 and does not touch the buffer.
        return if pos < self.size() { self.buffer_[pos] } else { Char::default() };
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Char& operator[](size_t pos) noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn operator_index(&mut self, pos: usize) -> &mut Char {
//|         return buffer_[pos];
        // [deviation: tr_strbuf.007]
        assert!(pos <= self.size());
        // pos == size() is the NUL slot that ensure_sz keeps in the capacity past size(); upstream indexes the fmt buffer unchecked.
        // A moved-from buffer has no capacity past size() yet: ensure_sz makes that slot (as the upstream fmt buffer has it).
        return if pos < self.size() {
            &mut self.buffer_[pos]
        } else {
            self.ensure_sz();
            self.buffer_.spare_capacity_mut()[0].write(Char::default())
        };
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Char operator[](size_t pos) const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn operator_index__2(&self, pos: usize) -> Char {
//|         return buffer_[pos];
        // [deviation: tr_strbuf.008]
        assert!(pos <= self.size());
        // pos == size() is the NUL slot that ensure_sz keeps in the capacity past size(); upstream indexes the fmt buffer unchecked.
        // With no slot past size() (moved-from buffer, UB-tr_strbuf-001) it reads as 0 and does not touch the buffer.
        return if pos < self.size() { self.buffer_[pos] } else { Char::default() };
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto size() const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn size(&self) -> usize {
//|         return buffer_.size();
        // [deviation: tr_strbuf.009]
        return self.buffer_.len();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool empty() const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn empty(&self) -> bool {
//|         return size() == 0;
        return self.size() == 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto* data() noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn data(&mut self) -> *mut Char {
//|         return buffer_.data();
        // [deviation: tr_strbuf.010]
        return self.buffer_.as_mut_ptr();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const* data() const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn data__2(&self) -> *const Char {
//|         return buffer_.data();
        // [deviation: tr_strbuf.011]
        return self.buffer_.as_ptr();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const* c_str() const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn c_str(&self) -> *const Char {
//|         return data();
        return self.data__2();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto sv() const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn sv(&self) -> &[Char] {
//|         return std::basic_string_view<Char>{ data(), size() };
        return &self.buffer_[..self.size()];
//|     }
    }
}
//|
//|     template<typename ContiguousRange>
//|     [[nodiscard]] constexpr bool operator==(ContiguousRange const& x) const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn operator_eq<ContiguousRange: AsRef<[Char]>>(&self, x: &ContiguousRange) -> bool {
//|         return sv() == x;
        return self.sv() == x.as_ref();
//|     }
    }
}
//|
//|     ///
//|
//|     [[nodiscard]] constexpr bool ends_with(Char const& x) const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn ends_with(&self, x: &Char) -> bool {
//|         auto const n = size();
        let n = self.size();
//|         return n != 0 && data()[n - 1] == x;
        return n != 0 && self.buffer_[n - 1] == *x;
//|     }
    }
}
//|
//|     template<typename ContiguousRange>
//|     [[nodiscard]] constexpr bool ends_with(ContiguousRange const& x) const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn ends_with__2<ContiguousRange: AsRef<[Char]>>(&self, x: &ContiguousRange) -> bool {
//|         auto const x_len = std::size(x);
        let x_len = x.as_ref().len();
//|         auto const len = size();
        let len = self.size();
//|         return len >= x_len && this->sv().substr(len - x_len) == x;
        return len >= x_len && &self.sv()[len.wrapping_sub(x_len)..] == x.as_ref();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool ends_with(Char const* x) const noexcept
//|     {
impl<const N: usize> tr_strbuf<u8, N> {
    pub fn ends_with__3(&self, x: *const u8) -> bool {
//|         return x != nullptr && ends_with(std::basic_string_view<Char>(x));
        // SAFETY: a non-null x is a NUL-terminated string supplied by the caller, as upstream.
        return !x.is_null() && self.ends_with__2(&unsafe { cstr_to_sv(x as *const c_char) });
//|     }
    }
}
//|
//|     ///
//|
//|     [[nodiscard]] constexpr bool starts_with(Char const& x) const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn starts_with(&self, x: &Char) -> bool {
//|         return !empty() && *data() == x;
        return !self.empty() && self.buffer_[0] == *x;
//|     }
    }
}
//|
//|     template<typename ContiguousRange>
//|     [[nodiscard]] constexpr bool starts_with(ContiguousRange const& x) const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn starts_with__2<ContiguousRange: AsRef<[Char]>>(&self, x: &ContiguousRange) -> bool {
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
impl<const N: usize> tr_strbuf<u8, N> {
    pub fn starts_with__3(&self, x: *const u8) -> bool {
//|         return x != nullptr && starts_with(std::basic_string_view<Char>(x));
        // SAFETY: a non-null x is a NUL-terminated string supplied by the caller, as upstream.
        return !x.is_null() && self.starts_with__2(&unsafe { cstr_to_sv(x as *const c_char) });
//|     }
    }
}
//|
//|     ///
//|
//|     void clear()
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn clear(&mut self) {
//|         buffer_.clear();
        // [deviation: tr_strbuf.012]
        self.buffer_.clear();
//|         ensure_sz();
        self.ensure_sz();
//|     }
    }
}
//|
//|     void resize(size_t n)
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn resize(&mut self, n: usize) {
//|         buffer_.resize(n);
        // [deviation: tr_strbuf.013]
        // [deviation: tr_strbuf.019]
        self.grow_to(n);
        self.buffer_.resize(n, Default::default());
//|         ensure_sz();
        self.ensure_sz();
//|     }
    }
}
//|
//|     ///
//|
//|     void append(Char const& value)
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn append(&mut self, value: &Char) {
//|         buffer_.push_back(value);
        // [deviation: tr_strbuf.019]
        self.grow_to(self.buffer_.len() + 1);
        // [deviation: tr_strbuf.014]
        self.buffer_.push(*value);
//|         ensure_sz();
        self.ensure_sz();
//|     }
    }
}
//|
//|     template<typename ContiguousRange>
//|     void append(ContiguousRange const& args)
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn append__2<ContiguousRange: AsRef<[Char]>>(&mut self, args: &ContiguousRange) {
//|         buffer_.append(std::data(args), std::data(args) + std::size(args));
        // [deviation: tr_strbuf.019]
        self.grow_to(self.buffer_.len() + args.as_ref().len());
        // [deviation: tr_strbuf.015]
        self.buffer_.extend_from_slice(args.as_ref());
//|         ensure_sz();
        self.ensure_sz();
//|     }
    }
}
//|
//|     void append(Char const* sz_value)
//|     {
impl<const N: usize> tr_strbuf<u8, N> {
    pub fn append__3(&mut self, sz_value: *const u8) {
//|         if (sz_value != nullptr)
//|         {
        if !sz_value.is_null() {
//|             append(std::basic_string_view<Char>{ sz_value });
            // SAFETY: a non-null sz_value is a NUL-terminated string supplied by the caller, as upstream.
            self.append__2(&unsafe { cstr_to_sv(sz_value as *const c_char) });
//|         }
        }
//|     }
    }
}
//|
//|     template<typename... Args>
//|     void append(Args const&... args)
//|     {
impl<const N: usize> tr_strbuf<u8, N> {
    pub fn append__4<A: tr_strbuf__Args<N>>(&mut self, args: A) {
//|         (append(args), ...);
        args.append_all(self);
//|     }
    }
}
//|
//|     template<typename Arg>
//|     auto& operator+=(Arg const& arg)
//|     {
impl<const N: usize> tr_strbuf<u8, N> {
    // [deviation: tr_strbuf.020]
    pub fn operator_add_assign<Arg: tr_strbuf__Arg<N> + ?Sized>(&mut self, arg: &Arg) -> &mut Self {
//|         append(arg);
        arg.append_to(self);
//|         return *this;
        return self;
//|     }
    }
}
//|
//|     ///
//|
//|     template<typename... Args>
//|     void assign(Args const&... args)
//|     {
impl<const N: usize> tr_strbuf<u8, N> {
    pub fn assign<A: tr_strbuf__Args<N>>(&mut self, args: A) {
//|         clear();
        self.clear();
//|         append(args...);
        self.append__4(args);
//|     }
    }
}
//|
//|     template<typename Arg>
//|     auto& operator=(Arg const& arg)
//|     {
impl<const N: usize> tr_strbuf<u8, N> {
    // [deviation: tr_strbuf.020]
    pub fn operator_assign<Arg: tr_strbuf__Arg<N> + ?Sized>(&mut self, arg: &Arg) -> &mut Self {
//|         assign(arg);
        self.assign((arg,));
//|         return *this;
        return self;
//|     }
    }
}
//|
//|     void push_back(Char const& value)
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn push_back(&mut self, value: &Char) {
//|         append(value);
        self.append(value);
//|     }
    }
}
//|
//|     ///
//|
//|     // NOLINTNEXTLINE(google-explicit-constructor)
//|     [[nodiscard]] constexpr operator std::basic_string_view<Char>() const noexcept
//|     {
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn operator_string_view(&self) -> &[Char] {
//|         return sv();
        return self.sv();
//|     }
    }
}
//|
//|     // NOLINTNEXTLINE(google-explicit-constructor)
//|     [[nodiscard]] constexpr operator auto() const noexcept
//|     {
// [gap: name of the conversion operator `operator auto`]
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    pub fn operator_auto(&self) -> *const Char {
//|         return c_str();
        return self.c_str();
//|     }
    }
}
//|
//|     bool popdir() noexcept
//|     {
impl<const N: usize> tr_strbuf<u8, N> {
    pub fn popdir(&mut self) -> bool {
//|         // NOLINTNEXTLINE(readability-redundant-declaration): P.S. This looks like some dark magic
//|         std::string_view tr_sys_path_dirname(std::string_view path);
// [no-equivalent: forward declaration]
//|         auto const parent = tr_sys_path_dirname(sv());
        let parent = crate::file::tr_sys_path_dirname(self.sv());
        // [deviation: tr_strbuf.016]
        let parent_is_in_place: bool = parent.as_ptr() == self.data__2() as *const u8;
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
                self.assign((&parent,));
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
impl<Char: Copy + Default + PartialEq, const N: usize> tr_strbuf<Char, N> {
    // [deviation: tr_strbuf.019]
    // Emulates fmt's inline capacity N: growing past it moves the elements to a new heap block, as upstream does.
    fn grow_to(&mut self, total: usize) {
        if total > N && self.buffer_.len() <= N && self.buffer_.capacity() <= N {
            let mut heap = Vec::with_capacity(total.max(2 * N));
            heap.extend_from_slice(&self.buffer_);
            self.buffer_ = heap;
        } else {
            self.buffer_.reserve(total.saturating_sub(self.buffer_.len()));
        }
    }
    fn ensure_sz(&mut self) {
//|         auto const n = size();
        let n = self.size();
//|         buffer_.reserve(n + 1);
        // [deviation: tr_strbuf.017]
        // [deviation: tr_strbuf.019]
        self.grow_to(n.wrapping_add(1));
//|         buffer_[n] = '\0';
        // capacity is at least n + 1 after the reserve above; the slot past size() is where fmt keeps the NUL.
        self.buffer_.spare_capacity_mut()[0].write(Char::default());
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Debug)]
pub struct tr_strbuf<Char, const N: usize> {
    buffer_: Vec<Char>,
}
impl<Char: Copy + Default + PartialEq, const N: usize> Default for tr_strbuf<Char, N> {
    fn default() -> Self { Self::new() }
}
impl<Char, const N: usize> AsRef<[Char]> for tr_strbuf<Char, N> {
    fn as_ref(&self) -> &[Char] { &self.buffer_[..] }
}
// [gap: overload resolution of the ContiguousRange/variadic append templates cannot be written per call on a generic class; this per-argument dispatch trait stands in for C++ overload resolution]
pub trait tr_strbuf__Arg<const N: usize> {
    fn append_to(&self, buf: &mut tr_strbuf<u8, N>);
}
impl<const N: usize> tr_strbuf__Arg<N> for u8 {
    fn append_to(&self, buf: &mut tr_strbuf<u8, N>) { buf.append(self); }
}
impl<const N: usize> tr_strbuf__Arg<N> for *const u8 {
    fn append_to(&self, buf: &mut tr_strbuf<u8, N>) { buf.append__3(*self); }
}
impl<const N: usize> tr_strbuf__Arg<N> for [u8] {
    fn append_to(&self, buf: &mut tr_strbuf<u8, N>) { buf.append__2(&self); }
}
impl<const N: usize> tr_strbuf__Arg<N> for Vec<u8> {
    fn append_to(&self, buf: &mut tr_strbuf<u8, N>) { buf.append__2(self); }
}
impl<const N: usize, const K: usize> tr_strbuf__Arg<N> for [u8; K] {
    fn append_to(&self, buf: &mut tr_strbuf<u8, N>) { buf.append__2(self); }
}
impl<const N: usize, const M: usize> tr_strbuf__Arg<N> for tr_strbuf<u8, M> {
    fn append_to(&self, buf: &mut tr_strbuf<u8, N>) { buf.append__2(self); }
}
impl<const N: usize, T: tr_strbuf__Arg<N> + ?Sized> tr_strbuf__Arg<N> for &T {
    fn append_to(&self, buf: &mut tr_strbuf<u8, N>) { (**self).append_to(buf); }
}
pub trait tr_strbuf__Args<const N: usize> {
    fn append_all(self, buf: &mut tr_strbuf<u8, N>);
}
macro_rules! tr_strbuf__tuple_args {
    ($($T:ident $i:tt),*) => {
        impl<const N: usize, $($T: tr_strbuf__Arg<N>),*> tr_strbuf__Args<N> for ($($T,)*) {
            fn append_all(self, buf: &mut tr_strbuf<u8, N>) { $( self.$i.append_to(buf); )* }
        }
    };
}
tr_strbuf__tuple_args!();
tr_strbuf__tuple_args!(A0 0);
tr_strbuf__tuple_args!(A0 0, A1 1);
tr_strbuf__tuple_args!(A0 0, A1 1, A2 2);
tr_strbuf__tuple_args!(A0 0, A1 1, A2 2, A3 3);
tr_strbuf__tuple_args!(A0 0, A1 1, A2 2, A3 3, A4 4);
tr_strbuf__tuple_args!(A0 0, A1 1, A2 2, A3 3, A4 4, A5 5);
tr_strbuf__tuple_args!(A0 0, A1 1, A2 2, A3 3, A4 4, A5 5, A6 6, A7 7);
//|
//| template<typename Char, size_t N>
//| struct fmt::formatter<tr_strbuf<Char, N>> : formatter<std::basic_string_view<Char>, Char>
//| {
// [deviation: tr_strbuf.018]
impl<const N: usize> fmt::Display for tr_strbuf<u8, N> {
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
pub type tr_urlbuf = tr_strbuf<u8, 2000>;
//|
//| /**
//|  * Good for building short-term filenames.
//|  * The initial size is big enough to avoid heap allocs in most cases,
//|  * but that also makes it a poor choice for longer-term storage.
//|  * https://stackoverflow.com/a/65174437
//|  */
//| using tr_pathbuf = tr_strbuf<char, 4096>;
pub type tr_pathbuf = tr_strbuf<u8, 4096>;

// glue (RULEBOOK 11, HasCStr): generic `T: HasCStr` callers (tr_sys_path_*, tr_sys_dir_*) accept a tr_pathbuf.
impl<const N: usize> crate::shim::HasCStr for tr_strbuf<u8, N> {
    fn c_str(&self) -> crate::shim::CStrTemp {
        crate::shim::c_str(self.as_ref())
    }
}

// glue (R4.21, PartialEq): EXPECT_EQ on tr_pathbuf values compares the byte views.
impl<const N: usize> PartialEq for tr_strbuf<u8, N> {
    fn eq(&self, other: &Self) -> bool {
        self.sv() == other.sv()
    }
}
