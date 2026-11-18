use crate::*;
//@ upstream: tests/libtransmission/lpd-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
use crate::shim::{milliseconds, seconds};
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <set>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/transmission.h> // tr_torrent_activity
use crate::transmission::*;
//|
//| #include <libtransmission/crypto-utils.h> // tr_rand_obj()
use crate::crypto_utils::*;
//| #include <libtransmission/net.h>
use crate::net::*;
//| #include <libtransmission/session.h>
use crate::session::*;
//| #include <libtransmission/timer.h>
use crate::timer::*;
//| #include <libtransmission/tr-lpd.h>
use crate::tr_lpd::tr_lpd;
use crate::tr_lpd::*;
use crate::tr_macros::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
use crate::shim::gtest::*;
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| using LpdTest = SessionTest;
pub type LpdTest = SessionTest;
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| class MyMediator final : public tr_lpd::Mediator
//| {
//| public:
// [no-equivalent: access specifier]
//|     explicit MyMediator(tr_session& session)
//|         : session_{ session }
//|     {
impl MyMediator {
pub fn new(session: *mut tr_session) -> Self {
let mut this = Self { session_: session, port_: tr_port::from_host(51413), allows_lpd_: true, torrents_: Default::default(), found_: Default::default(), found_returns_: true };
//|     }
this
}
}
//|
//|     [[nodiscard]] tr_address bind_address(tr_address_type type) const override
//|     {
impl MyMediator {
pub fn bind_address(&self, r#type: tr_address_type) -> tr_address {
//|         auto ret = tr_address{};
let mut ret = tr_address::new();
//|         ret.type = type;
ret.r#type = r#type;
//|         return ret;
return ret;
//|     }
}
}
//|
//|     [[nodiscard]] tr_port port() const override
//|     {
impl MyMediator {
pub fn port(&self) -> tr_port {
//|         return port_;
return self.port_;
//|     }
}
}
//|
//|     [[nodiscard]] bool allowsLPD() const override
//|     {
impl MyMediator {
pub fn allowsLPD(&self) -> bool {
//|         return allows_lpd_;
return self.allows_lpd_;
//|     }
}
}
//|
//|     [[nodiscard]] std::vector<TorrentInfo> torrents() const override
//|     {
impl MyMediator {
pub fn torrents(&self) -> Vec<tr_lpd__Mediator__TorrentInfo> {
//|         return torrents_;
return self.torrents_.clone();
//|     }
}
}
//|
//|     [[nodiscard]] libtransmission::TimerMaker& timerMaker() override
//|     {
impl MyMediator {
pub fn timerMaker(&mut self) -> &mut dyn TimerMaker {
//|         return session_.timerMaker();
// SAFETY: session_ is the session opened by the fixture, which outlives this mediator
return unsafe { (*self.session_).timerMaker() };
//|     }
}
}
//|
//|     void setNextAnnounceTime(std::string_view info_hash_str, time_t announce_after) override
//|     {
impl MyMediator {
pub fn setNextAnnounceTime(&mut self, info_hash_str: &[u8], announce_after: i64) {
//|         for (auto& tor : torrents_)
//|         {
for tor in self.torrents_.iter_mut() {
//|             if (tor.info_hash_str == info_hash_str)
//|             {
// SAFETY: tor.info_hash_str points at a hash string owned by the test, which lives for the whole test
if unsafe { &*tor.info_hash_str } == info_hash_str {
//|                 tor.announce_after = announce_after;
tor.announce_after = announce_after;
//|                 break;
break;
//|             }
}
//|         }
}
//|     }
}
}
//|
//|     bool onPeerFound(std::string_view info_hash_str, tr_address /*address*/, tr_port /*port*/) override
//|     {
impl MyMediator {
pub fn onPeerFound(&mut self, info_hash_str: &[u8], address: tr_address, port: tr_port) -> bool {
//|         found_.insert(std::string{ info_hash_str });
self.found_.borrow_mut().insert(info_hash_str.to_vec());
//|         return found_returns_;
return self.found_returns_;
//|     }
}
}
//|
//|     tr_session& session_;
// [no-equivalent: field; see struct MyMediator below]
//|     tr_port port_ = tr_port::from_host(51413);
// [no-equivalent: field; see struct MyMediator below]
//|     bool allows_lpd_ = true;
// [no-equivalent: field; see struct MyMediator below]
//|     std::vector<TorrentInfo> torrents_;
// [no-equivalent: field; see struct MyMediator below]
//|     std::set<std::string> found_;
// [no-equivalent: field; see struct MyMediator below]
//|     bool found_returns_ = true;
// [no-equivalent: field; see struct MyMediator below]
//| };
#[repr(C)]
struct MyMediator {
    pub session_: *mut tr_session,
    pub port_: tr_port,
    pub allows_lpd_: bool,
    pub torrents_: Vec<tr_lpd__Mediator__TorrentInfo>,
    // [deviation: lpd_test.100] BUG-43a (DHT-UDP-B3): shared with the test, since the LPD object owns its mediator
    pub found_: std::rc::Rc<std::cell::RefCell<std::collections::BTreeSet<Vec<u8>>>>,
    pub found_returns_: bool,
}
impl tr_lpd__Mediator for MyMediator {
    fn bind_address(&self, r#type: tr_address_type) -> tr_address { MyMediator::bind_address(self, r#type) }
    fn port(&self) -> tr_port { MyMediator::port(self) }
    fn allowsLPD(&self) -> bool { MyMediator::allowsLPD(self) }
    fn torrents(&self) -> Vec<tr_lpd__Mediator__TorrentInfo> { MyMediator::torrents(self) }
    fn timerMaker(&mut self) -> &mut dyn TimerMaker { MyMediator::timerMaker(self) }
    fn setNextAnnounceTime(&mut self, info_hash_str: &[u8], announce_after: i64) { MyMediator::setNextAnnounceTime(self, info_hash_str, announce_after) }
    fn onPeerFound(&mut self, info_hash_str: &[u8], address: tr_address, port: tr_port) -> bool { MyMediator::onPeerFound(self, info_hash_str, address, port) }
}
//|
//| auto makeRandomHash()
//| {
fn makeRandomHash() -> tr_sha1_digest_t {
//|     return tr_sha1::digest(tr_rand_obj<std::array<char, 256>>());
return tr_sha1::digest((tr_rand_obj::<[u8; 256]>(),));
//| }
}
//|
//| auto makeRandomHashString()
//| {
fn makeRandomHashString() -> Vec<u8> {
//|     return tr_strupper(tr_sha1_to_string(makeRandomHash()));
return tr_strupper(tr_sha1_to_string(&makeRandomHash()));
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| TEST_F(LpdTest, HelloWorld)
//| {
TEST_F!(LpdTest, HelloWorld, |this| {
//|     auto mediator = MyMediator{ *session_ };
let mut mediator = MyMediator::new(this.session_);
let found_mediator = mediator.found_.clone();
//|     auto lpd = tr_lpd::create(mediator, session_->event_base());
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let mut lpd = <dyn tr_lpd>::create(Box::new(mediator), unsafe { (*this.session_).event_base() });
//|     EXPECT_TRUE(lpd);
EXPECT_TRUE!(lpd.is_some());
//|     EXPECT_EQ(0U, std::size(mediator.found_));
EXPECT_EQ!(0, found_mediator.borrow().len());
// [deviation: lpd_test.100] BUG-43a (DHT-UDP-B3): the LPD object owns its mediator: dropping the caller's handle to the shared mock state keeps the state alive, and dropping the object frees the mediator.
let weak = std::rc::Rc::downgrade(&found_mediator);
drop(found_mediator);
EXPECT_TRUE!(weak.upgrade().is_some());
drop(lpd);
EXPECT_TRUE!(weak.upgrade().is_none());
//| }
});
//|
//| // TODO(anyone): flaky test should be fixed instead of disabled
//| TEST_F(LpdTest, DISABLED_CanAnnounceAndRead)
//| {
TEST_F!(#[ignore] LpdTest, DISABLED_CanAnnounceAndRead, |this| {
//|     auto mediator_a = MyMediator{ *session_ };
let mut mediator_a = MyMediator::new(this.session_);
let found_mediator_a = mediator_a.found_.clone();
//|     auto lpd_a = tr_lpd::create(mediator_a, session_->event_base());
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let mut lpd_a = <dyn tr_lpd>::create(Box::new(mediator_a), unsafe { (*this.session_).event_base() });
//|     EXPECT_TRUE(lpd_a);
EXPECT_TRUE!(lpd_a.is_some());
//|
//|     auto const info_hash_str = makeRandomHashString();
let info_hash_str = makeRandomHashString();
//|     auto info = tr_lpd::Mediator::TorrentInfo{};
let mut info = tr_lpd__Mediator__TorrentInfo { info_hash_str: std::ptr::slice_from_raw_parts(std::ptr::null(), 0), activity: tr_torrent_activity(0), allows_lpd: false, announce_after: 0 };
//|     info.info_hash_str = info_hash_str;
info.info_hash_str = info_hash_str.as_slice() as *const [u8];
//|     info.activity = TR_STATUS_SEED;
info.activity = TR_STATUS_SEED;
//|     info.allows_lpd = true;
info.allows_lpd = true;
//|     info.announce_after = 0; // never announced
info.announce_after = 0;
//|
//|     auto mediator_b = MyMediator{ *session_ };
let mut mediator_b = MyMediator::new(this.session_);
let found_mediator_b = mediator_b.found_.clone();
//|     mediator_b.torrents_.push_back(info);
mediator_b.torrents_.push(info);
//|     auto lpd_b = tr_lpd::create(mediator_b, session_->event_base());
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let mut lpd_b = <dyn tr_lpd>::create(Box::new(mediator_b), unsafe { (*this.session_).event_base() });
//|
//|     waitFor([&mediator_a]() { return !std::empty(mediator_a.found_); }, 1s);
waitFor(&mut || !found_mediator_a.borrow().is_empty(), milliseconds::from(seconds(1)));
//|     EXPECT_EQ(1U, mediator_a.found_.count(info_hash_str));
EXPECT_EQ!(1, found_mediator_a.borrow().contains(&info_hash_str) as usize);
//|     EXPECT_EQ(0U, mediator_b.found_.count(info_hash_str));
EXPECT_EQ!(0, found_mediator_b.borrow().contains(&info_hash_str) as usize);
//| }
});
//|
//| // TODO(anyone): flaky test should be fixed instead of disabled
//| TEST_F(LpdTest, DISABLED_canMultiAnnounce)
//| {
TEST_F!(#[ignore] LpdTest, DISABLED_canMultiAnnounce, |this| {
//|     auto mediator_a = MyMediator{ *session_ };
let mut mediator_a = MyMediator::new(this.session_);
let found_mediator_a = mediator_a.found_.clone();
//|     auto lpd_a = tr_lpd::create(mediator_a, session_->event_base());
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let mut lpd_a = <dyn tr_lpd>::create(Box::new(mediator_a), unsafe { (*this.session_).event_base() });
//|     EXPECT_TRUE(lpd_a);
EXPECT_TRUE!(lpd_a.is_some());
//|
//|     auto info_hash_strings = std::array<std::string, 2>{};
let mut info_hash_strings: [Vec<u8>; 2] = Default::default();
//|     auto infos = std::array<tr_lpd::Mediator::TorrentInfo, 2>{};
let mut infos: [tr_lpd__Mediator__TorrentInfo; 2] = [tr_lpd__Mediator__TorrentInfo { info_hash_str: std::ptr::slice_from_raw_parts(std::ptr::null(), 0), activity: tr_torrent_activity(0), allows_lpd: false, announce_after: 0 }; 2];
//|     auto mediator_b = MyMediator{ *session_ };
let mut mediator_b = MyMediator::new(this.session_);
let found_mediator_b = mediator_b.found_.clone();
//|     for (size_t i = 0; i < std::size(info_hash_strings); ++i)
//|     {
{
let mut i: usize = 0;
while i < info_hash_strings.len() {
//|         auto& info_hash_string = info_hash_strings[i];
let info_hash_string = &mut info_hash_strings[i];
//|         auto& info = infos[i];
let info = &mut infos[i];
//|
//|         info_hash_string = makeRandomHashString();
*info_hash_string = makeRandomHashString();
//|
//|         info.info_hash_str = info_hash_string;
info.info_hash_str = info_hash_string.as_slice() as *const [u8];
//|         info.activity = TR_STATUS_SEED;
info.activity = TR_STATUS_SEED;
//|         info.allows_lpd = true;
info.allows_lpd = true;
//|         info.announce_after = 0; // never announced
info.announce_after = 0;
//|     }
i = i.wrapping_add(1);
}
}
//|
//|     for (auto const& info : infos)
//|     {
for info in infos.iter() {
//|         mediator_b.torrents_.push_back(info);
mediator_b.torrents_.push(*info);
//|     }
}
//|
//|     auto lpd_b = tr_lpd::create(mediator_b, session_->event_base());
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let mut lpd_b = <dyn tr_lpd>::create(Box::new(mediator_b), unsafe { (*this.session_).event_base() });
//|     waitFor([&mediator_a]() { return !std::empty(mediator_a.found_); }, 1s);
waitFor(&mut || !found_mediator_a.borrow().is_empty(), milliseconds::from(seconds(1)));
//|
//|     for (auto const& info : infos)
//|     {
for info in infos.iter() {
//|         EXPECT_EQ(1U, mediator_a.found_.count(std::string{ info.info_hash_str }));
// SAFETY: info.info_hash_str points into info_hash_strings, which lives for the whole test
let info_hash = unsafe { (*info.info_hash_str).to_vec() };
EXPECT_EQ!(1, found_mediator_a.borrow().contains(&info_hash) as usize);
//|     }
}
//| }
});
//|
//| // TODO(anyone): flaky test should be fixed instead of disabled
//| TEST_F(LpdTest, DISABLED_DoesNotReannounceTooSoon)
//| {
TEST_F!(#[ignore] LpdTest, DISABLED_DoesNotReannounceTooSoon, |this| {
//|     auto mediator_a = MyMediator{ *session_ };
let mut mediator_a = MyMediator::new(this.session_);
let found_mediator_a = mediator_a.found_.clone();
//|     auto lpd_a = tr_lpd::create(mediator_a, session_->event_base());
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let mut lpd_a = <dyn tr_lpd>::create(Box::new(mediator_a), unsafe { (*this.session_).event_base() });
//|     EXPECT_TRUE(lpd_a);
EXPECT_TRUE!(lpd_a.is_some());
//|
//|     // similar to canMultiAnnounce...
//|     auto info_hash_strings = std::array<std::string, 2>{};
let mut info_hash_strings: [Vec<u8>; 2] = Default::default();
//|     auto infos = std::array<tr_lpd::Mediator::TorrentInfo, 2>{};
let mut infos: [tr_lpd__Mediator__TorrentInfo; 2] = [tr_lpd__Mediator__TorrentInfo { info_hash_str: std::ptr::slice_from_raw_parts(std::ptr::null(), 0), activity: tr_torrent_activity(0), allows_lpd: false, announce_after: 0 }; 2];
//|     auto mediator_b = MyMediator{ *session_ };
let mut mediator_b = MyMediator::new(this.session_);
let found_mediator_b = mediator_b.found_.clone();
//|     for (size_t i = 0; i < std::size(info_hash_strings); ++i)
//|     {
{
let mut i: usize = 0;
while i < info_hash_strings.len() {
//|         auto& info_hash_string = info_hash_strings[i];
let info_hash_string = &mut info_hash_strings[i];
//|         auto& info = infos[i];
let info = &mut infos[i];
//|
//|         info_hash_string = makeRandomHashString();
*info_hash_string = makeRandomHashString();
//|
//|         info.info_hash_str = info_hash_string;
info.info_hash_str = info_hash_string.as_slice() as *const [u8];
//|         info.activity = TR_STATUS_SEED;
info.activity = TR_STATUS_SEED;
//|         info.allows_lpd = true;
info.allows_lpd = true;
//|         info.announce_after = 0; // never announced
info.announce_after = 0;
//|     }
i = i.wrapping_add(1);
}
}
//|
//|     // ...except one torrent has already been announced
//|     // and doesn't need to be reannounced until later
//|     auto const now = time(nullptr);
let now = shim::time_now();
//|     infos[0].announce_after = now + 60;
infos[0].announce_after = now + 60;
//|
//|     for (auto const& info : infos)
//|     {
for info in infos.iter() {
//|         mediator_b.torrents_.push_back(info);
mediator_b.torrents_.push(*info);
//|     }
}
//|
//|     auto lpd_b = tr_lpd::create(mediator_b, session_->event_base());
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let mut lpd_b = <dyn tr_lpd>::create(Box::new(mediator_b), unsafe { (*this.session_).event_base() });
//|     waitFor([&mediator_a]() { return !std::empty(mediator_a.found_); }, 1s);
waitFor(&mut || !found_mediator_a.borrow().is_empty(), milliseconds::from(seconds(1)));
//|
//|     for (auto& info : infos)
//|     {
for info in infos.iter_mut() {
//|         auto const expected_count = info.announce_after <= now ? 1U : 0U;
let expected_count = if info.announce_after <= now { 1 } else { 0 };
//|         EXPECT_EQ(expected_count, mediator_a.found_.count(std::string{ info.info_hash_str }));
// SAFETY: info.info_hash_str points into info_hash_strings, which lives for the whole test
let info_hash = unsafe { (*info.info_hash_str).to_vec() };
EXPECT_EQ!(expected_count, found_mediator_a.borrow().contains(&info_hash) as usize);
//|     }
}
//| }
});
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]
