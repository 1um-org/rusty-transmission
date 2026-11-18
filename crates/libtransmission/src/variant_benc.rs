use crate::*;
//@ upstream: libtransmission/variant-benc.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cctype> /* isdigit() */
use libc;
//| #include <cstddef> // size_t, std::byte
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // int64_t
// [no-equivalent: #include of C++ standard library]
//| #include <deque>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/compile.h>
// [no-equivalent: replaced library fmt]
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use std::io::Write;
//|
//| #include <small/vector.hpp>
// [no-equivalent: replaced library small]
//|
//| #define LIBTRANSMISSION_VARIANT_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/benc.h"
use crate::benc::*;
use crate::benc::benc;
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
use crate::shim::*;
use std::os::raw::c_char;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| auto constexpr MaxBencStrLength = size_t{ 128 * 1024 * 1024 }; // arbitrary
const MaxBencStrLength: usize = 128 * 1024 * 1024;
//|
//| // ---
//|
//| namespace transmission::benc::impl
// [gap: namespace transmission::benc::impl is split over benc.rs and this file; the module is crate::variant_benc::r#impl and benc.rs re-exports its two functions]
//| {
pub mod r#impl {
    use super::*;
//|
//| /**
//|  * The initial i and trailing e are beginning and ending delimiters.
//|  * You can have negative numbers such as i-3e. You cannot prefix the
//|  * number with a zero such as i04e. However, i0e is valid.
//|  * Example: i3e represents the integer "3"
//|  *
//|  * The maximum number of bit of this integer is unspecified,
//|  * but to handle it as a signed 64bit integer is mandatory to handle
//|  * "large files" aka .torrent for more that 4Gbyte
//|  */
//| std::optional<int64_t> ParseInt(std::string_view* benc)
//| {
pub fn ParseInt(benc: &mut &[u8]) -> Option<i64> {
//|     auto constexpr Prefix = "i"sv;
    const Prefix: &[u8] = sv!("i");
//|     auto constexpr Suffix = "e"sv;
    const Suffix: &[u8] = sv!("e");
//|
//|     // find the beginning delimiter
//|     auto walk = *benc;
    let mut walk: &[u8] = *benc;
//|     if (std::size(walk) < 3 || !tr_strv_starts_with(walk, Prefix))
//|     {
    if walk.len() < 3 || !tr_strv_starts_with__2(walk, Prefix) {
//|         return {};
        return None;
//|     }
    }
//|
//|     // find the ending delimiter
//|     walk.remove_prefix(std::size(Prefix));
    walk = &walk[Prefix.len()..];
//|     if (auto const pos = walk.find(Suffix); pos == std::string_view::npos)
//|     {
    {
        let pos = sv_find(walk, &Suffix);
        if pos == usize::MAX {
//|         return {};
            return None;
//|     }
        }
    }
//|
//|     // leading zeroes are not allowed
//|     if ((walk[0] == '0' && (isdigit(static_cast<unsigned char>(walk[1])) != 0)) ||
//|         (walk[0] == '-' && walk[1] == '0' && (isdigit(static_cast<unsigned char>(walk[2])) != 0)))
//|     {
    // [deviation: variant_benc.008]
    if (walk[0] == b'0' && walk[1].is_ascii_digit())
        || (walk[0] == b'-' && walk[1] == b'0' && walk[2].is_ascii_digit())
    {
//|         return {};
        return None;
//|     }
    }
//|
//|     // parse the string and make sure the next char is `Suffix`
//|     auto value = tr_num_parse<int64_t>(walk, &walk);
    let value = tr_num_parse::<i64>(walk, Some(&mut walk), 10);
//|     if (!value || !tr_strv_starts_with(walk, Suffix))
//|     {
    if value.is_none() || !tr_strv_starts_with__2(walk, Suffix) {
//|         return {};
        return None;
//|     }
    }
//|
//|     walk.remove_prefix(std::size(Suffix));
    walk = &walk[Suffix.len()..];
//|     *benc = walk;
    *benc = walk;
//|     return value;
    return value;
//| }
}
//|
//| /**
//|  * Byte strings are encoded as follows:
//|  * <string length encoded in base ten ASCII>:<string data>
//|  * Note that there is no constant beginning delimiter, and no ending delimiter.
//|  * Example: 4:spam represents the string "spam"
//|  */
//| std::optional<std::string_view> ParseString(std::string_view* benc)
//| {
pub fn ParseString<'a>(benc: &mut &'a [u8]) -> Option<&'a [u8]> {
//|     // find the ':' delimiter
//|     auto const colon_pos = benc->find(':');
    let colon_pos: usize = sv_find(*benc, &b':');
//|     if (colon_pos == std::string_view::npos)
//|     {
    if colon_pos == usize::MAX {
//|         return {};
        return None;
//|     }
    }
//|
//|     // get the string length
//|     auto svtmp = benc->substr(0, colon_pos);
    let mut svtmp: &[u8] = &(*benc)[0..colon_pos];
//|     if (!std::all_of(std::begin(svtmp), std::end(svtmp), [](auto ch) { return isdigit(static_cast<unsigned char>(ch)) != 0; }))
//|     {
    // [deviation: variant_benc.008]
    if !svtmp.iter().all(|ch| ch.is_ascii_digit()) {
//|         return {};
        return None;
//|     }
    }
//|
//|     auto const len = tr_num_parse<size_t>(svtmp, &svtmp);
    let len = tr_num_parse::<usize>(svtmp, Some(&mut svtmp), 10);
//|     if (!len || *len >= MaxBencStrLength)
//|     {
    if len.is_none() || len.unwrap() >= MaxBencStrLength {
//|         return {};
        return None;
//|     }
    }
//|
//|     // do we have `len` bytes of string data?
//|     svtmp = benc->substr(colon_pos + 1);
    svtmp = &(*benc)[colon_pos.wrapping_add(1)..];
//|     if (std::size(svtmp) < len)
//|     {
    if len.map_or(false, |l| svtmp.len() < l) {
//|         return {};
        return None;
//|     }
    }
//|
//|     auto const string = svtmp.substr(0, *len);
    let string = &svtmp[0..len.unwrap()];
//|     *benc = svtmp.substr(*len);
    *benc = &svtmp[len.unwrap()..];
//|     return string;
    return Some(string);
//| }
}
//|
//| } // namespace transmission::benc::impl
}
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace parse_helpers
//| {
// [gap: named namespace inside an anonymous namespace: private module whose items are pub so the enclosing module can use them]
mod parse_helpers {
    use super::*;
//| struct MyHandler : public transmission::benc::Handler
//| {
//|     tr_variant* const top_;
// [no-equivalent: field; see struct MyHandler below]
//|     bool inplace_;
// [no-equivalent: field; see struct MyHandler below]
//|     std::deque<tr_variant*> stack_;
// [no-equivalent: field; see struct MyHandler below]
//|     std::optional<tr_quark> key_;
// [no-equivalent: field; see struct MyHandler below]
//|
//|     MyHandler(tr_variant* top, bool inplace)
//|         : top_{ top }
//|         , inplace_{ inplace }
//|     {
impl MyHandler {
    pub fn new(top: *mut tr_variant, inplace: bool) -> Self {
        let mut this = Self {
            top_: top,
            inplace_: inplace,
            stack_: std::collections::VecDeque::new(),
            key_: None,
            skip_value_: false,
            dropped_: Vec::new(),
        };
//|     }
        this
    }
}
//|
//|     MyHandler(MyHandler&&) = delete;
// [no-equivalent: deleted special member]
//|     MyHandler(MyHandler const&) = delete;
// [no-equivalent: deleted special member]
//|     MyHandler& operator=(MyHandler&&) = delete;
// [no-equivalent: deleted special member]
//|     MyHandler& operator=(MyHandler const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     ~MyHandler() override = default;
// [no-equivalent: destructor is implicit]
//|
//|     bool Int64(int64_t value, Context const& /*context*/) final
//|     {
impl MyHandler {
    pub fn Int64(&mut self, value: i64, _: &mut benc::Handler__Context<'_, '_>) -> bool {
//|         auto* const variant = get_node();
        let variant: *mut tr_variant = self.get_node();
//|         if (variant == nullptr)
//|         {
        if variant.is_null() {
//|             return false;
            return false;
//|         }
        }
//|
//|         *variant = value;
        // [gap: tr_variant template operator= overload for Val = int64_t; ordinal assumed]
        node_mut(&variant).operator_assign(value);
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool String(std::string_view sv, Context const& /*context*/) final
//|     {
impl MyHandler {
    pub fn String(&mut self, sv: &[u8], _: &mut benc::Handler__Context<'_, '_>) -> bool {
//|         if (auto* const variant = get_node(); variant != nullptr)
        {
            let variant: *mut tr_variant = self.get_node();
//|         {
            if !variant.is_null() {
//|             *variant = inplace_ ? tr_variant::unmanaged_string(sv) : tr_variant{ sv };
                // [deviation: variant_benc.009] in-place parsing copies too: a view into `input` would outlive it (VARIANT-B2)
                *node_mut(&variant) = tr_variant::new__2(sv);
//|             return true;
                return true;
//|         }
            }
        }
//|
//|         return false;
        return false;
//|     }
    }
}
//|
//|     bool StartDict(Context const& /*context*/) final
//|     {
impl MyHandler {
    pub fn StartDict(&mut self, _: &mut benc::Handler__Context<'_, '_>) -> bool {
//|         auto* const variant = get_node();
        let variant: *mut tr_variant = self.get_node();
//|         if (variant == nullptr)
//|         {
        if variant.is_null() {
//|             return false;
            return false;
//|         }
        }
//|
//|         tr_variantInitDict(variant, 0);
        tr_variantInitDict(node_mut(&variant), 0);
//|         stack_.push_back(variant);
        self.stack_.push_back(variant);
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool Key(std::string_view sv, Context const& /*context*/) final
//|     {
impl MyHandler {
    pub fn Key(&mut self, sv: &[u8], _: &mut benc::Handler__Context<'_, '_>) -> bool {
//|         key_ = tr_quark_new(sv);
        // [deviation: variant_benc.010] unknown keys are interned only up to a cap (QUARK-GROWTH); past it the parse
        // succeeds and the key's value is consumed into a scratch node that is dropped with the handler
        self.key_ = tr_quark_new_parsed(sv);
        self.skip_value_ = self.key_.is_none();
//|
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool EndDict(Context const& /*context*/) final
//|     {
impl MyHandler {
    pub fn EndDict(&mut self, _: &mut benc::Handler__Context<'_, '_>) -> bool {
//|         if (std::empty(stack_))
//|         {
        if self.stack_.is_empty() {
//|             return false;
            return false;
//|         }
        }
//|
//|         stack_.pop_back();
        self.stack_.pop_back();
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool StartArray(Context const& /*context*/) final
//|     {
impl MyHandler {
    pub fn StartArray(&mut self, _: &mut benc::Handler__Context<'_, '_>) -> bool {
//|         auto* const variant = get_node();
        let variant: *mut tr_variant = self.get_node();
//|         if (variant == nullptr)
//|         {
        if variant.is_null() {
//|             return false;
            return false;
//|         }
        }
//|
//|         tr_variantInitList(variant, 0);
        tr_variantInitList(node_mut(&variant), 0);
//|         stack_.push_back(variant);
        self.stack_.push_back(variant);
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool EndArray(Context const& /*context*/) final
//|     {
impl MyHandler {
    pub fn EndArray(&mut self, _: &mut benc::Handler__Context<'_, '_>) -> bool {
//|         if (std::empty(stack_))
//|         {
        if self.stack_.is_empty() {
//|             return false;
            return false;
//|         }
        }
//|
//|         stack_.pop_back();
        self.stack_.pop_back();
//|         return true;
        return true;
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     tr_variant* get_node()
//|     {
impl MyHandler {
    fn get_node(&mut self) -> *mut tr_variant {
//|         tr_variant* node = nullptr;
        let mut node: *mut tr_variant = std::ptr::null_mut();
//|
//|         if (std::empty(stack_))
//|         {
        if self.stack_.is_empty() {
//|             node = top_;
            node = self.top_;
//|         }
        }
//|         else if (auto* parent = stack_.back(); parent != nullptr && parent->holds_alternative<tr_variant::Vector>())
//|         {
        else {
            let parent: *mut tr_variant = *self.stack_.back().unwrap();
            // [gap: tr_variant::holds_alternative<Val> template member; written with a turbofish]
            if !parent.is_null() && node_mut(&parent).holds_alternative::<tr_variant__Vector>() {
//|             node = tr_variantListAdd(parent);
                node = tr_variantListAdd(Some(node_mut(&parent)));
//|         }
            }
//|         else if (key_ && parent != nullptr && parent->holds_alternative<tr_variant::Map>())
//|         {
            else if self.key_.is_some() && !parent.is_null() && node_mut(&parent).holds_alternative::<tr_variant__Map>() {
//|             node = tr_variantDictAdd(parent, *key_);
                node = tr_variantDictAdd(Some(node_mut(&parent)), self.key_.unwrap());
//|             key_.reset();
                self.key_ = None;
//|         }
            }
            else if self.skip_value_ && !parent.is_null() && node_mut(&parent).holds_alternative::<tr_variant__Map>() {
                // [deviation: variant_benc.010] value of a key that could not be interned: parsed into a node nobody reads
                self.skip_value_ = false;
                self.dropped_.push(Box::new(tr_variant::new()));
                node = &mut **self.dropped_.last_mut().unwrap() as *mut tr_variant;
            }
        }
//|
//|         return node;
        return node;
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Debug)]
pub struct MyHandler {
    pub top_: *mut tr_variant,
    pub inplace_: bool,
    pub stack_: std::collections::VecDeque<*mut tr_variant>,
    pub key_: Option<tr_quark>,
    pub skip_value_: bool,
    pub dropped_: Vec<Box<tr_variant>>,
}
/// Reborrows a node of the tree under construction. Private to this module: every pointer passed in is
/// non-null and comes from `get_node()` (a node just added to the tree) or from `stack_` (nodes pushed by
/// StartDict/StartArray), all of which point into the tree rooted at `top_`, which outlives the parse; the
/// parse is single-threaded and each returned reference is used only for the duration of one call, so no
/// other reference to the same node is live. The result borrows the pointer variable `p`, so it cannot outlive
/// the caller's local; callers must not keep it across a call that re-enters or frees the tree.
fn node_mut(p: &*mut tr_variant) -> &mut tr_variant {
    let p = *p;
    debug_assert!(!p.is_null());
    // SAFETY: see the invariants documented above; p is a live, non-null, uniquely accessed tree node.
    unsafe { &mut *p }
}
impl<'a> benc::Handler<'a> for MyHandler {
    fn Int64(&mut self, a: i64, context: &mut benc::Handler__Context<'a, '_>) -> bool {
        MyHandler::Int64(self, a, context)
    }
    fn String(&mut self, a: &[u8], context: &mut benc::Handler__Context<'a, '_>) -> bool {
        MyHandler::String(self, a, context)
    }
    fn StartDict(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> bool {
        MyHandler::StartDict(self, context)
    }
    fn Key(&mut self, a: &'a [u8], context: &mut benc::Handler__Context<'a, '_>) -> bool {
        MyHandler::Key(self, a, context)
    }
    fn EndDict(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> bool {
        MyHandler::EndDict(self, context)
    }
    fn StartArray(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> bool {
        MyHandler::StartArray(self, context)
    }
    fn EndArray(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> bool {
        MyHandler::EndArray(self, context)
    }
}
//| } // namespace parse_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::optional<tr_variant> tr_variant_serde::parse_benc(std::string_view input)
//| {
// [gap: private member defined outside the module of its class; pub(crate) so variant.rs can call it]
impl tr_variant_serde {
    pub(crate) fn parse_benc(&mut self, input: &[u8]) -> Option<tr_variant> {
//|     using namespace parse_helpers;
        // [no-equivalent: using-directive]
        use parse_helpers::*;
//|     using Stack = transmission::benc::ParserStack<512>;
        type Stack = benc::ParserStack<512>;
//|
//|     auto top = tr_variant{};
        let mut top = tr_variant::new();
//|     auto stack = Stack{};
        let mut stack = Stack::default();
//|     auto handler = MyHandler{ &top, parse_inplace_ };
        let mut handler = MyHandler::new(&mut top as *mut tr_variant, self.parse_inplace_);
//|     if (transmission::benc::parse(input, stack, handler, &end_, &error_) && std::empty(stack))
//|     {
        if benc::parse(input, &mut stack, &mut handler, Some(&mut self.end_), Some(&mut self.error_)) && stack.empty() {
//|         return std::optional<tr_variant>{ std::move(top) };
            return Some(top);
//|     }
        }
//|
//|     return {};
        return None;
//| }
    }
}
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace to_string_helpers
//| {
mod to_string_helpers {
    use super::*;
//| using OutBuf = fmt::memory_buffer;
// [deviation: variant_benc.001]
pub type OutBuf = Vec<u8>;
//|
//| [[nodiscard]] auto sorted_entries(tr_variant::Map const& map)
//| {
pub fn sorted_entries(map: &tr_variant__Map) -> Vec<(&'static [u8], &tr_variant)> {
//|     static auto constexpr N = 32U;
    const N: u32 = 32;
//|     auto entries = small::vector<std::pair<std::string_view, tr_variant const*>, N>{};
    // [deviation: variant_benc.002]
    let mut entries: Vec<(&'static [u8], &tr_variant)> = Vec::new();
//|     entries.reserve(map.size());
    entries.reserve(map.size());
//|     for (auto const& [key, child] : map)
//|     {
    for (key, child) in map.iter() {
//|         entries.emplace_back(tr_quark_get_string_view(key), &child);
        entries.push((tr_quark_get_string_view(*key), child));
//|     }
    }
//|
//|     std::sort(std::begin(entries), std::end(entries));
    // pair<string_view, pointer> ordering: key first, then the address of the child
    entries.sort_unstable_by(|a, b| a.0.cmp(b.0).then_with(|| (a.1 as *const tr_variant).cmp(&(b.1 as *const tr_variant))));
//|     return entries;
    return entries;
//| }
}
//|
//| struct BencWriter
//| {
//|     void operator()(std::monostate /*unused*/) const
//|     {
impl BencWriter<'_> {
    pub fn operator_call(&self, _: ()) {
//|     }
    }
}
//|
//|     void operator()(std::nullptr_t) const
//|     {
impl BencWriter<'_> {
    // [gap: std::nullptr_t parameter written as ()]
    pub fn operator_call__2(&self, _: ()) {
//|         write_string(""sv);
        self.write_string(sv!(""));
//|     }
    }
}
//|
//|     void operator()(bool val) const
//|     {
impl BencWriter<'_> {
    pub fn operator_call__3(&self, val: bool) {
//|         append_literal(val ? "i1e"sv : "i0e"sv);
        self.append_literal(if val { sv!("i1e") } else { sv!("i0e") });
//|     }
    }
}
//|
//|     void operator()(int64_t val) const
//|     {
impl BencWriter<'_> {
    pub fn operator_call__4(&self, val: i64) {
//|         write_int(val);
        self.write_int(val);
//|     }
    }
}
//|
//|     void operator()(double val) const
//|     {
impl BencWriter<'_> {
    pub fn operator_call__5(&self, val: f64) {
//|         write_real(val);
        self.write_real(val);
//|     }
    }
}
//|
//|     void operator()(std::string_view sv) const
//|     {
impl BencWriter<'_> {
    pub fn operator_call__6(&self, sv: &[u8]) {
//|         write_string(sv);
        self.write_string(sv);
//|     }
    }
}
//|
//|     void operator()(tr_variant::Vector const& vec) const
//|     {
impl BencWriter<'_> {
    pub fn operator_call__7(&self, vec: &tr_variant__Vector) {
//|         out_.push_back('l');
        self.out_.borrow_mut().push(b'l');
//|         for (auto const& child : vec)
//|         {
        for child in vec.iter() {
//|             child.visit(*this);
            child.visit__2(*self);
//|         }
        }
//|         out_.push_back('e');
        self.out_.borrow_mut().push(b'e');
//|     }
    }
}
//|
//|     void operator()(tr_variant::Map const& map) const
//|     {
impl BencWriter<'_> {
    pub fn operator_call__8(&self, map: &tr_variant__Map) {
//|         out_.push_back('d');
        self.out_.borrow_mut().push(b'd');
//|         auto entries = sorted_entries(map);
        let mut entries = sorted_entries(map);
//|         for (auto const& [key, child] : entries)
//|         {
        for (key, child) in entries.iter() {
//|             write_string(key);
            self.write_string(key);
//|             child->visit(*this);
            child.visit__2(*self);
//|         }
        }
//|         out_.push_back('e');
        self.out_.borrow_mut().push(b'e');
//|     }
    }
}
//|
//|     OutBuf& out_;
// [no-equivalent: field; see struct BencWriter below]
//|
//| private:
// [no-equivalent: access specifier]
//|     void write_string(std::string_view sv) const
//|     {
impl BencWriter<'_> {
    fn write_string(&self, sv: &[u8]) {
//|         fmt::format_to(fmt::appender(out_), "{:d}:{:s}", std::size(sv), sv);
        bwrite!(self.out_.borrow_mut(), "{}:{}", sv.len(), B(sv));
//|     }
    }
}
//|
//|     void write_int(int64_t val) const
//|     {
impl BencWriter<'_> {
    fn write_int(&self, val: i64) {
//|         fmt::format_to(fmt::appender(out_), "i{:d}e", val);
        bwrite!(self.out_.borrow_mut(), "i{}e", val);
//|     }
    }
}
//|
//|     void write_real(double val) const
//|     {
impl BencWriter<'_> {
    fn write_real(&self, val: f64) {
//|         auto buf = std::array<char, 64>{};
//|         auto const* const out_ptr = fmt::format_to(std::data(buf), "{:f}", val);
        // [deviation: variant_benc.005]
        // [upstream-bug: UB-variant_benc-001]
        // [deviation: variant_benc.011] heap-formatted: no 64-byte limit (upstream overflows its buffer); non-finite values print as fmt does (nan, -nan, inf, -inf)
        let formatted: Vec<u8> = if val.is_nan() {
            if val.is_sign_negative() { b"-nan".to_vec() } else { b"nan".to_vec() }
        } else {
            bformat!("{:.6}", val)
        };
//|         write_string({ std::data(buf), static_cast<size_t>(out_ptr - std::data(buf)) });
        self.write_string(&formatted);
//|     }
    }
}
//|
//|     void append_literal(std::string_view literal) const
//|     {
impl BencWriter<'_> {
    fn append_literal(&self, literal: &[u8]) {
//|         out_.append(std::data(literal), std::data(literal) + std::size(literal));
        self.out_.borrow_mut().extend_from_slice(literal);
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct BencWriter<'a> {
    pub out_: &'a std::cell::RefCell<OutBuf>,
}
// [gap: the visitor protocol of tr_variant::visit__2 is not specified by the rulebook; BencWriter exposes operator_call..operator_call__8 and is passed by value (it is Copy)]
// [glue: R4.11] tr_variant__Visitor (variant.rs) has one method per alternative of the variant; std::string and std::string_view
// both select operator()(std::string_view), Vector and Map select the Vector/Map overloads (operator_call__7/__8 above).
impl tr_variant__Visitor for BencWriter<'_> {
    type Output = ();
    fn operator_call(&mut self, value: &()) { BencWriter::operator_call(self, *value) }
    fn operator_call__2(&mut self, value: &shim::nullptr_t) { BencWriter::operator_call__2(self, ()) }
    fn operator_call__3(&mut self, value: &bool) { BencWriter::operator_call__3(self, *value) }
    fn operator_call__4(&mut self, value: &i64) { BencWriter::operator_call__4(self, *value) }
    fn operator_call__5(&mut self, value: &f64) { BencWriter::operator_call__5(self, *value) }
    fn operator_call__6(&mut self, value: &Vec<u8>) { BencWriter::operator_call__6(self, value.as_slice()) }
    fn operator_call__7(&mut self, value: &[u8]) { BencWriter::operator_call__6(self, value) }
    fn operator_call__8(&mut self, value: &tr_variant__Vector) { BencWriter::operator_call__7(self, value) }
    fn operator_call__9(&mut self, value: &tr_variant__Map) { BencWriter::operator_call__8(self, value) }
}
//|
//| } // namespace to_string_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::string tr_variant_serde::to_benc_string(tr_variant const& var)
//| {
// [gap: private static member defined outside the module of its class; pub(crate) so variant.rs can call it]
impl tr_variant_serde {
    pub(crate) fn to_benc_string(var: &tr_variant) -> Vec<u8> {
//|     using namespace to_string_helpers;
        // [no-equivalent: using-directive]
        use to_string_helpers::*;
//|
//|     auto buf = OutBuf{};
        let buf = std::cell::RefCell::new(OutBuf::new());
//|     var.visit(BencWriter{ buf });
        var.visit__2(BencWriter { out_: &buf });
//|     return fmt::to_string(buf);
        // [deviation: variant_benc.006]
        return buf.into_inner();
//| }
    }
}
