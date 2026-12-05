use super::ByteRange;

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
