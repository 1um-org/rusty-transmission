use std::collections::BTreeMap;

use crate::bandwidth::{
    AltSpeedChange, AltSpeedReason, AltSpeedSettings, AltSpeeds, Direction, Limits,
};
use crate::seams::{ClockMode, EnvMode, ManualClock};

const SUNDAY: i64 = 1_672_531_200;

fn alt_fixture(tz: &str, unix_time: i64) -> (AltSpeeds, ManualClock, ClockMode) {
    let env = EnvMode::Fixed(BTreeMap::from([("TZ".into(), tz.into())]));
    let clock = ManualClock::new(unix_time * 1000);
    (
        AltSpeeds::from_env(&env),
        clock.clone(),
        ClockMode::Manual(clock),
    )
}

#[test]
fn alt_defaults_and_user_activation_match_upstream() {
    let (mut alt, _, clock) = alt_fixture("UTC0", SUNDAY);
    assert_eq!(alt.settings(), AltSpeedSettings::default());
    assert!(!alt.is_active());
    assert_eq!(
        alt.active_limit(Direction::Download, Limits::default()),
        None
    );
    assert_eq!(
        alt.set_active(true, &clock),
        Some(AltSpeedChange {
            is_active: true,
            reason: AltSpeedReason::User,
            unix_time: SUNDAY
        })
    );
    assert_eq!(alt.set_active(true, &clock), None);
    alt.set_speed_limits(77, 100);
    assert_eq!(
        alt.active_limit(Direction::Download, Limits::default()),
        Some(77_000)
    );
    assert_eq!(
        alt.active_limit(Direction::Upload, Limits::default()),
        Some(100_000)
    );
}

#[test]
fn alt_schedule_switches_at_exact_local_minute_boundaries() {
    let (mut alt, manual, clock) = alt_fixture("EST5", SUNDAY + 5 * 3600);
    assert_eq!(alt.set_start_minute(60, &clock), None);
    assert_eq!(alt.set_end_minute(120, &clock), None);
    assert_eq!(alt.set_weekdays(127, &clock), None);
    assert_eq!(alt.set_scheduler_enabled(true, &clock), None);
    for (minute, expected) in [
        (59, None),
        (60, Some(true)),
        (119, None),
        (120, Some(false)),
    ] {
        let unix_time = SUNDAY + 5 * 3600 + minute * 60;
        manual.set_millis(unix_time * 1000);
        assert_eq!(
            alt.check_scheduler(&clock),
            expected.map(|is_active| AltSpeedChange {
                is_active,
                reason: AltSpeedReason::Scheduler,
                unix_time
            })
        );
    }
}

#[test]
fn alt_schedule_wraps_days_respects_manual_override_and_clamps_extremes() {
    let (mut alt, manual, clock) = alt_fixture("UTC0", SUNDAY);
    let saturday = 1 << 6;
    let settings = AltSpeedSettings {
        scheduler_enabled: true,
        weekdays: saturday,
        minute_begin: 1439,
        minute_end: 1,
        ..Default::default()
    };
    let changes = alt.load(settings, &clock);
    assert!(matches!(
        changes.as_slice(),
        [
            AltSpeedChange {
                is_active: true,
                reason: AltSpeedReason::Scheduler,
                ..
            },
            AltSpeedChange {
                is_active: true,
                reason: AltSpeedReason::LoadSettings,
                ..
            },
        ]
    ));
    assert!(alt.is_active_minute(SUNDAY - 60));
    assert!(alt.is_active_minute(SUNDAY + 59));
    assert!(!alt.is_active_minute(SUNDAY + 60));
    assert!(alt.set_active(false, &clock).is_some());
    assert_eq!(alt.check_scheduler(&clock), None);
    assert!(alt.set_weekdays(saturday, &clock).is_some());

    assert_eq!(
        alt.set_end_minute(i64::MIN, &clock)
            .map(|change| change.is_active),
        Some(false)
    );
    assert_eq!(alt.settings().minute_end, 0);
    assert!(alt.is_active_minute(SUNDAY - 1));
    assert!(!alt.is_active_minute(SUNDAY));
    alt.set_start_minute(i64::MAX, &clock);
    assert_eq!(alt.settings().minute_begin, 1440);
    assert!(!alt.is_active_minute(SUNDAY - 1));

    alt.set_end_minute(1440, &clock);
    assert!(alt.is_active_minute(SUNDAY));
    assert!(alt.is_active_minute(SUNDAY + 86_399));
    assert!(!alt.is_active_minute(SUNDAY + 86_400));
    manual.set_millis((SUNDAY + 86_400) * 1000);
    assert_eq!(
        alt.check_scheduler(&clock).map(|change| change.is_active),
        Some(false)
    );
}
