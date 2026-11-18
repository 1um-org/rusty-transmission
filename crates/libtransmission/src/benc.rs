use crate::*;
//@ upstream: libtransmission/benc.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
use libc;
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // int64_t
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // make_pair
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/error.h"
use crate::error::*;
use crate::shim::*;
use std::os::raw::c_char;
//|
//| namespace transmission::benc
//| {
// [gap: namespace transmission::benc is a nested module of the file module benc, so its items are crate::benc::benc::X; `transmission` is flattened]
pub mod benc {
    use super::*;
//|
//| namespace impl
//| {
pub mod r#impl {
    use super::*;
//|
//| std::optional<int64_t> ParseInt(std::string_view* benc);
// [no-equivalent: declaration; definition in source section]
//|
//| std::optional<std::string_view> ParseString(std::string_view* benc);
// [no-equivalent: declaration; definition in source section]
// [gap: namespace transmission::benc::impl spans two files; the definitions are in variant_benc.rs and are re-exported here]
pub use crate::variant_benc::r#impl::{ParseInt, ParseString};
//|
//| } // namespace impl
}
//|
//| struct Handler
//| {
//|     class Context
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         constexpr Context(char const* stream_begin_in, tr_error& error_in)
//|             : error{ error_in }
//|             , stream_begin_{ stream_begin_in }
//|         {
impl<'a, 'e> Handler__Context<'a, 'e> {
    pub fn new(stream_begin_in: &'a [u8], error_in: &'e mut tr_error) -> Self {
        let this = Self { error: error_in, token_begin_: 0, token_end_: 0, stream_begin_: stream_begin_in };
//|         }
        this
    }
}
//|
//|         [[nodiscard]] constexpr std::pair<long, long> tokenSpan() const
//|         {
impl<'a, 'e> Handler__Context<'a, 'e> {
    pub fn tokenSpan(&self) -> (i64, i64) {
//|             return { token_begin_ - stream_begin_, token_end_ - stream_begin_ };
        // [deviation: benc.003] a fresh Context reports an empty span (offsets 0, 0)
        return (self.token_begin_ as i64, self.token_end_ as i64);
//|         }
    }
}
//|
//|         [[nodiscard]] constexpr auto raw() const
//|         {
impl<'a, 'e> Handler__Context<'a, 'e> {
    pub fn raw(&self) -> &'a [u8] {
//|             return std::string_view{ token_begin_, size_t(token_end_ - token_begin_) };
        // BENC-B6: the view borrows the input stream ('a), so it cannot outlive the buffer.
        return self.stream_begin_.get(self.token_begin_..self.token_end_).unwrap_or(&[]);
//|         }
    }
    /// BENC-B6: the input from `begin` (a stream offset) up to the end of the current token.
    pub fn stream_to_token_end(&self, begin: usize) -> &'a [u8] {
        self.stream_begin_.get(begin..self.token_end_).unwrap_or(&[])
    }
}
//|
//|         constexpr void setTokenSpan(char const* a, size_t len)
//|         {
impl<'a, 'e> Handler__Context<'a, 'e> {
    pub fn setTokenSpan(&mut self, a: usize, len: usize) {
//|             token_begin_ = a;
        self.token_begin_ = a;
//|             token_end_ = token_begin_ + len;
        self.token_end_ = self.token_begin_.saturating_add(len);
//|         }
    }
}
//|
//|         tr_error& error;
// [no-equivalent: field; see struct Handler__Context below]
//|
//|     private:
// [no-equivalent: access specifier]
//|         char const* token_begin_ = nullptr;
// [no-equivalent: field; see struct Handler__Context below]
//|         char const* token_end_ = nullptr;
// [no-equivalent: field; see struct Handler__Context below]
//|         char const* const stream_begin_;
// [no-equivalent: field; see struct Handler__Context below]
//|     };
#[derive(Debug)]
pub struct Handler__Context<'a, 'e> {
    pub error: &'e mut tr_error,
    // [deviation: benc.002] offsets into stream_begin_ instead of raw pointers (BENC-B6)
    token_begin_: usize,
    // [deviation: benc.002]
    token_end_: usize,
    stream_begin_: &'a [u8],
}
//|
//|     virtual ~Handler() = default;
// [no-equivalent: destructor is implicit]
//|
//|     virtual bool Int64(int64_t, Context const& context) = 0;
// [no-equivalent: pure virtual declaration; see trait Handler below]
//|     virtual bool String(std::string_view, Context const& context) = 0;
// [no-equivalent: pure virtual declaration; see trait Handler below]
//|
//|     virtual bool StartDict(Context const& context) = 0;
// [no-equivalent: pure virtual declaration; see trait Handler below]
//|     virtual bool Key(std::string_view, Context const& context) = 0;
// [no-equivalent: pure virtual declaration; see trait Handler below]
//|     virtual bool EndDict(Context const& context) = 0;
// [no-equivalent: pure virtual declaration; see trait Handler below]
//|
//|     virtual bool StartArray(Context const& context) = 0;
// [no-equivalent: pure virtual declaration; see trait Handler below]
//|     virtual bool EndArray(Context const& context) = 0;
// [no-equivalent: pure virtual declaration; see trait Handler below]
//| };
pub trait Handler<'a> {
    fn Int64(&mut self, _: i64, context: &mut Handler__Context<'a, '_>) -> bool;
    fn String(&mut self, _: &[u8], context: &mut Handler__Context<'a, '_>) -> bool;
    fn StartDict(&mut self, context: &mut Handler__Context<'a, '_>) -> bool;
    fn Key(&mut self, _: &'a [u8], context: &mut Handler__Context<'a, '_>) -> bool;
    fn EndDict(&mut self, context: &mut Handler__Context<'a, '_>) -> bool;
    fn StartArray(&mut self, context: &mut Handler__Context<'a, '_>) -> bool;
    fn EndArray(&mut self, context: &mut Handler__Context<'a, '_>) -> bool;
}
//|
//| template<std::size_t MaxDepth>
//| struct BasicHandler : public Handler
//| {
//|     bool Int64(int64_t /*value*/, Context const& /*context*/) override
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn Int64(&mut self, _: i64, _: &mut Handler__Context<'a, '_>) -> bool {
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool String(std::string_view /*value*/, Context const& /*context*/) override
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn String(&mut self, _: &[u8], _: &mut Handler__Context<'a, '_>) -> bool {
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool StartDict(Context const& /*context*/) override
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn StartDict(&mut self, _: &mut Handler__Context<'a, '_>) -> bool {
//|         push();
        self.push();
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool Key(std::string_view key, Context const& /*context*/) override
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn Key(&mut self, key: &'a [u8], _: &mut Handler__Context<'a, '_>) -> bool {
//|         keys_[depth_] = key;
        self.keys_[self.depth_] = Some(key);
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool EndDict(Context const& /*context*/) override
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn EndDict(&mut self, _: &mut Handler__Context<'a, '_>) -> bool {
//|         pop();
        self.pop();
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool StartArray(Context const& /*context*/) override
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn StartArray(&mut self, _: &mut Handler__Context<'a, '_>) -> bool {
//|         push();
        self.push();
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool EndArray(Context const& /*context*/) override
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn EndArray(&mut self, _: &mut Handler__Context<'a, '_>) -> bool {
//|         pop();
        self.pop();
//|         return true;
        return true;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto key(size_t i) const
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    /// BUG-32 (BENC-B6): a stored key view borrows the input buffer, so it cannot outlive it:
    ///
    /// ```compile_fail,E0597
    /// use libtransmission::benc::benc::{parse, BasicHandler, ParserStack};
    /// let mut handler = BasicHandler::<4>::new();
    /// {
    ///     let buf = b"d1:ai1ee".to_vec();
    ///     let mut stack = ParserStack::<4>::new();
    ///     parse(&buf, &mut stack, &mut handler, None, None);
    /// }
    /// let _key = handler.key(1);
    /// ```
    pub fn key(&self, i: usize) -> Option<&'a [u8]> {
//|         return keys_[i];
        return self.keys_[i];
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto depth() const
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn depth(&self) -> usize {
//|         return depth_;
        return self.depth_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto currentKey() const
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn currentKey(&self) -> Option<&'a [u8]> {
//|         return key(depth());
        return self.key(self.depth());
//|     }
    }
}
//|
//|     static auto constexpr ArrayKey = std::nullopt;
// [gap: type of the std::nullopt constant; written as the optional it is compared with]
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub const ArrayKey: Option<&'static [u8]> = None;
}
//|
//| protected:
// [no-equivalent: access specifier]
//|     [[nodiscard]] std::string path() const
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub(crate) fn path(&self) -> Vec<u8> {
//|         auto ret = std::string{};
        let mut ret: Vec<u8> = Vec::new();
//|         for (size_t i = 0; i <= depth(); ++i)
//|         {
        {
            let mut i: usize = 0;
            while i <= self.depth() {
//|             ret += '[';
                ret.push(b'[');
//|             ret += key(i).value_or(std::string_view{});
                ret.extend_from_slice(self.key(i).unwrap_or(&[]));
//|             ret += ']';
                ret.push(b']');
//|         }
                i = i.wrapping_add(1);
            }
        }
//|         return ret;
        return ret;
//|     }
    }
}
//|
//|     template<typename... Args>
//|     [[nodiscard]] bool pathStartsWith(Args... args) const noexcept
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub(crate) fn pathStartsWith<Args: BasicHandler__Args>(&self, args: Args) -> bool {
//|         auto i = 1U;
        let mut i: u32 = 1;
//|         return (depth() >= sizeof...(args)) && ((key(i++) == args) && ...);
        return (self.depth() >= Args::SIZE)
            && args.matches_all(&mut || {
                let k = self.key(i as usize);
                i = i.wrapping_add(1);
                k
            });
//|     }
    }
}
//|
//|     template<typename... Args>
//|     [[nodiscard]] bool pathIs(Args... args) const noexcept
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub(crate) fn pathIs<Args: BasicHandler__Args>(&self, args: Args) -> bool {
//|         auto i = 1U;
        let mut i: u32 = 1;
//|         return (depth() == sizeof...(args)) && ((key(i++) == args) && ...);
        return (self.depth() == Args::SIZE)
            && args.matches_all(&mut || {
                let k = self.key(i as usize);
                i = i.wrapping_add(1);
                k
            });
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     constexpr void push() noexcept
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    fn push(&mut self) {
//|         ++depth_;
        self.depth_ = self.depth_.wrapping_add(1);
//|         keys_[depth_] = {};
        self.keys_[self.depth_] = None;
//|     }
    }
}
//|
//|     constexpr void pop() noexcept
//|     {
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    fn pop(&mut self) {
//|         --depth_;
        self.depth_ = self.depth_.wrapping_sub(1);
//|     }
    }
}
//|
//|     size_t depth_ = 0;
// [no-equivalent: field; see struct BasicHandler below]
//|     std::array<std::optional<std::string_view>, MaxDepth> keys_;
// [no-equivalent: field; see struct BasicHandler below]
//| };
#[derive(Clone, Copy, Debug)]
pub struct BasicHandler<'a, const MaxDepth: usize> {
    depth_: usize,
    // [gap: stored string_view; borrows the input stream, BENC-B6]
    keys_: [Option<&'a [u8]>; MaxDepth],
}
// [gap: implicit default constructor of BasicHandler]
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn new() -> Self {
        Self { depth_: 0, keys_: [None; MaxDepth] }
    }
}
impl<'a, const MaxDepth: usize> Default for BasicHandler<'a, MaxDepth> {
    fn default() -> Self {
        Self::new()
    }
}
impl<'a, const MaxDepth: usize> Handler<'a> for BasicHandler<'a, MaxDepth> {
    fn Int64(&mut self, a: i64, context: &mut Handler__Context<'a, '_>) -> bool {
        BasicHandler::<'a, MaxDepth>::Int64(self, a, context)
    }
    fn String(&mut self, a: &[u8], context: &mut Handler__Context<'a, '_>) -> bool {
        BasicHandler::<'a, MaxDepth>::String(self, a, context)
    }
    fn StartDict(&mut self, context: &mut Handler__Context<'a, '_>) -> bool {
        BasicHandler::<'a, MaxDepth>::StartDict(self, context)
    }
    fn Key(&mut self, a: &'a [u8], context: &mut Handler__Context<'a, '_>) -> bool {
        BasicHandler::<'a, MaxDepth>::Key(self, a, context)
    }
    fn EndDict(&mut self, context: &mut Handler__Context<'a, '_>) -> bool {
        BasicHandler::<'a, MaxDepth>::EndDict(self, context)
    }
    fn StartArray(&mut self, context: &mut Handler__Context<'a, '_>) -> bool {
        BasicHandler::<'a, MaxDepth>::StartArray(self, context)
    }
    fn EndArray(&mut self, context: &mut Handler__Context<'a, '_>) -> bool {
        BasicHandler::<'a, MaxDepth>::EndArray(self, context)
    }
}
// [gap: variadic template members pathStartsWith/pathIs; tuple glue traits per R4.6 (variadics that do not forward)]
pub trait BasicHandler__Arg {
    fn matches(&self, key: Option<&[u8]>) -> bool;
}
impl BasicHandler__Arg for &[u8] {
    fn matches(&self, key: Option<&[u8]>) -> bool {
        key == Some(*self)
    }
}
impl<const K: usize> BasicHandler__Arg for &[u8; K] {
    fn matches(&self, key: Option<&[u8]>) -> bool {
        key == Some(&self[..])
    }
}
impl BasicHandler__Arg for Option<&[u8]> {
    fn matches(&self, key: Option<&[u8]>) -> bool {
        key == *self
    }
}
pub trait BasicHandler__Args {
    const SIZE: usize;
    fn matches_all<'a>(&self, next_key: &mut dyn FnMut() -> Option<&'a [u8]>) -> bool;
}
macro_rules! BasicHandler__tuple_args {
    ($($T:ident $i:tt),*) => {
        impl<$($T: BasicHandler__Arg),*> BasicHandler__Args for ($($T,)*) {
            const SIZE: usize = 0usize $(+ { let _ = $i; 1usize })*;
            fn matches_all<'a>(&self, next_key: &mut dyn FnMut() -> Option<&'a [u8]>) -> bool {
                true $( && self.$i.matches(next_key()) )*
            }
        }
    };
}
BasicHandler__tuple_args!();
BasicHandler__tuple_args!(A0 0);
BasicHandler__tuple_args!(A0 0, A1 1);
BasicHandler__tuple_args!(A0 0, A1 1, A2 2);
BasicHandler__tuple_args!(A0 0, A1 1, A2 2, A3 3);
BasicHandler__tuple_args!(A0 0, A1 1, A2 2, A3 3, A4 4);
//|
//| template<std::size_t MaxDepth>
//| struct ParserStack
//| {
//|     enum class ParentType : uint8_t
//|     {
//|         Array,
//|         Dict
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct ParserStack__ParentType(pub u8);
impl ParserStack__ParentType {
    pub const Array: ParserStack__ParentType = ParserStack__ParentType(0);
    pub const Dict: ParserStack__ParentType = ParserStack__ParentType(ParserStack__ParentType::Array.0 + 1);
}
//|     struct Node
//|     {
//|         ParentType parent_type;
// [no-equivalent: field; see struct ParserStack__Node below]
//|         size_t n_children_walked;
// [no-equivalent: field; see struct ParserStack__Node below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ParserStack__Node {
    pub parent_type: ParserStack__ParentType,
    pub n_children_walked: usize,
}
//|     std::array<Node, MaxDepth> stack;
// [no-equivalent: field; see struct ParserStack below]
//|     std::size_t depth = 0;
// [no-equivalent: field; see struct ParserStack below]
//|
//|     constexpr void clear() noexcept
//|     {
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn clear(&mut self) {
//|         depth = 0;
        self.depth = 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto empty() const noexcept
//|     {
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn empty(&self) -> bool {
//|         return depth == 0;
        return self.depth == 0;
//|     }
    }
}
//|
//|     constexpr void tokenWalked()
//|     {
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn tokenWalked(&mut self) {
//|         ++stack[depth].n_children_walked;
        self.stack[self.depth].n_children_walked = self.stack[self.depth].n_children_walked.wrapping_add(1);
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Node& current()
//|     {
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn current(&mut self) -> &mut ParserStack__Node {
//|         return stack[depth];
        return &mut self.stack[self.depth];
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Node& current() const
//|     {
// [upstream-bug: UB-benc-001]
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn current__2(&self) -> &ParserStack__Node {
//|         return stack[depth];
        return &self.stack[self.depth];
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool expectingDictKey() const
//|     {
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn expectingDictKey(&self) -> bool {
//|         return depth > 0 && stack[depth].parent_type == ParentType::Dict && (stack[depth].n_children_walked % 2) == 0;
        return self.depth > 0
            && self.stack[self.depth].parent_type == ParserStack__ParentType::Dict
            && (self.stack[self.depth].n_children_walked % 2) == 0;
//|     }
    }
}
//|
//|     std::optional<ParentType> pop(tr_error& error)
//|     {
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn pop(&mut self, error: &mut tr_error) -> Option<ParserStack__ParentType> {
//|         if (depth == 0)
        if self.depth == 0 {
//|         {
//|             error.set(EILSEQ, "Cannot pop empty stack");
            error.set__3(libc::EILSEQ, c"Cannot pop empty stack".as_ptr());
//|             return {};
            return None;
//|         }
        }
//|
//|         if (stack[depth].parent_type == ParentType::Dict && ((stack[depth].n_children_walked % 2) != 0))
//|         {
        if self.stack[self.depth].parent_type == ParserStack__ParentType::Dict && ((self.stack[self.depth].n_children_walked % 2) != 0) {
//|             error.set(EILSEQ, "Premature end-of-dict found. Malformed benc?");
            error.set__3(libc::EILSEQ, c"Premature end-of-dict found. Malformed benc?".as_ptr());
//|             return {};
            return None;
//|         }
        }
//|
//|         auto const ret = stack[depth].parent_type;
        let ret = self.stack[self.depth].parent_type;
//|         --depth;
        self.depth = self.depth.wrapping_sub(1);
//|         return ret;
        return Some(ret);
//|     }
    }
}
//|
//|     bool push(ParentType parent_type, tr_error& error)
//|     {
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn push(&mut self, parent_type: ParserStack__ParentType, error: &mut tr_error) -> bool {
//|         if (depth + 1 >= std::size(stack))
        if self.depth.wrapping_add(1) >= self.stack.len() {
//|         {
//|             error.set(E2BIG, "Max stack depth reached; unable to continue parsing");
            error.set__3(libc::E2BIG, c"Max stack depth reached; unable to continue parsing".as_ptr());
//|             return false;
            return false;
//|         }
        }
//|
//|         ++depth;
        self.depth = self.depth.wrapping_add(1);
//|         current() = { parent_type, 0 };
        *self.current() = ParserStack__Node { parent_type, n_children_walked: 0 };
//|         return true;
        return true;
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ParserStack<const MaxDepth: usize> {
    pub stack: [ParserStack__Node; MaxDepth],
    pub depth: usize,
}
// [gap: aggregate initialisation of a template struct; Default glue stands in for `ParserStack<N>{}`]
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn new() -> Self {
        Self::default()
    }
}
impl<const MaxDepth: usize> Default for ParserStack<MaxDepth> {
    fn default() -> Self {
        Self {
            stack: [ParserStack__Node { parent_type: ParserStack__ParentType::Array, n_children_walked: 0 }; MaxDepth],
            depth: 0,
        }
    }
}
//|
//| template<size_t MaxDepth>
//| bool parse(
//|     std::string_view benc,
//|     ParserStack<MaxDepth>& stack,
//|     Handler& handler,
//|     char const** setme_end = nullptr,
//|     tr_error* error = nullptr)
//| {
pub fn parse<'a, const MaxDepth: usize>(
    mut benc: &'a [u8],
    stack: &mut ParserStack<MaxDepth>,
    handler: &mut dyn Handler<'a>,
    setme_end: Option<&mut *const c_char>,
    error: Option<&mut tr_error>,
) -> bool {
//|     // ensure `error` isn't a nullptr
//|     auto local_error = tr_error{};
    let mut local_error = tr_error::new();
//|     if (error == nullptr)
//|     {
    // [deviation: benc.001]
    let error: &mut tr_error = if error.is_none() {
//|         error = &local_error;
        &mut local_error
//|     }
    } else {
        error.unwrap()
    };
//|
//|     stack.clear();
    stack.clear();
//|     auto const* const stream_begin = std::data(benc);
    let stream_begin: &'a [u8] = benc;
//|     auto context = Handler::Context{ stream_begin, *error };
    let mut context = Handler__Context::new(stream_begin, &mut *error);
//|
//|     int err = 0;
    let mut err: i32 = 0;
//|     for (;;)
//|     {
    loop {
//|         if (std::empty(benc))
//|         {
        if benc.is_empty() {
//|             err = EILSEQ;
            err = libc::EILSEQ;
            // [deviation: benc.003] set the error message too (BENC-B5); upstream leaves `error` unset here
            if stack.depth > 0 {
                context.error.set__3(err, c"premature end-of-data reached".as_ptr());
            } else {
                context.error.set__3(err, c"no bencoded data to parse".as_ptr());
            }
//|         }
        }
//|
//|         if (err != 0)
//|         {
        if err != 0 {
//|             break;
            break;
//|         }
        }
//|
//|         auto const* const front = std::data(benc);
        let front: usize = stream_begin.len() - benc.len();
//|         switch (benc.front())
//|         {
        'sw: {
            match benc[0] {
//|         case 'i': // int
                b'i' => {
//|             if (auto const value = impl::ParseInt(&benc); !value)
//|             {
                    {
                        let value = r#impl::ParseInt(&mut benc);
                        if value.is_none() {
//|                 err = EILSEQ;
                            err = libc::EILSEQ;
//|                 error->set(err, "Malformed benc? Unable to parse integer");
                            context.error.set__3(err, c"Malformed benc? Unable to parse integer".as_ptr());
//|             }
                        }
//|             else
//|             {
                        else {
//|                 context.setTokenSpan(front, std::data(benc) - front);
                            context.setTokenSpan(front, (stream_begin.len() - benc.len()) - front);
//|
//|                 if (!handler.Int64(*value, context))
//|                 {
                            if !handler.Int64(value.unwrap(), &mut context) {
//|                     err = ECANCELED;
                                err = libc::ECANCELED;
//|                 }
                            }
//|                 else
//|                 {
                            else {
//|                     stack.tokenWalked();
                                stack.tokenWalked();
//|                 }
                            }
//|             }
                        }
                    }
//|             break;
                    // [no-equivalent: break ends switch case]
                }
//|
//|         case 'l': // list
//|         case 'd': // dict
                b'l' | b'd' => {
//|             {
                    {
//|                 bool ok = benc.front() == 'l' ? stack.push(ParserStack<MaxDepth>::ParentType::Array, *error) :
//|                                                 stack.push(ParserStack<MaxDepth>::ParentType::Dict, *error);
                        let mut ok: bool = if benc[0] == b'l' {
                            stack.push(ParserStack__ParentType::Array, &mut *context.error)
                        } else {
                            stack.push(ParserStack__ParentType::Dict, &mut *context.error)
                        };
//|                 if (!ok)
//|                 {
                        if !ok {
//|                     err = EILSEQ;
                            err = libc::EILSEQ;
//|                     break;
                            break 'sw;
//|                 }
                        }
//|
//|                 context.setTokenSpan(front, 1);
                        context.setTokenSpan(front, 1);
//|                 ok = benc.front() == 'l' ? handler.StartArray(context) : handler.StartDict(context);
                        ok = if benc[0] == b'l' { handler.StartArray(&mut context) } else { handler.StartDict(&mut context) };
//|                 if (!ok)
//|                 {
                        if !ok {
//|                     err = ECANCELED;
                            err = libc::ECANCELED;
//|                     break;
                            break 'sw;
//|                 }
                        }
//|
//|                 benc.remove_prefix(1);
                        benc = &benc[1..];
//|                 break;
                        // [no-equivalent: break ends switch case]
//|             }
                    }
                }
//|         case 'e': // end of list or dict
                b'e' => {
//|             benc.remove_prefix(1);
                    benc = &benc[1..];
//|
//|             if (auto const parent_type = stack.pop(*error); !parent_type)
//|             {
                    {
                        let parent_type = stack.pop(&mut *context.error);
                        if parent_type.is_none() {
//|                 err = EILSEQ;
                            err = libc::EILSEQ;
//|             }
                        }
//|             else
//|             {
                        else {
//|                 stack.tokenWalked();
                            stack.tokenWalked();
//|                 context.setTokenSpan(front, 1);
                            context.setTokenSpan(front, 1);
//|
//|                 if (auto const ok = *parent_type == ParserStack<MaxDepth>::ParentType::Array ? handler.EndArray(context) :
//|                                                                                                handler.EndDict(context);
//|                     !ok)
//|                 {
                            {
                                let ok = if parent_type.unwrap() == ParserStack__ParentType::Array {
                                    handler.EndArray(&mut context)
                                } else {
                                    handler.EndDict(&mut context)
                                };
                                if !ok {
//|                     err = ECANCELED;
                                    err = libc::ECANCELED;
//|                 }
                                }
                            }
//|             }
                        }
                    }
//|             break;
                    // [no-equivalent: break ends switch case]
                }
//|
//|         case '0':
//|         case '1':
//|         case '2':
//|         case '3':
//|         case '4':
//|         case '5':
//|         case '6':
//|         case '7':
//|         case '8':
//|         case '9': // string
                b'0' | b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' => {
//|             if (auto const sv = impl::ParseString(&benc); !sv)
//|             {
                    {
                        let sv = r#impl::ParseString(&mut benc);
                        if sv.is_none() {
//|                 err = EILSEQ;
                            err = libc::EILSEQ;
//|                 error->set(err, "Malformed benc? Unable to parse string");
                            context.error.set__3(err, c"Malformed benc? Unable to parse string".as_ptr());
//|             }
                        }
//|             else
//|             {
                        else {
//|                 context.setTokenSpan(front, std::data(benc) - front);
                            context.setTokenSpan(front, (stream_begin.len() - benc.len()) - front);
//|                 if (bool const ok = stack.expectingDictKey() ? handler.Key(*sv, context) : handler.String(*sv, context); !ok)
//|                 {
                            {
                                let ok: bool = if stack.expectingDictKey() {
                                    handler.Key(sv.unwrap(), &mut context)
                                } else {
                                    handler.String(sv.unwrap(), &mut context)
                                };
                                if !ok {
//|                     err = ECANCELED;
                                    err = libc::ECANCELED;
//|                 }
                                }
//|                 else
//|                 {
                                else {
//|                     stack.tokenWalked();
                                    stack.tokenWalked();
//|                 }
                                }
                            }
//|             }
                        }
                    }
//|             break;
                    // [no-equivalent: break ends switch case]
                }
//|
//|         default:
//|             err = EILSEQ;
                _ => {
                    err = libc::EILSEQ;
//|             error->set(err, "Malformed benc? invalid bencoded text");
                    context.error.set__3(err, c"Malformed benc? invalid bencoded text".as_ptr());
//|             break;
                    // [no-equivalent: break ends switch case]
                }
//|         }
            }
        }
//|
//|         if (stack.depth == 0)
//|         {
        if stack.depth == 0 {
//|             break;
            break;
//|         }
        }
//|     }
    }
//|
//|     if (setme_end != nullptr)
//|     {
    if let Some(setme_end) = setme_end {
//|         *setme_end = std::data(benc);
        *setme_end = benc.as_ptr() as *const c_char;
//|     }
    }
//|
//|     if (err != 0)
//|     {
    if err != 0 {
//|         errno = err;
        set_errno(err);
//|         return false;
        return false;
//|     }
    }
//|
//|     if (stack.depth != 0)
//|     {
    if stack.depth != 0 {
//|         err = EILSEQ;
        err = libc::EILSEQ;
//|         error->set(err, "premature end-of-data reached");
        error.set__3(err, c"premature end-of-data reached".as_ptr());
//|         errno = err;
        set_errno(err);
//|         return false;
        return false;
//|     }
    }
//|
//|     if (stack.stack[0].n_children_walked == 0)
//|     {
    if stack.stack[0].n_children_walked == 0 {
//|         err = EILSEQ;
        err = libc::EILSEQ;
//|         error->set(err, "no bencoded data to parse");
        error.set__3(err, c"no bencoded data to parse".as_ptr());
//|         errno = err;
        set_errno(err);
//|         return false;
        return false;
//|     }
    }
//|
//|     return true;
    return true;
//| }
}
//|
//| } // namespace transmission::benc
}
