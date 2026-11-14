// Demo of the gtest shim contract (RULEBOOK 9): TEST, TEST_F, TEST_P, soft failure, ASSERT return.
use crate::*;
use std::sync::atomic::{AtomicUsize, Ordering};

TEST!(ShimDemo, plain, {
    EXPECT_TRUE!(1 + 1 == 2);
    EXPECT_EQ!(sv!("abc").len(), 3);
    EXPECT_STREQ!(c"x".as_ptr(), c"x".as_ptr());
});

// D-038: attributes are emitted on the generated #[test] fn. The body panics, so this test
// passes only because it is reported as ignored (plain `cargo test` shows "ignored").
TEST!(#[ignore] ShimDemo, DISABLED_ignored_is_generated, {
    panic!("an #[ignore]d shim test ran");
});

static SUITE_SETUPS: AtomicUsize = AtomicUsize::new(0);

pub struct DemoFixture {
    pub value: i32,
}

impl Fixture for DemoFixture {
    fn __new() -> Self {
        DemoFixture { value: 0 }
    }
    fn SetUpTestSuite() {
        SUITE_SETUPS.fetch_add(1, Ordering::SeqCst);
    }
    fn SetUp(&mut self) {
        self.value = 41;
    }
    fn TearDown(&mut self) {
        self.value = -1;
    }
}

TEST_F!(DemoFixture, sees_setup, |this| {
    EXPECT_EQ!(this.value, 41);
    this.value += 1;
    EXPECT_EQ!(this.value, 42);
    EXPECT_EQ!(SUITE_SETUPS.load(Ordering::SeqCst), 1);
});

TEST_F!(DemoFixture, second_test_same_suite_setup, |this| {
    EXPECT_EQ!(this.value, 41);
    EXPECT_EQ!(SUITE_SETUPS.load(Ordering::SeqCst), 1);
});

pub struct ParamFixture {
    param: usize,
}

impl Fixture for ParamFixture {
    fn __new() -> Self {
        ParamFixture { param: 0 }
    }
}

impl WithParam<usize> for ParamFixture {
    fn GetParam(&self) -> &usize {
        &self.param
    }
    fn set_param(&mut self, p: usize) {
        self.param = p;
    }
}

TEST_P!(ParamFixture, doubles, |this| {
    EXPECT_EQ!(*this.GetParam() * 2, *this.GetParam() + *this.GetParam());
    EXPECT_LT!(*this.GetParam(), 1000);
});

TEST_P!(ParamFixture, nonzero_or_zero, |this| {
    EXPECT_GE!(*this.GetParam(), 0);
});

INSTANTIATE_TEST_SUITE_P!(
    Sizes,
    ParamFixture,
    [doubles, nonzero_or_zero],
    [0usize, 7, 32, 100]
);

#[should_panic(expected = "2 failure(s)")]
#[test]
fn ShimDemo_soft_failure_detected_and_run_continues() {
    run_test("ShimDemo", "soft", || {
        EXPECT_EQ!(1, 2);
        EXPECT_TRUE!(false);
    });
}

TEST!(ShimDemo, assert_returns_early, {
    let reached = std::cell::Cell::new(false);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run_test("ShimDemo", "inner_assert", || {
            ASSERT_EQ!(1, 2);
            reached.set(true);
        })
    }));
    EXPECT_TRUE!(r.is_err());
    EXPECT_FALSE!(reached.get());
});

TEST!(ShimDemo, macro_from_later_module_is_visible, {
    // macro_probe_a is declared before macro_probe_b, which defines PROBE_MACRO
    EXPECT_EQ!(crate::macro_probe_a::probe_a_value(), 6);
    EXPECT_EQ!(PROBE_MACRO!(4), 8);
});
