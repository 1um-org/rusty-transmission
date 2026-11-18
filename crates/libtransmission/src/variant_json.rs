use crate::*;
//@ upstream: libtransmission/variant-json.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno> /* EILSEQ, EINVAL */
// [no-equivalent: #include of C++ standard library]
use libc;
//| #include <cstddef> // std::byte
// [no-equivalent: #include of C++ standard library]
use std::os::raw::c_char;
//| #include <cstdint> // uint16_t
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <stack>
// [no-equivalent: #include of C++ standard library]
use std::collections::VecDeque;
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <type_traits>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <variant>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
use std::fmt::Display;
//|
//| #include <small/vector.hpp>
// [no-equivalent: replaced library small]
//|
//| #include <rapidjson/encodedstream.h>
// [no-equivalent: replaced library rapidjson]
use crate::shim::rapidjson;
//| #include <rapidjson/encodings.h>
// [no-equivalent: replaced library rapidjson]
//| #include <rapidjson/error/en.h>
// [no-equivalent: replaced library rapidjson]
//| #include <rapidjson/memorystream.h>
// [no-equivalent: replaced library rapidjson]
//| #include <rapidjson/prettywriter.h>
// [no-equivalent: replaced library rapidjson]
//| #include <rapidjson/reader.h>
// [no-equivalent: replaced library rapidjson]
//| #include <rapidjson/stringbuffer.h>
// [no-equivalent: replaced library rapidjson]
//| #include <rapidjson/writer.h>
// [no-equivalent: replaced library rapidjson]
//|
//| #define LIBTRANSMISSION_VARIANT_MODULE
// [no-equivalent: include restriction]
//|
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace parse_helpers
//| {
// [gap: named namespace inside an anonymous namespace: private module whose items are pub so the enclosing module can use them]
mod parse_helpers {
    use super::*;
//| struct json_to_variant_handler : public rapidjson::BaseReaderHandler<>
//| {
//|     static_assert(std::is_same_v<Ch, char>);
// [no-equivalent: static_assert]
//|
//|     explicit json_to_variant_handler(tr_variant* const top)
//|     {
impl json_to_variant_handler {
    pub fn new() -> Self {
        let mut this = Self {
            prealloc_guess_: [0; json_to_variant_handler::MaxDepth],
            builder_: tr_variant_builder::new(),
        };
//|         stack_.emplace(top);
// [gap: the root is the builder's `top`; stack_.size() is builder_.depth() + 1]
//|     }
        this
    }
}
//|
//|     bool Null()
//|     {
impl json_to_variant_handler {
    pub fn Null(&mut self) -> bool {
//|         *get_leaf() = nullptr;
return self.add_leaf(shim::nullptr_t);
//|         return true;
//|     }
    }
}
//|
//|     bool Bool(bool const val)
//|     {
impl json_to_variant_handler {
    pub fn Bool(&mut self, val: bool) -> bool {
//|         *get_leaf() = val;
return self.add_leaf(val);
//|         return true;
//|     }
    }
}
//|
//|     bool Int(int const val)
//|     {
impl json_to_variant_handler {
    pub fn Int(&mut self, val: i32) -> bool {
//|         return Int64(val);
return self.Int64(val as i64);
//|     }
    }
}
//|
//|     bool Uint(unsigned const val)
//|     {
impl json_to_variant_handler {
    pub fn Uint(&mut self, val: u32) -> bool {
//|         return Uint64(val);
return self.Uint64(val as u64);
//|     }
    }
}
//|
//|     bool Int64(int64_t const val)
//|     {
impl json_to_variant_handler {
    pub fn Int64(&mut self, val: i64) -> bool {
//|         *get_leaf() = val;
return self.add_leaf(val);
//|         return true;
//|     }
    }
}
//|
//|     bool Uint64(uint64_t const val)
//|     {
impl json_to_variant_handler {
    pub fn Uint64(&mut self, val: u64) -> bool {
//|         return Int64(val);
// [deviation: variant_json.017] above i64::MAX the value becomes a double, not a wrapped negative integer (JSON-B7)
if val > i64::MAX as u64 {
    return self.Double(val as f64);
}
return self.Int64(val as i64);
//|     }
    }
}
//|
//|     bool Double(double const val)
//|     {
impl json_to_variant_handler {
    pub fn Double(&mut self, val: f64) -> bool {
//|         *get_leaf() = val;
return self.add_leaf(val);
//|         return true;
//|     }
    }
}
//|
//|     bool String(Ch const* const str, rapidjson::SizeType const len, bool const copy)
//|     {
impl json_to_variant_handler {
    pub fn String(&mut self, str: &[u8]) -> bool {
//|         *get_leaf() = copy ? tr_variant{ std::string_view{ str, len } } : tr_variant::unmanaged_string({ str, len });
// [gap: unmanaged_string() keeps a view of the parser input; the shim hands the handler a borrowed slice, assumed to be accepted as the view]
// [deviation: variant_json.015] always copies: a view into the parser input would outlive it (VARIANT-B2)
return self.add_leaf(tr_variant::new__2(str));
//|         return true;
//|     }
    }
}
//|
//|     bool StartObject()
//|     {
impl json_to_variant_handler {
    pub fn StartObject(&mut self) -> bool {
//|         if (auto* node = push_stack())
//|         {
{
// [deviation: variant_json.012]
// the container is built on the owned stack with the guess of its depth, then pushed (push_stack() fails at MaxDepth)
let guess = self.prealloc_guess();
let mut node = tr_variant::new();
tr_variantInitDict(&mut node, guess);
    if self.push_stack(node) {
//|             tr_variantInitDict(node, prealloc_guess());
//|             return true;
return true;
//|         }
    }
//|
//|         return false;
return false;
//|     }
    }
    }
}
//|
//|     bool Key(Ch const* const str, rapidjson::SizeType const len, bool const copy)
//|     {
impl json_to_variant_handler {
    pub fn Key(&mut self, str: &[u8]) -> bool {
//|         if (copy)
//|         {
// [gap: the rapidjson `copy` flag is not needed: both branches stored an owned key (RW-04)]
//|             key_buf_.assign(str, len);
// [deviation: variant_json.012]
self.builder_.set_key(tr_variant__MapKey::from_bytes(str));
//|             cur_key_ = key_buf_;
//|         }
//|         else
//|         {
//|             cur_key_ = std::string_view{ str, len };
//|         }
//|         return true;
return true;
//|     }
    }
}
//|
//|     bool EndObject(rapidjson::SizeType const len)
//|     {
impl json_to_variant_handler {
    pub fn EndObject(&mut self, len: rapidjson::SizeType) -> bool {
//|         pop_stack(len);
self.pop_stack(len);
//|         return true;
return true;
//|     }
    }
}
//|
//|     bool StartArray()
//|     {
impl json_to_variant_handler {
    pub fn StartArray(&mut self) -> bool {
//|         if (auto* node = push_stack())
//|         {
{
// [deviation: variant_json.012]
// the container is built on the owned stack with the guess of its depth, then pushed (push_stack() fails at MaxDepth)
let guess = self.prealloc_guess();
let mut node = tr_variant::new();
tr_variantInitList(&mut node, guess);
    if self.push_stack(node) {
//|             tr_variantInitList(node, prealloc_guess());
//|             return true;
return true;
//|         }
    }
//|
//|         return false;
return false;
//|     }
    }
    }
}
//|
//|     bool EndArray(rapidjson::SizeType const len)
//|     {
impl json_to_variant_handler {
    pub fn EndArray(&mut self, len: rapidjson::SizeType) -> bool {
//|         pop_stack(len);
self.pop_stack(len);
//|         return true;
return true;
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     [[nodiscard]] size_t prealloc_guess() const noexcept
//|     {
impl json_to_variant_handler {
    fn prealloc_guess(&self) -> usize {
//|         auto const depth = std::size(stack_);
let depth: usize = self.builder_.depth() + 1;
//|         return depth < MaxDepth ? prealloc_guess_[depth] : 0;
return if depth < json_to_variant_handler::MaxDepth { self.prealloc_guess_[depth] } else { 0 };
//|     }
    }
}
//|
//|     tr_variant* push_stack() noexcept
//|     {
impl json_to_variant_handler {
    fn push_stack(&mut self, node: tr_variant) -> bool {
//|         return std::size(stack_) < MaxDepth ? stack_.emplace(get_leaf()) : nullptr;
// the depth cap is the Reader's (Reader::with_max_depth(MaxDepth))
return self.builder_.push(node);
//|     }
    }
}
//|
//|     void pop_stack(rapidjson::SizeType const len) noexcept
//|     {
impl json_to_variant_handler {
    fn pop_stack(&mut self, len: rapidjson::SizeType) {
//| #ifdef TR_ENABLE_ASSERTS
// [no-equivalent: preprocessor directive]
//|         if (auto* top = stack_.top(); top->holds_alternative<tr_variant::Vector>())
//|         {
#[cfg(debug_assertions)]
{
    let top: &mut tr_variant = self.builder_.last_mut().unwrap();
    if top.holds_alternative::<tr_variant__Vector>() {
//|             TR_ASSERT(std::size(*top->get_if<tr_variant::Vector>()) == len);
TR_ASSERT!(top.get_if::<tr_variant__Vector>().unwrap().len() == len as usize);
//|         }
    }
//|         else if (top->holds_alternative<tr_variant::Map>())
//|         {
else if top.holds_alternative::<tr_variant__Map>() {
//|             TR_ASSERT(std::size(*top->get_if<tr_variant::Map>()) == len);
// [deviation: variant_json.016] duplicate keys in one object share an entry, so the map can be smaller than the parsed length
TR_ASSERT!(top.get_if::<tr_variant__Map>().unwrap().size() <= len as usize);
//|         }
    }
}
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|         auto const depth = std::size(stack_);
let depth: usize = self.builder_.depth() + 1;
//|         stack_.pop();
// [gap: closing moves the container into its parent]
let popped = self.builder_.pop();
//|         TR_ASSERT(!std::empty(stack_));
TR_ASSERT!(popped);
//|         if (depth < MaxDepth)
//|         {
if depth < json_to_variant_handler::MaxDepth {
//|             prealloc_guess_[depth] = len;
self.prealloc_guess_[depth] = len as usize;
//|         }
}
//|     }
    }
}
//|
//|     tr_variant* get_leaf()
//|     {
//|         auto* const parent = stack_.top();
//|         TR_ASSERT(parent != nullptr);
//|
//|         if (parent->holds_alternative<tr_variant::Vector>())
//|         {
//|             return tr_variantListAdd(parent);
//|         }
//|         if (parent->holds_alternative<tr_variant::Map>())
//|         {
//|             TR_ASSERT(!std::empty(cur_key_));
// [deviation: variant_json.018] empty keys are accepted, as the parser accepts them (X-DEBUG-ASSERTS)
//|             auto tmp = std::string_view{};
// [deviation: variant_json.012]
//|             std::swap(cur_key_, tmp);
//|             return tr_variantDictAdd(parent, tr_quark_new(tmp));
// [deviation: variant_json.016] the key is a lookup, never an intern (QUARK-GROWTH): an unknown key is kept as owned bytes
//|         }
//|
//|         return parent;
//|     }
//|
//|     /* arbitrary value... this is much deeper than our code goes */
//|     static auto constexpr MaxDepth = size_t{ 64 };
impl json_to_variant_handler {
    pub(crate) const MaxDepth: usize = 64;
}
// [deviation: variant_json.012]
impl json_to_variant_handler {
    // get_leaf() with a finished scalar: the builder puts it in the next slot of the innermost container
    fn add_leaf<Val: tr_variant__Val>(&mut self, val: Val) -> bool {
        let mut leaf = tr_variant::new();
        leaf.operator_assign(val);
        self.builder_.leaf(leaf)
    }
}
//|
//|     /* A very common pattern is for a container's children to be similar,
//|      * e.g. they may all be objects with the same set of keys. So when
//|      * a container is popped off the stack, remember its size to use as
//|      * a preallocation heuristic for the next container at that depth. */
//|     std::array<size_t, MaxDepth> prealloc_guess_{};
// [no-equivalent: field; see struct json_to_variant_handler below]
//|
//|     std::string key_buf_;
// [no-equivalent: field; see struct json_to_variant_handler below]
//|     std::string_view cur_key_;
// [no-equivalent: field; see struct json_to_variant_handler below]
//|     std::stack<tr_variant*> stack_;
// [no-equivalent: field; see struct json_to_variant_handler below]
//| };
// [deviation: variant_json.001]
#[repr(C)]
#[derive(Debug)]
pub struct json_to_variant_handler {
    prealloc_guess_: [usize; json_to_variant_handler::MaxDepth],
    pub(crate) builder_: tr_variant_builder,
}
impl rapidjson::Handler for json_to_variant_handler {
    fn Null(&mut self) -> bool { json_to_variant_handler::Null(self) }
    fn Bool(&mut self, val: bool) -> bool { json_to_variant_handler::Bool(self, val) }
    fn Int(&mut self, val: i32) -> bool { json_to_variant_handler::Int(self, val) }
    fn Uint(&mut self, val: u32) -> bool { json_to_variant_handler::Uint(self, val) }
    fn Int64(&mut self, val: i64) -> bool { json_to_variant_handler::Int64(self, val) }
    fn Uint64(&mut self, val: u64) -> bool { json_to_variant_handler::Uint64(self, val) }
    fn Double(&mut self, val: f64) -> bool { json_to_variant_handler::Double(self, val) }
    fn String(&mut self, str: &[u8], _copy: bool) -> bool { json_to_variant_handler::String(self, str) }
    fn StartObject(&mut self) -> bool { json_to_variant_handler::StartObject(self) }
    fn Key(&mut self, str: &[u8], _copy: bool) -> bool { json_to_variant_handler::Key(self, str) }
    fn EndObject(&mut self, len: rapidjson::SizeType) -> bool { json_to_variant_handler::EndObject(self, len) }
    fn StartArray(&mut self) -> bool { json_to_variant_handler::StartArray(self) }
    fn EndArray(&mut self, len: rapidjson::SizeType) -> bool { json_to_variant_handler::EndArray(self, len) }
}
//| } // namespace parse_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::optional<tr_variant> tr_variant_serde::parse_json(std::string_view input)
//| {
// [gap: private member defined outside the module of its class; pub(crate) so variant.rs can call it]
impl tr_variant_serde {
    pub(crate) fn parse_json(&mut self, input: &[u8]) -> Option<tr_variant> {
//|     auto* begin = std::data(input);
let mut begin: *const u8 = input.as_ptr();
//|     if (begin == nullptr)
//|     {
if begin.is_null() {
//|         // RapidJSON will dereference a nullptr otherwise
//|         begin = "";
begin = c"".as_ptr() as *const u8;
//|     }
}
//|
//|     auto const size = std::size(input);
let size: usize = input.len();
//|     auto top = tr_variant{};
// [gap: `top` lives in the handler's builder]
//|     auto handler = parse_helpers::json_to_variant_handler{ &top };
let mut handler = parse_helpers::json_to_variant_handler::new();
//|     auto ms = rapidjson::MemoryStream{ begin, size };
// [deviation: variant_json.002]
let mut ms = rapidjson::MemoryStream::new(input);
//|     auto eis = rapidjson::AutoUTFInputStream<unsigned, rapidjson::MemoryStream>{ ms };
let mut eis = rapidjson::AutoUTFInputStream::new(ms);
//|     auto reader = rapidjson::GenericReader<rapidjson::AutoUTF<unsigned>, rapidjson::UTF8<char>>{};
let mut reader = rapidjson::Reader::with_max_depth(parse_helpers::json_to_variant_handler::MaxDepth);
//|     reader.Parse<rapidjson::kParseStopWhenDoneFlag>(eis, handler);
// [deviation: variant_json.003]
reader.parse(&mut eis, &mut handler, rapidjson::ParseFlags::StopWhenDone);
//|
//|     // Due to the nature of how AutoUTFInputStream works, when AutoUTFInputStream
//|     // is used with MemoryStream, the read cursor position is always 1 ahead of
//|     // the current character (unless the end of stream is reached).
//|     auto const pos = eis.Peek() == '\0' ? eis.Tell() : eis.Tell() - 1U;
let pos: usize = if eis.Peek() == 0 { eis.Tell() } else { eis.Tell().wrapping_sub(1) };
//|     end_ = begin + pos;
// pos is at most size, so begin + pos stays inside (or one past) the input; the pointer is only stored, never dereferenced here
self.end_ = begin.wrapping_add(pos) as *const c_char;
//|
//|     if (!reader.HasParseError())
//|     {
if !reader.HasParseError() {
//|         return std::optional<tr_variant>{ std::move(top) };
return Some(handler.builder_.finish());
//|     }
}
//|     if (auto err_code = reader.GetParseErrorCode(); err_code == rapidjson::kParseErrorDocumentEmpty)
//|     {
{
    let err_code = reader.GetParseErrorCode();
    if err_code == rapidjson::ParseErrorCode::kParseErrorDocumentEmpty {
//|         error_.set(EINVAL, "No content");
self.error_.set__3(libc::EINVAL, c"No content".as_ptr());
//|     }
    }
//|     else if (err_code == rapidjson::kParseErrorTermination)
//|     {
else if err_code == rapidjson::ParseErrorCode::kParseErrorTermination {
//|         error_.set(E2BIG, "Max stack depth reached; unable to continue parsing");
self.error_.set__3(libc::E2BIG, c"Max stack depth reached; unable to continue parsing".as_ptr());
//|     }
}
//|     else
//|     {
else {
//|         error_.set(
//|             EILSEQ,
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't parse JSON at position {position} '{text}': {error} ({error_code})")),
//|                 fmt::arg("position", pos),
//|                 fmt::arg("text", std::string_view{ begin + pos, std::min(size_t{ 16U }, size - pos) }),
//|                 fmt::arg("error", rapidjson::GetParseError_En(err_code)),
//|                 fmt::arg("error_code", static_cast<std::underlying_type_t<decltype(err_code)>>(err_code))));
//|     }
// [deviation: variant_json.004]
// [deviation: variant_json.013]
let tail: &[u8] = &input[std::cmp::min(pos, size)..];
self.error_.set(libc::EILSEQ, fmt_runtime(__!(b"Couldn't parse JSON at position {position} '{text}': {error} ({error_code})"), &[("position", &pos as &dyn Display), ("text", &B(&tail[..std::cmp::min(16usize, tail.len())]) as &dyn Display), ("error", &rapidjson::GetParseError_En(err_code) as &dyn Display), ("error_code", &(err_code as i32) as &dyn Display)]));
    }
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
// [gap: named namespace inside an anonymous namespace: private module whose items are pub so the enclosing module can use them]
mod to_string_helpers {
    use super::*;
//| // implements RapidJSON's write-only stream concept using fmt::memory_buffer.
//| // See <rapidjson/stream.h> for details.
//| struct FmtOutputStream
//| {
//|     using Ch = char;
pub type FmtOutputStream__Ch = u8;
//|
//|     void Put(Ch const ch)
//|     {
impl FmtOutputStream {
    pub fn Put(&mut self, ch: u8) {
//|         buf_.push_back(ch);
self.buf_.push(ch);
//|     }
    }
}
//|
//|     void Flush()
//|     {
impl FmtOutputStream {
    pub fn Flush(&mut self) {
//|     }
    }
}
//|
//|     [[nodiscard]] std::string to_string() const
//|     {
impl FmtOutputStream {
    pub fn to_string(&self) -> Vec<u8> {
//|         return fmt::to_string(buf_);
// [deviation: variant_json.005]
return self.buf_.clone();
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     fmt::memory_buffer buf_;
// [no-equivalent: field; see struct FmtOutputStream below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct FmtOutputStream {
    buf_: Vec<u8>,
}
impl Default for FmtOutputStream {
    fn default() -> Self {
        Self { buf_: Vec::new() }
    }
}
impl rapidjson::OutputStream for FmtOutputStream {
    fn Put(&mut self, ch: u8) { FmtOutputStream::Put(self, ch) }
    fn Flush(&mut self) { FmtOutputStream::Flush(self) }
}
//|
//| [[nodiscard]] auto sorted_entries(tr_variant::Map const& map)
//| {
pub fn sorted_entries(map: &tr_variant__Map) -> Vec<(&[u8], &tr_variant)> {
//|     static auto constexpr N = 32U;
const N: u32 = 32;
//|     auto entries = small::vector<std::pair<std::string_view, tr_variant const*>, N>{};
// [deviation: variant_json.006]
// [deviation: variant_json.014]
let mut entries: Vec<(&[u8], &tr_variant)> = Vec::new();
//|     entries.reserve(map.size());
entries.reserve(map.size());
//|     for (auto const& [key, child] : map)
//|     {
// [deviation: variant_json.016] the key bytes come from the map key itself (never interned)
for (key, child) in map.iter_keys() {
//|         entries.emplace_back(tr_quark_get_string_view(key), &child);
entries.push((key.bytes(), child));
//|     }
}
//|     std::sort(std::begin(entries), std::end(entries));
entries.sort_unstable_by(|a, b| a.0.cmp(b.0).then_with(|| (a.1 as *const tr_variant).cmp(&(b.1 as *const tr_variant))));
//|     return entries;
return entries;
//| }
}
//|
//| template<typename WriterT>
//| struct JsonWriter
//| {
//|     WriterT& writer;
// [no-equivalent: field; see struct JsonWriter below]
//|
//|     void operator()(std::monostate /*unused*/) const
//|     {
// [gap: the visitor protocol of tr_variant::visit__2 is not specified by the rulebook; JsonWriter exposes operator_call..operator_call__8 (monostate, nullptr_t, bool, int64_t, double, string_view, Vector, Map) and is passed by value (it is Copy)]
impl<WriterT: rapidjson::JsonOut> JsonWriter<'_, WriterT> {
    pub fn operator_call(&mut self, _: ()) {
//|     }
    }
}
//|
//|     void operator()(std::nullptr_t) const
//|     {
// [gap: std::nullptr_t parameter written as ()]
impl<WriterT: rapidjson::JsonOut> JsonWriter<'_, WriterT> {
    pub fn operator_call__2(&mut self, _: ()) {
//|         writer.Null();
self.writer.Null();
//|     }
    }
}
//|
//|     void operator()(bool const val) const
//|     {
impl<WriterT: rapidjson::JsonOut> JsonWriter<'_, WriterT> {
    pub fn operator_call__3(&mut self, val: bool) {
//|         writer.Bool(val);
self.writer.Bool(val);
//|     }
    }
}
//|
//|     void operator()(int64_t const val) const
//|     {
impl<WriterT: rapidjson::JsonOut> JsonWriter<'_, WriterT> {
    pub fn operator_call__4(&mut self, val: i64) {
//|         writer.Int64(val);
self.writer.Int64(val);
//|     }
    }
}
//|
//|     void operator()(double const val) const
//|     {
impl<WriterT: rapidjson::JsonOut> JsonWriter<'_, WriterT> {
    pub fn operator_call__5(&mut self, val: f64) {
//|         writer.Double(val);
// [deviation: variant_json.011]
// [p6-fix: UB-rpc-402] rapidjson writes nothing for NaN/inf, leaving `"key":,`; write JSON null instead
if !val.is_finite() { self.writer.Null(); } else { self.writer.Double(val); } // [p6-fix: UB-rpc-402]
//|     }
    }
}
//|
//|     void operator()(std::string_view const val) const
//|     {
impl<WriterT: rapidjson::JsonOut> JsonWriter<'_, WriterT> {
    pub fn operator_call__6(&mut self, val: &[u8]) {
//|         // workaround for this issue: in Writer::String() at
//|         // rapidjson/writer.h:205: `RAPIDJSON_ASSERT(str != 0);`
//|         // that fails when val.data() is nullptr when val.empty()
//|         char const* data = std::data(val);
// a slice's data pointer is never null, so the empty-string workaround below is not needed
//|         writer.String(data != nullptr ? data : "", std::size(val));
self.writer.String(val);
//|     }
    }
}
//|
//|     void operator()(tr_variant::Vector const& val) const
//|     {
impl<WriterT: rapidjson::JsonOut> JsonWriter<'_, WriterT> {
    pub fn operator_call__7(&mut self, val: &tr_variant__Vector) {
//|         writer.StartArray();
self.writer.StartArray();
//|         for (auto const& child : val)
//|         {
for child in val.iter() {
//|             child.visit(*this);
write_value(&mut *self.writer, child);
//|         }
}
//|         writer.EndArray();
self.writer.EndArray();
//|     }
    }
}
//|
//|     void operator()(tr_variant::Map const& val) const
//|     {
impl<WriterT: rapidjson::JsonOut> JsonWriter<'_, WriterT> {
    pub fn operator_call__8(&mut self, val: &tr_variant__Map) {
//|         writer.StartObject();
self.writer.StartObject();
//|         for (auto const& [key, child] : sorted_entries(val))
//|         {
for (key, child) in sorted_entries(val).iter() {
//|             writer.Key(std::data(key), std::size(key));
self.writer.Key(key);
//|             child->visit(*this);
write_value(&mut *self.writer, child);
//|         }
}
//|         writer.EndObject();
self.writer.EndObject();
//|     }
    }
}
//| };
// [deviation: variant_json.013]
#[repr(C)]
pub struct JsonWriter<'w, WriterT> {
    pub writer: &'w mut WriterT,
}
// RW-04: the one recursive writer; containers recurse through JsonWriter::operator_call__7/__8
pub fn write_value<W: rapidjson::JsonOut>(writer: &mut W, var: &tr_variant) {
    var.visit__2(JsonWriter { writer });
}
// [gap: template argument WriterT is one of rapidjson::Writer / rapidjson::PrettyWriter; they share rapidjson::JsonOut (RW-04)]
// [glue: R4.11] tr_variant__Visitor (variant.rs) has one method per alternative of the variant; std::string and std::string_view
// both select operator()(std::string_view); Vector and Map select operator_call__7/__8 above.
impl<WriterT: rapidjson::JsonOut> tr_variant__Visitor for JsonWriter<'_, WriterT> {
    type Output = ();
    fn operator_call(&mut self, value: &()) { JsonWriter::<'_, WriterT>::operator_call(self, *value) }
    fn operator_call__2(&mut self, value: &shim::nullptr_t) { JsonWriter::<'_, WriterT>::operator_call__2(self, ()) }
    fn operator_call__3(&mut self, value: &bool) { JsonWriter::<'_, WriterT>::operator_call__3(self, *value) }
    fn operator_call__4(&mut self, value: &i64) { JsonWriter::<'_, WriterT>::operator_call__4(self, *value) }
    fn operator_call__5(&mut self, value: &f64) { JsonWriter::<'_, WriterT>::operator_call__5(self, *value) }
    fn operator_call__6(&mut self, value: &Vec<u8>) { JsonWriter::<'_, WriterT>::operator_call__6(self, value.as_slice()) }
    fn operator_call__7(&mut self, value: &[u8]) { JsonWriter::<'_, WriterT>::operator_call__6(self, value) }
    fn operator_call__8(&mut self, value: &tr_variant__Vector) { JsonWriter::<'_, WriterT>::operator_call__7(self, value) }
    fn operator_call__9(&mut self, value: &tr_variant__Map) { JsonWriter::<'_, WriterT>::operator_call__8(self, value) }
}
//|
//| template<typename WriterT>
//| JsonWriter(WriterT&) -> JsonWriter<WriterT>;
// [no-equivalent: deduction guide]
//|
//| } // namespace to_string_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::string tr_variant_serde::to_json_string(tr_variant const& var) const
//| {
// [gap: private member defined outside the module of its class; pub(crate) so variant.rs can call it]
impl tr_variant_serde {
    pub(crate) fn to_json_string(&self, var: &tr_variant) -> Vec<u8> {
//|     using namespace to_string_helpers;
use to_string_helpers::*;
//|
//|     auto buf = FmtOutputStream{};
let mut buf = FmtOutputStream::default();
//|     if (compact_)
//|     {
if self.compact_ {
//|         auto writer = rapidjson::Writer{ buf };
// [deviation: variant_json.007]
let mut writer = rapidjson::Writer::new(&mut buf);
//|         var.visit(JsonWriter{ writer });
write_value(&mut writer, var);
//|     }
}
//|     else
//|     {
else {
//|         // Explicitly specify template parameter to workaround
//|         // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=85790
//|         auto writer = rapidjson::PrettyWriter<FmtOutputStream>{ buf };
// [deviation: variant_json.008]
let mut writer = rapidjson::PrettyWriter::<FmtOutputStream>::new(&mut buf);
//|         var.visit(JsonWriter{ writer });
write_value(&mut writer, var);
//|     }
}
//|     return buf.to_string();
return buf.to_string();
//| }
    }
}

// RW-04 golden tests: byte-exact JSON output (compact and pretty) and the depth cap
#[cfg(test)]
mod rw04_golden_tests {
    use super::*;

    fn render(var: &tr_variant, compact: bool) -> Vec<u8> {
        let mut serde = tr_variant_serde::json();
        if compact {
            serde.compact_ = true;
        }
        serde.to_string(var)
    }

    fn parsed(input: &[u8]) -> tr_variant {
        tr_variant_serde::json().parse(input).unwrap()
    }

    #[test]
    fn golden_nested_containers() {
        let var = parsed(br#"{"t":true,"b":[1,2.5,"x",[],{}],"a":{"k":null,"e":[]},"n":[[1],[2,[3]]]}"#);
        assert_eq!(
            render(&var, true),
            br#"{"a":{"e":[],"k":null},"b":[1,2.5,"x",[],{}],"n":[[1],[2,[3]]],"t":true}"#.to_vec()
        );
        let pretty = b"{\n    \"a\": {\n        \"e\": [],\n        \"k\": null\n    },\n    \"b\": [\n        1,\n        2.5,\n        \"x\",\n        [],\n        {}\n    ],\n    \"n\": [\n        [\n            1\n        ],\n        [\n            2,\n            [\n                3\n            ]\n        ]\n    ],\n    \"t\": true\n}";
        assert_eq!(render(&var, false), pretty.to_vec());
        assert_eq!(render(&parsed(b"[]"), true), b"[]".to_vec());
        assert_eq!(render(&parsed(b"{}"), false), b"{}".to_vec());
        assert_eq!(render(&parsed(b"7"), false), b"7".to_vec());
    }

    #[test]
    fn golden_escapes_and_utf8() {
        let mut var = tr_variant::new();
        tr_variantInitList(&mut var, 0);
        tr_variantListAddStr(Some(&mut var), b"a\"b\\c\n\r\t\x08\x0c\x01\x1f\x7f/\xc3\xa9\xe2\x82\xac");
        tr_variantListAddStr(Some(&mut var), b"");
        assert_eq!(
            render(&var, true),
            b"[\"a\\\"b\\\\c\\n\\r\\t\\b\\f\\u0001\\u001F\x7f/\xc3\xa9\xe2\x82\xac\",\"\"]".to_vec()
        );
        assert_eq!(
            render(&var, false),
            b"[\n    \"a\\\"b\\\\c\\n\\r\\t\\b\\f\\u0001\\u001F\x7f/\xc3\xa9\xe2\x82\xac\",\n    \"\"\n]".to_vec()
        );
        // parse of the escaped text gives the original bytes back
        let back = parsed(&render(&var, true));
        assert_eq!(render(&back, true), render(&var, true));
    }

    #[test]
    fn golden_nan_and_inf_become_null() {
        let mut var = tr_variant::new();
        tr_variantInitList(&mut var, 0);
        tr_variantListAddReal(Some(&mut var), f64::NAN);
        tr_variantListAddReal(Some(&mut var), f64::INFINITY);
        tr_variantListAddReal(Some(&mut var), f64::NEG_INFINITY);
        tr_variantListAddReal(Some(&mut var), 1.5);
        assert_eq!(render(&var, true), b"[null,null,null,1.5]".to_vec());
        assert_eq!(render(&var, false), b"[\n    null,\n    null,\n    null,\n    1.5\n]".to_vec());
    }

    #[test]
    fn golden_max_depth_error() {
        let nested = |n: usize| [vec![b'['; n], vec![b']'; n]].concat();
        let mut ok = tr_variant_serde::json();
        assert!(ok.parse(&nested(63)).is_some());
        let mut serde = tr_variant_serde::json();
        assert!(serde.parse(&nested(64)).is_none());
        assert_eq!(serde.error_.code(), libc::E2BIG);
        assert_eq!(
            serde.error_.message(),
            b"Max stack depth reached; unable to continue parsing".as_slice()
        );
        let objs = [b"{\"a\":".repeat(64), b"1".to_vec(), b"}".repeat(64)].concat();
        let mut serde = tr_variant_serde::json();
        assert!(serde.parse(&objs).is_none());
        assert_eq!(serde.error_.code(), libc::E2BIG);
    }
}
