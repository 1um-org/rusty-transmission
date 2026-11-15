use crate::*;
use crate::shim::{nullptr_t, milliseconds};
//@ upstream: tests/libtransmission/settings-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // int64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <small/vector.hpp>
// [no-equivalent: #include of third-party header]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/log.h>
use crate::log::*;
//| #include <libtransmission/net.h>
use crate::net::*;
//| #include <libtransmission/open-files.h>
use crate::open_files::*;
//| #include <libtransmission/peer-io.h>
use crate::peer_io::*;
//| #include <libtransmission/quark.h>
use crate::quark::*;
//| #include <libtransmission/session.h>
use crate::session::*;
//| #include <libtransmission/variant.h>
use crate::variant::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| using SettingsTest = ::libtransmission::test::TransmissionTest;
pub type SettingsTest = TransmissionTest;
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| TEST_F(SettingsTest, canInstantiate)
//| {
TEST_F!(SettingsTest, canInstantiate, |this| {
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|
//|     auto map = settings.save();
    let mut map = settings.save();
//|     EXPECT_FALSE(std::empty(map));
    EXPECT_FALSE!(map.empty());
//| }
});
//|
//| TEST_F(SettingsTest, canLoadBools)
//| {
TEST_F!(SettingsTest, canLoadBools, |this| {
//|     static auto constexpr Key = TR_KEY_seed_queue_enabled;
    const Key: tr_quark = TR_KEY_seed_queue_enabled;
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     auto const expected_value = !settings.seed_queue_enabled;
    let expected_value = !settings.seed_queue_enabled;
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, expected_value);
    map.try_emplace(Key, expected_value);
//|     settings.load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|
//|     EXPECT_EQ(expected_value, settings.seed_queue_enabled);
    EXPECT_EQ!(expected_value, settings.seed_queue_enabled);
//| }
});
//|
//| TEST_F(SettingsTest, canSaveBools)
//| {
TEST_F!(SettingsTest, canSaveBools, |this| {
//|     static auto constexpr Key = TR_KEY_seed_queue_enabled;
    const Key: tr_quark = TR_KEY_seed_queue_enabled;
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     auto const expected_value = !settings.seed_queue_enabled;
    let expected_value = !settings.seed_queue_enabled;
//|     settings.seed_queue_enabled = expected_value;
    settings.seed_queue_enabled = expected_value;
//|
//|     auto const map = settings.save();
    let map = settings.save();
//|     auto const val = map.value_if<bool>(Key);
    let val = map.value_if::<bool>(Key);
//|     ASSERT_TRUE(val);
    ASSERT_TRUE!(val.is_some());
//|     EXPECT_EQ(expected_value, *val);
    EXPECT_EQ!(expected_value, val.unwrap());
//| }
});
//|
//| TEST_F(SettingsTest, canLoadDoubles)
//| {
TEST_F!(SettingsTest, canLoadDoubles, |this| {
//|     static auto constexpr Key = TR_KEY_ratio_limit;
    const Key: tr_quark = TR_KEY_ratio_limit;
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     auto const expected_value = settings.ratio_limit + 1.0;
    let expected_value = settings.ratio_limit + 1.0;
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, expected_value);
    map.try_emplace(Key, expected_value);
//|     settings.load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_NEAR(expected_value, settings.ratio_limit, 0.001);
    EXPECT_NEAR!(expected_value, settings.ratio_limit, 0.001);
//| }
});
//|
//| TEST_F(SettingsTest, canSaveDoubles)
//| {
TEST_F!(SettingsTest, canSaveDoubles, |this| {
//|     static auto constexpr Key = TR_KEY_seed_queue_enabled;
    const Key: tr_quark = TR_KEY_seed_queue_enabled;
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     auto const default_value = settings.seed_queue_enabled;
    let default_value = settings.seed_queue_enabled;
//|     auto const expected_value = !default_value;
    let expected_value = !default_value;
//|     settings.seed_queue_enabled = expected_value;
    settings.seed_queue_enabled = expected_value;
//|
//|     auto const map = settings.save();
    let map = settings.save();
//|     auto const val = map.value_if<bool>(Key);
    let val = map.value_if::<bool>(Key);
//|     ASSERT_TRUE(val);
    ASSERT_TRUE!(val.is_some());
//|     EXPECT_EQ(expected_value, *val);
    EXPECT_EQ!(expected_value, val.unwrap());
//| }
});
//|
//| TEST_F(SettingsTest, canLoadEncryptionMode)
//| {
TEST_F!(SettingsTest, canLoadEncryptionMode, |this| {
//|     static auto constexpr Key = TR_KEY_encryption;
    const Key: tr_quark = TR_KEY_encryption;
//|     static auto constexpr ExpectedValue = TR_ENCRYPTION_REQUIRED;
    const ExpectedValue: tr_encryption_mode = TR_ENCRYPTION_REQUIRED;
//|
//|     auto settings = std::make_unique<tr_session::Settings>();
    let mut settings = Box::new(tr_session__Settings::new());
//|     ASSERT_NE(ExpectedValue, settings->encryption_mode);
    ASSERT_NE!(ExpectedValue, settings.encryption_mode);
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, ExpectedValue);
    map.try_emplace(Key, ExpectedValue);
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ExpectedValue, settings->encryption_mode);
    EXPECT_EQ!(ExpectedValue, settings.encryption_mode);
//|
//|     settings = std::make_unique<tr_session::Settings>();
    settings = Box::new(tr_session__Settings::new());
//|     map = tr_variant::Map{ 1U };
    map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, "required"sv);
    map.try_emplace(Key, "required".as_bytes());
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ExpectedValue, settings->encryption_mode);
    EXPECT_EQ!(ExpectedValue, settings.encryption_mode);
//| }
});
//|
//| TEST_F(SettingsTest, canSaveEncryptionMode)
//| {
TEST_F!(SettingsTest, canSaveEncryptionMode, |this| {
//|     static auto constexpr Key = TR_KEY_encryption;
    const Key: tr_quark = TR_KEY_encryption;
//|     static auto constexpr SourceValue = TR_ENCRYPTION_REQUIRED;
    const SourceValue: tr_encryption_mode = TR_ENCRYPTION_REQUIRED;
//|     static auto constexpr ExpectedValue = "required"sv;
    const ExpectedValue: &[u8] = b"required";
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     EXPECT_NE(SourceValue, settings.seed_queue_enabled);
    EXPECT_NE!(SourceValue.0 as i64, settings.seed_queue_enabled as i64); // [deviation: settings_test.001] C++ compares the enum with a bool (int promotion)
//|     settings.encryption_mode = SourceValue;
    settings.encryption_mode = SourceValue;
//|
//|     auto const map = settings.save();
    let map = settings.save();
//|     auto const val = map.value_if<std::string_view>(Key);
    let val = map.value_if::<&[u8]>(Key);
//|     ASSERT_TRUE(val);
    ASSERT_TRUE!(val.is_some());
//|     EXPECT_EQ(ExpectedValue, *val);
    EXPECT_EQ!(ExpectedValue, val.unwrap());
//| }
});
//|
//| TEST_F(SettingsTest, canLoadLogLevel)
//| {
TEST_F!(SettingsTest, canLoadLogLevel, |this| {
//|     static auto constexpr Key = TR_KEY_message_level;
    const Key: tr_quark = TR_KEY_message_level;
//|
//|     auto settings = std::make_unique<tr_session::Settings>();
    let mut settings = Box::new(tr_session__Settings::new());
//|     auto const default_value = settings->log_level;
    let default_value = settings.log_level;
//|     auto constexpr ExpectedValue = TR_LOG_DEBUG;
    const ExpectedValue: tr_log_level = TR_LOG_DEBUG;
//|     ASSERT_NE(ExpectedValue, default_value);
    ASSERT_NE!(ExpectedValue, default_value);
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, ExpectedValue);
    map.try_emplace(Key, ExpectedValue.0 as i64); // [deviation: settings_test.001] C++ converts the unscoped enum to int64_t implicitly
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ExpectedValue, settings->log_level);
    EXPECT_EQ!(ExpectedValue, settings.log_level);
//|
//|     settings = std::make_unique<tr_session::Settings>();
    settings = Box::new(tr_session__Settings::new());
//|     map = tr_variant::Map{ 1U };
    map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, "debug"sv);
    map.try_emplace(Key, "debug".as_bytes());
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ExpectedValue, settings->log_level);
    EXPECT_EQ!(ExpectedValue, settings.log_level);
//| }
});
//|
//| TEST_F(SettingsTest, canSaveLogLevel)
//| {
TEST_F!(SettingsTest, canSaveLogLevel, |this| {
//|     static auto constexpr Key = TR_KEY_message_level;
    const Key: tr_quark = TR_KEY_message_level;
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     auto const default_value = settings.log_level;
    let default_value = settings.log_level;
//|     auto constexpr ExpectedValue = TR_LOG_DEBUG;
    const ExpectedValue: tr_log_level = TR_LOG_DEBUG;
//|     ASSERT_NE(ExpectedValue, default_value);
    ASSERT_NE!(ExpectedValue, default_value);
//|
//|     settings.log_level = ExpectedValue;
    settings.log_level = ExpectedValue;
//|     auto const map = settings.save();
    let map = settings.save();
//|     auto const val = map.value_if<int64_t>(Key);
    let val = map.value_if::<i64>(Key);
//|     ASSERT_TRUE(val);
    ASSERT_TRUE!(val.is_some());
//|     EXPECT_EQ(ExpectedValue, *val);
    EXPECT_EQ!(ExpectedValue.0 as i64, val.unwrap()); // [deviation: settings_test.001] C++ compares the unscoped enum with int64_t
//| }
});
//|
//| TEST_F(SettingsTest, canLoadMode)
//| {
TEST_F!(SettingsTest, canLoadMode, |this| {
//|     static auto constexpr Key = TR_KEY_umask;
    const Key: tr_quark = TR_KEY_umask;
//|
//|     auto settings = std::make_unique<tr_session::Settings>();
    let mut settings = Box::new(tr_session__Settings::new());
//|     auto const default_value = settings->umask;
    let default_value = settings.umask;
//|     auto constexpr ExpectedValue = tr_mode_t{ 0777 };
    const ExpectedValue: tr_mode_t = 0o777;
//|     ASSERT_NE(ExpectedValue, default_value);
    ASSERT_NE!(ExpectedValue, default_value);
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, ExpectedValue);
    map.try_emplace(Key, ExpectedValue);
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ExpectedValue, settings->umask);
    EXPECT_EQ!(ExpectedValue, settings.umask);
//|
//|     settings = std::make_unique<tr_session::Settings>();
    settings = Box::new(tr_session__Settings::new());
//|     map = tr_variant::Map{ 1U };
    map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, "0777"sv);
    map.try_emplace(Key, "0777".as_bytes());
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ExpectedValue, settings->umask);
    EXPECT_EQ!(ExpectedValue, settings.umask);
//| }
});
//|
//| TEST_F(SettingsTest, canSaveMode)
//| {
TEST_F!(SettingsTest, canSaveMode, |this| {
//|     static auto constexpr Key = TR_KEY_umask;
    const Key: tr_quark = TR_KEY_umask;
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     auto const default_value = settings.log_level;
    let default_value = settings.log_level;
//|     auto constexpr ExpectedValue = tr_mode_t{ 0777 };
    const ExpectedValue: tr_mode_t = 0o777;
//|     ASSERT_NE(ExpectedValue, default_value);
    ASSERT_NE!(ExpectedValue as i64, default_value.0 as i64); // [deviation: settings_test.001] C++ compares tr_mode_t with the unscoped tr_log_level (int promotion)
//|
//|     settings.umask = ExpectedValue;
    settings.umask = ExpectedValue;
//|     auto const map = settings.save();
    let map = settings.save();
//|     auto const val = map.value_if<std::string_view>(Key);
    let val = map.value_if::<&[u8]>(Key);
//|     ASSERT_TRUE(val);
    ASSERT_TRUE!(val.is_some());
//|     EXPECT_EQ("0777"sv, *val);
    EXPECT_EQ!("0777".as_bytes(), val.unwrap());
//| }
});
//|
//| TEST_F(SettingsTest, canLoadPort)
//| {
TEST_F!(SettingsTest, canLoadPort, |this| {
//|     static auto constexpr Key = TR_KEY_peer_port;
    const Key: tr_quark = TR_KEY_peer_port;
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     auto const default_value = settings.peer_port;
    let default_value = settings.peer_port;
//|     auto constexpr ExpectedValue = tr_port::from_host(8080);
    let ExpectedValue = tr_port::from_host(8080);
//|     ASSERT_NE(ExpectedValue, default_value);
    ASSERT_NE!(ExpectedValue, default_value);
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, ExpectedValue.host());
    map.try_emplace(Key, ExpectedValue.host());
//|     settings.load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ExpectedValue, settings.peer_port);
    EXPECT_EQ!(ExpectedValue, settings.peer_port);
//| }
});
//|
//| TEST_F(SettingsTest, canSavePort)
//| {
TEST_F!(SettingsTest, canSavePort, |this| {
//|     static auto constexpr Key = TR_KEY_peer_port;
    const Key: tr_quark = TR_KEY_peer_port;
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     auto const default_value = settings.peer_port;
    let default_value = settings.peer_port;
//|     auto constexpr ExpectedValue = tr_port::from_host(8080);
    let ExpectedValue = tr_port::from_host(8080);
//|     ASSERT_NE(ExpectedValue, default_value);
    ASSERT_NE!(ExpectedValue, default_value);
//|
//|     settings.peer_port = ExpectedValue;
    settings.peer_port = ExpectedValue;
//|     auto const map = settings.save();
    let map = settings.save();
//|     auto const val = map.value_if<int64_t>(Key);
    let val = map.value_if::<i64>(Key);
//|     ASSERT_TRUE(val);
    ASSERT_TRUE!(val.is_some());
//|     EXPECT_EQ(ExpectedValue.host(), *val);
    EXPECT_EQ!(ExpectedValue.host() as i64, val.unwrap());
//| }
});
//|
//| TEST_F(SettingsTest, canLoadPreallocation)
//| {
TEST_F!(SettingsTest, canLoadPreallocation, |this| {
//|     static auto constexpr Key = TR_KEY_preallocation;
    const Key: tr_quark = TR_KEY_preallocation;
//|
//|     auto settings = std::make_unique<tr_session::Settings>();
    let mut settings = Box::new(tr_session__Settings::new());
//|     auto const default_value = settings->preallocation_mode;
    let default_value = settings.preallocation_mode;
//|     auto constexpr ExpectedValue = tr_open_files::Preallocation::Full;
    let ExpectedValue = tr_open_files__Preallocation::Full;
//|     ASSERT_NE(ExpectedValue, default_value);
    ASSERT_NE!(ExpectedValue, default_value);
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, static_cast<int64_t>(ExpectedValue));
    map.try_emplace(Key, ExpectedValue.0 as i64);
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ExpectedValue, settings->preallocation_mode);
    EXPECT_EQ!(ExpectedValue, settings.preallocation_mode);
//|
//|     settings = std::make_unique<tr_session::Settings>();
    settings = Box::new(tr_session__Settings::new());
//|     map = tr_variant::Map{ 1U };
    map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, "full"sv);
    map.try_emplace(Key, "full".as_bytes());
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ExpectedValue, settings->preallocation_mode);
    EXPECT_EQ!(ExpectedValue, settings.preallocation_mode);
//| }
});
//|
//| TEST_F(SettingsTest, canSavePreallocation)
//| {
TEST_F!(SettingsTest, canSavePreallocation, |this| {
//|     static auto constexpr Key = TR_KEY_preallocation;
    const Key: tr_quark = TR_KEY_preallocation;
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     auto const default_value = settings.preallocation_mode;
    let default_value = settings.preallocation_mode;
//|     auto constexpr ExpectedValue = tr_open_files::Preallocation::Full;
    let ExpectedValue = tr_open_files__Preallocation::Full;
//|     ASSERT_NE(ExpectedValue, default_value);
    ASSERT_NE!(ExpectedValue, default_value);
//|
//|     settings.preallocation_mode = ExpectedValue;
    settings.preallocation_mode = ExpectedValue;
//|     auto const map = settings.save();
    let map = settings.save();
//|     auto const val = map.value_if<int64_t>(Key);
    let val = map.value_if::<i64>(Key);
//|     ASSERT_TRUE(val);
    ASSERT_TRUE!(val.is_some());
//|     EXPECT_EQ(static_cast<int64_t>(ExpectedValue), *val);
    EXPECT_EQ!(ExpectedValue.0 as i64, val.unwrap());
//| }
});
//|
//| TEST_F(SettingsTest, canLoadSizeT)
//| {
TEST_F!(SettingsTest, canLoadSizeT, |this| {
//|     static auto constexpr Key = TR_KEY_queue_stalled_minutes;
    const Key: tr_quark = TR_KEY_queue_stalled_minutes;
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     auto const expected_value = settings.queue_stalled_minutes + 5U;
    let expected_value = settings.queue_stalled_minutes + 5usize;
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, expected_value);
    map.try_emplace(Key, expected_value);
//|     settings.load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(expected_value, settings.queue_stalled_minutes);
    EXPECT_EQ!(expected_value, settings.queue_stalled_minutes);
//| }
});
//|
//| TEST_F(SettingsTest, canSaveSizeT)
//| {
TEST_F!(SettingsTest, canSaveSizeT, |this| {
//|     static auto constexpr Key = TR_KEY_queue_stalled_minutes;
    const Key: tr_quark = TR_KEY_queue_stalled_minutes;
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     auto const expected_value = settings.queue_stalled_minutes + 5U;
    let expected_value = settings.queue_stalled_minutes + 5usize;
//|
//|     settings.queue_stalled_minutes = expected_value;
    settings.queue_stalled_minutes = expected_value;
//|     auto const map = settings.save();
    let map = settings.save();
//|     auto const val = map.value_if<int64_t>(Key);
    let val = map.value_if::<i64>(Key);
//|     ASSERT_TRUE(val);
    ASSERT_TRUE!(val.is_some());
//|     EXPECT_EQ(expected_value, static_cast<size_t>(*val));
    EXPECT_EQ!(expected_value, val.unwrap() as usize);
//| }
});
//|
//| TEST_F(SettingsTest, canLoadString)
//| {
TEST_F!(SettingsTest, canLoadString, |this| {
//|     static auto constexpr Key = TR_KEY_bind_address_ipv4;
    const Key: tr_quark = TR_KEY_bind_address_ipv4;
//|     static auto constexpr ChangedValue = std::string_view{ "127.0.0.1" };
    const ChangedValue: &[u8] = b"127.0.0.1";
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     EXPECT_NE(ChangedValue, tr_session::Settings{}.bind_address_ipv4);
    EXPECT_NE!(ChangedValue, tr_session__Settings::new().bind_address_ipv4);
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, ChangedValue);
    map.try_emplace(Key, ChangedValue);
//|     settings.load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ChangedValue, settings.bind_address_ipv4);
    EXPECT_EQ!(ChangedValue, settings.bind_address_ipv4);
//| }
});
//|
//| TEST_F(SettingsTest, canSaveString)
//| {
TEST_F!(SettingsTest, canSaveString, |this| {
//|     static auto constexpr Key = TR_KEY_bind_address_ipv4;
    const Key: tr_quark = TR_KEY_bind_address_ipv4;
//|     static auto constexpr ChangedValue = std::string_view{ "127.0.0.1" };
    const ChangedValue: &[u8] = b"127.0.0.1";
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     EXPECT_NE(ChangedValue, tr_session::Settings{}.bind_address_ipv4);
    EXPECT_NE!(ChangedValue, tr_session__Settings::new().bind_address_ipv4);
//|
//|     settings.bind_address_ipv4 = ChangedValue;
    settings.bind_address_ipv4 = ChangedValue.to_vec();
//|     auto const map = settings.save();
    let map = settings.save();
//|     auto const val = map.value_if<std::string_view>(Key);
    let val = map.value_if::<&[u8]>(Key);
//|     ASSERT_TRUE(val);
    ASSERT_TRUE!(val.is_some());
//|     EXPECT_EQ(ChangedValue, *val);
    EXPECT_EQ!(ChangedValue, val.unwrap());
//| }
});
//|
//| TEST_F(SettingsTest, canLoadNullableString)
//| {
TEST_F!(SettingsTest, canLoadNullableString, |this| {
//|     static auto constexpr Key = TR_KEY_proxy_url;
    const Key: tr_quark = TR_KEY_proxy_url;
//|     static auto constexpr ChangedValue = std::string_view{ "http://127.0.0.1" };
    const ChangedValue: &[u8] = sv!("http://127.0.0.1");
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     EXPECT_EQ(std::nullopt, settings.proxy_url);
    EXPECT_EQ!(None::<Vec<u8>>, settings.proxy_url);
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, ChangedValue);
    map.try_emplace(Key, ChangedValue);
//|     settings.load(std::move(map));
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ChangedValue, settings.proxy_url);
    EXPECT_EQ!(Some(ChangedValue.to_vec()), settings.proxy_url);
//|
//|     map = tr_variant::Map{ 1U };
    map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, nullptr);
    map.try_emplace(Key, nullptr_t);
//|     settings.load(std::move(map));
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(std::nullopt, settings.proxy_url);
    EXPECT_EQ!(None::<Vec<u8>>, settings.proxy_url);
//| }
});
//|

//| TEST_F(SettingsTest, canSaveNullableString)
//| {
TEST_F!(SettingsTest, canSaveNullableString, |this| {
//|     static auto constexpr Key = TR_KEY_proxy_url;
    const Key: tr_quark = TR_KEY_proxy_url;
//|     static auto constexpr ChangedValue = std::string_view{ "http://127.0.0.1" };
    const ChangedValue: &[u8] = sv!("http://127.0.0.1");
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     EXPECT_EQ(std::nullopt, settings.proxy_url);
    EXPECT_EQ!(None::<Vec<u8>>, settings.proxy_url);
//|
//|     settings.proxy_url = ChangedValue;
    settings.proxy_url = Some(ChangedValue.to_vec());
//|     auto map = settings.save();
    let mut map = settings.save();
//|     auto const sv = map.value_if<std::string_view>(Key);
    let sv = map.value_if::<&[u8]>(Key);
//|     EXPECT_EQ(ChangedValue, sv);
    EXPECT_EQ!(Some(ChangedValue), sv);
//|
//|     settings.proxy_url = std::nullopt;
    settings.proxy_url = None;
//|     map = settings.save();
    map = settings.save();
//|     auto const null_p = map.value_if<std::nullptr_t>(Key);
    let null_p = map.value_if::<nullptr_t>(Key);
//|     EXPECT_TRUE(null_p);
    EXPECT_TRUE!(null_p.is_some());
//| }
});
//|

//| TEST_F(SettingsTest, canLoadDiffServ)
//| {
TEST_F!(SettingsTest, canLoadDiffServ, |this| {
//|     static auto constexpr Key = TR_KEY_peer_socket_diffserv;
    const Key: tr_quark = TR_KEY_peer_socket_diffserv;
//|     static auto constexpr ChangedValue = tr_diffserv_t{ 0x20 };
    let ChangedValue = tr_diffserv_t::new__2(0x20);
//|
//|     auto settings = std::make_unique<tr_session::Settings>();
    let mut settings = Box::new(tr_session__Settings::new());
//|     auto const default_value = settings->peer_socket_diffserv;
    let default_value = settings.peer_socket_diffserv;
//|     ASSERT_NE(ChangedValue, default_value);
    ASSERT_NE!(ChangedValue.operator_int(), default_value.operator_int());
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, 0x20);
    map.try_emplace(Key, 0x20);
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ChangedValue, settings->peer_socket_diffserv);
    EXPECT_EQ!(ChangedValue.operator_int(), settings.peer_socket_diffserv.operator_int());
//|
//|     settings = std::make_unique<tr_session::Settings>();
    settings = Box::new(tr_session__Settings::new());
//|     map = tr_variant::Map{ 1U };
    map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, "cs1"sv);
    map.try_emplace(Key, sv!("cs1"));
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ChangedValue, settings->peer_socket_diffserv);
    EXPECT_EQ!(ChangedValue.operator_int(), settings.peer_socket_diffserv.operator_int());
//| }
});
//|

//| TEST_F(SettingsTest, canSaveDiffServ)
//| {
TEST_F!(SettingsTest, canSaveDiffServ, |this| {
//|     static auto constexpr Key = TR_KEY_peer_socket_diffserv;
    const Key: tr_quark = TR_KEY_peer_socket_diffserv;
//|     static auto constexpr ChangedValue = tr_diffserv_t{ 0x20 };
    let ChangedValue = tr_diffserv_t::new__2(0x20);
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     ASSERT_NE(ChangedValue, settings.peer_socket_diffserv);
    ASSERT_NE!(ChangedValue.operator_int(), settings.peer_socket_diffserv.operator_int());
//|
//|     settings.peer_socket_diffserv = tr_diffserv_t(0x20);
    settings.peer_socket_diffserv = tr_diffserv_t::new__2(0x20);
//|     auto const map = settings.save();
    let map = settings.save();
//|     auto const val = map.value_if<std::string_view>(Key);
    let val = map.value_if::<&[u8]>(Key);
//|     ASSERT_TRUE(val);
    ASSERT_TRUE!(val.is_some());
//|     EXPECT_EQ(ChangedValue.toString(), *val);
    EXPECT_EQ!(ChangedValue.toString(), val.unwrap());
//| }
});
//|

//| TEST_F(SettingsTest, canLoadVerify)
//| {
TEST_F!(SettingsTest, canLoadVerify, |this| {
//|     static auto constexpr Key = TR_KEY_torrent_added_verify_mode;
    const Key: tr_quark = TR_KEY_torrent_added_verify_mode;
//|     static auto constexpr ChangedValue = TR_VERIFY_ADDED_FULL;
    const ChangedValue: tr_verify_added_mode = TR_VERIFY_ADDED_FULL;
//|
//|     auto settings = std::make_unique<tr_session::Settings>();
    let mut settings = Box::new(tr_session__Settings::new());
//|     auto const default_value = settings->torrent_added_verify_mode;
    let default_value = settings.torrent_added_verify_mode;
//|     ASSERT_NE(ChangedValue, default_value);
    ASSERT_NE!(ChangedValue, default_value);
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, "full"sv);
    map.try_emplace(Key, sv!("full"));
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ChangedValue, settings->torrent_added_verify_mode);
    EXPECT_EQ!(ChangedValue, settings.torrent_added_verify_mode);
//|
//|     settings = std::make_unique<tr_session::Settings>();
    settings = Box::new(tr_session__Settings::new());
//|     map = tr_variant::Map{ 1U };
    map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, ChangedValue);
    map.try_emplace(Key, ChangedValue.0 as i64); // [deviation: settings_test.002] no tr_variant__Val for tr_verify_added_mode; stores its int value as C++ does
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ChangedValue, settings->torrent_added_verify_mode);
    EXPECT_EQ!(ChangedValue, settings.torrent_added_verify_mode);
//| }
});
//|

//| TEST_F(SettingsTest, canSaveVerify)
//| {
TEST_F!(SettingsTest, canSaveVerify, |this| {
//|     static auto constexpr Key = TR_KEY_torrent_added_verify_mode;
    const Key: tr_quark = TR_KEY_torrent_added_verify_mode;
//|     static auto constexpr ChangedValue = TR_VERIFY_ADDED_FULL;
    const ChangedValue: tr_verify_added_mode = TR_VERIFY_ADDED_FULL;
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     ASSERT_NE(ChangedValue, settings.torrent_added_verify_mode);
    ASSERT_NE!(ChangedValue, settings.torrent_added_verify_mode);
//|
//|     settings.torrent_added_verify_mode = ChangedValue;
    settings.torrent_added_verify_mode = ChangedValue;
//|     auto const map = settings.save();
    let map = settings.save();
//|     auto const val = map.value_if<std::string_view>(Key);
    let val = map.value_if::<&[u8]>(Key);
//|     ASSERT_TRUE(val);
    ASSERT_TRUE!(val.is_some());
//|     EXPECT_EQ("full"sv, *val);
    EXPECT_EQ!(sv!("full"), val.unwrap());
//| }
});
//|

//| TEST_F(SettingsTest, canLoadPreferredTransport)
//| {
TEST_F!(SettingsTest, canLoadPreferredTransport, |this| {
//|     static auto constexpr Key = TR_KEY_preferred_transports;
    const Key: tr_quark = TR_KEY_preferred_transports;
//|     auto const expected_value = small::max_size_vector<tr_preferred_transport, TR_NUM_PREFERRED_TRANSPORT>{
//|         TR_PREFER_TCP,
//|         TR_PREFER_UTP,
//|     };
    let expected_value: Vec<tr_preferred_transport> = vec![TR_PREFER_TCP, TR_PREFER_UTP];
//|     auto expected_value_vec = tr_variant::Vector{};
    let mut expected_value_vec = tr_variant__Vector::new();
//|     expected_value_vec.reserve(std::size(expected_value));
    expected_value_vec.reserve(expected_value.len());
//|     for (auto const ele : expected_value)
//|     {
    for ele in expected_value.iter() {
//|         expected_value_vec.emplace_back(ele);
        expected_value_vec.push(tr_variant::new__2(*ele));
//|     }
    }
//|
//|     auto settings = std::make_unique<tr_session::Settings>();
    let mut settings = Box::new(tr_session__Settings::new());
//|     auto const& default_value = settings->preferred_transports;
    let default_value = &settings.preferred_transports;
//|     ASSERT_NE(expected_value, default_value);
    ASSERT_NE!(expected_value, *default_value);
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, std::move(expected_value_vec));
    map.try_emplace(Key, expected_value_vec);
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(expected_value, settings->preferred_transports);
    EXPECT_EQ!(expected_value, settings.preferred_transports);
//|
//|     auto const expected_value_single = small::max_size_vector<tr_preferred_transport, TR_NUM_PREFERRED_TRANSPORT>{
//|         TR_PREFER_TCP
//|     };
    let expected_value_single: Vec<tr_preferred_transport> = vec![TR_PREFER_TCP];
//|
//|     expected_value_vec = tr_variant::Vector{};
    expected_value_vec = tr_variant__Vector::new();
//|     expected_value_vec.reserve(std::size(expected_value_single));
    expected_value_vec.reserve(expected_value_single.len());
//|     for (auto const ele : expected_value_single)
//|     {
    for ele in expected_value_single.iter() {
//|         expected_value_vec.emplace_back(ele);
        expected_value_vec.push(tr_variant::new__2(*ele));
//|     }
    }
//|     settings = std::make_unique<tr_session::Settings>();
    settings = Box::new(tr_session__Settings::new());
//|     map = tr_variant::Map{ 1U };
    map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, std::move(expected_value_vec));
    map.try_emplace(Key, expected_value_vec);
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(expected_value_single, settings->preferred_transports);
    EXPECT_EQ!(expected_value_single, settings.preferred_transports);
//|
//|     settings = std::make_unique<tr_session::Settings>();
    settings = Box::new(tr_session__Settings::new());
//|     map = tr_variant::Map{ 1U };
    map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, "tcp"sv);
    map.try_emplace(Key, sv!("tcp"));
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(expected_value_single, settings->preferred_transports);
    EXPECT_EQ!(expected_value_single, settings.preferred_transports);
//| }
});
//|

//| TEST_F(SettingsTest, canSavePreferredTransport)
//| {
TEST_F!(SettingsTest, canSavePreferredTransport, |this| {
//|     static auto constexpr Key = TR_KEY_preferred_transports;
    const Key: tr_quark = TR_KEY_preferred_transports;
//|     static auto constexpr ExpectedValue = std::array<std::string_view, TR_NUM_PREFERRED_TRANSPORT>{ "tcp"sv, "utp"sv };
    const ExpectedValue: [&[u8]; TR_NUM_PREFERRED_TRANSPORT.0 as usize] = [sv!("tcp"), sv!("utp")];
//|     auto const setting_value = small::max_size_vector<tr_preferred_transport, TR_NUM_PREFERRED_TRANSPORT>{
//|         TR_PREFER_TCP,
//|         TR_PREFER_UTP,
//|     };
    let setting_value: Vec<tr_preferred_transport> = vec![TR_PREFER_TCP, TR_PREFER_UTP];
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     auto const& default_value = settings.preferred_transports;
    let default_value = &settings.preferred_transports;
//|     ASSERT_NE(setting_value, default_value);
    ASSERT_NE!(setting_value, *default_value);
//|
//|     settings.preferred_transports = setting_value;
    settings.preferred_transports = setting_value;
//|     auto const map = settings.save();
    let mut map = settings.save();
//|     auto* const l = map.find_if<tr_variant::Vector>(Key);
    let l = map.find_if::<tr_variant__Vector>(Key);
//|     ASSERT_NE(l, nullptr);
    ASSERT_TRUE!(l.is_some());
    let l = l.unwrap();
//|     ASSERT_EQ(std::size(ExpectedValue), std::size(*l));
    ASSERT_EQ!(ExpectedValue.len(), l.len());
//|     for (size_t i = 0, n = std::size(*l); i < n; ++i)
//|     {
    let n = l.len();
    for i in 0..n {
//|         auto const& expected = ExpectedValue[i];
        let expected = ExpectedValue[i];
//|         auto const& actual = (*l)[i];
        let actual = &mut l[i]; // [deviation: settings_test.003] upstream binds auto const&; &mut because value_if needs a mutable variant access (E0596 otherwise)
//|         ASSERT_TRUE(actual.index() == tr_variant::StringIndex || actual.index() == tr_variant::StringViewIndex);
        ASSERT_TRUE!(actual.index() == tr_variant::StringIndex.0 as usize || actual.index() == tr_variant::StringViewIndex.0 as usize);
//|         EXPECT_EQ(expected, actual.value_if<std::string_view>());
        EXPECT_EQ!(Some(expected), actual.value_if::<&[u8]>());
//|     }
    }
//| }
});
//|

//| TEST_F(SettingsTest, fixupToPreferredTransports)
//| {
TEST_F!(SettingsTest, fixupToPreferredTransports, |this| {
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|
//|     // control case
    // control case
//|     auto expected_value = decltype(settings.preferred_transports){ TR_PREFER_UTP, TR_PREFER_TCP };
    let mut expected_value: Vec<tr_preferred_transport> = vec![TR_PREFER_UTP, TR_PREFER_TCP];
//|     settings.utp_enabled = true;
    settings.utp_enabled = true;
//|     settings.tcp_enabled = true;
    settings.tcp_enabled = true;
//|     settings.fixup_to_preferred_transports();
    settings.fixup_to_preferred_transports();
//|     EXPECT_EQ(expected_value, settings.preferred_transports);
    EXPECT_EQ!(expected_value, settings.preferred_transports);
//|
//|     // preserves order if no insert is needed
    // preserves order if no insert is needed
//|     settings.preferred_transports = { TR_PREFER_TCP, TR_PREFER_UTP };
    settings.preferred_transports = vec![TR_PREFER_TCP, TR_PREFER_UTP];
//|     expected_value = { TR_PREFER_TCP, TR_PREFER_UTP };
    expected_value = vec![TR_PREFER_TCP, TR_PREFER_UTP];
//|     settings.utp_enabled = true;
    settings.utp_enabled = true;
//|     settings.tcp_enabled = true;
    settings.tcp_enabled = true;
//|     settings.fixup_to_preferred_transports();
    settings.fixup_to_preferred_transports();
//|     EXPECT_EQ(expected_value, settings.preferred_transports);
    EXPECT_EQ!(expected_value, settings.preferred_transports);
//|
//|     // removes utp if needed
    // removes utp if needed
//|     expected_value = { TR_PREFER_TCP };
    expected_value = vec![TR_PREFER_TCP];
//|     settings.utp_enabled = false;
    settings.utp_enabled = false;
//|     settings.tcp_enabled = true;
    settings.tcp_enabled = true;
//|     settings.fixup_to_preferred_transports();
    settings.fixup_to_preferred_transports();
//|     EXPECT_EQ(expected_value, settings.preferred_transports);
    EXPECT_EQ!(expected_value, settings.preferred_transports);
//|
//|     // inserts UTP in front of TCP
    // inserts UTP in front of TCP
//|     expected_value = { TR_PREFER_UTP, TR_PREFER_TCP };
    expected_value = vec![TR_PREFER_UTP, TR_PREFER_TCP];
//|     settings.utp_enabled = true;
    settings.utp_enabled = true;
//|     settings.tcp_enabled = true;
    settings.tcp_enabled = true;
//|     settings.fixup_to_preferred_transports();
    settings.fixup_to_preferred_transports();
//|     EXPECT_EQ(expected_value, settings.preferred_transports);
    EXPECT_EQ!(expected_value, settings.preferred_transports);
//|
//|     // removes tcp if needed
    // removes tcp if needed
//|     expected_value = { TR_PREFER_UTP };
    expected_value = vec![TR_PREFER_UTP];
//|     settings.utp_enabled = true;
    settings.utp_enabled = true;
//|     settings.tcp_enabled = false;
    settings.tcp_enabled = false;
//|     settings.fixup_to_preferred_transports();
    settings.fixup_to_preferred_transports();
//|     EXPECT_EQ(expected_value, settings.preferred_transports);
    EXPECT_EQ!(expected_value, settings.preferred_transports);
//|
//|     // inserts TCP behind UTP
    // inserts TCP behind UTP
//|     expected_value = { TR_PREFER_UTP, TR_PREFER_TCP };
    expected_value = vec![TR_PREFER_UTP, TR_PREFER_TCP];
//|     settings.utp_enabled = true;
    settings.utp_enabled = true;
//|     settings.tcp_enabled = true;
    settings.tcp_enabled = true;
//|     settings.fixup_to_preferred_transports();
    settings.fixup_to_preferred_transports();
//|     EXPECT_EQ(expected_value, settings.preferred_transports);
    EXPECT_EQ!(expected_value, settings.preferred_transports);
//| }
});
//|

//| TEST_F(SettingsTest, fixupFromPreferredTransports)
//| {
TEST_F!(SettingsTest, fixupFromPreferredTransports, |this| {
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|
//|     settings.fixup_from_preferred_transports();
    settings.fixup_from_preferred_transports();
//|     EXPECT_TRUE(settings.utp_enabled);
    EXPECT_TRUE!(settings.utp_enabled);
//|     EXPECT_TRUE(settings.tcp_enabled);
    EXPECT_TRUE!(settings.tcp_enabled);
//|
//|     settings.preferred_transports = { TR_PREFER_UTP };
    settings.preferred_transports = vec![TR_PREFER_UTP];
//|     settings.fixup_from_preferred_transports();
    settings.fixup_from_preferred_transports();
//|     EXPECT_TRUE(settings.utp_enabled);
    EXPECT_TRUE!(settings.utp_enabled);
//|     EXPECT_FALSE(settings.tcp_enabled);
    EXPECT_FALSE!(settings.tcp_enabled);
//|
//|     settings.preferred_transports = { TR_PREFER_TCP };
    settings.preferred_transports = vec![TR_PREFER_TCP];
//|     settings.fixup_from_preferred_transports();
    settings.fixup_from_preferred_transports();
//|     EXPECT_FALSE(settings.utp_enabled);
    EXPECT_FALSE!(settings.utp_enabled);
//|     EXPECT_TRUE(settings.tcp_enabled);
    EXPECT_TRUE!(settings.tcp_enabled);
//| }
});
//|

//| TEST_F(SettingsTest, canLoadSleepPerSecondsDuringVerify)
//| {
TEST_F!(SettingsTest, canLoadSleepPerSecondsDuringVerify, |this| {
//|     static auto constexpr Key = TR_KEY_sleep_per_seconds_during_verify;
    const Key: tr_quark = TR_KEY_sleep_per_seconds_during_verify;
//|     auto constexpr ExpectedValue = 90ms;
    let ExpectedValue = milliseconds(90);
//|
//|     auto settings = std::make_unique<tr_session::Settings>();
    let mut settings = Box::new(tr_session__Settings::new());
//|     auto const default_value = settings->sleep_per_seconds_during_verify;
    let default_value = settings.sleep_per_seconds_during_verify;
//|     ASSERT_NE(ExpectedValue, default_value);
    ASSERT_NE!(ExpectedValue, default_value);
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, ExpectedValue.count());
    map.try_emplace(Key, ExpectedValue.count());
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ExpectedValue, settings->sleep_per_seconds_during_verify);
    EXPECT_EQ!(ExpectedValue, settings.sleep_per_seconds_during_verify);
//|
//|     settings = std::make_unique<tr_session::Settings>();
    settings = Box::new(tr_session__Settings::new());
//|     map = tr_variant::Map{ 1U };
    map = tr_variant__Map::new__2(1usize);
//|     map.try_emplace(Key, 90);
    map.try_emplace(Key, 90);
//|     settings->load(tr_variant{ std::move(map) });
    settings.load(&tr_variant::new__2(map));
//|     EXPECT_EQ(ExpectedValue, settings->sleep_per_seconds_during_verify);
    EXPECT_EQ!(ExpectedValue, settings.sleep_per_seconds_during_verify);
//| }
});
//|

//| TEST_F(SettingsTest, canSaveSleepPerSecondsDuringVerify)
//| {
TEST_F!(SettingsTest, canSaveSleepPerSecondsDuringVerify, |this| {
//|     static auto constexpr Key = TR_KEY_sleep_per_seconds_during_verify;
    const Key: tr_quark = TR_KEY_sleep_per_seconds_during_verify;
//|     static auto constexpr ExpectedValue = 90ms;
    let ExpectedValue = milliseconds(90);
//|
//|     auto settings = tr_session::Settings{};
    let mut settings = tr_session__Settings::new();
//|     auto const default_value = settings.sleep_per_seconds_during_verify;
    let default_value = settings.sleep_per_seconds_during_verify;
//|     ASSERT_NE(ExpectedValue, default_value);
    ASSERT_NE!(ExpectedValue, default_value);
//|
//|     settings.sleep_per_seconds_during_verify = ExpectedValue;
    settings.sleep_per_seconds_during_verify = ExpectedValue;
//|     auto const map = settings.save();
    let map = settings.save();
//|     auto const val_raw = map.value_if<int64_t>(Key);
    let val_raw = map.value_if::<i64>(Key);
//|     ASSERT_TRUE(val_raw);
    ASSERT_TRUE!(val_raw.is_some());
//|     EXPECT_EQ(ExpectedValue, std::chrono::milliseconds{ *val_raw });
    EXPECT_EQ!(ExpectedValue, milliseconds(val_raw.unwrap()));
//| }
});
