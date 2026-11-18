use crate::*;
//@ upstream: tests/libtransmission/ip-cache-test.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/ip-cache.h>
use crate::ip_cache::*;
//| #include <libtransmission/net.h>
use crate::net::*;
//| #include <libtransmission/timer.h>
use crate::timer::*;
//| #include <libtransmission/web.h>
use crate::web::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
// [gap: names used from gtest and the C++ std headers above come from the shim]
use crate::shim::gtest::*;
use crate::shim::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| class IPCacheTest : public ::libtransmission::test::TransmissionTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     class MockTimerMaker final : public libtransmission::TimerMaker
//|     {
//|     public:
//|         [[nodiscard]] std::unique_ptr<libtransmission::Timer> create() override
//|         {
impl IPCacheTest__MockTimerMaker {
    pub fn create(&mut self) -> Option<Box<dyn Timer>> {
//|             return std::make_unique<MockTimer>();
        return Some(Box::new(IPCacheTest__MockTimer));
//|         }
    }
}
//|     };
pub struct IPCacheTest__MockTimerMaker;
impl TimerMaker for IPCacheTest__MockTimerMaker {
    fn create(&mut self) -> Option<Box<dyn Timer>> {
        IPCacheTest__MockTimerMaker::create(self)
    }
}
//|
//|     class MockTimer final : public libtransmission::Timer
//|     {
//|         void stop() override
//|         {
impl IPCacheTest__MockTimer {
    pub fn stop(&mut self) {
//|         }
    }
//|
//|         void set_callback(std::function<void()> /* callback */) override
//|         {
    pub fn set_callback(&mut self, _callback: Box<dyn FnMut()>) {
//|         }
    }
//|
//|         void set_repeating(bool /* is_repeating */ = true) override
//|         {
    pub fn set_repeating(&mut self, _is_repeating: bool) {
//|         }
    }
//|
//|         void set_interval(std::chrono::milliseconds /* msec */) override
//|         {
    pub fn set_interval(&mut self, _msec: milliseconds) {
//|         }
    }
//|
//|         void start() override
//|         {
    pub fn start(&mut self) {
//|         }
    }
//|
//|         [[nodiscard]] std::chrono::milliseconds interval() const noexcept override
//|         {
    pub fn interval(&self) -> milliseconds {
//|             return {};
        return milliseconds::default();
//|         }
    }
//|
//|         [[nodiscard]] bool is_repeating() const noexcept override
//|         {
    pub fn is_repeating(&self) -> bool {
//|             return {};
        return false;
//|         }
    }
//|     };
}
pub struct IPCacheTest__MockTimer;
impl Timer for IPCacheTest__MockTimer {
    fn stop(&mut self) {
        IPCacheTest__MockTimer::stop(self)
    }
    fn set_callback(&mut self, callback: Box<dyn FnMut()>) {
        IPCacheTest__MockTimer::set_callback(self, callback)
    }
    fn set_repeating(&mut self, is_repeating: bool) {
        IPCacheTest__MockTimer::set_repeating(self, is_repeating)
    }
    fn set_interval(&mut self, msec: milliseconds) {
        IPCacheTest__MockTimer::set_interval(self, msec)
    }
    fn start(&mut self) {
        IPCacheTest__MockTimer::start(self)
    }
    fn interval(&self) -> milliseconds {
        IPCacheTest__MockTimer::interval(self)
    }
    fn is_repeating(&self) -> bool {
        IPCacheTest__MockTimer::is_repeating(self)
    }
}
//|
//|     class MockMediator : public tr_ip_cache::Mediator
//|     {
//|     public:
//|         [[nodiscard]] libtransmission::TimerMaker& timer_maker() override
//|         {
impl IPCacheTest__MockMediator {
    pub fn timer_maker(&mut self) -> &mut dyn TimerMaker {
//|             return timer_maker_;
        return &mut self.timer_maker_;
//|         }
    }
}
//|
//|     private:
// [no-equivalent: access specifier]
//|         MockTimerMaker timer_maker_;
//|     };
pub struct IPCacheTest__MockMediator {
    timer_maker_: IPCacheTest__MockTimerMaker,
}
impl tr_ip_cache__Mediator for IPCacheTest__MockMediator {
    fn timer_maker(&mut self) -> &mut dyn TimerMaker {
        IPCacheTest__MockMediator::timer_maker(self)
    }
}
//|
//|     void TearDown() override
//|     {
impl IPCacheTest {
    pub fn TearDown(&mut self) {
//|         if (ip_cache_)
//|         {
        if self.ip_cache_.is_some() {
//|             ip_cache_->try_shutdown();
            // [deviation: ip_cache_test.002]
            self.ip_cache_.as_ref().unwrap().try_shutdown();
//|         }
        }
//|         ::testing::Test::TearDown();
        self.base.TearDown();
//|     }
    }
}
//|
//|     // To be created within the test body
//|     std::shared_ptr<tr_ip_cache> ip_cache_;
// [no-equivalent: field; see struct IPCacheTest below]
//| };
pub struct IPCacheTest {
    pub base: TransmissionTest,
    pub ip_cache_: Option<std::rc::Rc<tr_ip_cache>>,
}
impl Fixture for IPCacheTest {
    fn __new() -> Self {
        IPCacheTest { base: TransmissionTest, ip_cache_: None }
    }
    fn SetUpTestSuite() {
        TransmissionTest::SetUpTestSuite()
    }
    fn TearDown(&mut self) {
        IPCacheTest::TearDown(self)
    }
}
//|
//| TEST_F(IPCacheTest, bindAddr)
//| {
TEST_F!(IPCacheTest, bindAddr, |this| {
//|     static constexpr auto AddrTests = std::array{
//|         std::array<std::pair<std::string_view, std::string_view>, 4>{ {
//|             { "8.8.8.8"sv, "8.8.8.8"sv },
//|             { "192.168.133.133"sv, "192.168.133.133"sv },
//|             { "2001:1890:1112:1::20"sv, "0.0.0.0"sv },
//|             { "asdasd"sv, "0.0.0.0"sv },
//|         } } /* IPv4 */,
//|         std::array<std::pair<std::string_view, std::string_view>, 4>{ {
//|             { "fd12:3456:789a:1::1"sv, "fd12:3456:789a:1::1"sv },
//|             { "192.168.133.133"sv, "::"sv },
//|             { "2001:1890:1112:1::20"sv, "2001:1890:1112:1::20"sv },
//|             { "asdasd"sv, "::"sv },
//|         } } /* IPv6 */
//|     };
    const AddrTests: [[(&[u8], &[u8]); 4]; 2] = [
        [
            (sv!("8.8.8.8"), sv!("8.8.8.8")),
            (sv!("192.168.133.133"), sv!("192.168.133.133")),
            (sv!("2001:1890:1112:1::20"), sv!("0.0.0.0")),
            (sv!("asdasd"), sv!("0.0.0.0")),
        ],
        [
            (sv!("fd12:3456:789a:1::1"), sv!("fd12:3456:789a:1::1")),
            (sv!("192.168.133.133"), sv!("::")),
            (sv!("2001:1890:1112:1::20"), sv!("2001:1890:1112:1::20")),
            (sv!("asdasd"), sv!("::")),
        ],
    ];
//|     static_assert(TR_AF_INET == 0);
    const _: () = assert!(TR_AF_INET.0 == 0);
//|     static_assert(TR_AF_INET6 == 1);
    const _: () = assert!(TR_AF_INET6.0 == 1);
//|     static_assert(NUM_TR_AF_INET_TYPES == 2);
    // [deviation: ip_cache_test.004]
    const _: () = assert!(NUM_TR_AF_INET_TYPES.0 == 2);
//|
//|     struct LocalMockMediator final : public MockMediator
//|     {
//|         [[nodiscard]] std::string_view settings_bind_addr(tr_address_type type) override
//|         {
    impl LocalMockMediator {
        // [deviation: ip_cache_test.003]
        pub fn settings_bind_addr(&self, type_: tr_address_type) -> &[u8] {
//|             return AddrTests[type][j_].first;
            // [deviation: ip_cache_test.008]
            return AddrTests[type_.0 as usize][self.j_.get()].0;
//|         }
        }
//|
// [no-equivalent: field; see struct LocalMockMediator below]
//|         std::size_t j_{};
//|     };
    }
    struct LocalMockMediator {
        base: IPCacheTest__MockMediator,
        // [deviation: ip_cache_test.008]
        j_: std::rc::Rc<std::cell::Cell<usize>>,
    }
    impl tr_ip_cache__Mediator for LocalMockMediator {
        // [deviation: ip_cache_test.003]
        fn settings_bind_addr(&self, type_: tr_address_type) -> &[u8] {
            LocalMockMediator::settings_bind_addr(self, type_)
        }
        fn timer_maker(&mut self) -> &mut dyn TimerMaker {
            self.base.timer_maker()
        }
    }
//|
//|     auto mediator = LocalMockMediator{};
    // [deviation: ip_cache_test.008]
    let j_ = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let mediator = LocalMockMediator { base: IPCacheTest__MockMediator { timer_maker_: IPCacheTest__MockTimerMaker }, j_: j_.clone() };
//|     ip_cache_ = tr_ip_cache::create(mediator);
    this.ip_cache_ = Some(tr_ip_cache::create(Box::new(mediator)));
//|
//|     for (std::size_t i = 0; i < NUM_TR_AF_INET_TYPES; ++i)
//|     {
    {
        let mut i: usize = 0;
        // [deviation: ip_cache_test.004]
        while i < NUM_TR_AF_INET_TYPES.0 as usize {
//|         mediator.j_ = 0;
            // [deviation: ip_cache_test.008]
            j_.set(0);
//|         for (std::size_t& j = mediator.j_; j < std::size(AddrTests[i]); ++j)
//|         {
            {
                // [deviation: ip_cache_test.007]
                // [deviation: ip_cache_test.008]
                while j_.get() < AddrTests[i].len() {
//|             auto const addr = ip_cache_->bind_addr(static_cast<tr_address_type>(i));
                    // [deviation: ip_cache_test.002]
                    let addr = this.ip_cache_.as_ref().unwrap().bind_addr(tr_address_type(i as u8));
//|             EXPECT_EQ(addr.display_name(), AddrTests[i][j].second);
                    EXPECT_EQ!(addr.display_name__2(), AddrTests[i][j_.get()].1);
//|         }
                    // [deviation: ip_cache_test.008]
                    j_.set(j_.get() + 1);
                }
            }
//|     }
            i += 1;
        }
    }
//| }
});
//|
//| TEST_F(IPCacheTest, setGlobalAddr)
//| {
TEST_F!(IPCacheTest, setGlobalAddr, |this| {
//|     static auto constexpr AddrStr = std::array{
//|         "8.8.8.8"sv, "192.168.133.133"sv, "172.16.241.133"sv, "2001:1890:1112:1::20"sv, "fd12:3456:789a:1::1"sv,
//|     };
    const AddrStr: [&[u8]; 5] = [
        sv!("8.8.8.8"), sv!("192.168.133.133"), sv!("172.16.241.133"), sv!("2001:1890:1112:1::20"), sv!("fd12:3456:789a:1::1"),
    ];
//|     static auto constexpr AddrTests = std::array{ true, false, false, true, true };
    const AddrTests: [bool; 5] = [true, false, false, true, true];
//|     static_assert(TR_AF_INET == 0);
    const _: () = assert!(TR_AF_INET.0 == 0);
//|     static_assert(TR_AF_INET6 == 1);
    const _: () = assert!(TR_AF_INET6.0 == 1);
//|     static_assert(NUM_TR_AF_INET_TYPES == 2);
    // [deviation: ip_cache_test.004]
    const _: () = assert!(NUM_TR_AF_INET_TYPES.0 == 2);
//|     static_assert(std::size(AddrStr) == std::size(AddrTests));
    const _: () = assert!(AddrStr.len() == AddrTests.len());
//|
//|     auto mediator = MockMediator{};
    let mediator = IPCacheTest__MockMediator { timer_maker_: IPCacheTest__MockTimerMaker };
//|     ip_cache_ = tr_ip_cache::create(mediator);
    this.ip_cache_ = Some(tr_ip_cache::create(Box::new(mediator)));
//|
//|     for (std::size_t i = 0; i < std::size(AddrStr); ++i)
//|     {
    { let mut i: usize = 0; while i < AddrStr.len() {
//|         auto const addr = tr_address::from_string(AddrStr[i]);
        let addr = tr_address::from_string(AddrStr[i]);
//|         ASSERT_TRUE(addr.has_value());
        ASSERT_TRUE!(addr.is_some());
//|         EXPECT_EQ(ip_cache_->set_global_addr(*addr), AddrTests[i]) << AddrStr[i];
        let addr = addr.unwrap();
        // [deviation: ip_cache_test.002]
        EXPECT_EQ!(this.ip_cache_.as_ref().unwrap().set_global_addr(&addr), AddrTests[i]; AddrStr[i]);
//|         if (auto const val = ip_cache_->global_addr(addr->type); val && AddrTests[i])
//|         {
        // [deviation: ip_cache_test.002]
        let val = this.ip_cache_.as_ref().unwrap().global_addr(addr.r#type);
        if val.is_some() && AddrTests[i] {
//|             EXPECT_EQ(val->display_name(), AddrStr[i]);
            EXPECT_EQ!(val.as_ref().unwrap().display_name__2(), AddrStr[i]);
//|         }
        }
//|     }
    i = i.wrapping_add(1); } }
//| }
});
//|
//| TEST_F(IPCacheTest, globalSourceIPv4)
//| {
TEST_F!(IPCacheTest, globalSourceIPv4, |this| {
//|     struct LocalMockMediator final : public MockMediator
//|     {
//|         [[nodiscard]] std::string_view settings_bind_addr(tr_address_type /* type */) override
//|         {
    struct LocalMockMediator {
        base: IPCacheTest__MockMediator,
    }
    impl LocalMockMediator {
        // [deviation: ip_cache_test.003]
        pub fn settings_bind_addr(&self, _type: tr_address_type) -> &[u8] {
//|             return "0.0.0.0"sv;
            return sv!("0.0.0.0");
//|         }
        }
//|     };
    }
    impl tr_ip_cache__Mediator for LocalMockMediator {
        // [deviation: ip_cache_test.003]
        fn settings_bind_addr(&self, type_: tr_address_type) -> &[u8] {
            LocalMockMediator::settings_bind_addr(self, type_)
        }
        fn timer_maker(&mut self) -> &mut dyn TimerMaker {
            self.base.timer_maker()
        }
    }
//|     auto mediator = LocalMockMediator{};
    let mediator = LocalMockMediator { base: IPCacheTest__MockMediator { timer_maker_: IPCacheTest__MockTimerMaker } };
//|     ip_cache_ = tr_ip_cache::create(mediator);
    this.ip_cache_ = Some(tr_ip_cache::create(Box::new(mediator)));
//|
//|     ip_cache_->update_source_addr(TR_AF_INET);
    // [deviation: ip_cache_test.002]
    this.ip_cache_.as_ref().unwrap().update_source_addr(TR_AF_INET);
//|     auto const addr = ip_cache_->source_addr(TR_AF_INET);
    // [deviation: ip_cache_test.002]
    let addr = this.ip_cache_.as_ref().unwrap().source_addr(TR_AF_INET);
//|     if (!addr)
//|     {
    if addr.is_none() {
//|         GTEST_SKIP() << "globalSourceIPv4 did not return an address, either:\n"
//|                      << "1. globalSourceIPv4 is broken\n"
//|                      << "2. Your system does not support IPv4\n"
//|                      << "3. You don't have an IPv4 address to your interface";
        GTEST_SKIP!(; "globalSourceIPv4 did not return an address, either:\n", "1. globalSourceIPv4 is broken\n", "2. Your system does not support IPv4\n", "3. You don't have an IPv4 address to your interface");
//|     }
    }
//|     EXPECT_TRUE(addr->is_ipv4());
    EXPECT_TRUE!(addr.as_ref().unwrap().is_ipv4());
//| }
});
//|
//| TEST_F(IPCacheTest, globalSourceIPv6)
//| {
TEST_F!(IPCacheTest, globalSourceIPv6, |this| {
//|     struct LocalMockMediator final : public MockMediator
//|     {
//|         [[nodiscard]] std::string_view settings_bind_addr(tr_address_type /* type */) override
//|         {
    struct LocalMockMediator {
        base: IPCacheTest__MockMediator,
    }
    impl LocalMockMediator {
        // [deviation: ip_cache_test.003]
        pub fn settings_bind_addr(&self, _type: tr_address_type) -> &[u8] {
//|             return "::"sv;
            return sv!("::");
//|         }
        }
//|     };
    }
    impl tr_ip_cache__Mediator for LocalMockMediator {
        // [deviation: ip_cache_test.003]
        fn settings_bind_addr(&self, type_: tr_address_type) -> &[u8] {
            LocalMockMediator::settings_bind_addr(self, type_)
        }
        fn timer_maker(&mut self) -> &mut dyn TimerMaker {
            self.base.timer_maker()
        }
    }
//|     auto mediator = LocalMockMediator{};
    let mediator = LocalMockMediator { base: IPCacheTest__MockMediator { timer_maker_: IPCacheTest__MockTimerMaker } };
//|     ip_cache_ = tr_ip_cache::create(mediator);
    this.ip_cache_ = Some(tr_ip_cache::create(Box::new(mediator)));
//|
//|     ip_cache_->update_source_addr(TR_AF_INET6);
    // [deviation: ip_cache_test.002]
    this.ip_cache_.as_ref().unwrap().update_source_addr(TR_AF_INET6);
//|     auto const addr = ip_cache_->source_addr(TR_AF_INET6);
    // [deviation: ip_cache_test.002]
    let addr = this.ip_cache_.as_ref().unwrap().source_addr(TR_AF_INET6);
//|     if (!addr)
//|     {
    if addr.is_none() {
//|         GTEST_SKIP() << "globalSourceIPv6 did not return an address, either:\n"
//|                      << "1. globalSourceIPv6 is broken\n"
//|                      << "2. Your system does not support IPv6\n"
//|                      << "3. You don't have an IPv6 address to your interface";
        GTEST_SKIP!(; "globalSourceIPv6 did not return an address, either:\n", "1. globalSourceIPv6 is broken\n", "2. Your system does not support IPv6\n", "3. You don't have an IPv6 address to your interface");
//|     }
    }
//|     EXPECT_TRUE(addr->is_ipv6());
    EXPECT_TRUE!(addr.as_ref().unwrap().is_ipv6());
//| }
});
//|
//| TEST_F(IPCacheTest, onResponseIPQuery)
//| {
TEST_F!(IPCacheTest, onResponseIPQuery, |this| {
//|     static auto constexpr AddrStr = std::array{
//|         "8.8.8.8"sv,      "192.168.133.133"sv,      "172.16.241.133"sv, "2001:1890:1112:1::20"sv, "fd12:3456:789a:1::1"sv,
//|         "91.121.74.28"sv, "2001:1890:1112:1::20"sv,
//|     };
    const AddrStr: [&[u8]; 7] = [
        sv!("8.8.8.8"), sv!("192.168.133.133"), sv!("172.16.241.133"), sv!("2001:1890:1112:1::20"), sv!("fd12:3456:789a:1::1"),
        sv!("91.121.74.28"), sv!("2001:1890:1112:1::20"),
    ];
//|     static auto constexpr AddrTests = std::array{
//|         std::array{ true, false, false, false, false, true, false /* IPv4 */ },
//|         std::array{ false, false, false, true, true, false, true /* IPv6 */ },
//|     };
    const AddrTests: [[bool; 7]; 2] = [
        [true, false, false, false, false, true, false], // IPv4
        [false, false, false, true, true, false, true], // IPv6
    ];
//|     static_assert(TR_AF_INET == 0);
    const _: () = assert!(TR_AF_INET.0 == 0);
//|     static_assert(TR_AF_INET6 == 1);
    const _: () = assert!(TR_AF_INET6.0 == 1);
//|     static_assert(NUM_TR_AF_INET_TYPES == 2);
    // [deviation: ip_cache_test.004]
    const _: () = assert!(NUM_TR_AF_INET_TYPES.0 == 2);
//|     static_assert(std::size(AddrStr) == std::size(AddrTests[TR_AF_INET]));
    const _: () = assert!(AddrStr.len() == AddrTests[0].len());
//|     static_assert(std::size(AddrStr) == std::size(AddrTests[TR_AF_INET6]));
    const _: () = assert!(AddrStr.len() == AddrTests[1].len());
//|
//|     struct LocalMockMediator final : public MockMediator
//|     {
//|         void fetch(tr_web::FetchOptions&& options) override // NOLINT(cppcoreguidelines-rvalue-reference-param-not-moved)
//|         {
    impl LocalMockMediator {
        pub fn fetch(&self, mut options: tr_web__FetchOptions) {
//|             auto response = tr_web::FetchResponse{
//|                 http_code, std::string{ AddrStr[k_] }, std::string{}, true, false, options.done_func_user_data,
//|             };
            let mut response = tr_web__FetchResponse {
                // [deviation: ip_cache_test.008]
                status: self.st.http_code.get(),
                body: AddrStr[self.st.k_.get()].to_vec(),
                // [deviation: ip_cache_test.006]
                primary_ip: Vec::new(),
                did_connect: true,
                did_timeout: false,
                user_data: std::ptr::null_mut(),
            };
//|             options.done_func(response);
            (options.done_func.as_mut().unwrap())(&response);
//|         }
        }
//|
// [no-equivalent: field; see struct LocalMockMediator below]
//|         std::size_t address_type{};
// [no-equivalent: field; see struct LocalMockMediator below]
//|         long http_code{};
// [no-equivalent: field; see struct LocalMockMediator below]
//|         std::size_t k_{};
//|     };
    }
    struct LocalMockMediator {
        base: IPCacheTest__MockMediator,
        // [deviation: ip_cache_test.008]
        st: std::rc::Rc<LocalMediatorState>,
    }
    // [deviation: ip_cache_test.008]
    struct LocalMediatorState {
        address_type: std::cell::Cell<usize>,
        http_code: std::cell::Cell<i64>,
        k_: std::cell::Cell<usize>,
    }
    impl tr_ip_cache__Mediator for LocalMockMediator {
        fn fetch(&self, options: tr_web__FetchOptions) {
            LocalMockMediator::fetch(self, options)
        }
        fn timer_maker(&mut self) -> &mut dyn TimerMaker {
            self.base.timer_maker()
        }
    }
//|
//|     auto mediator = LocalMockMediator{};
    // [deviation: ip_cache_test.008]
    let st = std::rc::Rc::new(LocalMediatorState { address_type: std::cell::Cell::new(0), http_code: std::cell::Cell::new(0), k_: std::cell::Cell::new(0) });
    let mediator = LocalMockMediator { base: IPCacheTest__MockMediator { timer_maker_: IPCacheTest__MockTimerMaker }, st: st.clone() };
//|     ip_cache_ = tr_ip_cache::create(mediator);
    this.ip_cache_ = Some(tr_ip_cache::create(Box::new(mediator)));
//|
//|     mediator.address_type = 0;
    // [deviation: ip_cache_test.008]
    st.address_type.set(0);
//|     for (std::size_t& i = mediator.address_type; i < NUM_TR_AF_INET_TYPES; ++i)
//|     {
    // [deviation: ip_cache_test.004]
    while st.address_type.get() < NUM_TR_AF_INET_TYPES.0 as usize {
//|         // https://developer.mozilla.org/en-US/docs/Web/HTTP/Status
//|         mediator.http_code = 100;
        // [deviation: ip_cache_test.008]
        st.http_code.set(100);
//|         for (long& j = mediator.http_code; j <= 599; ++j)
//|         {
        // [deviation: ip_cache_test.008]
        while st.http_code.get() <= 599 {
//|             mediator.k_ = 0;
            // [deviation: ip_cache_test.008]
            st.k_.set(0);
//|             for (std::size_t& k = mediator.k_; k < std::size(AddrStr); ++k)
//|             {
            // [deviation: ip_cache_test.008]
            while st.k_.get() < AddrStr.len() {
//|                 auto const type = static_cast<tr_address_type>(i);
                // [deviation: ip_cache_test.008]
                let type_ = tr_address_type(st.address_type.get() as u8);
//|
//|                 ip_cache_->update_global_addr(type);
                // [deviation: ip_cache_test.002]
                // [deviation: ip_cache_test.009]
    this.ip_cache_.as_ref().unwrap().update_global_addr(type_);
//|
//|                 auto const global_addr = ip_cache_->global_addr(type);
                // [deviation: ip_cache_test.002]
                let global_addr = this.ip_cache_.as_ref().unwrap().global_addr(type_);
//|                 EXPECT_EQ(!!global_addr, j == 200 /* HTTP_OK */ && AddrTests[i][k])
//|                     << "i = " << i << ", j = "sv << j << ", addr = "sv << AddrStr[k];
                // [deviation: ip_cache_test.008]
                EXPECT_EQ!(global_addr.is_some(), st.http_code.get() == 200 /* HTTP_OK */ && AddrTests[st.address_type.get()][st.k_.get()]; "i = ", st.address_type.get(), ", j = ", st.http_code.get(), ", addr = ", B(AddrStr[st.k_.get()]));
//|                 if (global_addr)
//|                 {
                if global_addr.is_some() {
//|                     EXPECT_EQ(global_addr->display_name(), AddrStr[k]);
                    // [deviation: ip_cache_test.008]
                    EXPECT_EQ!(global_addr.as_ref().unwrap().display_name__2(), AddrStr[st.k_.get()]);
//|                 }
                }
//|             }
                // [deviation: ip_cache_test.008]
                st.k_.set(st.k_.get() + 1);
            }
//|         }
            // [deviation: ip_cache_test.008]
            st.http_code.set(st.http_code.get() + 1);
        }
//|     }
        // [deviation: ip_cache_test.008]
        st.address_type.set(st.address_type.get() + 1);
    }
//| }
});

// UNS-14 (part 2): a done closure dropped unrun on another thread (web shutdown) must not touch the cache's Rc/Weak counts.
#[cfg(test)]
mod uns14_done_handle {
    use super::*;
    struct Capture {
        base: IPCacheTest__MockMediator,
        taken: std::rc::Rc<std::cell::RefCell<Vec<tr_web__FetchOptions>>>,
    }
    impl tr_ip_cache__Mediator for Capture {
        fn fetch(&self, options: tr_web__FetchOptions) {
            self.taken.borrow_mut().push(options);
        }
        fn timer_maker(&mut self) -> &mut dyn TimerMaker {
            self.base.timer_maker()
        }
    }
    #[test]
    fn unrun_done_closure_dropped_off_thread_leaves_counts() {
        let taken = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let cache = tr_ip_cache::create(Box::new(Capture { base: IPCacheTest__MockMediator { timer_maker_: IPCacheTest__MockTimerMaker }, taken: taken.clone() }));
        cache.update_global_addr(TR_AF_INET);
        let options = taken.borrow_mut().pop().expect("a query was issued");
        let (strong, weak) = (std::rc::Rc::strong_count(&cache), std::rc::Rc::weak_count(&cache));
        // SAFETY: the options are moved whole to one thread and dropped there while this thread only waits (join), so nothing races; this simulates the curl thread dropping a pending request at web shutdown
        let moved = unsafe { crate::shim::AssertSend::new(options) };
        std::thread::spawn(move || drop(moved.into_inner())).join().unwrap();
        assert_eq!(std::rc::Rc::strong_count(&cache), strong);
        assert_eq!(std::rc::Rc::weak_count(&cache), weak, "the unrun closure's weak handle is leaked, never dropped off the session thread");
    }
}
