// A44 CHAR: pins the BUG-45 / D-1663 decision (version bytes are u8 on every target) against the C++ 4.1.4
// `tr_clientForId` built with -funsigned-char (aarch64 `char`). Expected strings come from the C++ run in
// ci-logs/cpp-A44-CHAR-clients-unsigned.txt (program ci-logs/src-A44-CHAR-clients.cc). The same inputs under -fsigned-char
// (x86_64 `char`) give the strings in the comments; the port deliberately does not follow those (D-1663).
use crate::clients::tr_clientForId_buf;

fn name(prefix: &[u8]) -> String {
    let mut id = [b'x'; 20];
    id[..prefix.len()].copy_from_slice(prefix);
    let mut buf = [0u8; 128];
    tr_clientForId_buf(&mut buf, id);
    let end = buf.iter().position(|&c| c == 0).unwrap();
    String::from_utf8_lossy(&buf[..end]).into_owned()
}

#[test]
fn clients_high_bytes_match_cpp_unsigned_char_on_every_target() {
    // (peer id prefix, C++ -funsigned-char output; C++ -fsigned-char output)
    let cases: &[(&[u8], &str)] = &[
        (b"BLZ\xFE\x81", "Blizzard Downloader 255129"),   // signed: -1-127
        (b"BLZ\x80\x80", "Blizzard Downloader 129128"),   // signed: -127-128
        (b"BLZ\x7F\x7F", "Blizzard Downloader 128127"),   // signed: same
        (b"BLZ\xFF\xFF", "Blizzard Downloader 256255"),   // signed: 0-1
        (b"-TR\x8010Z-", "Transmission x.1.0 (Dev)"),     // signed: Transmission x.10 (Dev)
        (b"-TR\xFF10Z-", "Transmission x.1.0 (Dev)"),     // signed: Transmission x.10 (Dev)
        (b"-TR\x7F10Z-", "Transmission x.1.0 (Dev)"),     // signed: same
        (b"-TR\x3410Z-", "Transmission 4.1.0 (Dev)"),     // signed: same
        (b"-TR3010Z-", "Transmission 3.01"),              // signed: same
        (b"\0\x90BS", "BitSpirit 144"),                   // signed: BitSpirit -112
        (b"\0\xFFBS", "BitSpirit 255"),                   // signed: BitSpirit -1
        (b"\0\x05BS", "BitSpirit 5"),
        (b"\0\0BS", "BitSpirit 1"),
    ];
    for (prefix, want) in cases {
        assert_eq!(*want, name(prefix), "peer id prefix {prefix:02x?}");
    }
}
