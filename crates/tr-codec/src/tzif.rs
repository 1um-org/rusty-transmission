use crate::CodecError;
use crate::tzif_posix::{PosixTz, civil_from_days};

const WDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalDateTime {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub weekday: u8,
    pub gmtoff_secs: i32,
    pub is_dst: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalZone {
    transitions: Vec<(i64, u8)>,
    types: Vec<(i32, bool)>,
    posix: Option<PosixTz>,
}

struct Header {
    ver: u8,
    time: usize,
    types: usize,
    leap: usize,
    tail: usize,
}

impl LocalZone {
    pub fn utc() -> Self {
        Self {
            transitions: Vec::new(),
            types: vec![(0, false)],
            posix: None,
        }
    }

    pub fn from_tzif(bytes: &[u8]) -> Result<Self, CodecError> {
        let mut cur = bytes;
        let h1 = parse_header(&mut cur)?;
        if h1.ver == 0 {
            let (transitions, types) = parse_block(&mut cur, &h1, false)?;
            return Ok(Self {
                transitions,
                types,
                posix: None,
            });
        }
        let _ = take(&mut cur, block_len(&h1, 4, 8)?, "tzif v1 block")?;
        let h2 = parse_header(&mut cur)?;
        if !matches!(h2.ver, b'2' | b'3') {
            return Err(CodecError::Invalid(
                "tzif v2/v3 block has invalid version".into(),
            ));
        }
        let (transitions, types) = parse_block(&mut cur, &h2, true)?;
        Ok(Self {
            transitions,
            types,
            posix: parse_footer(cur)?,
        })
    }

    pub fn from_posix_tz(spec: &str) -> Result<Self, CodecError> {
        if spec.is_empty() || spec.starts_with(':') {
            return Err(CodecError::Invalid("invalid posix tz spec".into()));
        }
        Ok(Self {
            transitions: Vec::new(),
            types: Vec::new(),
            posix: Some(PosixTz::parse(spec)?),
        })
    }

    pub fn resolve(tz_env: Option<&str>, tzfile: Option<&[u8]>) -> Self {
        let from_file = || {
            tzfile
                .and_then(|b| Self::from_tzif(b).ok())
                .unwrap_or_else(Self::utc)
        };
        match tz_env {
            Some("") => Self::utc(),
            Some(s) if s.starts_with(':') => from_file(),
            Some(s) => Self::from_posix_tz(s).unwrap_or_else(|_| from_file()),
            None => from_file(),
        }
    }

    pub fn offset_at(&self, unix_secs: i64) -> (i32, bool) {
        let idx = self.transitions.partition_point(|&(at, _)| at <= unix_secs);
        if let Some(posix) = self
            .posix
            .as_ref()
            .filter(|_| idx == self.transitions.len())
        {
            return posix.offset_at(unix_secs);
        }
        idx.checked_sub(1)
            .and_then(|i| self.transitions.get(i))
            .and_then(|&(_, ti)| self.types.get(usize::from(ti)))
            .or_else(|| self.types.first())
            .copied()
            .unwrap_or((0, false))
    }

    pub fn local_parts(&self, unix_secs: i64) -> LocalDateTime {
        let (gmtoff_secs, is_dst) = self.offset_at(unix_secs);
        let local_secs = unix_secs.saturating_add(i64::from(gmtoff_secs));
        let days = local_secs.div_euclid(86_400);
        let secs = local_secs.rem_euclid(86_400) as u32;
        let (year, month, day, weekday) = civil_from_days(days);
        LocalDateTime {
            year,
            month,
            day,
            hour: (secs / 3600) as u8,
            minute: ((secs % 3600) / 60) as u8,
            second: (secs % 60) as u8,
            weekday,
            gmtoff_secs,
            is_dst,
        }
    }

    pub fn format_log_ts(&self, unix_secs: i64, millis: u16) -> String {
        let dt = self.local_parts(unix_secs);
        let ms = millis.min(999);
        let sign = if dt.gmtoff_secs >= 0 { '+' } else { '-' };
        let abs = dt.gmtoff_secs.unsigned_abs();
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{ms:03}{sign}{:02}{:02}",
            dt.year,
            dt.month,
            dt.day,
            dt.hour,
            dt.minute,
            dt.second,
            abs / 3600,
            (abs % 3600) / 60
        )
    }

    pub fn format_ctime(&self, unix_secs: i64) -> String {
        let dt = self.local_parts(unix_secs);
        let wday = WDAYS.get(usize::from(dt.weekday)).copied().unwrap_or("???");
        let mon = MONTHS
            .get(usize::from(dt.month.saturating_sub(1)))
            .copied()
            .unwrap_or("???");
        format!(
            "{wday} {mon} {:02} {:02}:{:02}:{:02} {:04}\n",
            dt.day, dt.hour, dt.minute, dt.second, dt.year
        )
    }
}

fn take<'a>(cur: &mut &'a [u8], n: usize, ctx: &'static str) -> Result<&'a [u8], CodecError> {
    let (head, tail) = cur.split_at_checked(n).ok_or(CodecError::Truncated(ctx))?;
    *cur = tail;
    Ok(head)
}

fn read_arr<const N: usize>(cur: &mut &[u8], ctx: &'static str) -> Result<[u8; N], CodecError> {
    take(cur, N, ctx)?
        .try_into()
        .map_err(|_| CodecError::Truncated(ctx))
}

fn read_usize(cur: &mut &[u8], ctx: &'static str) -> Result<usize, CodecError> {
    usize::try_from(u32::from_be_bytes(read_arr(cur, ctx)?))
        .map_err(|_| CodecError::TooLarge { max: usize::MAX })
}

fn parse_header(cur: &mut &[u8]) -> Result<Header, CodecError> {
    if take(cur, 4, "tzif magic")? != b"TZif" {
        return Err(CodecError::Invalid("invalid tzif magic".into()));
    }
    let [ver] = read_arr::<1>(cur, "tzif version")?;
    if !matches!(ver, 0 | b'2' | b'3') {
        return Err(CodecError::Invalid("unsupported tzif version".into()));
    }
    let _ = take(cur, 15, "tzif reserved")?;
    let (isut, isstd, leap) = (
        read_usize(cur, "isutcnt")?,
        read_usize(cur, "isstdcnt")?,
        read_usize(cur, "leapcnt")?,
    );
    let (time, types, chars) = (
        read_usize(cur, "timecnt")?,
        read_usize(cur, "typecnt")?,
        read_usize(cur, "charcnt")?,
    );
    if types == 0 {
        return Err(CodecError::Invalid("tzif typecnt must be >= 1".into()));
    }
    let tail = chars
        .checked_add(isstd)
        .and_then(|v| v.checked_add(isut))
        .ok_or(CodecError::TooLarge { max: usize::MAX })?;
    Ok(Header {
        ver,
        time,
        types,
        leap,
        tail,
    })
}

fn block_len(h: &Header, time_size: usize, leap_size: usize) -> Result<usize, CodecError> {
    let a = h.time.checked_mul(time_size + 1);
    let b = h.types.checked_mul(6);
    let c = h.leap.checked_mul(leap_size);
    a.and_then(|x| b.and_then(|y| x.checked_add(y)))
        .and_then(|x| c.and_then(|y| x.checked_add(y)))
        .and_then(|x| x.checked_add(h.tail))
        .ok_or(CodecError::TooLarge { max: usize::MAX })
}

type ParsedBlock = (Vec<(i64, u8)>, Vec<(i32, bool)>);

fn parse_block(cur: &mut &[u8], h: &Header, is_v2: bool) -> Result<ParsedBlock, CodecError> {
    let (time_size, leap_size) = if is_v2 { (8, 12) } else { (4, 8) };
    if cur.len() < block_len(h, time_size, leap_size)? {
        return Err(CodecError::Truncated("tzif data block"));
    }
    let time_bytes = take(cur, h.time * time_size, "tzif transition times")?;
    let type_bytes = take(cur, h.time, "tzif transition types")?;
    let mut transitions = Vec::with_capacity(h.time);
    for (chunk, &ti) in time_bytes.chunks_exact(time_size).zip(type_bytes.iter()) {
        if usize::from(ti) >= h.types {
            return Err(CodecError::Invalid("tzif type index out of range".into()));
        }
        let at = if let Ok(b8) = <[u8; 8]>::try_from(chunk) {
            i64::from_be_bytes(b8)
        } else {
            let b4: [u8; 4] = chunk
                .try_into()
                .map_err(|_| CodecError::Truncated("tzif time"))?;
            i64::from(i32::from_be_bytes(b4))
        };
        transitions.push((at, ti));
    }
    let mut types = Vec::with_capacity(h.types);
    for _ in 0..h.types {
        let gmtoff = i32::from_be_bytes(read_arr(cur, "tzif tt_utoff")?);
        let [is_dst, _] = read_arr::<2>(cur, "tzif ttinfo flags")?;
        if is_dst > 1 {
            return Err(CodecError::Invalid("tzif is_dst > 1".into()));
        }
        types.push((gmtoff, is_dst == 1));
    }
    let _ = take(cur, h.leap * leap_size + h.tail, "tzif trailing block")?;
    Ok((transitions, types))
}

fn parse_footer(cur: &[u8]) -> Result<Option<PosixTz>, CodecError> {
    if cur.is_empty() {
        return Ok(None);
    }
    let inner = cur
        .strip_prefix(b"\n")
        .and_then(|s| s.strip_suffix(b"\n"))
        .ok_or_else(|| CodecError::Invalid("invalid tzif footer".into()))?;
    if inner.is_empty() {
        return Ok(None);
    }
    let s = core::str::from_utf8(inner)
        .map_err(|_| CodecError::Invalid("non-utf8 tzif footer".into()))?;
    PosixTz::parse(s).map(Some)
}
