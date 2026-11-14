use tr_crcany_sys::crc32iscsi_byte;

#[test]
fn crc32c_check_value() {
    let data = b"123456789";
    let crc = unsafe { crc32iscsi_byte(0, data.as_ptr().cast(), data.len()) };
    assert_eq!(crc, 0xE306_9283);
}
