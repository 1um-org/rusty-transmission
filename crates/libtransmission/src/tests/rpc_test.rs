use crate::*;
//@ upstream: tests/libtransmission/rpc-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // int64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <future>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator> // std::inserter
// [no-equivalent: #include of C++ standard library]
//| #include <set>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//| #include <libtransmission/rpcimpl.h>
use crate::rpcimpl::*;
//| #include <libtransmission/variant.h>
use crate::variant::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
use crate::shim::gtest::*;
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| struct tr_session;
// [no-equivalent: forward declaration]
use crate::session::tr_session;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| using RpcTest = SessionTest;
pub type RpcTest = SessionTest;
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| [[nodiscard]] std::string makeRequest(tr_session* session, std::string_view const jsonreq)
//| {
fn makeRequest(session: *mut tr_session, jsonreq: &[u8]) -> Vec<u8> {
//|     auto serde = tr_variant_serde::json().inplace();
// [deviation: rpc_test.001] the json() temporary must be bound to a local so that inplace() can borrow it mutably
let mut serde_tmp = tr_variant_serde::json();
let serde = serde_tmp.inplace();
//|
//|     auto request = serde.parse(jsonreq);
let mut request = serde.parse(jsonreq);
//|     if (!request)
//|     {
if request.is_none() {
//|         return {};
return Vec::new();
//|     }
}
//|
//|     auto response = tr_variant{};
let mut response = tr_variant::new();
//|     tr_rpc_request_exec(
//|         session,
//|         *request,
//|         [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec(session, request.as_mut().unwrap(), Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|     return serde.to_string(response);
return serde.to_string(&response);
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| TEST_F(RpcTest, EmptyRequest)
//| {
TEST_F!(RpcTest, EmptyRequest, |this| {
//|     static auto constexpr Request = ""sv;
const Request: &[u8] = sv!("");
//|
//|     auto response = tr_variant{};
let mut response = tr_variant::new();
//|     tr_rpc_request_exec(
//|         session_,
//|         Request,
//|         [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec__2(this.session_, Request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|     auto const* const response_map = response.get_if<tr_variant::Map>();
let response_map = response.get_if::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
let response_map = response_map.unwrap();
//|     auto const* const result = response_map->find_if<tr_variant::Map>(TR_KEY_result);
let result = response_map.find_if__2::<tr_variant__Map>(TR_KEY_result);
//|     EXPECT_EQ(result, nullptr);
EXPECT_TRUE!(result.is_none());
//|     auto const* const error = response_map->find_if<tr_variant::Map>(TR_KEY_error);
let error = response_map.find_if__2::<tr_variant__Map>(TR_KEY_error);
//|     ASSERT_NE(error, nullptr);
ASSERT_TRUE!(error.is_some());
//|     auto const error_code = error->value_if<int64_t>(TR_KEY_code);
let error_code = error.unwrap().value_if::<i64>(TR_KEY_code);
//|     ASSERT_TRUE(error_code);
ASSERT_TRUE!(error_code.is_some());
//|     EXPECT_EQ(*error_code, -32700); // don't use constants here in case they are wrong
EXPECT_EQ!(error_code.unwrap(), -32700);
//|     auto const error_message = error->value_if<std::string_view>(TR_KEY_message);
let error_message = error.unwrap().value_if::<&[u8]>(TR_KEY_message);
//|     ASSERT_TRUE(error_message);
ASSERT_TRUE!(error_message.is_some());
//|     EXPECT_EQ(*error_message, "Parse error"sv);
EXPECT_EQ!(error_message.unwrap(), sv!("Parse error"));
//|     auto const id = response_map->value_if<std::nullptr_t>(TR_KEY_id);
let id = response_map.value_if::<shim::nullptr_t>(TR_KEY_id);
//|     EXPECT_TRUE(id);
EXPECT_TRUE!(id.is_some());
//| }
});
//|
//| TEST_F(RpcTest, NotArrayOrObject)
//| {
TEST_F!(RpcTest, NotArrayOrObject, |this| {
//|     auto requests = std::vector<tr_variant>{};
let mut requests = tr_variant__Vector::new();
//|     requests.emplace_back(12345);
requests.push(tr_variant::new__2(12345));
//|     requests.emplace_back(0.5);
requests.push(tr_variant::new__2(0.5));
//|     requests.emplace_back("12345"sv);
requests.push(tr_variant::new__2(sv!("12345")));
//|     requests.emplace_back(nullptr);
requests.push(tr_variant::new__2(shim::nullptr_t));
//|     requests.emplace_back(true);
requests.push(tr_variant::new__2(true));
//|
//|     for (auto& req : requests)
//|     {
for req in requests.iter_mut() {
//|         auto response = tr_variant{};
let mut response = tr_variant::new();
//|         tr_rpc_request_exec(
//|             session_,
//|             req,
//|             [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec(this.session_, req, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|         auto const* const response_map = response.get_if<tr_variant::Map>();
let response_map = response.get_if::<tr_variant__Map>();
//|         ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
let response_map = response_map.unwrap();
//|         auto const result = response_map->find(TR_KEY_result);
let result = response_map.find__2(TR_KEY_result);
//|         EXPECT_EQ(result, std::end(*response_map));
EXPECT_EQ!(result, response_map.end__2());
//|         auto const* const error = response_map->find_if<tr_variant::Map>(TR_KEY_error);
let error = response_map.find_if__2::<tr_variant__Map>(TR_KEY_error);
//|         ASSERT_NE(error, nullptr);
ASSERT_TRUE!(error.is_some());
//|         auto const error_code = error->value_if<int64_t>(TR_KEY_code);
let error_code = error.unwrap().value_if::<i64>(TR_KEY_code);
//|         ASSERT_TRUE(error_code);
ASSERT_TRUE!(error_code.is_some());
//|         EXPECT_EQ(*error_code, -32600); // don't use constants here in case they are wrong
EXPECT_EQ!(error_code.unwrap(), -32600);
//|         auto const error_message = error->value_if<std::string_view>(TR_KEY_message);
let error_message = error.unwrap().value_if::<&[u8]>(TR_KEY_message);
//|         ASSERT_TRUE(error_message);
ASSERT_TRUE!(error_message.is_some());
//|         EXPECT_EQ(*error_message, "Invalid Request"sv);
EXPECT_EQ!(error_message.unwrap(), sv!("Invalid Request"));
//|         auto const error_data = error->find_if<tr_variant::Map>(TR_KEY_data);
let error_data = error.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_data);
//|         ASSERT_NE(error_data, nullptr);
ASSERT_TRUE!(error_data.is_some());
//|         auto const error_string = error_data->value_if<std::string_view>(TR_KEY_error_string);
let error_string = error_data.unwrap().value_if::<&[u8]>(TR_KEY_error_string);
//|         ASSERT_TRUE(error_string);
ASSERT_TRUE!(error_string.is_some());
//|         EXPECT_EQ(*error_string, "request must be an Array or Object"sv);
EXPECT_EQ!(error_string.unwrap(), sv!("request must be an Array or Object"));
//|         auto const id = response_map->value_if<std::nullptr_t>(TR_KEY_id);
let id = response_map.value_if::<shim::nullptr_t>(TR_KEY_id);
//|         EXPECT_TRUE(id);
EXPECT_TRUE!(id.is_some());
//|     }
}
//| }
});
//|
//| TEST_F(RpcTest, JsonRpcWrongVersion)
//| {
TEST_F!(RpcTest, JsonRpcWrongVersion, |this| {
//|     auto request_map = tr_variant::Map{ 3U };
let mut request_map = tr_variant__Map::new__2(3);
//|     request_map.try_emplace(TR_KEY_jsonrpc, "1.0");
request_map.try_emplace(TR_KEY_jsonrpc, c"1.0".as_ptr());
//|     request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_stats));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_stats));
//|     request_map.try_emplace(TR_KEY_id, 12345);
request_map.try_emplace(TR_KEY_id, 12345);
//|     auto request = tr_variant{ std::move(request_map) };
let mut request = tr_variant::new__2(request_map);
//|
//|     auto response = tr_variant{};
let mut response = tr_variant::new();
//|     tr_rpc_request_exec(
//|         session_,
//|         request,
//|         [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|     auto const* const response_map = response.get_if<tr_variant::Map>();
let response_map = response.get_if::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
let response_map = response_map.unwrap();
//|     auto const result = response_map->find(TR_KEY_result);
let result = response_map.find__2(TR_KEY_result);
//|     EXPECT_EQ(result, std::end(*response_map));
EXPECT_EQ!(result, response_map.end__2());
//|     auto const* const error = response_map->find_if<tr_variant::Map>(TR_KEY_error);
let error = response_map.find_if__2::<tr_variant__Map>(TR_KEY_error);
//|     ASSERT_NE(error, nullptr);
ASSERT_TRUE!(error.is_some());
//|     auto const error_code = error->value_if<int64_t>(TR_KEY_code);
let error_code = error.unwrap().value_if::<i64>(TR_KEY_code);
//|     ASSERT_TRUE(error_code);
ASSERT_TRUE!(error_code.is_some());
//|     EXPECT_EQ(*error_code, -32600); // don't use constants here in case they are wrong
EXPECT_EQ!(error_code.unwrap(), -32600);
//|     auto const error_message = error->value_if<std::string_view>(TR_KEY_message);
let error_message = error.unwrap().value_if::<&[u8]>(TR_KEY_message);
//|     ASSERT_TRUE(error_message);
ASSERT_TRUE!(error_message.is_some());
//|     EXPECT_EQ(*error_message, "Invalid Request"sv);
EXPECT_EQ!(error_message.unwrap(), sv!("Invalid Request"));
//|     auto const error_data = error->find_if<tr_variant::Map>(TR_KEY_data);
let error_data = error.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_data);
//|     ASSERT_NE(error_data, nullptr);
ASSERT_TRUE!(error_data.is_some());
//|     auto const error_string = error_data->value_if<std::string_view>(TR_KEY_error_string);
let error_string = error_data.unwrap().value_if::<&[u8]>(TR_KEY_error_string);
//|     ASSERT_TRUE(error_string);
ASSERT_TRUE!(error_string.is_some());
//|     EXPECT_EQ(*error_string, "JSON-RPC version is not 2.0"sv);
EXPECT_EQ!(error_string.unwrap(), sv!("JSON-RPC version is not 2.0"));
//|     auto const id = response_map->value_if<std::nullptr_t>(TR_KEY_id);
let id = response_map.value_if::<shim::nullptr_t>(TR_KEY_id);
//|     EXPECT_TRUE(id);
EXPECT_TRUE!(id.is_some());
//| }
});
//|
//| TEST_F(RpcTest, idSync)
//| {
TEST_F!(RpcTest, idSync, |this| {
//|     auto ids = std::vector<tr_variant>{};
let mut ids = tr_variant__Vector::new();
//|     ids.emplace_back(12345);
ids.push(tr_variant::new__2(12345));
//|     ids.emplace_back(0.5);
ids.push(tr_variant::new__2(0.5));
//|     ids.emplace_back("12345"sv);
ids.push(tr_variant::new__2(sv!("12345")));
//|     ids.emplace_back(nullptr);
ids.push(tr_variant::new__2(shim::nullptr_t));
//|
//|     for (auto const& request_id : ids)
//|     {
for request_id in ids.iter() {
//|         auto request_map = tr_variant::Map{ 3U };
let mut request_map = tr_variant__Map::new__2(3);
//|         request_map.try_emplace(TR_KEY_jsonrpc, JsonRpc::Version);
request_map.try_emplace(TR_KEY_jsonrpc, Version);
//|         request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_stats));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_stats));
//|         request_map[TR_KEY_id].merge(request_id); // copy
request_map.operator_index(&TR_KEY_id).merge(request_id);
//|         auto request = tr_variant{ std::move(request_map) };
let mut request = tr_variant::new__2(request_map);
//|
//|         auto response = tr_variant{};
let mut response = tr_variant::new();
//|         tr_rpc_request_exec(
//|             session_,
//|             request,
//|             [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|         auto const* const response_map = response.get_if<tr_variant::Map>();
let response_map = response.get_if::<tr_variant__Map>();
//|         ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
let response_map = response_map.unwrap();
//|         auto const* const result = response_map->find_if<tr_variant::Map>(TR_KEY_result);
let result = response_map.find_if__2::<tr_variant__Map>(TR_KEY_result);
//|         EXPECT_NE(result, nullptr);
EXPECT_TRUE!(result.is_some());
//|         auto const error = response_map->find(TR_KEY_error);
let error = response_map.find__2(TR_KEY_error);
//|         EXPECT_EQ(error, std::end(*response_map));
EXPECT_EQ!(error, response_map.end__2());
//|         switch (request_id.index())
//|         {
match tr_variant__Type(request_id.index() as u8) {
//|         case tr_variant::IntIndex:
tr_variant::IntIndex => {
//|             EXPECT_EQ(request_id.value_if<int64_t>(), response_map->value_if<int64_t>(TR_KEY_id));
EXPECT_EQ!(request_id.value_if__2::<i64>(), response_map.value_if::<i64>(TR_KEY_id));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         case tr_variant::DoubleIndex:
tr_variant::DoubleIndex => {
//|             EXPECT_EQ(request_id.value_if<double>(), response_map->value_if<double>(TR_KEY_id));
EXPECT_EQ!(request_id.value_if__2::<f64>(), response_map.value_if::<f64>(TR_KEY_id));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         case tr_variant::StringIndex:
//|         case tr_variant::StringViewIndex:
tr_variant::StringIndex | tr_variant::StringViewIndex => {
//|             EXPECT_EQ(request_id.value_if<std::string_view>(), response_map->value_if<std::string_view>(TR_KEY_id));
EXPECT_EQ!(request_id.value_if__2::<&[u8]>(), response_map.value_if::<&[u8]>(TR_KEY_id));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         case tr_variant::NullIndex:
tr_variant::NullIndex => {
//|             EXPECT_EQ(request_id.value_if<std::nullptr_t>(), response_map->value_if<std::nullptr_t>(TR_KEY_id));
EXPECT_EQ!(request_id.value_if__2::<shim::nullptr_t>(), response_map.value_if::<shim::nullptr_t>(TR_KEY_id));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         default:
_ => {
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         }
}
//|     }
}
//| }
});
//|
//| TEST_F(RpcTest, idWrongType)
//| {
TEST_F!(RpcTest, idWrongType, |this| {
//|     auto ids = std::vector<tr_variant>{};
let mut ids = tr_variant__Vector::new();
//|     ids.emplace_back(tr_variant::Map{});
ids.push(tr_variant::new__2(tr_variant__Map::new()));
//|     ids.emplace_back(tr_variant::Vector{});
ids.push(tr_variant::new__2(tr_variant__Vector::new()));
//|     ids.emplace_back(true);
ids.push(tr_variant::new__2(true));
//|
//|     for (auto const& request_id : ids)
//|     {
for request_id in ids.iter() {
//|         auto request_map = tr_variant::Map{ 3U };
let mut request_map = tr_variant__Map::new__2(3);
//|         request_map.try_emplace(TR_KEY_jsonrpc, JsonRpc::Version);
request_map.try_emplace(TR_KEY_jsonrpc, Version);
//|         request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_stats));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_stats));
//|         request_map[TR_KEY_id].merge(request_id); // copy
request_map.operator_index(&TR_KEY_id).merge(request_id);
//|         auto request = tr_variant{ std::move(request_map) };
let mut request = tr_variant::new__2(request_map);
//|
//|         auto response = tr_variant{};
let mut response = tr_variant::new();
//|         tr_rpc_request_exec(
//|             session_,
//|             request,
//|             [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|         auto const* const response_map = response.get_if<tr_variant::Map>();
let response_map = response.get_if::<tr_variant__Map>();
//|         ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
let response_map = response_map.unwrap();
//|         auto const result = response_map->find(TR_KEY_result);
let result = response_map.find__2(TR_KEY_result);
//|         EXPECT_EQ(result, std::end(*response_map));
EXPECT_EQ!(result, response_map.end__2());
//|         auto const error = response_map->find_if<tr_variant::Map>(TR_KEY_error);
let error = response_map.find_if__2::<tr_variant__Map>(TR_KEY_error);
//|         ASSERT_NE(error, nullptr);
ASSERT_TRUE!(error.is_some());
//|         auto const error_code = error->value_if<int64_t>(TR_KEY_code);
let error_code = error.unwrap().value_if::<i64>(TR_KEY_code);
//|         ASSERT_TRUE(error_code);
ASSERT_TRUE!(error_code.is_some());
//|         EXPECT_EQ(*error_code, -32600); // don't use constants here in case they are wrong
EXPECT_EQ!(error_code.unwrap(), -32600);
//|         auto const error_message = error->value_if<std::string_view>(TR_KEY_message);
let error_message = error.unwrap().value_if::<&[u8]>(TR_KEY_message);
//|         ASSERT_TRUE(error_message);
ASSERT_TRUE!(error_message.is_some());
//|         EXPECT_EQ(*error_message, "Invalid Request"sv);
EXPECT_EQ!(error_message.unwrap(), sv!("Invalid Request"));
//|         auto const error_data = error->find_if<tr_variant::Map>(TR_KEY_data);
let error_data = error.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_data);
//|         ASSERT_NE(error_data, nullptr);
ASSERT_TRUE!(error_data.is_some());
//|         auto const error_string = error_data->value_if<std::string_view>(TR_KEY_error_string);
let error_string = error_data.unwrap().value_if::<&[u8]>(TR_KEY_error_string);
//|         ASSERT_TRUE(error_string);
ASSERT_TRUE!(error_string.is_some());
//|         EXPECT_EQ(*error_string, "id type must be String, Number, or Null"sv);
EXPECT_EQ!(error_string.unwrap(), sv!("id type must be String, Number, or Null"));
//|         auto const id = response_map->value_if<std::nullptr_t>(TR_KEY_id);
let id = response_map.value_if::<shim::nullptr_t>(TR_KEY_id);
//|         EXPECT_TRUE(id);
EXPECT_TRUE!(id.is_some());
//|     }
}
//| }
});
//|
//| TEST_F(RpcTest, tagSyncLegacy)
//| {
TEST_F!(RpcTest, tagSyncLegacy, |this| {
//|     auto request_map = tr_variant::Map{ 2U };
let mut request_map = tr_variant__Map::new__2(2);
//|     request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_stats));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_stats));
//|     request_map.try_emplace(TR_KEY_tag, 12345);
request_map.try_emplace(TR_KEY_tag, 12345);
//|     auto request = tr_variant{ std::move(request_map) };
let mut request = tr_variant::new__2(request_map);
//|
//|     auto response = tr_variant{};
let mut response = tr_variant::new();
//|     tr_rpc_request_exec(
//|         session_,
//|         request,
//|         [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|     auto const* const response_map = response.get_if<tr_variant::Map>();
let response_map = response.get_if::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
let response_map = response_map.unwrap();
//|     auto const result = response_map->value_if<std::string_view>(TR_KEY_result);
let result = response_map.value_if::<&[u8]>(TR_KEY_result);
//|     ASSERT_TRUE(result);
ASSERT_TRUE!(result.is_some());
//|     EXPECT_EQ(*result, "success"sv);
EXPECT_EQ!(result.unwrap(), sv!("success"));
//|     auto const tag = response_map->value_if<int64_t>(TR_KEY_tag);
let tag = response_map.value_if::<i64>(TR_KEY_tag);
//|     ASSERT_TRUE(tag);
ASSERT_TRUE!(tag.is_some());
//|     EXPECT_EQ(*tag, 12345);
EXPECT_EQ!(tag.unwrap(), 12345);
//| }
});
//|
//| TEST_F(RpcTest, idAsync)
//| {
TEST_F!(RpcTest, idAsync, |this| {
//|     auto ids = std::vector<tr_variant>{};
let mut ids = tr_variant__Vector::new();
//|     ids.emplace_back(12345);
ids.push(tr_variant::new__2(12345));
//|     ids.emplace_back(0.5);
ids.push(tr_variant::new__2(0.5));
//|     ids.emplace_back("12345"sv);
ids.push(tr_variant::new__2(sv!("12345")));
//|     ids.emplace_back(nullptr);
ids.push(tr_variant::new__2(shim::nullptr_t));
//|
//|     for (auto const& request_id : ids)
//|     {
for request_id in ids.iter() {
//|         auto* tor = zeroTorrentInit(ZeroTorrentState::Complete);
let mut tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
//|         EXPECT_NE(nullptr, tor);
EXPECT_NE!(std::ptr::null_mut(), tor);
//|
//|         auto request_map = tr_variant::Map{ 3U };
let mut request_map = tr_variant__Map::new__2(3);
//|         request_map.try_emplace(TR_KEY_jsonrpc, JsonRpc::Version);
request_map.try_emplace(TR_KEY_jsonrpc, Version);
//|         request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_torrent_rename_path));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_rename_path));
//|         request_map[TR_KEY_id].merge(request_id); // copy
request_map.operator_index(&TR_KEY_id).merge(request_id);
//|
//|         auto params_map = tr_variant::Map{ 2U };
let mut params_map = tr_variant__Map::new__2(2);
//|         params_map.try_emplace(TR_KEY_path, "files-filled-with-zeroes/512");
params_map.try_emplace(TR_KEY_path, c"files-filled-with-zeroes/512".as_ptr());
//|         params_map.try_emplace(TR_KEY_name, "512_test");
params_map.try_emplace(TR_KEY_name, c"512_test".as_ptr());
//|         request_map.try_emplace(TR_KEY_params, std::move(params_map));
request_map.try_emplace(TR_KEY_params, params_map);
//|
//|         auto request = tr_variant{ std::move(request_map) };
let mut request = tr_variant::new__2(request_map);
//|         auto promise = std::promise<tr_variant>{};
let (promise_tx, promise_rx) = std::sync::mpsc::channel::<tr_variant>();
//|         auto future = promise.get_future();
//|         tr_rpc_request_exec(
//|             session_,
//|             request,
//|             [&promise](tr_session* /*session*/, tr_variant&& resp) { promise.set_value(std::move(resp)); });
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    promise_tx.send(resp).unwrap();
})));
//|         auto const response = future.get();
let response = promise_rx.recv_timeout(std::time::Duration::from_secs(60)).unwrap();
//|
//|         auto const* const response_map = response.get_if<tr_variant::Map>();
let response_map = response.get_if__2::<tr_variant__Map>();
//|         ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
//|         auto const result = response_map->find_if<tr_variant::Map>(TR_KEY_result);
let result = response_map.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_result);
//|         EXPECT_NE(result, nullptr);
EXPECT_TRUE!(result.is_some());
//|         auto const error = response_map->find(TR_KEY_error);
let error = response_map.unwrap().find__2(TR_KEY_error);
//|         EXPECT_EQ(error, std::end(*response_map));
EXPECT_EQ!(error, response_map.unwrap().end__2());
//|         switch (request_id.index())
//|         {
match tr_variant__Type(request_id.index() as u8) {
//|         case tr_variant::IntIndex:
tr_variant::IntIndex => {
//|             EXPECT_EQ(request_id.value_if<int64_t>(), response_map->value_if<int64_t>(TR_KEY_id));
EXPECT_EQ!(request_id.value_if__2::<i64>(), response_map.unwrap().value_if::<i64>(TR_KEY_id));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         case tr_variant::DoubleIndex:
tr_variant::DoubleIndex => {
//|             EXPECT_EQ(request_id.value_if<double>(), response_map->value_if<double>(TR_KEY_id));
EXPECT_EQ!(request_id.value_if__2::<f64>(), response_map.unwrap().value_if::<f64>(TR_KEY_id));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         case tr_variant::StringIndex:
//|         case tr_variant::StringViewIndex:
tr_variant::StringIndex | tr_variant::StringViewIndex => {
//|             EXPECT_EQ(request_id.value_if<std::string_view>(), response_map->value_if<std::string_view>(TR_KEY_id));
EXPECT_EQ!(request_id.value_if__2::<&[u8]>(), response_map.unwrap().value_if::<&[u8]>(TR_KEY_id));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         case tr_variant::NullIndex:
tr_variant::NullIndex => {
//|             EXPECT_EQ(request_id.value_if<std::nullptr_t>(), response_map->value_if<std::nullptr_t>(TR_KEY_id));
EXPECT_EQ!(request_id.value_if__2::<shim::nullptr_t>(), response_map.unwrap().value_if::<shim::nullptr_t>(TR_KEY_id));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         default:
_ => {
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         }
}
//|
//|         // cleanup
//|         tr_torrentRemove(tor, false, nullptr, nullptr);
tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
//|     }
}
//| }
});
//|
//| TEST_F(RpcTest, tagAsyncLegacy)
//| {
TEST_F!(RpcTest, tagAsyncLegacy, |this| {
//|     auto* tor = zeroTorrentInit(ZeroTorrentState::Complete);
let mut tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
//|     EXPECT_NE(nullptr, tor);
EXPECT_NE!(std::ptr::null_mut(), tor);
//|
//|     auto request_map = tr_variant::Map{ 3U };
let mut request_map = tr_variant__Map::new__2(3);
//|     request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_torrent_rename_path));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_rename_path));
//|     request_map.try_emplace(TR_KEY_tag, 12345);
request_map.try_emplace(TR_KEY_tag, 12345);
//|
//|     auto arguments_map = tr_variant::Map{ 2U };
let mut arguments_map = tr_variant__Map::new__2(2);
//|     arguments_map.try_emplace(TR_KEY_path, "files-filled-with-zeroes/512");
arguments_map.try_emplace(TR_KEY_path, c"files-filled-with-zeroes/512".as_ptr());
//|     arguments_map.try_emplace(TR_KEY_name, "512_test");
arguments_map.try_emplace(TR_KEY_name, c"512_test".as_ptr());
//|     request_map.try_emplace(TR_KEY_arguments, std::move(arguments_map));
request_map.try_emplace(TR_KEY_arguments, arguments_map);
//|
//|     auto request = tr_variant{ std::move(request_map) };
let mut request = tr_variant::new__2(request_map);
//|     auto promise = std::promise<tr_variant>{};
let (promise_tx, promise_rx) = std::sync::mpsc::channel::<tr_variant>();
//|     auto future = promise.get_future();
//|     tr_rpc_request_exec(
//|         session_,
//|         request,
//|         [&promise](tr_session* /*session*/, tr_variant&& resp) { promise.set_value(std::move(resp)); });
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    promise_tx.send(resp).unwrap();
})));
//|     auto const response = future.get();
let response = promise_rx.recv_timeout(std::time::Duration::from_secs(60)).unwrap();
//|
//|     auto const* const response_map = response.get_if<tr_variant::Map>();
let response_map = response.get_if__2::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
//|     auto const result = response_map->value_if<std::string_view>(TR_KEY_result);
let result = response_map.unwrap().value_if::<&[u8]>(TR_KEY_result);
//|     ASSERT_TRUE(result);
ASSERT_TRUE!(result.is_some());
//|     EXPECT_EQ(*result, "success"sv);
EXPECT_EQ!(result.unwrap(), sv!("success"));
//|     auto const tag = response_map->value_if<int64_t>(TR_KEY_tag);
let tag = response_map.unwrap().value_if::<i64>(TR_KEY_tag);
//|     ASSERT_TRUE(tag);
ASSERT_TRUE!(tag.is_some());
//|     EXPECT_EQ(*tag, 12345);
EXPECT_EQ!(tag.unwrap(), 12345);
//|
//|     // cleanup
//|     tr_torrentRemove(tor, false, nullptr, nullptr);
tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
//| }
});
//|
//| TEST_F(RpcTest, NotificationSync)
//| {
TEST_F!(RpcTest, NotificationSync, |this| {
//|     auto request_map = tr_variant::Map{ 2U };
let mut request_map = tr_variant__Map::new__2(2);
//|     request_map.try_emplace(TR_KEY_jsonrpc, JsonRpc::Version);
request_map.try_emplace(TR_KEY_jsonrpc, Version);
//|     request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_stats));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_stats));
//|     auto request = tr_variant{ std::move(request_map) };
let mut request = tr_variant::new__2(request_map);
//|
//|     auto response = tr_variant{};
let mut response = tr_variant::new();
//|     tr_rpc_request_exec(
//|         session_,
//|         request,
//|         [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|     EXPECT_FALSE(response.has_value());
EXPECT_FALSE!(response.has_value());
//| }
});
//|
//| TEST_F(RpcTest, NotificationAsync)
//| {
TEST_F!(RpcTest, NotificationAsync, |this| {
//|     auto* tor = zeroTorrentInit(ZeroTorrentState::Complete);
let mut tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
//|     EXPECT_NE(nullptr, tor);
EXPECT_NE!(std::ptr::null_mut(), tor);
//|
//|     auto request_map = tr_variant::Map{ 2U };
let mut request_map = tr_variant__Map::new__2(2);
//|     request_map.try_emplace(TR_KEY_jsonrpc, JsonRpc::Version);
request_map.try_emplace(TR_KEY_jsonrpc, Version);
//|     request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_torrent_rename_path));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_rename_path));
//|
//|     auto params_map = tr_variant::Map{ 2U };
let mut params_map = tr_variant__Map::new__2(2);
//|     params_map.try_emplace(TR_KEY_path, "files-filled-with-zeroes/512");
params_map.try_emplace(TR_KEY_path, c"files-filled-with-zeroes/512".as_ptr());
//|     params_map.try_emplace(TR_KEY_name, "512_test");
params_map.try_emplace(TR_KEY_name, c"512_test".as_ptr());
//|     request_map.try_emplace(TR_KEY_params, std::move(params_map));
request_map.try_emplace(TR_KEY_params, params_map);
//|
//|     auto request = tr_variant{ std::move(request_map) };
let mut request = tr_variant::new__2(request_map);
//|     auto promise = std::promise<tr_variant>{};
let (promise_tx, promise_rx) = std::sync::mpsc::channel::<tr_variant>();
//|     auto future = promise.get_future();
//|     tr_rpc_request_exec(
//|         session_,
//|         request,
//|         [&promise](tr_session* /*session*/, tr_variant&& resp) { promise.set_value(std::move(resp)); });
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    promise_tx.send(resp).unwrap();
})));
//|     auto const response = future.get();
let response = promise_rx.recv_timeout(std::time::Duration::from_secs(60)).unwrap();
//|
//|     EXPECT_FALSE(response.has_value());
EXPECT_FALSE!(response.has_value());
//|
//|     // cleanup
//|     tr_torrentRemove(tor, false, nullptr, nullptr);
tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
//| }
});
//|
//| TEST_F(RpcTest, tagNoHandler)
//| {
TEST_F!(RpcTest, tagNoHandler, |this| {
//|     auto request_map = tr_variant::Map{ 3U };
let mut request_map = tr_variant__Map::new__2(3);
//|     request_map.try_emplace(TR_KEY_jsonrpc, JsonRpc::Version);
request_map.try_emplace(TR_KEY_jsonrpc, Version);
//|     request_map.try_emplace(TR_KEY_method, "sdgdhsgg");
request_map.try_emplace(TR_KEY_method, c"sdgdhsgg".as_ptr());
//|     request_map.try_emplace(TR_KEY_id, 12345);
request_map.try_emplace(TR_KEY_id, 12345);
//|     auto request = tr_variant{ std::move(request_map) };
let mut request = tr_variant::new__2(request_map);
//|
//|     auto response = tr_variant{};
let mut response = tr_variant::new();
//|     tr_rpc_request_exec(
//|         session_,
//|         request,
//|         [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|     auto const* const response_map = response.get_if<tr_variant::Map>();
let response_map = response.get_if::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
let response_map = response_map.unwrap();
//|     auto const jsonrpc = response_map->value_if<std::string_view>(TR_KEY_jsonrpc);
let jsonrpc = response_map.value_if::<&[u8]>(TR_KEY_jsonrpc);
//|     ASSERT_TRUE(jsonrpc);
ASSERT_TRUE!(jsonrpc.is_some());
//|     EXPECT_EQ(*jsonrpc, JsonRpc::Version);
EXPECT_EQ!(jsonrpc.unwrap(), Version);
//|     auto const result = response_map->find_if<tr_variant::Map>(TR_KEY_result);
let result = response_map.find_if__2::<tr_variant__Map>(TR_KEY_result);
//|     EXPECT_EQ(result, nullptr);
EXPECT_TRUE!(result.is_none());
//|     auto const error = response_map->find_if<tr_variant::Map>(TR_KEY_error);
let error = response_map.find_if__2::<tr_variant__Map>(TR_KEY_error);
//|     ASSERT_NE(error, nullptr);
ASSERT_TRUE!(error.is_some());
//|     auto const error_code = error->value_if<int64_t>(TR_KEY_code);
let error_code = error.unwrap().value_if::<i64>(TR_KEY_code);
//|     ASSERT_TRUE(error_code);
ASSERT_TRUE!(error_code.is_some());
//|     EXPECT_EQ(*error_code, JsonRpc::Error::METHOD_NOT_FOUND);
EXPECT_EQ!(error_code.unwrap(), Error::METHOD_NOT_FOUND.0 as i64); // [deviation: rpc_test.002] C++ compares the enum Code with int64_t
//|     auto const error_message = error->value_if<std::string_view>(TR_KEY_message);
let error_message = error.unwrap().value_if::<&[u8]>(TR_KEY_message);
//|     ASSERT_TRUE(error_message);
ASSERT_TRUE!(error_message.is_some());
//|     EXPECT_EQ(*error_message, "Method not found"sv);
EXPECT_EQ!(error_message.unwrap(), sv!("Method not found"));
//|     auto const id = response_map->value_if<int64_t>(TR_KEY_id);
let id = response_map.value_if::<i64>(TR_KEY_id);
//|     ASSERT_TRUE(id);
ASSERT_TRUE!(id.is_some());
//|     EXPECT_EQ(*id, 12345);
EXPECT_EQ!(id.unwrap(), 12345);
//| }
});
//|
//| TEST_F(RpcTest, tagNoHandlerLegacy)
//| {
TEST_F!(RpcTest, tagNoHandlerLegacy, |this| {
//|     auto request_map = tr_variant::Map{ 2U };
let mut request_map = tr_variant__Map::new__2(2);
//|     request_map.try_emplace(TR_KEY_method, "sdgdhsgg");
request_map.try_emplace(TR_KEY_method, c"sdgdhsgg".as_ptr());
//|     request_map.try_emplace(TR_KEY_tag, 12345);
request_map.try_emplace(TR_KEY_tag, 12345);
//|     auto request = tr_variant{ std::move(request_map) };
let mut request = tr_variant::new__2(request_map);
//|
//|     auto response = tr_variant{};
let mut response = tr_variant::new();
//|     tr_rpc_request_exec(
//|         session_,
//|         request,
//|         [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|     auto const* const response_map = response.get_if<tr_variant::Map>();
let response_map = response.get_if::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
let response_map = response_map.unwrap();
//|     auto const result = response_map->value_if<std::string_view>(TR_KEY_result);
let result = response_map.value_if::<&[u8]>(TR_KEY_result);
//|     ASSERT_TRUE(result);
ASSERT_TRUE!(result.is_some());
//|     EXPECT_EQ(*result, "no method name"sv);
EXPECT_EQ!(result.unwrap(), sv!("no method name"));
//|     auto const tag = response_map->value_if<int64_t>(TR_KEY_tag);
let tag = response_map.value_if::<i64>(TR_KEY_tag);
//|     ASSERT_TRUE(tag);
ASSERT_TRUE!(tag.is_some());
//|     EXPECT_EQ(*tag, 12345);
EXPECT_EQ!(tag.unwrap(), 12345);
//| }
});
//|
//| TEST_F(RpcTest, batch)
//| {
TEST_F!(RpcTest, batch, |this| {
//|     auto request_vec = tr_variant::Vector{};
let mut request_vec = tr_variant__Vector::new();
//|     request_vec.reserve(8U);
request_vec.reserve(8);
//|
//|     auto request_map = tr_variant::Map{ 3U };
let mut request_map = tr_variant__Map::new__2(3);
//|     request_map.try_emplace(TR_KEY_jsonrpc, JsonRpc::Version);
request_map.try_emplace(TR_KEY_jsonrpc, Version);
//|     request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_stats));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_stats));
//|     request_map.try_emplace(TR_KEY_id, 12345);
request_map.try_emplace(TR_KEY_id, 12345);
//|     request_vec.emplace_back(std::move(request_map));
request_vec.push(tr_variant::new__2(request_map));
//|
//|     request_map = tr_variant::Map{ 2U };
request_map = tr_variant__Map::new__2(2);
//|     request_map.try_emplace(TR_KEY_jsonrpc, JsonRpc::Version);
request_map.try_emplace(TR_KEY_jsonrpc, Version);
//|     request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_set));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_set));
//|     request_vec.emplace_back(std::move(request_map));
request_vec.push(tr_variant::new__2(request_map));
//|
//|     request_map = tr_variant::Map{ 3U };
request_map = tr_variant__Map::new__2(3);
//|     request_map.try_emplace(TR_KEY_jsonrpc, JsonRpc::Version);
request_map.try_emplace(TR_KEY_jsonrpc, Version);
//|     request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_stats));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_stats));
//|     request_map.try_emplace(TR_KEY_id, "12345"sv);
request_map.try_emplace(TR_KEY_id, sv!("12345"));
//|     request_vec.emplace_back(std::move(request_map));
request_vec.push(tr_variant::new__2(request_map));
//|
//|     request_map = tr_variant::Map{ 1U };
request_map = tr_variant__Map::new__2(1);
//|     request_map.try_emplace(tr_quark_new("foo"sv), "boo"sv);
request_map.try_emplace(tr_quark_new(sv!("foo")), sv!("boo"));
//|     request_vec.emplace_back(std::move(request_map));
request_vec.push(tr_variant::new__2(request_map));
//|
//|     request_vec.emplace_back(1);
request_vec.push(tr_variant::new__2(1));
//|
//|     request_map = tr_variant::Map{ 3U };
request_map = tr_variant__Map::new__2(3);
//|     request_map.try_emplace(TR_KEY_jsonrpc, JsonRpc::Version);
request_map.try_emplace(TR_KEY_jsonrpc, Version);
//|     request_map.try_emplace(TR_KEY_method, "dnfsojnsdkjf");
request_map.try_emplace(TR_KEY_method, c"dnfsojnsdkjf".as_ptr());
//|     request_map.try_emplace(TR_KEY_id, 12345);
request_map.try_emplace(TR_KEY_id, 12345);
//|     request_vec.emplace_back(std::move(request_map));
request_vec.push(tr_variant::new__2(request_map));
//|
//|     request_map = tr_variant::Map{ 1U };
request_map = tr_variant__Map::new__2(1);
//|     request_map.try_emplace(TR_KEY_jsonrpc, JsonRpc::Version);
request_map.try_emplace(TR_KEY_jsonrpc, Version);
//|     request_map.try_emplace(TR_KEY_method, "dnfsojnsdkjf");
request_map.try_emplace(TR_KEY_method, c"dnfsojnsdkjf".as_ptr());
//|     request_vec.emplace_back(std::move(request_map));
request_vec.push(tr_variant::new__2(request_map));
//|
//|     request_map = tr_variant::Map{ 2U };
request_map = tr_variant__Map::new__2(2);
//|     request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_stats));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_stats));
//|     request_map.try_emplace(TR_KEY_tag, 12345);
request_map.try_emplace(TR_KEY_tag, 12345);
//|     request_vec.emplace_back(std::move(request_map));
request_vec.push(tr_variant::new__2(request_map));
//|
//|     auto request = tr_variant{ std::move(request_vec) };
let mut request = tr_variant::new__2(request_vec);
//|     auto response = tr_variant{};
let mut response = tr_variant::new();
//|     tr_rpc_request_exec(
//|         session_,
//|         request,
//|         [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|     auto* const response_vec_ptr = response.get_if<tr_variant::Vector>();
let response_vec_ptr = response.get_if::<tr_variant__Vector>();
//|     ASSERT_NE(response_vec_ptr, nullptr);
ASSERT_TRUE!(response_vec_ptr.is_some());
//|     auto const& response_vec = *response_vec_ptr;
let response_vec = response_vec_ptr.unwrap();
//|
//|     ASSERT_EQ(std::size(response_vec), 6U);
ASSERT_EQ!(response_vec.len(), 6);
//|
//|     auto const* response_map = response_vec[0].get_if<tr_variant::Map>();
let mut response_map = response_vec[0].get_if__2::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
//|     auto const* result = response_map->find_if<tr_variant::Map>(TR_KEY_result);
let mut result = response_map.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_result);
//|     EXPECT_NE(result, nullptr);
EXPECT_TRUE!(result.is_some());
//|     auto error_it = response_map->find(TR_KEY_error);
let mut error_it = response_map.unwrap().find__2(TR_KEY_error);
//|     EXPECT_EQ(error_it, std::end(*response_map));
EXPECT_EQ!(error_it, response_map.unwrap().end__2());
//|     auto id_int = response_map->value_if<int64_t>(TR_KEY_id);
let mut id_int = response_map.unwrap().value_if::<i64>(TR_KEY_id);
//|     ASSERT_TRUE(id_int);
ASSERT_TRUE!(id_int.is_some());
//|     EXPECT_EQ(*id_int, 12345);
EXPECT_EQ!(id_int.unwrap(), 12345);
//|
//|     response_map = response_vec[1].get_if<tr_variant::Map>();
response_map = response_vec[1].get_if__2::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
//|     result = response_map->find_if<tr_variant::Map>(TR_KEY_result);
result = response_map.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_result);
//|     EXPECT_NE(result, nullptr);
EXPECT_TRUE!(result.is_some());
//|     error_it = response_map->find(TR_KEY_error);
error_it = response_map.unwrap().find__2(TR_KEY_error);
//|     EXPECT_EQ(error_it, std::end(*response_map));
EXPECT_EQ!(error_it, response_map.unwrap().end__2());
//|     auto id_str = response_map->value_if<std::string_view>(TR_KEY_id);
let id_str = response_map.unwrap().value_if::<&[u8]>(TR_KEY_id);
//|     ASSERT_TRUE(id_str);
ASSERT_TRUE!(id_str.is_some());
//|     EXPECT_EQ(*id_str, "12345"sv);
EXPECT_EQ!(id_str.unwrap(), sv!("12345"));
//|
//|     response_map = response_vec[2].get_if<tr_variant::Map>();
response_map = response_vec[2].get_if__2::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
//|     auto result_it = response_map->find(TR_KEY_result);
let mut result_it = response_map.unwrap().find__2(TR_KEY_result);
//|     EXPECT_EQ(result_it, std::end(*response_map));
EXPECT_EQ!(result_it, response_map.unwrap().end__2());
//|     auto error = response_map->find_if<tr_variant::Map>(TR_KEY_error);
let mut error = response_map.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_error);
//|     ASSERT_NE(error, nullptr);
ASSERT_TRUE!(error.is_some());
//|     auto error_code = error->value_if<int64_t>(TR_KEY_code);
let mut error_code = error.unwrap().value_if::<i64>(TR_KEY_code);
//|     ASSERT_TRUE(error_code);
ASSERT_TRUE!(error_code.is_some());
//|     EXPECT_EQ(*error_code, -32600); // don't use constants here in case they are wrong
EXPECT_EQ!(error_code.unwrap(), -32600);
//|     auto error_message = error->value_if<std::string_view>(TR_KEY_message);
let mut error_message = error.unwrap().value_if::<&[u8]>(TR_KEY_message);
//|     ASSERT_TRUE(error_message);
ASSERT_TRUE!(error_message.is_some());
//|     EXPECT_EQ(*error_message, "Invalid Request"sv);
EXPECT_EQ!(error_message.unwrap(), sv!("Invalid Request"));
//|     auto id_null = response_map->value_if<std::nullptr_t>(TR_KEY_id);
let mut id_null = response_map.unwrap().value_if::<shim::nullptr_t>(TR_KEY_id);
//|     EXPECT_TRUE(id_null);
EXPECT_TRUE!(id_null.is_some());
//|
//|     response_map = response_vec[3].get_if<tr_variant::Map>();
response_map = response_vec[3].get_if__2::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
//|     result_it = response_map->find(TR_KEY_result);
result_it = response_map.unwrap().find__2(TR_KEY_result);
//|     EXPECT_EQ(result_it, std::end(*response_map));
EXPECT_EQ!(result_it, response_map.unwrap().end__2());
//|     error = response_map->find_if<tr_variant::Map>(TR_KEY_error);
error = response_map.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_error);
//|     ASSERT_NE(error, nullptr);
ASSERT_TRUE!(error.is_some());
//|     error_code = error->value_if<int64_t>(TR_KEY_code);
error_code = error.unwrap().value_if::<i64>(TR_KEY_code);
//|     ASSERT_TRUE(error_code);
ASSERT_TRUE!(error_code.is_some());
//|     EXPECT_EQ(*error_code, -32600); // don't use constants here in case they are wrong
EXPECT_EQ!(error_code.unwrap(), -32600);
//|     error_message = error->value_if<std::string_view>(TR_KEY_message);
error_message = error.unwrap().value_if::<&[u8]>(TR_KEY_message);
//|     ASSERT_TRUE(error_message);
ASSERT_TRUE!(error_message.is_some());
//|     EXPECT_EQ(*error_message, "Invalid Request"sv);
EXPECT_EQ!(error_message.unwrap(), sv!("Invalid Request"));
//|     auto error_data = error->find_if<tr_variant::Map>(TR_KEY_data);
let mut error_data = error.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_data);
//|     ASSERT_NE(error_data, nullptr);
ASSERT_TRUE!(error_data.is_some());
//|     auto error_string = error_data->value_if<std::string_view>(TR_KEY_error_string);
let mut error_string = error_data.unwrap().value_if::<&[u8]>(TR_KEY_error_string);
//|     ASSERT_TRUE(error_string);
ASSERT_TRUE!(error_string.is_some());
//|     EXPECT_EQ(*error_string, "request must be an Object"sv);
EXPECT_EQ!(error_string.unwrap(), sv!("request must be an Object"));
//|     id_null = response_map->value_if<std::nullptr_t>(TR_KEY_id);
id_null = response_map.unwrap().value_if::<shim::nullptr_t>(TR_KEY_id);
//|     EXPECT_TRUE(id_null);
EXPECT_TRUE!(id_null.is_some());
//|
//|     response_map = response_vec[4].get_if<tr_variant::Map>();
response_map = response_vec[4].get_if__2::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
//|     result_it = response_map->find(TR_KEY_result);
result_it = response_map.unwrap().find__2(TR_KEY_result);
//|     EXPECT_EQ(result_it, std::end(*response_map));
EXPECT_EQ!(result_it, response_map.unwrap().end__2());
//|     error = response_map->find_if<tr_variant::Map>(TR_KEY_error);
error = response_map.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_error);
//|     ASSERT_NE(error, nullptr);
ASSERT_TRUE!(error.is_some());
//|     error_code = error->value_if<int64_t>(TR_KEY_code);
error_code = error.unwrap().value_if::<i64>(TR_KEY_code);
//|     ASSERT_TRUE(error_code);
ASSERT_TRUE!(error_code.is_some());
//|     EXPECT_EQ(*error_code, -32601); // don't use constants here in case they are wrong
EXPECT_EQ!(error_code.unwrap(), -32601);
//|     error_message = error->value_if<std::string_view>(TR_KEY_message);
error_message = error.unwrap().value_if::<&[u8]>(TR_KEY_message);
//|     ASSERT_TRUE(error_message);
ASSERT_TRUE!(error_message.is_some());
//|     EXPECT_EQ(*error_message, "Method not found"sv);
EXPECT_EQ!(error_message.unwrap(), sv!("Method not found"));
//|     id_int = response_map->value_if<int64_t>(TR_KEY_id);
id_int = response_map.unwrap().value_if::<i64>(TR_KEY_id);
//|     ASSERT_TRUE(id_int);
ASSERT_TRUE!(id_int.is_some());
//|     EXPECT_EQ(*id_int, 12345);
EXPECT_EQ!(id_int.unwrap(), 12345);
//|
//|     response_map = response_vec[5].get_if<tr_variant::Map>();
response_map = response_vec[5].get_if__2::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
//|     result_it = response_map->find(TR_KEY_result);
result_it = response_map.unwrap().find__2(TR_KEY_result);
//|     EXPECT_EQ(result_it, std::end(*response_map));
EXPECT_EQ!(result_it, response_map.unwrap().end__2());
//|     error = response_map->find_if<tr_variant::Map>(TR_KEY_error);
error = response_map.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_error);
//|     ASSERT_NE(error, nullptr);
ASSERT_TRUE!(error.is_some());
//|     error_code = error->value_if<int64_t>(TR_KEY_code);
error_code = error.unwrap().value_if::<i64>(TR_KEY_code);
//|     ASSERT_TRUE(error_code);
ASSERT_TRUE!(error_code.is_some());
//|     EXPECT_EQ(*error_code, -32600); // don't use constants here in case they are wrong
EXPECT_EQ!(error_code.unwrap(), -32600);
//|     error_message = error->value_if<std::string_view>(TR_KEY_message);
error_message = error.unwrap().value_if::<&[u8]>(TR_KEY_message);
//|     ASSERT_TRUE(error_message);
ASSERT_TRUE!(error_message.is_some());
//|     EXPECT_EQ(*error_message, "Invalid Request"sv);
EXPECT_EQ!(error_message.unwrap(), sv!("Invalid Request"));
//|     error_data = error->find_if<tr_variant::Map>(TR_KEY_data);
error_data = error.unwrap().find_if__2::<tr_variant__Map>(TR_KEY_data);
//|     ASSERT_NE(error_data, nullptr);
ASSERT_TRUE!(error_data.is_some());
//|     error_string = error_data->value_if<std::string_view>(TR_KEY_error_string);
error_string = error_data.unwrap().value_if::<&[u8]>(TR_KEY_error_string);
//|     ASSERT_TRUE(error_string);
ASSERT_TRUE!(error_string.is_some());
//|     EXPECT_EQ(*error_string, "JSON-RPC version is not 2.0"sv);
EXPECT_EQ!(error_string.unwrap(), sv!("JSON-RPC version is not 2.0"));
//|     id_null = response_map->value_if<std::nullptr_t>(TR_KEY_id);
id_null = response_map.unwrap().value_if::<shim::nullptr_t>(TR_KEY_id);
//|     EXPECT_TRUE(id_null);
EXPECT_TRUE!(id_null.is_some());
//| }
});
//|
//| /***
//| ****
//| ***/
//|
//| TEST_F(RpcTest, sessionGet)
//| {
TEST_F!(RpcTest, sessionGet, |this| {
//|     auto* tor = zeroTorrentInit(ZeroTorrentState::NoFiles);
let mut tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
//|     EXPECT_NE(nullptr, tor);
EXPECT_NE!(std::ptr::null_mut(), tor);
//|
//|     auto request_map = tr_variant::Map{ 3U };
let mut request_map = tr_variant__Map::new__2(3);
//|     request_map.try_emplace(TR_KEY_jsonrpc, JsonRpc::Version);
request_map.try_emplace(TR_KEY_jsonrpc, Version);
//|     request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_session_get));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_session_get));
//|     request_map.try_emplace(TR_KEY_id, 12345);
request_map.try_emplace(TR_KEY_id, 12345);
//|     auto request = tr_variant{ std::move(request_map) };
let mut request = tr_variant::new__2(request_map);
//|
//|     auto response = tr_variant{};
let mut response = tr_variant::new();
//|     tr_rpc_request_exec(
//|         session_,
//|         request,
//|         [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|     auto* response_map = response.get_if<tr_variant::Map>();
let response_map = response.get_if::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
let response_map = response_map.unwrap();
//|     auto* args_map = response_map->find_if<tr_variant::Map>(TR_KEY_result);
let args_map = response_map.find_if::<tr_variant__Map>(TR_KEY_result);
//|     ASSERT_NE(args_map, nullptr);
ASSERT_TRUE!(args_map.is_some());
//|
//|     // what we expected
//|     static auto constexpr ExpectedKeysUnsorted = std::array{
//|         TR_KEY_alt_speed_down,
//|         TR_KEY_alt_speed_enabled,
//|         TR_KEY_alt_speed_time_begin,
//|         TR_KEY_alt_speed_time_day,
//|         TR_KEY_alt_speed_time_enabled,
//|         TR_KEY_alt_speed_time_end,
//|         TR_KEY_alt_speed_up,
//|         TR_KEY_anti_brute_force_enabled,
//|         TR_KEY_anti_brute_force_threshold,
//|         TR_KEY_blocklist_enabled,
//|         TR_KEY_blocklist_size,
//|         TR_KEY_blocklist_url,
//|         TR_KEY_cache_size_mib,
//|         TR_KEY_config_dir,
//|         TR_KEY_default_trackers,
//|         TR_KEY_dht_enabled,
//|         TR_KEY_download_dir,
//|         TR_KEY_download_dir_free_space,
//|         TR_KEY_download_queue_enabled,
//|         TR_KEY_download_queue_size,
//|         TR_KEY_encryption,
//|         TR_KEY_idle_seeding_limit,
//|         TR_KEY_idle_seeding_limit_enabled,
//|         TR_KEY_incomplete_dir,
//|         TR_KEY_incomplete_dir_enabled,
//|         TR_KEY_lpd_enabled,
//|         TR_KEY_peer_limit_global,
//|         TR_KEY_peer_limit_per_torrent,
//|         TR_KEY_peer_port,
//|         TR_KEY_peer_port_random_on_start,
//|         TR_KEY_pex_enabled,
//|         TR_KEY_port_forwarding_enabled,
//|         TR_KEY_preferred_transports,
//|         TR_KEY_queue_stalled_enabled,
//|         TR_KEY_queue_stalled_minutes,
//|         TR_KEY_rename_partial_files,
//|         TR_KEY_reqq,
//|         TR_KEY_rpc_version,
//|         TR_KEY_rpc_version_minimum,
//|         TR_KEY_rpc_version_semver,
//|         TR_KEY_script_torrent_added_enabled,
//|         TR_KEY_script_torrent_added_filename,
//|         TR_KEY_script_torrent_done_enabled,
//|         TR_KEY_script_torrent_done_filename,
//|         TR_KEY_script_torrent_done_seeding_enabled,
//|         TR_KEY_script_torrent_done_seeding_filename,
//|         TR_KEY_seed_queue_enabled,
//|         TR_KEY_seed_queue_size,
//|         TR_KEY_seed_ratio_limit,
//|         TR_KEY_seed_ratio_limited,
//|         TR_KEY_sequential_download,
//|         TR_KEY_session_id,
//|         TR_KEY_speed_limit_down,
//|         TR_KEY_speed_limit_down_enabled,
//|         TR_KEY_speed_limit_up,
//|         TR_KEY_speed_limit_up_enabled,
//|         TR_KEY_start_added_torrents,
//|         TR_KEY_tcp_enabled,
//|         TR_KEY_trash_original_torrent_files,
//|         TR_KEY_units,
//|         TR_KEY_utp_enabled,
//|         TR_KEY_version,
//|     };
const ExpectedKeysUnsorted: [tr_quark; 62] = [
    TR_KEY_alt_speed_down,
    TR_KEY_alt_speed_enabled,
    TR_KEY_alt_speed_time_begin,
    TR_KEY_alt_speed_time_day,
    TR_KEY_alt_speed_time_enabled,
    TR_KEY_alt_speed_time_end,
    TR_KEY_alt_speed_up,
    TR_KEY_anti_brute_force_enabled,
    TR_KEY_anti_brute_force_threshold,
    TR_KEY_blocklist_enabled,
    TR_KEY_blocklist_size,
    TR_KEY_blocklist_url,
    TR_KEY_cache_size_mib,
    TR_KEY_config_dir,
    TR_KEY_default_trackers,
    TR_KEY_dht_enabled,
    TR_KEY_download_dir,
    TR_KEY_download_dir_free_space,
    TR_KEY_download_queue_enabled,
    TR_KEY_download_queue_size,
    TR_KEY_encryption,
    TR_KEY_idle_seeding_limit,
    TR_KEY_idle_seeding_limit_enabled,
    TR_KEY_incomplete_dir,
    TR_KEY_incomplete_dir_enabled,
    TR_KEY_lpd_enabled,
    TR_KEY_peer_limit_global,
    TR_KEY_peer_limit_per_torrent,
    TR_KEY_peer_port,
    TR_KEY_peer_port_random_on_start,
    TR_KEY_pex_enabled,
    TR_KEY_port_forwarding_enabled,
    TR_KEY_preferred_transports,
    TR_KEY_queue_stalled_enabled,
    TR_KEY_queue_stalled_minutes,
    TR_KEY_rename_partial_files,
    TR_KEY_reqq,
    TR_KEY_rpc_version,
    TR_KEY_rpc_version_minimum,
    TR_KEY_rpc_version_semver,
    TR_KEY_script_torrent_added_enabled,
    TR_KEY_script_torrent_added_filename,
    TR_KEY_script_torrent_done_enabled,
    TR_KEY_script_torrent_done_filename,
    TR_KEY_script_torrent_done_seeding_enabled,
    TR_KEY_script_torrent_done_seeding_filename,
    TR_KEY_seed_queue_enabled,
    TR_KEY_seed_queue_size,
    TR_KEY_seed_ratio_limit,
    TR_KEY_seed_ratio_limited,
    TR_KEY_sequential_download,
    TR_KEY_session_id,
    TR_KEY_speed_limit_down,
    TR_KEY_speed_limit_down_enabled,
    TR_KEY_speed_limit_up,
    TR_KEY_speed_limit_up_enabled,
    TR_KEY_start_added_torrents,
    TR_KEY_tcp_enabled,
    TR_KEY_trash_original_torrent_files,
    TR_KEY_units,
    TR_KEY_utp_enabled,
    TR_KEY_version,
];
//|
//|     auto const expected_keys = std::set<tr_quark>{ std::begin(ExpectedKeysUnsorted), std::end(ExpectedKeysUnsorted) };
let expected_keys = ExpectedKeysUnsorted.iter().copied().collect::<std::collections::BTreeSet<tr_quark>>();
//|
//|     // what we got
//|     std::set<tr_quark> actual_keys;
let mut actual_keys = std::collections::BTreeSet::<tr_quark>::new();
//|     for (auto const& [key, val] : *args_map)
//|     {
for (key, _) in args_map.unwrap().iter() {
//|         actual_keys.insert(key);
actual_keys.insert(*key);
//|     }
}
//|
//|     auto missing_keys = std::vector<tr_quark>{};
let mut missing_keys = Vec::<tr_quark>::new();
//|     std::set_difference(
//|         std::begin(expected_keys),
//|         std::end(expected_keys),
//|         std::begin(actual_keys),
//|         std::end(actual_keys),
//|         std::inserter(missing_keys, std::begin(missing_keys)));
// [deviation: rpc_test.003] std::set_difference into std::inserter is BTreeSet::difference appended to the vector
missing_keys.extend(expected_keys.difference(&actual_keys).copied());
//|     EXPECT_EQ(decltype(missing_keys){}, missing_keys);
EXPECT_EQ!(Vec::<tr_quark>::new(), missing_keys);
//|
//|     auto unexpected_keys = std::vector<tr_quark>{};
let mut unexpected_keys = Vec::<tr_quark>::new();
//|     std::set_difference(
//|         std::begin(actual_keys),
//|         std::end(actual_keys),
//|         std::begin(expected_keys),
//|         std::end(expected_keys),
//|         std::inserter(unexpected_keys, std::begin(unexpected_keys)));
// [deviation: rpc_test.003] std::set_difference into std::inserter is BTreeSet::difference appended to the vector
unexpected_keys.extend(actual_keys.difference(&expected_keys).copied());
//|     EXPECT_EQ(decltype(unexpected_keys){}, unexpected_keys);
EXPECT_EQ!(Vec::<tr_quark>::new(), unexpected_keys);
//|
//|     // cleanup
//|     tr_torrentRemove(tor, false, nullptr, nullptr);
tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
//| }
});
//|
//| TEST_F(RpcTest, torrentGet)
//| {
TEST_F!(RpcTest, torrentGet, |this| {
//|     auto* tor = zeroTorrentInit(ZeroTorrentState::NoFiles);
let mut tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
//|     EXPECT_NE(nullptr, tor);
EXPECT_NE!(std::ptr::null_mut(), tor);
//|
//|     auto request_map = tr_variant::Map{ 3U };
let mut request_map = tr_variant__Map::new__2(3);
//|
//|     request_map.try_emplace(TR_KEY_jsonrpc, JsonRpc::Version);
request_map.try_emplace(TR_KEY_jsonrpc, Version);
//|     request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string(TR_KEY_torrent_get));
request_map.try_emplace(TR_KEY_method, tr_variant::unmanaged_string__2(TR_KEY_torrent_get));
//|     request_map.try_emplace(TR_KEY_id, 12345);
request_map.try_emplace(TR_KEY_id, 12345);
//|
//|     auto params = tr_variant::Map{ 1U };
let mut params = tr_variant__Map::new__2(1);
//|     auto fields = tr_variant::Vector{};
let mut fields = tr_variant__Vector::new();
//|     fields.emplace_back(tr_quark_get_string_view(TR_KEY_id));
fields.push(tr_variant::new__2(tr_quark_get_string_view(TR_KEY_id)));
//|     params.try_emplace(TR_KEY_fields, std::move(fields));
params.try_emplace(TR_KEY_fields, fields);
//|     request_map.try_emplace(TR_KEY_params, std::move(params));
request_map.try_emplace(TR_KEY_params, params);
//|
//|     auto request = tr_variant{ std::move(request_map) };
let mut request = tr_variant::new__2(request_map);
//|     auto response = tr_variant{};
let mut response = tr_variant::new();
//|     tr_rpc_request_exec(
//|         session_,
//|         request,
//|         [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|     auto* response_map = response.get_if<tr_variant::Map>();
let response_map = response.get_if::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
let response_map = response_map.unwrap();
//|     auto* result = response_map->find_if<tr_variant::Map>(TR_KEY_result);
let result = response_map.find_if::<tr_variant__Map>(TR_KEY_result);
//|     ASSERT_NE(result, nullptr);
ASSERT_TRUE!(result.is_some());
//|
//|     auto* torrents = result->find_if<tr_variant::Vector>(TR_KEY_torrents);
let torrents = result.unwrap().find_if::<tr_variant__Vector>(TR_KEY_torrents);
//|     ASSERT_NE(torrents, nullptr);
ASSERT_TRUE!(torrents.is_some());
let torrents = torrents.unwrap();
//|     EXPECT_EQ(1UL, std::size(*torrents));
EXPECT_EQ!(1, torrents.len());
//|
//|     auto* first_torrent = (*torrents)[0].get_if<tr_variant::Map>();
let first_torrent = torrents[0].get_if::<tr_variant__Map>();
//|     ASSERT_NE(first_torrent, nullptr);
ASSERT_TRUE!(first_torrent.is_some());
//|     auto first_torrent_id = first_torrent->value_if<int64_t>(TR_KEY_id);
let first_torrent_id = first_torrent.unwrap().value_if::<i64>(TR_KEY_id);
//|     ASSERT_TRUE(first_torrent_id);
ASSERT_TRUE!(first_torrent_id.is_some());
//|     EXPECT_EQ(1, *first_torrent_id);
EXPECT_EQ!(1, first_torrent_id.unwrap());
//|
//|     // cleanup
//|     tr_torrentRemove(tor, false, nullptr, nullptr);
tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
//| }
});
//|
//| TEST_F(RpcTest, torrentGetLegacy)
//| {
TEST_F!(RpcTest, torrentGetLegacy, |this| {
//|     auto* tor = zeroTorrentInit(ZeroTorrentState::NoFiles);
let mut tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
//|     EXPECT_NE(nullptr, tor);
EXPECT_NE!(std::ptr::null_mut(), tor);
//|
//|     auto request_map = tr_variant::Map{ 1U };
let mut request_map = tr_variant__Map::new__2(1);
//|
//|     request_map.try_emplace(TR_KEY_method, tr_quark_get_string_view(TR_KEY_torrent_get_kebab));
request_map.try_emplace(TR_KEY_method, tr_quark_get_string_view(TR_KEY_torrent_get_kebab));
//|
//|     auto args_in = tr_variant::Map{ 1U };
let mut args_in = tr_variant__Map::new__2(1);
//|     auto fields = tr_variant::Vector{};
let mut fields = tr_variant__Vector::new();
//|     fields.emplace_back(tr_quark_get_string_view(TR_KEY_id));
fields.push(tr_variant::new__2(tr_quark_get_string_view(TR_KEY_id)));
//|     args_in.try_emplace(TR_KEY_fields, std::move(fields));
args_in.try_emplace(TR_KEY_fields, fields);
//|     request_map.try_emplace(TR_KEY_arguments, std::move(args_in));
request_map.try_emplace(TR_KEY_arguments, args_in);
//|
//|     auto request = tr_variant{ std::move(request_map) };
let mut request = tr_variant::new__2(request_map);
//|     auto response = tr_variant{};
let mut response = tr_variant::new();
//|     tr_rpc_request_exec(
//|         session_,
//|         request,
//|         [&response](tr_session* /*session*/, tr_variant&& resp) { response = std::move(resp); });
let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));
let response_cb = response_rc.clone();
tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_session: *mut tr_session, resp: tr_variant| {
    *response_cb.borrow_mut() = resp;
})));
response = response_rc.take();
//|
//|     auto* response_map = response.get_if<tr_variant::Map>();
let response_map = response.get_if::<tr_variant__Map>();
//|     ASSERT_NE(response_map, nullptr);
ASSERT_TRUE!(response_map.is_some());
let response_map = response_map.unwrap();
//|     auto* args_out = response_map->find_if<tr_variant::Map>(TR_KEY_arguments);
let args_out = response_map.find_if::<tr_variant__Map>(TR_KEY_arguments);
//|     ASSERT_NE(args_out, nullptr);
ASSERT_TRUE!(args_out.is_some());
//|
//|     auto* torrents = args_out->find_if<tr_variant::Vector>(TR_KEY_torrents);
let torrents = args_out.unwrap().find_if::<tr_variant__Vector>(TR_KEY_torrents);
//|     ASSERT_NE(torrents, nullptr);
ASSERT_TRUE!(torrents.is_some());
let torrents = torrents.unwrap();
//|     EXPECT_EQ(1UL, std::size(*torrents));
EXPECT_EQ!(1, torrents.len());
//|
//|     auto* first_torrent = (*torrents)[0].get_if<tr_variant::Map>();
let first_torrent = torrents[0].get_if::<tr_variant__Map>();
//|     ASSERT_NE(first_torrent, nullptr);
ASSERT_TRUE!(first_torrent.is_some());
//|     auto first_torrent_id = first_torrent->value_if<int64_t>(TR_KEY_id);
let first_torrent_id = first_torrent.unwrap().value_if::<i64>(TR_KEY_id);
//|     ASSERT_TRUE(first_torrent_id);
ASSERT_TRUE!(first_torrent_id.is_some());
//|     EXPECT_EQ(1, *first_torrent_id);
EXPECT_EQ!(1, first_torrent_id.unwrap());
//|
//|     // cleanup
//|     tr_torrentRemove(tor, false, nullptr, nullptr);
tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
//| }
});
//|
//| namespace free_space_test
//| {
pub mod free_space_test {
use super::*;
//| constexpr std::string_view BadRequest = R"json({
//|     "id": 39693,
//|     "jsonrpc": "2.0",
//|     "method": "free_space",
//|     "params": {
//|         "path": "this/path/is/not/absolute"
//|     }
//| })json";
const BadRequest: &[u8] = sv!(r#"{
    "id": 39693,
    "jsonrpc": "2.0",
    "method": "free_space",
    "params": {
        "path": "this/path/is/not/absolute"
    }
}"#);
//| constexpr std::string_view BadResponse = R"json({
//|     "error": {
//|         "code": 3,
//|         "data": {
//|             "error_string": "directory path is not absolute"
//|         },
//|         "message": "path is not absolute"
//|     },
//|     "id": 39693,
//|     "jsonrpc": "2.0"
//| })json";
const BadResponse: &[u8] = sv!(r#"{
    "error": {
        "code": 3,
        "data": {
            "error_string": "directory path is not absolute"
        },
        "message": "path is not absolute"
    },
    "id": 39693,
    "jsonrpc": "2.0"
}"#);
//|
//| TEST_F(RpcTest, relativeFreeSpaceError)
//| {
TEST_F!(RpcTest, relativeFreeSpaceError, |this| {
//|     auto constexpr Input = BadRequest;
const Input: &[u8] = BadRequest;
//|     auto constexpr Expected = BadResponse;
const Expected: &[u8] = BadResponse;
//|     auto const actual = makeRequest(session_, Input);
let actual = makeRequest(this.session_, Input);
//|     EXPECT_EQ(Expected, actual);
EXPECT_EQ!(Expected, actual);
//| }
});
//|
//| constexpr std::string_view BadRequestLegacy = R"json({
//|     "arguments": {
//|         "path": "this/path/is/not/absolute"
//|     },
//|     "method": "free-space",
//|     "tag": 39693
//| })json";
const BadRequestLegacy: &[u8] = sv!(r#"{
    "arguments": {
        "path": "this/path/is/not/absolute"
    },
    "method": "free-space",
    "tag": 39693
}"#);
//|
//| constexpr std::string_view BadResponseLegacy = R"json({
//|     "arguments": {},
//|     "result": "directory path is not absolute",
//|     "tag": 39693
//| })json";
const BadResponseLegacy: &[u8] = sv!(r#"{
    "arguments": {},
    "result": "directory path is not absolute",
    "tag": 39693
}"#);
//|
//| TEST_F(RpcTest, relativeFreeSpaceErrorLegacy)
//| {
TEST_F!(RpcTest, relativeFreeSpaceErrorLegacy, |this| {
//|     auto constexpr Input = BadRequestLegacy;
const Input: &[u8] = BadRequestLegacy;
//|     auto constexpr Expected = BadResponseLegacy;
const Expected: &[u8] = BadResponseLegacy;
//|     auto const actual = makeRequest(session_, Input);
let actual = makeRequest(this.session_, Input);
//|     EXPECT_EQ(Expected, actual);
EXPECT_EQ!(Expected, actual);
//| }
});
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| // JSON expects backslashes escaped, hence the double escaping here.
//| #define RPC_NON_EXISTENT_PATH "C:\\\\this\\\\path\\\\does\\\\not\\\\exist"
//| #else
// [no-equivalent: preprocessor directive]
//| #define RPC_NON_EXISTENT_PATH "/this/path/does/not/exist"
pub const RPC_NON_EXISTENT_PATH: &[u8] = b"/this/path/does/not/exist";
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| constexpr std::string_view WellFormedRequest = R"json({
//|     "id": 41414,
//|     "jsonrpc": "2.0",
//|     "method": "free_space",
//|     "params": {
//|         "path": ")json" RPC_NON_EXISTENT_PATH R"json("
//|     }
//| })json";
const WellFormedRequest: &[u8] = sv!(r#"{
    "id": 41414,
    "jsonrpc": "2.0",
    "method": "free_space",
    "params": {
        "path": "/this/path/does/not/exist"
    }
}"#);
//|
//| constexpr std::string_view WellFormedResponse = R"json({
//|     "id": 41414,
//|     "jsonrpc": "2.0",
//|     "result": {
//|         "path": ")json" RPC_NON_EXISTENT_PATH R"json(",
//|         "size_bytes": -1,
//|         "total_size": -1
//|     }
//| })json";
const WellFormedResponse: &[u8] = sv!(r#"{
    "id": 41414,
    "jsonrpc": "2.0",
    "result": {
        "path": "/this/path/does/not/exist",
        "size_bytes": -1,
        "total_size": -1
    }
}"#);
//|
//| TEST_F(RpcTest, DISABLED_wellFormedFreeSpace)
//| {
TEST_F!(#[ignore] RpcTest, DISABLED_wellFormedFreeSpace, |this| {
//|     auto constexpr Input = WellFormedRequest;
const Input: &[u8] = WellFormedRequest;
//|     auto constexpr Expected = WellFormedResponse;
const Expected: &[u8] = WellFormedResponse;
//|     auto const actual = makeRequest(session_, Input);
let actual = makeRequest(this.session_, Input);
//|     EXPECT_EQ(Expected, actual);
EXPECT_EQ!(Expected, actual);
//| }
});
//|
//| constexpr std::string_view WellFormedLegacyRequest = R"json({
//|     "arguments": {
//|         "path": ")json" RPC_NON_EXISTENT_PATH R"json("
//|     },
//|     "method": "free-space",
//|     "tag": 41414
//| })json";
const WellFormedLegacyRequest: &[u8] = sv!(r#"{
    "arguments": {
        "path": "/this/path/does/not/exist"
    },
    "method": "free-space",
    "tag": 41414
}"#);
//|
//| constexpr std::string_view WellFormedLegacyResponse = R"json({
//|     "arguments": {
//|         "path": ")json" RPC_NON_EXISTENT_PATH R"json(",
//|         "size-bytes": -1,
//|         "total_size": -1
//|     },
//|     "result": "success",
//|     "tag": 41414
//| })json";
const WellFormedLegacyResponse: &[u8] = sv!(r#"{
    "arguments": {
        "path": "/this/path/does/not/exist",
        "size-bytes": -1,
        "total_size": -1
    },
    "result": "success",
    "tag": 41414
}"#);
//|
//| #undef RPC_NON_EXISTENT_PATH
// [no-equivalent: preprocessor directive]
//|
//| TEST_F(RpcTest, DISABLED_wellFormedLegacyFreeSpace)
//| {
TEST_F!(#[ignore] RpcTest, DISABLED_wellFormedLegacyFreeSpace, |this| {
//|     auto constexpr Input = WellFormedLegacyRequest;
const Input: &[u8] = WellFormedLegacyRequest;
//|     auto constexpr Expected = WellFormedLegacyResponse;
const Expected: &[u8] = WellFormedLegacyResponse;
//|     auto const actual = makeRequest(session_, Input);
let actual = makeRequest(this.session_, Input);
//|     EXPECT_EQ(Expected, actual);
EXPECT_EQ!(Expected, actual);
//| }
});
//| } // namespace free_space_test
}
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]

// BUG-20 (A05-B5): blocklist gzip bomb regression tests (GR). Not from upstream.
// Fixtures are gzip -9 -n outputs: 256 MiB + 1 of zeros, and 1 MiB of zeros.
#[test]
fn blocklist_gzip_bomb_over_cap_is_rejected() {
    let bomb: &[u8] = include_bytes!("fixtures/blocklist_bomb_256mib_plus1.gz");
    assert!(bomb.len() < 1024 * 1024);
    assert!(blocklist_decompress(bomb).is_err(), "gzip bomb above the cap must be rejected");
}

#[test]
fn blocklist_gzip_under_cap_round_trips() {
    let gz: &[u8] = include_bytes!("fixtures/blocklist_zeros_1mib.gz");
    assert_eq!(blocklist_decompress(gz).expect("under cap"), vec![0u8; 1024 * 1024]);
}

#[test]
fn blocklist_plain_body_is_passed_through() {
    let plain = b"1.2.3.4-1.2.3.5:Example list\n";
    assert_eq!(blocklist_decompress(plain).expect("uncompressed body"), plain.to_vec());
}

// BUG-20 GR: drive the real onBlocklistFetched path with the gzip bomb; it must fail with "blocklist too large" and not replace the blocklist.
TEST_F!(RpcTest, BlocklistGzipBombRejected, |this| {
    let bomb: &[u8] = include_bytes!("fixtures/blocklist_bomb_256mib_plus1.gz");
    let out: std::rc::Rc<std::cell::RefCell<Vec<u8>>> = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let out2 = out.clone();
    let data = Box::new(tr_rpc_idle_data {
        id: tr_variant::default(),
        session: this.session_,
        args_out: tr_variant__Map::new(),
        callback: Box::new(move |_s: *mut tr_session, mut resp: tr_variant| {
            let mut serde_tmp = tr_variant_serde::json();
            let serde = serde_tmp.inplace();
            *out2.borrow_mut() = serde.to_string(&resp);
        }),
        is_jsonrpc: false,
    });
    let mut resp = crate::web::tr_web__FetchResponse::new();
    resp.status = 200;
    resp.body = bomb.to_vec();
    onBlocklistFetched_owned(data, &resp);
    let text = String::from_utf8_lossy(&out.borrow()).to_string();
    assert!(text.contains("blocklist too large"), "response: {}", text);
    assert!(!text.contains("blocklist_size")  && !text.contains("blocklist-size"), "response: {}", text);
});

// BUG-19 GR (A05-B1, B2, B3, B4, B15, X-DEBUG-ASSERTS): numeric RPC inputs must be range-checked, not narrowed with `as`.
// Not translated from upstream. Each table row sends -1, 2^16, 2^32+k, i64::MAX (plus a few mode and wrap values) and
// asserts INVALID_PARAMS naming the key, and an unchanged getter value.
fn bug19_exec(session: *mut tr_session, request: &str) -> (i64, String, String) {
    let out: std::rc::Rc<std::cell::RefCell<Vec<u8>>> = Default::default();
    let out2 = out.clone();
    tr_rpc_request_exec__2(session, request.as_bytes(), Some(Box::new(move |_s: *mut tr_session, mut resp: tr_variant| {
        let mut serde_tmp = tr_variant_serde::json();
        let serde = serde_tmp.inplace();
        *out2.borrow_mut() = serde.to_string(&resp);
    })));
    let text = String::from_utf8_lossy(&out.borrow()).to_string();
    let mut serde_tmp = tr_variant_serde::json();
    let serde = serde_tmp.inplace();
    let mut parsed = serde.parse(text.as_bytes()).expect("response is JSON");
    let code = parsed
        .get_if::<tr_variant__Map>()
        .and_then(|m| m.find_if::<tr_variant__Map>(TR_KEY_error).and_then(|e| e.find_if::<i64>(TR_KEY_code).copied()))
        .unwrap_or(0);
    // the result part only (what a getter returned), for before/after comparison
    let result = text.split("\"result\"").nth(1).unwrap_or("").to_string();
    (code, text, result)
}

const BUG19_CANDIDATES: [i64; 11] = [-1, 0, 2, 3, 256, 257, 65536, 65537, (1i64 << 32) + 7, i64::MAX, i64::MIN];

fn bug19_table(this: &mut RpcTest, set_method: &str, get_method: &str, ids: &str, table: &[(&str, i64, i64)]) {
    for (key, lo, hi) in table {
        let get = format!(r#"{{"jsonrpc":"2.0","method":"{get_method}","params":{{{ids}"fields":["{key}"]}},"id":1}}"#);
        let (_, _, before) = bug19_exec(this.session_, &get);
        for v in BUG19_CANDIDATES {
            if v >= *lo && v <= *hi {
                continue;
            }
            let set = format!(r#"{{"jsonrpc":"2.0","method":"{set_method}","params":{{{ids}"{key}":{v}}},"id":2}}"#);
            let (code, text, _) = bug19_exec(this.session_, &set);
            assert_eq!(code, -32602, "{key}={v}: expected INVALID_PARAMS, got: {text}");
            assert!(text.contains(key), "{key}={v}: error must name the key: {text}");
            let (_, _, after) = bug19_exec(this.session_, &get);
            assert_eq!(before, after, "{key}={v}: getter value changed");
        }
    }
}

TEST_F!(RpcTest, Bug19SessionSetNumericRangeTable, |this| {
    const MAXV: i64 = i64::MAX;
    let table: [(&str, i64, i64); 15] = [
        ("alt_speed_down", 0, MAXV),
        ("alt_speed_up", 0, MAXV),
        ("alt_speed_time_begin", 0, MAXV),
        ("alt_speed_time_end", 0, MAXV),
        ("alt_speed_time_day", 0, 255),
        ("anti_brute_force_threshold", 1, i32::MAX as i64),
        ("cache_size_mib", 0, MAXV),
        ("download_queue_size", 0, MAXV),
        ("seed_queue_size", 0, MAXV),
        ("idle_seeding_limit", 0, 65535),
        ("peer_limit_global", 0, 65535),
        ("peer_limit_per_torrent", 0, 65535),
        ("peer_port", 0, 65535),
        ("queue_stalled_minutes", 1, i32::MAX as i64),
        ("reqq", 0, MAXV),
    ];
    bug19_table(this, "session_set", "session_get", "", &table);
    // an in-range value is still applied
    let (code, text, _) = bug19_exec(this.session_, r#"{"jsonrpc":"2.0","method":"session_set","params":{"peer_port":65535},"id":3}"#);
    assert_ne!(code, -32602, "{text}");
});

TEST_F!(RpcTest, Bug19TorrentSetNumericRangeTable, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    assert!(!tor.is_null());
    let id = crate::torrent::torrent_from_ptr(tor).id();
    let ids = format!(r#""ids":[{id}],"#);
    const MAXV: i64 = i64::MAX;
    let table: [(&str, i64, i64); 8] = [
        ("bandwidth_priority", -1, 1),
        ("peer_limit", 0, 65535),
        ("download_limit", 0, MAXV),
        ("upload_limit", 0, MAXV),
        ("seed_idle_limit", 0, 65535),
        ("queue_position", 0, MAXV),
        ("sequential_download_from_piece", 0, u32::MAX as i64),
        ("seed_ratio_mode", 0, 2),
    ];
    bug19_table(this, "torrent_set", "torrent_get", &ids, &table);
    // mode keys last: before the fix they abort a debug build (X-DEBUG-ASSERTS)
    bug19_table(this, "torrent_set", "torrent_get", &ids, &[("seed_idle_mode", 0, 2)]);
});

// A05-B1: an i64 torrent id above 2^31 must not wrap onto a real id.
TEST_F!(RpcTest, Bug19TorrentIdIsNotNarrowed, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    let id = crate::torrent::torrent_from_ptr(tor).id() as i64;
    for wrapped in [(1i64 << 32) + id, (1i64 << 33) + id, -(1i64 << 32) + id] {
        let req = format!(r#"{{"jsonrpc":"2.0","method":"torrent_get","params":{{"ids":[{wrapped}],"fields":["id"]}},"id":777}}"#);
        let (code, text, _) = bug19_exec(this.session_, &req);
        assert_eq!(code, 0, "{text}");
        assert!(text.contains("\"torrents\": []"), "id {wrapped} resolved to torrent {id}: {text}");
    }
});

// A05-B2: tracker ids are u32; 2^32 and -1 must not wrap onto tracker 0 or a huge id. Also file indices (rpcimpl.rs:1966).
TEST_F!(RpcTest, Bug19TrackerAndFileIdsAreNotNarrowed, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    let id = crate::torrent::torrent_from_ptr(tor).id();
    let get = format!(r#"{{"jsonrpc":"2.0","method":"torrent_get","params":{{"ids":[{id}],"fields":["tracker_list","wanted"]}},"id":1}}"#);
    let (_, _, before) = bug19_exec(this.session_, &get);
    // file index 2^32+1 must not resolve to file 1
    for bad in [(1i64 << 32) + 1, (1i64 << 33) + 2, i64::MAX] {
        let req = format!(r#"{{"jsonrpc":"2.0","method":"torrent_set","params":{{"ids":[{id}],"files_unwanted":[{bad}]}},"id":2}}"#);
        let (code, text, _) = bug19_exec(this.session_, &req);
        assert_eq!(code, Error::FILE_IDX_OOR.0 as i64, "files_unwanted [{bad}]: {text}");
    }
    for bad in [(1i64 << 32), -1, i64::MAX] {
        let req = format!(r#"{{"jsonrpc":"2.0","method":"torrent_set","params":{{"ids":[{id}],"tracker_remove":[{bad}]}},"id":2}}"#);
        let (code, text, _) = bug19_exec(this.session_, &req);
        assert_eq!(code, Error::INVALID_TRACKER_LIST.0 as i64, "tracker_remove [{bad}]: {text}");
        let req = format!(r#"{{"jsonrpc":"2.0","method":"torrent_set","params":{{"ids":[{id}],"tracker_replace":[{bad},"http://example.org/announce"]}},"id":2}}"#);
        let (code, text, _) = bug19_exec(this.session_, &req);
        assert_eq!(code, Error::INVALID_TRACKER_LIST.0 as i64, "tracker_replace [{bad}]: {text}");
        let (_, _, after) = bug19_exec(this.session_, &get);
        assert_eq!(before, after, "bad id {bad} changed the torrent");
    }
});

// A05-B4: a later successful tracker edit must not overwrite an earlier error.
TEST_F!(RpcTest, Bug19TorrentSetKeepsFirstError, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    let id = crate::torrent::torrent_from_ptr(tor).id();
    let req = format!(
        r#"{{"jsonrpc":"2.0","method":"torrent_set","params":{{"ids":[{id}],"files_wanted":[99999],"tracker_add":["http://example.org/announce"]}},"id":2}}"#
    );
    let (code, text, _) = bug19_exec(this.session_, &req);
    assert_eq!(code, Error::FILE_IDX_OOR.0 as i64, "first error must be kept: {text}");
});

// A05-B15: a None callback must behave as the no-op default on every path (it panicked on three).
TEST_F!(RpcTest, Bug19NoneCallbackDoesNotPanic, |this| {
    let mut serde_tmp = tr_variant_serde::json();
    let serde = serde_tmp.inplace();
    let mut empty_batch = serde.parse(b"[]").unwrap();
    tr_rpc_request_exec(this.session_, &mut empty_batch, None);
    let mut batch = serde.parse(br#"[{"jsonrpc":"2.0","method":"session_stats","id":1}]"#).unwrap();
    tr_rpc_request_exec(this.session_, &mut batch, None);
    tr_rpc_request_exec__2(this.session_, b"{not json", None);
});

// torrent_add: out-of-range numerics are rejected before a torrent is created
TEST_F!(RpcTest, Bug19TorrentAddNumericRange, |this| {
    for (key, bad) in [("peer_limit", 65536i64), ("peer_limit", -1), ("bandwidth_priority", 257), ("bandwidth_priority", 2), ("sequential_download_from_piece", (1i64 << 32) + 1)] {
        let req = format!(r#"{{"jsonrpc":"2.0","method":"torrent_add","params":{{"filename":"magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567","{key}":{bad}}},"id":1}}"#);
        let (code, text, _) = bug19_exec(this.session_, &req);
        assert_eq!(code, -32602, "{key}={bad}: {text}");
        assert!(text.contains(key), "{text}");
    }
});

// RW-23 behaviour locks (not translated from upstream): the HTTP edge of the RPC server over a real loopback socket.
// The OS may hand the same ephemeral port to two binds once the first listener is dropped, so a plain
// bind-and-drop is not unique (even within one test, and across tests on parallel threads). Every port
// returned here is remembered for the life of the process and never returned twice.
fn rw23_free_port() -> u16 {
    static HANDED_OUT: std::sync::Mutex<Vec<u16>> = std::sync::Mutex::new(Vec::new());
    loop {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let mut seen = HANDED_OUT.lock().unwrap();
        if !seen.contains(&port) {
            seen.push(port);
            return port;
        }
    }
}

fn rw23_connect(port: u16) -> Option<std::net::TcpStream> {
    for _ in 0..100 {
        if let Ok(s) = std::net::TcpStream::connect(("127.0.0.1", port)) {
            s.set_read_timeout(Some(std::time::Duration::from_secs(10))).unwrap();
            return Some(s);
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    None
}

fn rw23_roundtrip(port: u16, request: &str) -> String {
    use std::io::{Read, Write};
    let mut s = rw23_connect(port).expect("the RPC listener never came up");
    s.write_all(request.as_bytes()).unwrap();
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out);
    String::from_utf8_lossy(&out).to_string()
}

fn rw23_header<'a>(response: &'a str, name: &str) -> Option<&'a str> {
    response.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.eq_ignore_ascii_case(name).then(|| v.trim())
    })
}

TEST_F!(RpcTest, Rw23HttpHandshakeAndReply, |this| {
    let port = rw23_free_port();
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetRPCPort(this.session_, port) };
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetRPCEnabled(this.session_, true) };
    // no session id: 409 carries the id and the rpc version
    let r = rw23_roundtrip(port, "GET /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    assert!(r.starts_with("HTTP/1.1 409 "), "{r}");
    let id = rw23_header(&r, "X-Transmission-Session-Id").expect("session id header").to_string();
    assert!(rw23_header(&r, "X-Transmission-Rpc-Version").is_some(), "{r}");
    assert_eq!(rw23_header(&r, "Server"), Some("Transmission"), "{r}");
    assert_eq!(rw23_header(&r, "X-Frame-Options"), Some("SAMEORIGIN"), "{r}");
    assert!(r.contains(&id), "the 409 body repeats the session id: {r}");
    // with the id: the reply is sent from the rpc callback
    let body = r#"{"method":"session-get"}"#;
    let req = format!("POST /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nX-Transmission-Session-Id: {id}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    let r = rw23_roundtrip(port, &req);
    assert!(r.starts_with("HTTP/1.1 200 "), "{r}");
    assert_eq!(rw23_header(&r, "Content-Type"), Some("application/json; charset=UTF-8"), "{r}");
    assert!(r.contains("\"result\":\"success\""), "{r}");
    // unknown uri: 404 with an escaped body; a method outside the allowed set: 501; OPTIONS: 200
    let req = format!("GET /transmission/zz<b> HTTP/1.1\r\nHost: localhost\r\nX-Transmission-Session-Id: {id}\r\nConnection: close\r\n\r\n");
    let r = rw23_roundtrip(port, &req);
    assert!(r.starts_with("HTTP/1.1 404 "), "{r}");
    assert!(r.contains("<h1>404: Not Found</h1>"), "{r}");
    let r = rw23_roundtrip(port, "OPTIONS /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    assert!(r.starts_with("HTTP/1.1 200 "), "{r}");
    let r = rw23_roundtrip(port, "DELETE /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    assert!(r.starts_with("HTTP/1.1 501 "), "{r}");
    let r = rw23_roundtrip(port, "GET /transmission/ HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    assert!(r.starts_with("HTTP/1.1 301 "), "{r}");
    assert_eq!(rw23_header(&r, "Location"), Some("/transmission/web/"), "{r}");
});

TEST_F!(RpcTest, Rw23DisableStopsTheListenerAndEnableRestarts, |this| {
    let port = rw23_free_port();
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetRPCPort(this.session_, port) };
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetRPCEnabled(this.session_, true) };
    let r = rw23_roundtrip(port, "OPTIONS /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    assert!(r.starts_with("HTTP/1.1 200 "), "{r}");
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetRPCEnabled(this.session_, false) };
    let mut refused = false;
    for _ in 0..100 {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
            refused = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(refused, "the listener stayed up after disabling the server");
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetRPCEnabled(this.session_, true) };
    let r = rw23_roundtrip(port, "OPTIONS /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    assert!(r.starts_with("HTTP/1.1 200 "), "{r}");
});

// a port change while enabled restarts the listener on the new port
TEST_F!(RpcTest, Rw23PortChangeRestartsTheListener, |this| {
    let (p1, p2) = (rw23_free_port(), rw23_free_port());
    assert_ne!(p1, p2);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetRPCPort(this.session_, p1) };
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetRPCEnabled(this.session_, true) };
    let r = rw23_roundtrip(p1, "OPTIONS /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    assert!(r.starts_with("HTTP/1.1 200 "), "{r}");
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetRPCPort(this.session_, p2) };
    let r = rw23_roundtrip(p2, "OPTIONS /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    assert!(r.starts_with("HTTP/1.1 200 "), "{r}");
});

// the server is dropped (session close) with a request in flight: no crash, the connection ends
TEST_F!(RpcTest, Rw23SessionCloseWithRequestInFlight, |this| {
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-78] tr_sessionInit writes the process-global log level/queue
    use std::io::{Read, Write};
    let mut settings = tr_sessionGetDefaultSettings();
    let port = rw23_free_port();
    {
        let m = settings.get_if::<tr_variant__Map>().unwrap();
        m.insert_or_assign(TR_KEY_rpc_enabled, true);
        m.insert_or_assign(TR_KEY_rpc_port, port as i64);
        m.insert_or_assign(TR_KEY_rpc_whitelist_enabled, false);
    }
    let mut dir = this.base.sandboxDir();
    dir.extend_from_slice(b"/rw23-close");
    let session = tr_sessionInit(&dir, true, &settings);
    let r = rw23_roundtrip(port, "GET /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    let id = rw23_header(&r, "X-Transmission-Session-Id").expect("session id header").to_string();
    let mut s = rw23_connect(port).unwrap();
    let body = r#"{"method":"session-stats"}"#;
    let req = format!("POST /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nX-Transmission-Session-Id: {id}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    s.write_all(req.as_bytes()).unwrap();
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionClose(session, 15) };
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out);
    assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_err(), "the listener outlived the session");
});

// UNS-18 golden tests (not translated from upstream): pin the exact RPC output of the session accessors, the batch path and
// the torrent-set / torrent-get handlers, so that the unsafe removal in rpcimpl.rs stays byte-equal.
TEST_F!(RpcTest, Uns18GoldenSessionSetGet, |this| {
    let (code, set_text, _) = bug19_exec(
        this.session_,
        r#"{"jsonrpc":"2.0","method":"session_set","params":{"alt_speed_down":123,"alt_speed_up":45,"alt_speed_enabled":true,"alt_speed_time_begin":60,"alt_speed_time_end":120,"alt_speed_time_day":3,"peer_limit_global":77,"peer_limit_per_torrent":11,"seed_queue_size":3,"download_queue_size":4,"idle_seeding_limit":9,"idle_seeding_limit_enabled":true,"cache_size_mib":8,"queue_stalled_minutes":7,"queue_stalled_enabled":false,"speed_limit_down":300,"speed_limit_down_enabled":true,"speed_limit_up":200,"speed_limit_up_enabled":true,"start_added_torrents":false,"trash_original_torrent_files":true,"anti_brute_force_enabled":false,"anti_brute_force_threshold":5,"seed_ratio_limit":2.5,"seed_ratio_limited":true,"rename_partial_files":false,"download_queue_enabled":false,"seed_queue_enabled":true},"id":1}"#,
    );
    assert_eq!(code, 0, "{set_text}");
    let (code, get_text, _) = bug19_exec(
        this.session_,
        r#"{"jsonrpc":"2.0","method":"session_get","params":{"fields":["alt_speed_down","alt_speed_up","alt_speed_enabled","alt_speed_time_begin","alt_speed_time_end","alt_speed_time_day","peer_limit_global","peer_limit_per_torrent","seed_queue_size","download_queue_size","idle_seeding_limit","idle_seeding_limit_enabled","cache_size_mib","queue_stalled_minutes","queue_stalled_enabled","speed_limit_down","speed_limit_down_enabled","speed_limit_up","speed_limit_up_enabled","start_added_torrents","trash_original_torrent_files","anti_brute_force_enabled","anti_brute_force_threshold","seed_ratio_limit","seed_ratio_limited","rename_partial_files","download_queue_enabled","seed_queue_enabled"]},"id":2}"#,
    );
    assert_eq!(code, 0, "{get_text}");
    assert_eq!(set_text, "{\n    \"id\": 1,\n    \"jsonrpc\": \"2.0\",\n    \"result\": {}\n}");
    assert_eq!(get_text, "{\n    \"id\": 2,\n    \"jsonrpc\": \"2.0\",\n    \"result\": {\n        \"alt_speed_down\": 123,\n        \"alt_speed_enabled\": true,\n        \"alt_speed_time_begin\": 60,\n        \"alt_speed_time_day\": 3,\n        \"alt_speed_time_end\": 120,\n        \"alt_speed_up\": 45,\n        \"anti_brute_force_enabled\": false,\n        \"anti_brute_force_threshold\": 5,\n        \"cache_size_mib\": 8,\n        \"download_queue_enabled\": false,\n        \"download_queue_size\": 4,\n        \"idle_seeding_limit\": 9,\n        \"idle_seeding_limit_enabled\": true,\n        \"peer_limit_global\": 77,\n        \"peer_limit_per_torrent\": 11,\n        \"queue_stalled_enabled\": false,\n        \"queue_stalled_minutes\": 7,\n        \"rename_partial_files\": false,\n        \"seed_queue_enabled\": true,\n        \"seed_queue_size\": 3,\n        \"seed_ratio_limit\": 2.5,\n        \"seed_ratio_limited\": true,\n        \"speed_limit_down\": 300,\n        \"speed_limit_down_enabled\": true,\n        \"speed_limit_up\": 200,\n        \"speed_limit_up_enabled\": true,\n        \"start_added_torrents\": false,\n        \"trash_original_torrent_files\": true\n    }\n}");
});

TEST_F!(RpcTest, Uns18GoldenBatch, |this| {
    let out: std::rc::Rc<std::cell::RefCell<Vec<Vec<u8>>>> = Default::default();
    let out2 = out.clone();
    let mut serde_tmp = tr_variant_serde::json();
    let serde = serde_tmp.inplace();
    let mut request = serde
        .parse(br#"[{"jsonrpc":"2.0","method":"session_get","params":{"fields":["alt_speed_down"]},"id":1},{"jsonrpc":"2.0","method":"session_set","params":{"alt_speed_down":55}},{"jsonrpc":"2.0","method":"no_such_method","id":"x"},{"jsonrpc":"2.0","method":"session_get","params":{"fields":["alt_speed_down"]},"id":4}]"#)
        .unwrap();
    tr_rpc_request_exec(this.session_, &mut request, Some(Box::new(move |_s: *mut tr_session, resp: tr_variant| {
        let mut serde_tmp = tr_variant_serde::json();
        let serde = serde_tmp.inplace();
        out2.borrow_mut().push(serde.to_string(&resp));
    })));
    let calls = out.borrow();
    assert_eq!(calls.len(), 1, "the batch callback runs exactly once");
    assert_eq!(String::from_utf8_lossy(&calls[0]), "[\n    {\n        \"id\": 1,\n        \"jsonrpc\": \"2.0\",\n        \"result\": {\n            \"alt_speed_down\": 50\n        }\n    },\n    {\n        \"error\": {\n            \"code\": -32601,\n            \"message\": \"Method not found\"\n        },\n        \"id\": \"x\",\n        \"jsonrpc\": \"2.0\"\n    },\n    {\n        \"id\": 4,\n        \"jsonrpc\": \"2.0\",\n        \"result\": {\n            \"alt_speed_down\": 55\n        }\n    }\n]");
});

TEST_F!(RpcTest, Uns18GoldenTorrentSetGet, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    assert!(!tor.is_null());
    let id = crate::torrent::torrent_from_ptr(tor).id();
    let set = format!(
        r#"{{"jsonrpc":"2.0","method":"torrent_set","params":{{"ids":[{id}],"bandwidth_priority":1,"peer_limit":12,"download_limit":100,"download_limited":true,"upload_limit":50,"upload_limited":true,"honors_session_limits":false,"seed_ratio_limit":1.5,"seed_ratio_mode":1,"seed_idle_limit":13,"seed_idle_mode":1,"labels":["a","b"],"queue_position":0}},"id":1}}"#
    );
    let (code, set_text, _) = bug19_exec(this.session_, &set);
    assert_eq!(code, 0, "{set_text}");
    let get = format!(
        r#"{{"jsonrpc":"2.0","method":"torrent_get","params":{{"ids":[{id}],"fields":["bandwidth_priority","peer_limit","download_limit","download_limited","upload_limit","upload_limited","honors_session_limits","seed_ratio_limit","seed_ratio_mode","seed_idle_limit","seed_idle_mode","labels","queue_position"]}},"id":2}}"#
    );
    let (code, get_text, _) = bug19_exec(this.session_, &get);
    assert_eq!(code, 0, "{get_text}");
    assert_eq!(set_text, "{\n    \"id\": 1,\n    \"jsonrpc\": \"2.0\",\n    \"result\": {}\n}");
    assert_eq!(get_text, "{\n    \"id\": 2,\n    \"jsonrpc\": \"2.0\",\n    \"result\": {\n        \"torrents\": [\n            {\n                \"bandwidth_priority\": 1,\n                \"download_limit\": 100,\n                \"download_limited\": true,\n                \"honors_session_limits\": false,\n                \"labels\": [\n                    \"a\",\n                    \"b\"\n                ],\n                \"peer_limit\": 12,\n                \"queue_position\": 0,\n                \"seed_idle_limit\": 13,\n                \"seed_idle_mode\": 1,\n                \"seed_ratio_limit\": 1.5,\n                \"seed_ratio_mode\": 1,\n                \"upload_limit\": 50,\n                \"upload_limited\": true\n            }\n        ]\n    }\n}");
});
