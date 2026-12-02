#![no_main]
#![forbid(unsafe_code)]

use arbitrary::{Arbitrary, Unstructured};
use libfuzzer_sys::fuzz_target;
use tr_codec::blocklist::{
    encode_v3, lookup, merge_ranges, parse_text, parse_text_line, parse_v3, Range, BIN_V3_PREFIX,
    BIN_V3_RECORD_LEN,
};
use tr_codec::{gzip, CodecError, IpAddr};

#[derive(Arbitrary)]
struct Sample {
    low: u8,
    high: u8,
    probe: u8,
    prefix: u8,
    second_prefix: u8,
}

fuzz_target!(|bytes: &[u8]| {
    check_raw(bytes);
    let Ok(input) = Sample::arbitrary(&mut Unstructured::new(bytes)) else {
        return;
    };
    let ipv4 = Range {
        first: v4(input.low.min(input.high)),
        second: v4(input.low.max(input.high)),
    };
    let guardian = format!("fixture:{}-{}", v4(input.high), v4(input.low));
    let dat = format!("{} - {} , 000 , fixture", ipv4.first, ipv4.second);
    require(parse_text_line(&guardian) == Some(ipv4));
    require(parse_text_line(&dat) == Some(ipv4));

    let (cidr4, prefix4) = cidr(v4, input.low, input.prefix);
    let (cidr6, prefix6) = cidr(v6, input.high, input.second_prefix);
    let text = format!(
        "{guardian}\n{dat}\n{}/{}\n{}/{}\n",
        cidr4.first,
        24 + prefix4,
        cidr6.first,
        120 + prefix6
    );
    let original = [ipv4, cidr6, cidr4, ipv4];
    let mut ranges = original.to_vec();
    merge_ranges(&mut ranges);
    require(parse_text(&text) == ranges);
    let mut twice = ranges.clone();
    merge_ranges(&mut twice);
    require(twice == ranges);

    for addr in [
        v4(input.probe),
        v6(input.probe),
        cidr4.first,
        cidr4.second,
        cidr6.first,
        cidr6.second,
    ] {
        require(
            lookup(&ranges, addr) == original.iter().any(|r| r.first <= addr && addr <= r.second),
        );
    }
    check_binary(&original);
    check_binary(&ranges);
});

fn cidr(addr: fn(u8) -> IpAddr, octet: u8, width: u8) -> (Range, u8) {
    let width = width % 9;
    let host_mask = (u8::MAX as u16 >> width) as u8;
    let range = Range {
        first: addr(octet & !host_mask),
        second: addr(octet | host_mask),
    };
    (range, width)
}

fn v4(last: u8) -> IpAddr {
    IpAddr::V4([192, 0, 2, last])
}

fn v6(last: u8) -> IpAddr {
    IpAddr::V6((0x2001_0db8_u128 << 96 | u128::from(last)).to_be_bytes())
}

fn check_binary(ranges: &[Range]) {
    let wire = encode_v3(ranges);
    require(wire.starts_with(BIN_V3_PREFIX));
    require(wire.len() == BIN_V3_PREFIX.len() + ranges.len() * BIN_V3_RECORD_LEN);
    require(
        matches!(parse_v3(&wire), Ok(decoded) if decoded == ranges && encode_v3(&decoded) == wire),
    );

    let gzip = gzip::encode(&wire);
    require(gzip::decode_capped(&gzip, wire.len()) == Ok(wire.clone()));
    let max = wire.len() - 1;
    require(gzip::decode_capped(&gzip, max) == Err(CodecError::TooLarge { max }));
}

fn check_raw(bytes: &[u8]) {
    let bytes = bytes.get(..bytes.len().min(65_536)).unwrap_or_default();
    let _ = std::hint::black_box(parse_v3(bytes));
    let text = String::from_utf8_lossy(bytes);
    let _ = std::hint::black_box(parse_text(&text));
    for line in text.lines().take(128) {
        let _ = std::hint::black_box(parse_text_line(line));
    }
    const GZIP_CAP: usize = 262_144;
    if let Ok(decoded) = gzip::decode_capped(bytes, GZIP_CAP) {
        require(decoded.len() <= GZIP_CAP);
        let _ = std::hint::black_box(parse_v3(&decoded));
    }
}

fn require(valid: bool) {
    if !valid {
        std::process::abort();
    }
}
