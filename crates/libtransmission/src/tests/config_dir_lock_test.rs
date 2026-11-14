use crate::*;
//@ upstream: tests/libtransmission/config-dir-lock-test.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <gtest/gtest.h>
// [no-equivalent: replaced library googletest]
//|
//| #include <libtransmission/config-dir-lock.h>
use crate::config_dir_lock::*;
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| namespace tr::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| using ConfigDirLockTest = libtransmission::test::SandboxedTest;
pub type ConfigDirLockTest = SandboxedTest;
//|
//| TEST_F(ConfigDirLockTest, locksAConfigDirNoOneElseIsUsing)
//| {
TEST_F!(ConfigDirLockTest, locksAConfigDirNoOneElseIsUsing, |this| {
//|     EXPECT_TRUE(tr_config_dir_lock{ sandboxDir() }.is_held());
    EXPECT_TRUE!(tr_config_dir_lock::new(&this.sandboxDir()).is_held());
//| }
});
//|
//| TEST_F(ConfigDirLockTest, doesNotLockAConfigDirAnotherLockHolds)
//| {
TEST_F!(ConfigDirLockTest, doesNotLockAConfigDirAnotherLockHolds, |this| {
//|     auto const held = tr_config_dir_lock{ sandboxDir() };
    let held = tr_config_dir_lock::new(&this.sandboxDir());
//|     ASSERT_TRUE(held.is_held());
    ASSERT_TRUE!(held.is_held());
//|
//|     EXPECT_EQ(tr_config_dir_lock::Status::Contended, tr_config_dir_lock{ sandboxDir() }.status());
    EXPECT_EQ!(tr_config_dir_lock__Status::Contended, tr_config_dir_lock::new(&this.sandboxDir()).status());
//|
//|     // A failed attempt closes the descriptor it opened.
//|     // Ask a second time to confirm that closing it left the lock `held` owns in place.
//|     EXPECT_FALSE(tr_config_dir_lock{ sandboxDir() }.is_held());
    EXPECT_FALSE!(tr_config_dir_lock::new(&this.sandboxDir()).is_held());
//| }
});
//|
//| TEST_F(ConfigDirLockTest, doesNotLockAConfigDirItCannotOpen)
//| {
TEST_F!(ConfigDirLockTest, doesNotLockAConfigDirItCannotOpen, |this| {
//|     EXPECT_EQ(tr_config_dir_lock::Status::Unavailable, tr_config_dir_lock{ sandboxDir() + "/missing" }.status());
    EXPECT_EQ!(tr_config_dir_lock__Status::Unavailable, tr_config_dir_lock::new(&[this.sandboxDir(), b"/missing".to_vec()].concat()).status());
//| }
});
//|
//| TEST_F(ConfigDirLockTest, releasesTheLockWhenDestroyed)
//| {
TEST_F!(ConfigDirLockTest, releasesTheLockWhenDestroyed, |this| {
//|     {
    {
//|         auto const held = tr_config_dir_lock{ sandboxDir() };
        let held = tr_config_dir_lock::new(&this.sandboxDir());
//|         ASSERT_TRUE(held.is_held());
        ASSERT_TRUE!(held.is_held());
//|     }
    }
//|
//|     EXPECT_TRUE(tr_config_dir_lock{ sandboxDir() }.is_held());
    EXPECT_TRUE!(tr_config_dir_lock::new(&this.sandboxDir()).is_held());
//| }
});
//|
//| TEST_F(ConfigDirLockTest, reportsWhetherAnotherProcessHoldsTheDir)
//| {
TEST_F!(ConfigDirLockTest, reportsWhetherAnotherProcessHoldsTheDir, |this| {
//|     EXPECT_FALSE(tr_configDirIsContended(sandboxDir()));
    EXPECT_FALSE!(tr_configDirIsContended(&this.sandboxDir()));
//|
//|     auto const held = tr_config_dir_lock{ sandboxDir() };
    let held = tr_config_dir_lock::new(&this.sandboxDir());
//|     ASSERT_TRUE(held.is_held());
    ASSERT_TRUE!(held.is_held());
//|
//|     EXPECT_TRUE(tr_configDirIsContended(sandboxDir()));
    EXPECT_TRUE!(tr_configDirIsContended(&this.sandboxDir()));
//| }
});
//|
//| // The probe takes the lock to ask and gives it straight back. Asking twice in a row
//| // therefore answers the same both times, and leaves the dir free for the next session.
//| TEST_F(ConfigDirLockTest, probingDoesNotKeepTheDir)
//| {
TEST_F!(ConfigDirLockTest, probingDoesNotKeepTheDir, |this| {
//|     EXPECT_FALSE(tr_configDirIsContended(sandboxDir()));
    EXPECT_FALSE!(tr_configDirIsContended(&this.sandboxDir()));
//|     EXPECT_FALSE(tr_configDirIsContended(sandboxDir()));
    EXPECT_FALSE!(tr_configDirIsContended(&this.sandboxDir()));
//|
//|     EXPECT_TRUE(tr_config_dir_lock{ sandboxDir() }.is_held());
    EXPECT_TRUE!(tr_config_dir_lock::new(&this.sandboxDir()).is_held());
//| }
});
//|
//| TEST_F(ConfigDirLockTest, oneLockedConfigDirDoesNotLockAnother)
//| {
TEST_F!(ConfigDirLockTest, oneLockedConfigDirDoesNotLockAnother, |this| {
//|     auto const other_dir = sandboxDir() + "/other";
    let other_dir = [this.sandboxDir(), b"/other".to_vec()].concat();
//|     ASSERT_TRUE(tr_sys_dir_create(other_dir, TR_SYS_DIR_CREATE_PARENTS, 0700));
    ASSERT_TRUE!(tr_sys_dir_create__2(&other_dir, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o700, None));
//|
//|     auto const held = tr_config_dir_lock{ sandboxDir() };
    let held = tr_config_dir_lock::new(&this.sandboxDir());
//|     ASSERT_TRUE(held.is_held());
    ASSERT_TRUE!(held.is_held());
//|
//|     EXPECT_TRUE(tr_config_dir_lock{ other_dir }.is_held());
    EXPECT_TRUE!(tr_config_dir_lock::new(&other_dir).is_held());
//| }
});
//|
//| } // namespace tr::test
// [no-equivalent: namespace flattened]
