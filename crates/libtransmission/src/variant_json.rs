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
    pub fn new(top: *mut tr_variant) -> Self {
        let mut this = Self {
            prealloc_guess_: [0; json_to_variant_handler::MaxDepth],
            key_buf_: Vec::new(),
            cur_key_: &[] as &[u8] as *const [u8],
            stack_: VecDeque::new(),
        };
//|         stack_.emplace(top);
this.stack_.push_back(top);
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
// SAFETY: get_leaf() returns a live node of the tree under construction.
// [deviation: variant_json.010]
unsafe { (*self.get_leaf()).operator_assign(std_nullptr_t); }
//|         return true;
return true;
//|     }
    }
}
//|
//|     bool Bool(bool const val)
//|     {
impl json_to_variant_handler {
    pub fn Bool(&mut self, val: bool) -> bool {
//|         *get_leaf() = val;
// SAFETY: get_leaf() returns a live node of the tree under construction.
unsafe { (*self.get_leaf()).operator_assign(val); }
//|         return true;
return true;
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
// SAFETY: get_leaf() returns a live node of the tree under construction.
unsafe { (*self.get_leaf()).operator_assign(val); }
//|         return true;
return true;
//|     }
    }
}
//|
//|     bool Uint64(uint64_t const val)
//|     {
impl json_to_variant_handler {
    pub fn Uint64(&mut self, val: u64) -> bool {
//|         return Int64(val);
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
// SAFETY: get_leaf() returns a live node of the tree under construction.
unsafe { (*self.get_leaf()).operator_assign(val); }
//|         return true;
return true;
//|     }
    }
}
//|
//|     bool String(Ch const* const str, rapidjson::SizeType const len, bool const copy)
//|     {
impl json_to_variant_handler {
    pub fn String(&mut self, str: &[u8], copy: bool) -> bool {
//|         *get_leaf() = copy ? tr_variant{ std::string_view{ str, len } } : tr_variant::unmanaged_string({ str, len });
// [gap: unmanaged_string() keeps a view of the parser input; the shim hands the handler a borrowed slice, assumed to be accepted as the view]
// SAFETY: get_leaf() returns a live node of the tree under construction.
unsafe { (*self.get_leaf()).operator_assign(if copy { tr_variant::new__2(str) } else { tr_variant::unmanaged_string(str) }); }
//|         return true;
return true;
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
    let node: *mut tr_variant = self.push_stack();
    if !node.is_null() {
//|             tr_variantInitDict(node, prealloc_guess());
// SAFETY: node is a live node of the tree under construction, returned by push_stack().
unsafe { tr_variantInitDict(&mut *node, self.prealloc_guess()); }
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
    pub fn Key(&mut self, str: &[u8], copy: bool) -> bool {
//|         if (copy)
//|         {
if copy {
//|             key_buf_.assign(str, len);
// [gap: stored string_view]
self.key_buf_ = str.to_vec();
//|             cur_key_ = key_buf_;
self.cur_key_ = &self.key_buf_[..] as *const [u8];
//|         }
}
//|         else
//|         {
else {
//|             cur_key_ = std::string_view{ str, len };
self.cur_key_ = str as *const [u8];
//|         }
}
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
    let node: *mut tr_variant = self.push_stack();
    if !node.is_null() {
//|             tr_variantInitList(node, prealloc_guess());
// SAFETY: node is a live node of the tree under construction, returned by push_stack().
unsafe { tr_variantInitList(&mut *node, self.prealloc_guess()); }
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
    #[must_use]
    fn prealloc_guess(&self) -> usize {
//|         auto const depth = std::size(stack_);
let depth: usize = self.stack_.len();
//|         return depth < MaxDepth ? prealloc_guess_[depth] : 0;
return if depth < json_to_variant_handler::MaxDepth { self.prealloc_guess_[depth] } else { 0 };
//|     }
    }
}
//|
//|     tr_variant* push_stack() noexcept
//|     {
impl json_to_variant_handler {
    fn push_stack(&mut self) -> *mut tr_variant {
//|         return std::size(stack_) < MaxDepth ? stack_.emplace(get_leaf()) : nullptr;
return if self.stack_.len() < json_to_variant_handler::MaxDepth { let leaf: *mut tr_variant = self.get_leaf(); self.stack_.push_back(leaf); leaf } else { std::ptr::null_mut() };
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
    let top: *mut tr_variant = *self.stack_.back().unwrap();
    // SAFETY: top is a live node of the tree under construction, as in upstream.
    if unsafe { (*top).holds_alternative::<tr_variant__Vector>() } {
//|             TR_ASSERT(std::size(*top->get_if<tr_variant::Vector>()) == len);
// SAFETY: top is a live node of the tree under construction, as in upstream.
TR_ASSERT!(unsafe { (*top).get_if::<tr_variant__Vector>().unwrap().len() } == len as usize);
//|         }
    }
//|         else if (top->holds_alternative<tr_variant::Map>())
//|         {
// SAFETY: top is a live node of the tree under construction, as in upstream.
else if unsafe { (*top).holds_alternative::<tr_variant__Map>() } {
//|             TR_ASSERT(std::size(*top->get_if<tr_variant::Map>()) == len);
// SAFETY: top is a live node of the tree under construction, as in upstream.
TR_ASSERT!(unsafe { (*top).get_if::<tr_variant__Map>().unwrap().size() } == len as usize);
//|         }
    }
}
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|         auto const depth = std::size(stack_);
let depth: usize = self.stack_.len();
//|         stack_.pop();
self.stack_.pop_back();
//|         TR_ASSERT(!std::empty(stack_));
TR_ASSERT!(!self.stack_.is_empty());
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
impl json_to_variant_handler {
    fn get_leaf(&mut self) -> *mut tr_variant {
//|         auto* const parent = stack_.top();
let parent: *mut tr_variant = *self.stack_.back().unwrap();
//|         TR_ASSERT(parent != nullptr);
TR_ASSERT!(parent != std::ptr::null_mut());
//|
//|         if (parent->holds_alternative<tr_variant::Vector>())
//|         {
// SAFETY: parent is a live node of the tree under construction, as in upstream.
if unsafe { (*parent).holds_alternative::<tr_variant__Vector>() } {
//|             return tr_variantListAdd(parent);
// SAFETY: parent is a live node of the tree under construction, as in upstream.
return unsafe { tr_variantListAdd(Some(&mut *parent)) };
//|         }
}
//|         if (parent->holds_alternative<tr_variant::Map>())
//|         {
// SAFETY: parent is a live node of the tree under construction, as in upstream.
if unsafe { (*parent).holds_alternative::<tr_variant__Map>() } {
//|             TR_ASSERT(!std::empty(cur_key_));
// SAFETY: cur_key_ points into key_buf_ or into the parser input, both alive here, as in upstream.
TR_ASSERT!(!unsafe { (&*self.cur_key_).is_empty() });
//|             auto tmp = std::string_view{};
let mut tmp: *const [u8] = &[] as &[u8] as *const [u8];
//|             std::swap(cur_key_, tmp);
std::mem::swap(&mut self.cur_key_, &mut tmp);
//|             return tr_variantDictAdd(parent, tr_quark_new(tmp));
// SAFETY: tmp points into key_buf_ or into the parser input, both alive here, as in upstream; parent is a live node.
return unsafe { tr_variantDictAdd(Some(&mut *parent), tr_quark_new(&*tmp)) };
//|         }
}
//|
//|         return parent;
return parent;
//|     }
    }
}
//|
//|     /* arbitrary value... this is much deeper than our code goes */
//|     static auto constexpr MaxDepth = size_t{ 64 };
impl json_to_variant_handler {
    const MaxDepth: usize = 64;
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
#[derive(Clone, Debug)]
pub struct json_to_variant_handler {
    prealloc_guess_: [usize; json_to_variant_handler::MaxDepth],
    key_buf_: Vec<u8>,
    cur_key_: *const [u8],
    stack_: VecDeque<*mut tr_variant>,
}
impl rapidjson::Handler for json_to_variant_handler {
    fn Null(&mut self) -> bool { json_to_variant_handler::Null(self) }
    fn Bool(&mut self, val: bool) -> bool { json_to_variant_handler::Bool(self, val) }
    fn Int(&mut self, val: i32) -> bool { json_to_variant_handler::Int(self, val) }
    fn Uint(&mut self, val: u32) -> bool { json_to_variant_handler::Uint(self, val) }
    fn Int64(&mut self, val: i64) -> bool { json_to_variant_handler::Int64(self, val) }
    fn Uint64(&mut self, val: u64) -> bool { json_to_variant_handler::Uint64(self, val) }
    fn Double(&mut self, val: f64) -> bool { json_to_variant_handler::Double(self, val) }
    fn String(&mut self, str: &[u8], copy: bool) -> bool { json_to_variant_handler::String(self, str, copy) }
    fn StartObject(&mut self) -> bool { json_to_variant_handler::StartObject(self) }
    fn Key(&mut self, str: &[u8], copy: bool) -> bool { json_to_variant_handler::Key(self, str, copy) }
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
let mut top = tr_variant::new();
//|     auto handler = parse_helpers::json_to_variant_handler{ &top };
let mut handler = parse_helpers::json_to_variant_handler::new(&mut top as *mut tr_variant);
//|     auto ms = rapidjson::MemoryStream{ begin, size };
// [deviation: variant_json.002]
// SAFETY: begin points to size readable bytes (the input, or an empty string when the input has no data).
let mut ms = rapidjson::MemoryStream::new(unsafe { std::slice::from_raw_parts(begin, size) });
//|     auto eis = rapidjson::AutoUTFInputStream<unsigned, rapidjson::MemoryStream>{ ms };
let mut eis = rapidjson::AutoUTFInputStream::new(ms);
//|     auto reader = rapidjson::GenericReader<rapidjson::AutoUTF<unsigned>, rapidjson::UTF8<char>>{};
let mut reader = rapidjson::Reader::new();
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
// SAFETY: pos is at most size, so begin + pos stays inside (or one past) the input.
self.end_ = unsafe { begin.add(pos) } as *const c_char;
//|
//|     if (!reader.HasParseError())
//|     {
if !reader.HasParseError() {
//|         return std::optional<tr_variant>{ std::move(top) };
return Some(top);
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
// SAFETY: [begin + pos, begin + pos + n) lies inside the input, as in upstream.
self.error_.set(libc::EILSEQ, fmt_runtime(__!(b"Couldn't parse JSON at position {position} '{text}': {error} ({error_code})"), &[("position", &pos as &dyn Display), ("text", &B(unsafe { std::slice::from_raw_parts(begin.add(pos), std::cmp::min(16usize, size.wrapping_sub(pos))) }) as &dyn Display), ("error", &rapidjson::GetParseError_En(err_code) as &dyn Display), ("error_code", &(err_code as i32) as &dyn Display)]));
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
    #[must_use]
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
#[must_use]
pub fn sorted_entries(map: &tr_variant__Map) -> Vec<(&'static [u8], *const tr_variant)> {
//|     static auto constexpr N = 32U;
const N: u32 = 32;
//|     auto entries = small::vector<std::pair<std::string_view, tr_variant const*>, N>{};
// [deviation: variant_json.006]
let mut entries: Vec<(&'static [u8], *const tr_variant)> = Vec::new();
//|     entries.reserve(map.size());
entries.reserve(map.size());
//|     for (auto const& [key, child] : map)
//|     {
// [gap: range-for over tr_variant::Map (class with begin()/end() over a vector of pairs); assumes Map::iter() yielding &(tr_quark, tr_variant)]
// [deviation: variant_json.009]
for (key, child) in map.vec_.iter().map(|e| (&e.0, &e.1)) {
//|         entries.emplace_back(tr_quark_get_string_view(key), &child);
entries.push((tr_quark_get_string_view(*key), child as *const tr_variant));
//|     }
}
//|     std::sort(std::begin(entries), std::end(entries));
entries.sort_unstable_by(|a, b| a.cmp(b));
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
impl<WriterT: JsonWriter__WriterT> JsonWriter<WriterT> {
    pub fn operator_call(&self, _: ()) {
//|     }
    }
}
//|
//|     void operator()(std::nullptr_t) const
//|     {
// [gap: std::nullptr_t parameter written as ()]
impl<WriterT: JsonWriter__WriterT> JsonWriter<WriterT> {
    pub fn operator_call__2(&self, _: ()) {
//|         writer.Null();
// SAFETY: writer points at the writer owned by the caller of to_json_string, which outlives this visitor, as in upstream.
unsafe { (*self.writer).Null(); }
//|     }
    }
}
//|
//|     void operator()(bool const val) const
//|     {
impl<WriterT: JsonWriter__WriterT> JsonWriter<WriterT> {
    pub fn operator_call__3(&self, val: bool) {
//|         writer.Bool(val);
// SAFETY: writer points at the writer owned by the caller of to_json_string, which outlives this visitor, as in upstream.
unsafe { (*self.writer).Bool(val); }
//|     }
    }
}
//|
//|     void operator()(int64_t const val) const
//|     {
impl<WriterT: JsonWriter__WriterT> JsonWriter<WriterT> {
    pub fn operator_call__4(&self, val: i64) {
//|         writer.Int64(val);
// SAFETY: writer points at the writer owned by the caller of to_json_string, which outlives this visitor, as in upstream.
unsafe { (*self.writer).Int64(val); }
//|     }
    }
}
//|
//|     void operator()(double const val) const
//|     {
impl<WriterT: JsonWriter__WriterT> JsonWriter<WriterT> {
    pub fn operator_call__5(&self, val: f64) {
//|         writer.Double(val);
// SAFETY: writer points at the writer owned by the caller of to_json_string, which outlives this visitor, as in upstream.
unsafe { (*self.writer).Double(val); }
//|     }
    }
}
//|
//|     void operator()(std::string_view const val) const
//|     {
impl<WriterT: JsonWriter__WriterT> JsonWriter<WriterT> {
    pub fn operator_call__6(&self, val: &[u8]) {
//|         // workaround for this issue: in Writer::String() at
//|         // rapidjson/writer.h:205: `RAPIDJSON_ASSERT(str != 0);`
//|         // that fails when val.data() is nullptr when val.empty()
//|         char const* data = std::data(val);
let data: *const u8 = val.as_ptr();
//|         writer.String(data != nullptr ? data : "", std::size(val));
// SAFETY: data is either the non-null start of val or a NUL-terminated empty string, and val.len() bytes are readable from it; writer outlives this visitor, as in upstream.
unsafe { (*self.writer).String(std::slice::from_raw_parts(if !data.is_null() { data } else { c"".as_ptr() as *const u8 }, val.len())); }
//|     }
    }
}
//|
//|     void operator()(tr_variant::Vector const& val) const
//|     {
impl<WriterT: JsonWriter__WriterT> JsonWriter<WriterT> {
    pub fn operator_call__7(&self, val: &tr_variant__Vector) {
//|         writer.StartArray();
// SAFETY: writer points at the writer owned by the caller of to_json_string, which outlives this visitor, as in upstream.
unsafe { (*self.writer).StartArray(); }
//|         for (auto const& child : val)
//|         {
for child in val.iter() {
//|             child.visit(*this);
child.visit__2(*self);
//|         }
}
//|         writer.EndArray();
// SAFETY: writer points at the writer owned by the caller of to_json_string, which outlives this visitor, as in upstream.
unsafe { (*self.writer).EndArray(); }
//|     }
    }
}
//|
//|     void operator()(tr_variant::Map const& val) const
//|     {
impl<WriterT: JsonWriter__WriterT> JsonWriter<WriterT> {
    pub fn operator_call__8(&self, val: &tr_variant__Map) {
//|         writer.StartObject();
// SAFETY: writer points at the writer owned by the caller of to_json_string, which outlives this visitor, as in upstream.
unsafe { (*self.writer).StartObject(); }
//|         for (auto const& [key, child] : sorted_entries(val))
//|         {
for (key, child) in sorted_entries(val).iter() {
//|             writer.Key(std::data(key), std::size(key));
// SAFETY: writer points at the writer owned by the caller of to_json_string, which outlives this visitor, as in upstream.
unsafe { (*self.writer).Key(key); }
//|             child->visit(*this);
// SAFETY: child points at an element of val, which outlives this call.
unsafe { (**child).visit__2(*self); }
//|         }
}
//|         writer.EndObject();
// SAFETY: writer points at the writer owned by the caller of to_json_string, which outlives this visitor, as in upstream.
unsafe { (*self.writer).EndObject(); }
//|     }
    }
}
//| };
#[repr(C)]
pub struct JsonWriter<WriterT> {
    pub writer: *mut WriterT,
}
impl<WriterT> Clone for JsonWriter<WriterT> {
    fn clone(&self) -> Self { *self }
}
impl<WriterT> Copy for JsonWriter<WriterT> {}
// [gap: template argument WriterT is one of rapidjson::Writer / rapidjson::PrettyWriter, which share no trait in the shim; JsonWriter__WriterT is the glue trait with one impl per instantiation]
pub trait JsonWriter__WriterT {
    fn Null(&mut self) -> bool;
    fn Bool(&mut self, val: bool) -> bool;
    fn Int64(&mut self, val: i64) -> bool;
    fn Double(&mut self, val: f64) -> bool;
    fn String(&mut self, str: &[u8]) -> bool;
    fn StartObject(&mut self) -> bool;
    fn Key(&mut self, str: &[u8]) -> bool;
    fn EndObject(&mut self) -> bool;
    fn StartArray(&mut self) -> bool;
    fn EndArray(&mut self) -> bool;
}
impl<'a, OS: rapidjson::OutputStream> JsonWriter__WriterT for rapidjson::Writer<'a, OS> {
    fn Null(&mut self) -> bool { rapidjson::Writer::<OS>::Null(self) }
    fn Bool(&mut self, val: bool) -> bool { rapidjson::Writer::<OS>::Bool(self, val) }
    fn Int64(&mut self, val: i64) -> bool { rapidjson::Writer::<OS>::Int64(self, val) }
    fn Double(&mut self, val: f64) -> bool { rapidjson::Writer::<OS>::Double(self, val) }
    fn String(&mut self, str: &[u8]) -> bool { rapidjson::Writer::<OS>::String(self, str) }
    fn StartObject(&mut self) -> bool { rapidjson::Writer::<OS>::StartObject(self) }
    fn Key(&mut self, str: &[u8]) -> bool { rapidjson::Writer::<OS>::Key(self, str) }
    fn EndObject(&mut self) -> bool { rapidjson::Writer::<OS>::EndObject(self) }
    fn StartArray(&mut self) -> bool { rapidjson::Writer::<OS>::StartArray(self) }
    fn EndArray(&mut self) -> bool { rapidjson::Writer::<OS>::EndArray(self) }
}
impl<'a, OS: rapidjson::OutputStream> JsonWriter__WriterT for rapidjson::PrettyWriter<'a, OS> {
    fn Null(&mut self) -> bool { rapidjson::PrettyWriter::<OS>::Null(self) }
    fn Bool(&mut self, val: bool) -> bool { rapidjson::PrettyWriter::<OS>::Bool(self, val) }
    fn Int64(&mut self, val: i64) -> bool { rapidjson::PrettyWriter::<OS>::Int64(self, val) }
    fn Double(&mut self, val: f64) -> bool { rapidjson::PrettyWriter::<OS>::Double(self, val) }
    fn String(&mut self, str: &[u8]) -> bool { rapidjson::PrettyWriter::<OS>::String(self, str) }
    fn StartObject(&mut self) -> bool { rapidjson::PrettyWriter::<OS>::StartObject(self) }
    fn Key(&mut self, str: &[u8]) -> bool { rapidjson::PrettyWriter::<OS>::Key(self, str) }
    fn EndObject(&mut self) -> bool { rapidjson::PrettyWriter::<OS>::EndObject(self) }
    fn StartArray(&mut self) -> bool { rapidjson::PrettyWriter::<OS>::StartArray(self) }
    fn EndArray(&mut self) -> bool { rapidjson::PrettyWriter::<OS>::EndArray(self) }
}
// [glue: R4.11] tr_variant__Visitor (variant.rs) has one method per alternative of the variant; std::string and std::string_view
// both select operator()(std::string_view); Vector and Map select operator_call__7/__8 above.
impl<WriterT: JsonWriter__WriterT> tr_variant__Visitor for JsonWriter<WriterT> {
    type Output = ();
    fn operator_call(&mut self, value: &()) { JsonWriter::<WriterT>::operator_call(self, *value) }
    fn operator_call__2(&mut self, value: &std_nullptr_t) { JsonWriter::<WriterT>::operator_call__2(self, ()) }
    fn operator_call__3(&mut self, value: &bool) { JsonWriter::<WriterT>::operator_call__3(self, *value) }
    fn operator_call__4(&mut self, value: &i64) { JsonWriter::<WriterT>::operator_call__4(self, *value) }
    fn operator_call__5(&mut self, value: &f64) { JsonWriter::<WriterT>::operator_call__5(self, *value) }
    fn operator_call__6(&mut self, value: &Vec<u8>) { JsonWriter::<WriterT>::operator_call__6(self, value.as_slice()) }
    fn operator_call__7(&mut self, value: &[u8]) { JsonWriter::<WriterT>::operator_call__6(self, value) }
    fn operator_call__8(&mut self, value: &tr_variant__Vector) { JsonWriter::<WriterT>::operator_call__7(self, value) }
    fn operator_call__9(&mut self, value: &tr_variant__Map) { JsonWriter::<WriterT>::operator_call__8(self, value) }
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
var.visit__2(JsonWriter { writer: &mut writer as *mut _ });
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
var.visit__2(JsonWriter { writer: &mut writer as *mut _ });
//|     }
}
//|     return buf.to_string();
return buf.to_string();
//| }
    }
}
