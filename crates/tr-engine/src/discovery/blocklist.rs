//! Reloadable blocklist with bounded decompression and ordered IP lookup.

use std::cmp::Ordering;
use std::net::{IpAddr, Ipv4Addr};

pub use tr_codec::blocklist::Range as IpRange;
use tr_codec::blocklist::{
    BIN_V3_PREFIX, compact_ranges, decode_v3_record, encode_v3, lookup, merge_ranges,
    parse_text_line_bytes, v3_chunks,
};
use tr_codec::gzip::{MAX_BLOCKLIST_BODY, decode_blocklist};
use tr_codec::{CodecError, IpAddr as CodecIp};

use crate::error::EngineError;

const MIN_MERGE_CHUNK: usize = 65_536;
const MAX_MERGE_SLACK: usize = 524_288;
pub const MAX_BLOCKLIST_RANGES: usize = 2_000_000;

/// A single-owner snapshot. An invalid reload leaves the prior snapshot intact.
#[derive(Debug, Default, Clone)]
pub struct Blocklist {
    enabled: bool,
    ranges: Vec<IpRange>,
    v6_start: usize,
    v6_has_mapped: bool,
    pub(super) counters: super::blocklist_telemetry::BlocklistCounters,
}

impl Blocklist {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            ..Self::default()
        }
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }
    /// Accepts plaintext, v3 binary, or their gzip-wrapped forms.
    pub fn reload(&mut self, bytes: &[u8]) -> Result<usize, EngineError> {
        self.reload_with_cap(bytes, MAX_BLOCKLIST_RANGES)
    }
    fn reload_with_cap(&mut self, bytes: &[u8], max_ranges: usize) -> Result<usize, EngineError> {
        let mut builder = BlocklistBuilder::new(max_ranges);
        builder.push_bytes(bytes)?;
        *self = builder.finish(self.enabled)?;
        Ok(self.ranges.len())
    }
    pub fn ranges(&self) -> &[IpRange] {
        &self.ranges
    }
    /// Allocated backing bytes for the IP range vector.
    pub fn memory_bytes(&self) -> u64 {
        u64::try_from(
            self.ranges
                .capacity()
                .saturating_mul(std::mem::size_of::<IpRange>()),
        )
        .unwrap_or(u64::MAX)
    }
    pub fn try_from_codec_ranges(
        enabled: bool,
        ranges: impl IntoIterator<Item = IpRange>,
    ) -> Result<Self, EngineError> {
        let merged = merge_bounded(&mut ranges.into_iter(), MAX_BLOCKLIST_RANGES)?;
        Ok(Self::new(enabled).installed(merged))
    }
    fn installed(mut self, ranges: Vec<IpRange>) -> Self {
        let v6_start = ranges.partition_point(|r| matches!(r.first, CodecIp::V4(_)));
        self.v6_has_mapped = v6_has_mapped(ranges.get(v6_start..).unwrap_or_default());
        (self.v6_start, self.ranges) = (v6_start, ranges);
        self
    }
    pub fn encode_v3(&self) -> Vec<u8> {
        encode_v3(&self.ranges)
    }
    pub fn is_blocked(&self, ip: IpAddr) -> bool {
        if !self.enabled {
            return false;
        }
        let v4 = self.ranges.get(..self.v6_start).unwrap_or_default();
        let v6 = self.ranges.get(self.v6_start..).unwrap_or_default();
        match ip {
            IpAddr::V4(a) => {
                (!v4.is_empty() && lookup_v4(v4, a.octets()))
                    || (self.v6_has_mapped && lookup(v6, CodecIp::V6(a.to_ipv6_mapped().octets())))
            }
            IpAddr::V6(a) => {
                (!v6.is_empty() && lookup(v6, CodecIp::V6(a.octets())))
                    || (!v4.is_empty()
                        && a.to_ipv4_mapped()
                            .is_some_and(|m| lookup_v4(v4, m.octets())))
            }
        }
    }
}

pub(crate) struct BlocklistBuilder {
    merged: Vec<IpRange>,
    max_ranges: usize,
    next_merge: usize,
}

impl BlocklistBuilder {
    pub(crate) fn new(max_ranges: usize) -> Self {
        Self {
            merged: Vec::new(),
            max_ranges,
            next_merge: MIN_MERGE_CHUNK,
        }
    }
    pub(crate) fn push_bytes(&mut self, bytes: &[u8]) -> Result<(), EngineError> {
        if bytes.starts_with(&[0x1f, 0x8b]) {
            match decode_blocklist(bytes) {
                Ok(body) => return self.push_body(body.as_slice()).map_err(Into::into),
                Err(CodecError::Invalid(_)) => {}
                Err(error) => return Err(error.into()),
            }
        }
        self.push_body(bytes).map_err(Into::into)
    }
    pub(crate) fn finish(self, enabled: bool) -> Result<Blocklist, EngineError> {
        Ok(Blocklist::new(enabled).installed(self.finish_ranges()?))
    }
    fn check_cap(&self) -> Result<(), CodecError> {
        let max = self.max_ranges;
        (self.merged.len() <= max)
            .then_some(())
            .ok_or(CodecError::TooLarge { max })
    }
    fn push_range(&mut self, range: IpRange) -> Result<(), CodecError> {
        self.merged.push(range);
        if self.merged.len() >= self.next_merge {
            compact_ranges(&mut self.merged);
            self.check_cap()?;
            let slack = self.merged.len().clamp(MIN_MERGE_CHUNK, MAX_MERGE_SLACK);
            self.next_merge = self.merged.len().saturating_add(slack);
        }
        Ok(())
    }
    fn push_body(&mut self, body: &[u8]) -> Result<(), CodecError> {
        let max = MAX_BLOCKLIST_BODY;
        if body.len() > max {
            return Err(CodecError::TooLarge { max });
        }
        let inv = |msg: &str| CodecError::Invalid(msg.into());
        if body.starts_with(BIN_V3_PREFIX) {
            let chunks = v3_chunks(body)?;
            for c in chunks {
                if !same_family(&decode_v3_record(c)?) {
                    return Err(inv("mixed address families in blocklist range"));
                }
            }
            return chunks
                .iter()
                .try_for_each(|c| self.push_range(decode_v3_record(c)?));
        }
        let text = body.strip_prefix(b"\xef\xbb\xbf").unwrap_or(body);
        let (mut parsed, mut dropped) = (0usize, 0usize);
        for line in text.split(|&b| b == b'\n').map(<[u8]>::trim_ascii) {
            if !line.is_empty() && !line.starts_with(b"#") {
                match parse_text_line_bytes(line) {
                    Some(r) => {
                        parsed += 1;
                        self.push_range(r)?;
                    }
                    None => dropped += 1,
                }
            }
        }
        if dropped > 0 {
            log::warn!("Blocklist skipped {dropped} unparseable line(s)");
        }
        if parsed == 0 {
            return Err(inv("blocklist contains no valid rules"));
        }
        Ok(())
    }
    fn finish_ranges(mut self) -> Result<Vec<IpRange>, CodecError> {
        merge_ranges(&mut self.merged);
        self.check_cap()?;
        Ok(self.merged)
    }
}

fn lookup_v4(ranges: &[IpRange], target: [u8; 4]) -> bool {
    ranges
        .binary_search_by(|r| match (r.first, r.second) {
            (CodecIp::V4(_), CodecIp::V4(hi)) if hi < target => Ordering::Less,
            (CodecIp::V4(lo), _) if target < lo => Ordering::Greater,
            (CodecIp::V4(_), CodecIp::V4(_)) => Ordering::Equal,
            _ => Ordering::Greater,
        })
        .is_ok()
}
fn v6_has_mapped(v6: &[IpRange]) -> bool {
    let lo = CodecIp::V6(Ipv4Addr::UNSPECIFIED.to_ipv6_mapped().octets());
    let hi = CodecIp::V6(Ipv4Addr::BROADCAST.to_ipv6_mapped().octets());
    v6.get(v6.partition_point(|r| r.second < lo))
        .is_some_and(|r| r.first <= hi)
}
fn same_family(r: &IpRange) -> bool {
    matches!(
        (r.first, r.second),
        (CodecIp::V4(_), CodecIp::V4(_)) | (CodecIp::V6(_), CodecIp::V6(_))
    )
}
fn merge_bounded(
    ranges: &mut dyn Iterator<Item = IpRange>,
    cap: usize,
) -> Result<Vec<IpRange>, CodecError> {
    let mut b = BlocklistBuilder::new(cap);
    ranges
        .filter(same_family)
        .try_for_each(|r| b.push_range(r))?;
    b.finish_ranges()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv6Addr;
    type TestResult = Result<(), Box<dyn std::error::Error>>;
    fn range(first: CodecIp, second: CodecIp) -> IpRange {
        IpRange { first, second }
    }
    fn v4(a: [u8; 4], b: [u8; 4]) -> IpRange {
        range(CodecIp::V4(a), CodecIp::V4(b))
    }
    fn v6(lo: u16, hi: u16) -> IpRange {
        let mk = |n| CodecIp::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, n).octets());
        range(mk(lo), mk(hi))
    }
    fn hit(list: &Blocklist, ip: &str) -> Result<bool, std::net::AddrParseError> {
        Ok(list.is_blocked(ip.parse()?))
    }

    #[test]
    fn mapped_v6_matches_v4_rule_and_back() -> TestResult {
        let [mut list, mut mapped, mut wide] = std::array::from_fn(|_| Blocklist::new(true));
        list.reload(b"bad:10.1.2.3-10.1.2.3\n")?;
        assert!((list.v6_start, list.ranges().len(), list.v6_has_mapped) == (1, 1, false));
        assert!(hit(&list, "10.1.2.3")? && !hit(&list, "10.1.2.4")?);
        assert!(hit(&list, "::ffff:10.1.2.3")? && !hit(&list, "::ffff:10.1.2.4")?);
        mapped.reload(b"bad:::ffff:10.9.9.9-::ffff:10.9.9.9\n")?;
        assert!((mapped.v6_start, mapped.v6_has_mapped) == (0, true) && hit(&mapped, "10.9.9.9")?);
        wide.reload(b"all:::-ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff\n")?;
        assert!(wide.v6_has_mapped && hit(&wide, "198.51.100.1")?);
        Ok(())
    }

    #[test]
    fn try_from_codec_ranges_merges_v4_and_v6_preserves_enabled() -> TestResult {
        let v4_a = v4([10, 0, 0, 1], [10, 0, 0, 10]);
        let v4_b = v4([10, 0, 0, 5], [10, 0, 0, 20]);
        let (v6_a, v6_b) = (v6(1, 0x10), v6(0x08, 0x20));
        let mix = range(
            CodecIp::V4([1; 4]),
            CodecIp::V6(Ipv6Addr::LOCALHOST.octets()),
        );
        let en = Blocklist::try_from_codec_ranges(true, [v6_b, v4_b, mix, v6_a, v4_a])?;
        assert!(en.is_enabled() && !en.v6_has_mapped && (en.ranges().len(), en.v6_start) == (2, 1));
        assert!(hit(&en, "10.0.0.15")? && hit(&en, "2001:db8::18")?);
        assert!(!hit(&en, "2001:db8::21")? && !hit(&en, "1.1.1.1")?);
        let dis = Blocklist::try_from_codec_ranges(false, [v4_a, v6_a])?;
        assert!(!dis.is_enabled() && (dis.ranges().len(), dis.v6_start) == (2, 1));
        assert!(!hit(&dis, "10.0.0.5")? && !hit(&dis, "2001:db8::5")?);
        let mut reloaded = Blocklist::new(true);
        assert_eq!(reloaded.reload(&en.encode_v3())?, 2);
        assert!(reloaded.v6_start == 1 && hit(&reloaded, "2001:db8::18")?);
        Ok(())
    }

    #[test]
    fn reload_over_cap_rejects_and_preserves_prior_snapshot() -> TestResult {
        assert_eq!(MAX_BLOCKLIST_RANGES, 2_000_000);
        let (a, b) = (v4([10, 0, 0, 1], [10, 0, 0, 10]), v6(1, 9));
        let dups = (0..70_000u32).map(|i| if i.is_multiple_of(2) { a } else { b });
        let collapsed = Blocklist::try_from_codec_ranges(true, dups)?;
        assert_eq!((collapsed.ranges().len(), collapsed.v6_start), (2, 1));
        let mut list = Blocklist::new(true);
        list.reload(b"keep:10.0.0.1-10.0.0.2\n")?;
        let over = b"a:10.1.0.1-10.1.0.1\nb:10.1.0.3-10.1.0.3\nc:10.1.0.5-10.1.0.5\n";
        let err = list.reload_with_cap(over, 2);
        assert!(matches!(
            err,
            Err(EngineError::Codec(CodecError::TooLarge { max: 2 }))
        ));
        assert!(list.ranges().len() == 1 && hit(&list, "10.0.0.1")? && !hit(&list, "10.1.0.1")?);
        let mut big = (0..70_000u32).map(|i| v4((i * 2).to_be_bytes(), (i * 2).to_be_bytes()));
        assert!(merge_bounded(&mut big, 100) == Err(CodecError::TooLarge { max: 100 }));
        Ok(())
    }

    #[test]
    fn reload_accepts_latin1_peerguardian_and_skips_bad_lines() -> TestResult {
        let mut list = Blocklist::new(true);
        let raw = b"# comment\nCaf\xe9:10.20.30.1-10.20.30.2\nbad line\n";
        assert_eq!(list.reload(raw)?, 1);
        assert!(hit(&list, "10.20.30.1")? && !hit(&list, "10.20.30.3")?);
        Ok(())
    }
}
