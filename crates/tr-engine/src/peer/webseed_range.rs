use super::{ByteRange, EngineError, WebseedFileSpan, invalid};

pub(super) fn matches_range(value: Option<&str>, range: ByteRange) -> bool {
    let parsed = value
        .and_then(|value| value.strip_prefix("bytes ")?.split_once('/'))
        .and_then(|(span, total)| span.split_once('-').map(|(start, end)| (start, end, total)));
    let Some((start, end, total)) = parsed else {
        return false;
    };
    start.parse::<u64>() == Ok(range.start)
        && end.parse::<u64>() == Ok(range.end_inclusive)
        && (total == "*"
            || total
                .parse::<u64>()
                .is_ok_and(|len| len > range.end_inclusive))
}

pub(super) fn resolve_span(
    spans: &[WebseedFileSpan],
    off: u64,
    end: u64,
) -> Result<(&str, u64, u32, bool), EngineError> {
    let idx = spans.partition_point(|s| s.end <= off);
    let span = spans
        .get(idx)
        .filter(|s| s.begin <= off && off < s.end)
        .ok_or_else(|| invalid("webseed block has no file"))?;
    let len = u32::try_from(end.min(span.end) - off)
        .map_err(|_| invalid("webseed span length overflow"))?;
    Ok((span.path.as_str(), off - span.begin, len, span.is_pad))
}
