// BUG-16b regression tests (not translated from upstream; no line format, no ledger row): SESSION-B5, SESSION-B7, UB-session-551.
use super::test_fixtures::*;
use crate::log::*;
use crate::quark::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::transmission::*;
use crate::variant::*;
use crate::*;

// [UB-session-551] The early `message-level` read must accept every level, not only 0 and 1 (the bool accessor did).
TEST_F!(SessionTest, bug16bEarlyLogLevelAcceptsAllLevels, |this| {
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-69] log level is process-global
    let saved = tr_logGetLevel();
    for level in [5i64, 4, 3, 2, 1, 0] {
        tr_logSetLevel(TR_LOG_ERROR);
        let mut map = tr_variant__Map::new__2(1usize);
        map.try_emplace(TR_KEY_message_level, level);
        apply_early_log_level(&map);
        EXPECT_EQ!(level as u8, tr_logGetLevel().0);
    }
    tr_logSetLevel(saved);
});

// [UB-session-551] Session init with message-level 5 (trace) gives log level 5 (initImpl, SESSION-B7 handoff included).
TEST_F!(SessionTest, bug16bInitWithMessageLevel5, |this| {
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-69] log level is process-global
    let saved = tr_logGetLevel();
    let mut settings = tr_sessionGetDefaultSettings();
    let settings_map = settings.get_if::<tr_variant__Map>();
    ASSERT_TRUE!(settings_map.is_some());
    settings_map
        .unwrap()
        .insert_or_assign(TR_KEY_message_level, 5i64);
    tr_logSetLevel(TR_LOG_ERROR);
    let session = tr_sessionInit(&this.base.sandboxDir(), false, &settings);
    EXPECT_EQ!(5u8, tr_logGetLevel().0);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionClose(session, 15) };
    tr_logSetLevel(saved);
});

// [SESSION-B5] The DHT mediator reads the torrent list through `&self` and is empty for a session without torrents; the
// default trackers and settings entry points keep working through the raw-receiver form.
TEST_F!(SessionTest, bug16bDhtMediatorAndRawReceivers, |this| {
    let med = tr_session__DhtMediator::new(this.session_);
    EXPECT_TRUE!(med.torrents_allowing_dht().is_empty());
    // SAFETY: session_ is the live session of the fixture; the call is made from the test thread like the existing setDefaultTrackers tests.
    unsafe {
        tr_session::setDefaultTrackers__raw(
            this.session_,
            b"udp://tracker.bug16b.example:80/announce",
        )
    };
    // SAFETY: as above.
    let s = unsafe { &*this.session_ };
    EXPECT_EQ!(
        b"udp://tracker.bug16b.example:80/announce".to_vec(),
        s.settings_.default_trackers_str
    );
});
