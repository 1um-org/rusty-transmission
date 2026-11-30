use crate::CodecError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PosixTz {
    std_gmtoff: i32,
    dst: Option<(i32, TransitionRule, TransitionRule)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TransitionRule {
    kind: RuleKind,
    time_secs: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum RuleKind {
    JulianNoLeap(u16),
    ZeroBased(u16),
    MonthWeekDay(u8, u8, u8),
}

fn inv(msg: &'static str) -> CodecError {
    CodecError::Invalid(msg.into())
}

impl PosixTz {
    pub fn parse(spec: &str) -> Result<Self, CodecError> {
        let mut s = spec.as_bytes();
        take_name(&mut s)?;
        let std_gmtoff = -take_hms(&mut s, 24)?;
        if s.is_empty() {
            return Ok(Self {
                std_gmtoff,
                dst: None,
            });
        }
        take_name(&mut s)?;
        let dst_gmtoff = if s.first() == Some(&b',') {
            std_gmtoff + 3600
        } else {
            -take_hms(&mut s, 24)?
        };
        s = s
            .strip_prefix(b",")
            .ok_or_else(|| inv("missing dst start rule"))?;
        let start = take_rule(&mut s)?;
        s = s
            .strip_prefix(b",")
            .ok_or_else(|| inv("missing dst end rule"))?;
        let end = take_rule(&mut s)?;
        if !s.is_empty() {
            return Err(inv("trailing bytes in posix tz"));
        }
        Ok(Self {
            std_gmtoff,
            dst: Some((dst_gmtoff, start, end)),
        })
    }

    pub fn offset_at(&self, unix_secs: i64) -> (i32, bool) {
        let Some((dst_gmtoff, start, end)) = &self.dst else {
            return (self.std_gmtoff, false);
        };
        let approx_days = unix_secs
            .saturating_add(i64::from(self.std_gmtoff))
            .div_euclid(86_400);
        let (year, _, _, _) = civil_from_days(approx_days);
        let northern = start.utc_secs(year, self.std_gmtoff) <= end.utc_secs(year, *dst_gmtoff);
        let is_dst = (-1..=1).any(|dy| {
            let Some(ys) = year.checked_add(dy) else {
                return false;
            };
            let Some(ye) = (if northern {
                Some(ys)
            } else {
                ys.checked_add(1)
            }) else {
                return false;
            };
            let (s, e) = (
                start.utc_secs(ys, self.std_gmtoff),
                end.utc_secs(ye, *dst_gmtoff),
            );
            unix_secs >= s && unix_secs < e
        });
        if is_dst {
            (*dst_gmtoff, true)
        } else {
            (self.std_gmtoff, false)
        }
    }
}

impl TransitionRule {
    fn utc_secs(&self, year: i32, local_gmtoff: i32) -> i64 {
        let day = match self.kind {
            RuleKind::JulianNoLeap(n) => {
                let doy = if is_leap(year) && n >= 60 {
                    n
                } else {
                    n.saturating_sub(1)
                };
                days_from_civil(year, 1, 1) + i64::from(doy)
            }
            RuleKind::ZeroBased(n) => days_from_civil(year, 1, 1) + i64::from(n),
            RuleKind::MonthWeekDay(month, week, weekday) => {
                let first = days_from_civil(year, month, 1);
                let first_wday = ((first.rem_euclid(7) + 4) % 7) as u8;
                let months = [31u8, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
                let dim = if month == 2 && is_leap(year) {
                    29
                } else {
                    months
                        .get(usize::from(month.saturating_sub(1)))
                        .copied()
                        .unwrap_or(30)
                };
                let mut mday = 1 + (weekday + 7 - first_wday) % 7 + (week - 1) * 7;
                if mday > dim {
                    mday = mday.saturating_sub(7);
                }
                days_from_civil(year, month, mday)
            }
        };
        day.saturating_mul(86_400)
            .saturating_add(self.time_secs)
            .saturating_sub(i64::from(local_gmtoff))
    }
}

fn take_name(s: &mut &[u8]) -> Result<(), CodecError> {
    if let Some(after_lt) = s.strip_prefix(b"<") {
        let end = after_lt
            .iter()
            .position(|&b| b == b'>')
            .ok_or_else(|| inv("unclosed '<'"))?;
        let (name, rest) = after_lt
            .split_at_checked(end)
            .ok_or_else(|| inv("bad tz name"))?;
        let ok = !name.is_empty()
            && name
                .iter()
                .all(|&b| b.is_ascii_alphanumeric() || b == b'+' || b == b'-');
        if !ok {
            return Err(inv("invalid quoted tz name"));
        }
        *s = rest.get(1..).ok_or_else(|| inv("missing '>'"))?;
        return Ok(());
    }
    let len = s.iter().take_while(|b| b.is_ascii_alphabetic()).count();
    if len == 0 {
        return Err(inv("missing tz name"));
    }
    *s = s.get(len..).ok_or_else(|| inv("bad tz name"))?;
    Ok(())
}

fn take_uint(s: &mut &[u8], max_val: u32) -> Result<u32, CodecError> {
    let len = s.iter().take_while(|b| b.is_ascii_digit()).count();
    if len == 0 {
        return Err(inv("expected integer"));
    }
    let (digits, rest) = s.split_at_checked(len).ok_or_else(|| inv("int bounds"))?;
    let val = digits
        .iter()
        .try_fold(0u32, |v, &b| {
            let d = u32::from(b.saturating_sub(b'0'));
            v.checked_mul(10)?.checked_add(d).filter(|&x| x <= max_val)
        })
        .ok_or_else(|| inv("integer out of range"))?;
    *s = rest;
    Ok(val)
}

fn take_hms(s: &mut &[u8], max_hours: u32) -> Result<i32, CodecError> {
    let neg = if let Some(r) = s.strip_prefix(b"-") {
        *s = r;
        true
    } else {
        if let Some(r) = s.strip_prefix(b"+") {
            *s = r;
        }
        false
    };
    let hh = take_uint(s, max_hours)?;
    let (mm, ss) = if let Some(r) = s.strip_prefix(b":") {
        *s = r;
        let m = take_uint(s, 59)?;
        let sec = if let Some(r2) = s.strip_prefix(b":") {
            *s = r2;
            take_uint(s, 59)?
        } else {
            0
        };
        (m, sec)
    } else {
        (0, 0)
    };
    let total = i32::try_from(hh * 3600 + mm * 60 + ss).map_err(|_| inv("offset overflow"))?;
    Ok(if neg { -total } else { total })
}

fn take_rule(s: &mut &[u8]) -> Result<TransitionRule, CodecError> {
    let kind = if let Some(r) = s.strip_prefix(b"M") {
        *s = r;
        let month = take_uint(s, 12)? as u8;
        *s = s.strip_prefix(b".").ok_or_else(|| inv("invalid M rule"))?;
        let week = take_uint(s, 5)? as u8;
        *s = s.strip_prefix(b".").ok_or_else(|| inv("invalid M rule"))?;
        if month == 0 || week == 0 {
            return Err(inv("M rule month/week out of range"));
        }
        RuleKind::MonthWeekDay(month, week, take_uint(s, 6)? as u8)
    } else if let Some(r) = s.strip_prefix(b"J") {
        *s = r;
        let jday = take_uint(s, 365)? as u16;
        if jday == 0 {
            return Err(inv("J0 out of range"));
        }
        RuleKind::JulianNoLeap(jday)
    } else {
        RuleKind::ZeroBased(take_uint(s, 365)? as u16)
    };
    let time_secs = if let Some(r) = s.strip_prefix(b"/") {
        *s = r;
        i64::from(take_hms(s, 167)?)
    } else {
        7200
    };
    Ok(TransitionRule { kind, time_secs })
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub(crate) fn civil_from_days(days: i64) -> (i32, u8, u8, u8) {
    let z = days.saturating_add(719_468);
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    let wday = ((days.rem_euclid(7) + 4) % 7) as u8;
    (
        year.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32,
        m as u8,
        d as u8,
        wday,
    )
}

pub(crate) fn days_from_civil(year: i32, month: u8, day: u8) -> i64 {
    let y = i64::from(year) - i64::from(month <= 2);
    let m = i64::from(month);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
