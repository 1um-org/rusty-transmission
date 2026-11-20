// PORT-02b (D-695, D-697): the message code of libnatpmp (natpmp.c, natpmp.h) against what the library's own program
// natpmpc.c does with it, run on the client as it is. The library ships no unit tests: `natpmpc.c` is a manual
// command line client (it needs a live gateway), `testgetgateway.c` covers getgateway.c (not ported, DEV
// port_forwarding_natpmp.010), `JavaTest.java`, `natpmp-jni.c` and `libnatpmpmodule.c` are language bindings.
// The expected values are read from natpmp.c / natpmp.h by hand (line numbers in each case), not from the oracle:
// the oracle comparison stays in port_forwarding_natpmp_test.rs.
use crate::port_forwarding_natpmp::*;
use std::net::{Ipv4Addr, UdpSocket};
use std::time::{Duration, Instant};

// natpmp.h:97-135 values; the Rust constants are private, so the test names the numbers itself.
const ERR_INVALIDARGS: i32 = -1;
const ERR_NOPENDINGREQ: i32 = -6;
const ERR_UNSUPPORTEDVERSION: i32 = -14;
const ERR_UNSUPPORTEDOPCODE: i32 = -15;
const ERR_UNDEFINEDERROR: i32 = -49;
const ERR_NOTAUTHORIZED: i32 = -51;
const ERR_NETWORKFAILURE: i32 = -52;
const ERR_OUTOFRESOURCES: i32 = -53;

/// The gateway port is fixed (NATPMP_PORT, natpmp.h:33), so every user of it in the lib test binary retries the bind.
fn bind_gateway() -> UdpSocket {
    let mut last = None;
    for _ in 0..600 {
        match UdpSocket::bind((Ipv4Addr::LOCALHOST, 5351)) {
            Ok(s) => {
                s.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                return s;
            }
            Err(e) => {
                last = Some(e);
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
    panic!("bind 127.0.0.1:5351: {:?}", last);
}

/// natpmpc.c main(): `initnatpmp(&natpmp, forcegw, gateway)` with `-g 127.0.0.1`.
fn init_client() -> natpmp_client {
    let mut client = natpmp_client::new();
    assert_eq!(
        client.init(Some(Ipv4Addr::LOCALHOST)),
        0,
        "natpmpc.c: initnatpmp() returned 0 (SUCCESS)"
    );
    client
}

/// natpmpc.c main() read loop: `readnatpmpresponseorretry` until it is not NATPMP_TRYAGAIN.
fn read_until_settled(client: &mut natpmp_client, response: &mut natpmp_response) -> i32 {
    let start = Instant::now();
    loop {
        let r = client.read_response_or_retry(response);
        if r != NATPMP_TRYAGAIN || start.elapsed() > Duration::from_secs(5) {
            return r;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn recv(gateway: &UdpSocket) -> (Vec<u8>, std::net::SocketAddr) {
    let mut buf = [0u8; 64];
    let (len, from) = gateway.recv_from(&mut buf).expect("request datagram");
    (buf[..len].to_vec(), from)
}

/// natpmp.c readnatpmpresponse: byte 0 version, 1 opcode, 2..4 result code, 4..8 epoch, then the opcode's fields.
fn reply(opcode: u8, resultcode: u16, tail: &[u8]) -> Vec<u8> {
    let mut v = vec![0, opcode];
    v.extend_from_slice(&resultcode.to_be_bytes());
    v.extend_from_slice(&4242u32.to_be_bytes());
    v.extend_from_slice(tail);
    v
}

/// natpmpc.c, no option: "display the public IP address" (initnatpmp, sendpublicaddressrequest, read loop).
/// natpmp.c:165-175 (request [0, 0], returns 2), natpmp.c:266-270 (type 0, address from bytes 8..12 as sent).
#[test]
fn natpmpc_public_address_flow() {
    let _g = crate::shim::gtest::global_state_lock();
    let gateway = bind_gateway();
    let mut client = init_client();
    let mut response = natpmp_response::default();

    // natpmpc.c: readnatpmpresponseorretry before any request is sent -> NATPMP_ERR_NOPENDINGREQ (natpmp.c:293-294)
    assert_eq!(
        client.read_response_or_retry(&mut response),
        ERR_NOPENDINGREQ
    );

    // natpmpc.c: `r = sendpublicaddressrequest(&natpmp)`, printed "SUCCESS" when r == 2
    assert_eq!(client.send_public_address_request(), 2);
    let (request, from) = recv(&gateway);
    assert_eq!(
        request,
        vec![0, 0],
        "natpmp.c:170-172: version 0, opcode 0, length 2"
    );

    // natpmpc.c: no reply yet -> "TRY AGAIN" (natpmp.c:226-228)
    assert_eq!(
        client.read_response_or_retry(&mut response),
        NATPMP_TRYAGAIN
    );

    gateway
        .send_to(&reply(128, 0, &[203, 0, 113, 7]), from)
        .unwrap();
    assert_eq!(read_until_settled(&mut client, &mut response), 0);
    assert_eq!(
        response.kind, 0,
        "natpmp.h:89 NATPMP_RESPTYPE_PUBLICADDRESS"
    );
    assert_eq!(response.public_address, Ipv4Addr::new(203, 0, 113, 7));

    // the request is answered: no request is pending any more (natpmp.c:328)
    assert_eq!(
        client.read_response_or_retry(&mut response),
        ERR_NOPENDINGREQ
    );
}

/// natpmpc.c `-a <public port> <private port> <protocol> [lifetime]`: `sendnewportmappingrequest(&natpmp, protocol,
/// privateport, publicport, lifetime)` (natpmpc.c passes the private port first). natpmp.c:177-203 and 272-277.
#[test]
fn natpmpc_add_mapping_flow() {
    let _g = crate::shim::gtest::global_state_lock();
    // (protocol, public, private, lifetime, request bytes after the 4 header bytes)
    // natpmpc.c: lifetime 3600 when none is given, 0 removes a mapping, private port 0 and lifetime 0 remove all of them
    let cases: [(i32, u16, u16, u32); 6] = [
        (NATPMP_PROTOCOL_TCP, 51413, 51413, 3600),
        (NATPMP_PROTOCOL_UDP, 6881, 6882, 7200),
        (NATPMP_PROTOCOL_TCP, 0x0102, 0x0304, 0x0506_0708),
        (NATPMP_PROTOCOL_UDP, 40000, 51413, 0),
        (NATPMP_PROTOCOL_TCP, 0, 0, 0),
        (NATPMP_PROTOCOL_TCP, 65535, 65535, u32::MAX),
    ];
    for (protocol, public_port, private_port, lifetime) in cases {
        let gateway = bind_gateway();
        let mut client = init_client();
        let mut response = natpmp_response::default();

        // natpmp.h:94-95: UDP is 1, TCP is 2; natpmp.c:184 stores the protocol as the opcode
        assert_eq!(
            client.send_new_port_mapping_request(protocol, private_port, public_port, lifetime),
            12
        );
        let (request, from) = recv(&gateway);
        let mut want = vec![0, protocol as u8, 0, 0];
        want.extend_from_slice(&private_port.to_be_bytes()); // natpmp.c:189-190
        want.extend_from_slice(&public_port.to_be_bytes()); // natpmp.c:193-194
        want.extend_from_slice(&lifetime.to_be_bytes()); // natpmp.c:197-200
        assert_eq!(
            request, want,
            "protocol {protocol} private {private_port} public {public_port} lifetime {lifetime}"
        );

        // the reply carries the mapped port the gateway chose and a lifetime of its own (natpmp.c:274-276)
        let mut tail = Vec::new();
        tail.extend_from_slice(&private_port.to_be_bytes());
        tail.extend_from_slice(&40001u16.to_be_bytes());
        tail.extend_from_slice(&1800u32.to_be_bytes());
        gateway
            .send_to(&reply(128 + protocol as u8, 0, &tail), from)
            .unwrap();
        assert_eq!(read_until_settled(&mut client, &mut response), 0);
        assert_eq!(
            response.kind, protocol as u16,
            "natpmp.h:90-91: 1 UDP, 2 TCP"
        );
        assert_eq!(response.private_port, private_port);
        assert_eq!(response.mapped_public_port, 40001);
        assert_eq!(response.lifetime, 1800);
    }
}

/// natpmp.c:181-182: a protocol other than NATPMP_PROTOCOL_TCP and NATPMP_PROTOCOL_UDP is refused before anything is
/// sent (natpmpc.c checks "tcp" and "udp" itself and never reaches this).
#[test]
fn natpmp_invalid_protocol_is_refused() {
    let _g = crate::shim::gtest::global_state_lock();
    let gateway = bind_gateway();
    gateway
        .set_read_timeout(Some(Duration::from_millis(200)))
        .unwrap();
    let mut client = init_client();
    for protocol in [0, 3, -1, 256 + NATPMP_PROTOCOL_TCP] {
        assert_eq!(
            client.send_new_port_mapping_request(protocol, 1, 2, 3),
            ERR_INVALIDARGS,
            "protocol {protocol}"
        );
    }
    let mut buf = [0u8; 64];
    assert!(gateway.recv_from(&mut buf).is_err(), "nothing was sent");
}

/// natpmpc.c prints `strnatpmperr(r)` for a failed read (ENABLE_STRNATPMPERR): the result codes a gateway answers
/// with, natpmp.c:245-263, and the texts of natpmp.c:339-398 for the codes they return.
#[test]
fn natpmpc_server_result_codes_and_messages() {
    let _g = crate::shim::gtest::global_state_lock();
    // (result code from the gateway, the return code of natpmp.c:247-263, the strnatpmperr text of natpmp.c:379-395)
    let cases: [(u16, i32, &str); 8] = [
        (
            1,
            ERR_UNSUPPORTEDVERSION,
            "unsupported nat-pmp version error from server",
        ),
        (2, ERR_NOTAUTHORIZED, "not authorized"),
        (3, ERR_NETWORKFAILURE, "network failure"),
        (4, ERR_OUTOFRESOURCES, "nat-pmp server out of resources"),
        (
            5,
            ERR_UNSUPPORTEDOPCODE,
            "unsupported nat-pmp opcode error from server",
        ),
        (6, ERR_UNDEFINEDERROR, "undefined nat-pmp server error"),
        (7, ERR_UNDEFINEDERROR, "undefined nat-pmp server error"),
        (65535, ERR_UNDEFINEDERROR, "undefined nat-pmp server error"),
    ];
    for (resultcode, want_rc, want_text) in cases {
        let gateway = bind_gateway();
        let mut client = init_client();
        let mut response = natpmp_response::default();
        assert_eq!(client.send_public_address_request(), 2);
        let (_, from) = recv(&gateway);
        gateway
            .send_to(&reply(128, resultcode, &[0, 0, 0, 0]), from)
            .unwrap();
        let r = read_until_settled(&mut client, &mut response);
        assert_eq!(r, want_rc, "result code {resultcode}");
        assert_eq!(strnatpmperr(r), want_text, "result code {resultcode}");
    }
}

/// natpmp.c:241-244: a reply of another version or an opcode outside 128..=130 is an error; a good reply of a type
/// that does not answer the pending request (natpmp.c:322-326; natpmpc.c handlenatpmpbadreplytype) is kept waiting.
#[test]
fn natpmp_bad_version_opcode_and_unexpected_type() {
    let _g = crate::shim::gtest::global_state_lock();
    for (version, opcode, want) in [
        (1u8, 128u8, ERR_UNSUPPORTEDVERSION),
        (0, 127, ERR_UNSUPPORTEDOPCODE),
        (0, 131, ERR_UNSUPPORTEDOPCODE),
        (0, 0, ERR_UNSUPPORTEDOPCODE),
        (2, 200, ERR_UNSUPPORTEDVERSION),
    ] {
        let gateway = bind_gateway();
        let mut client = init_client();
        let mut response = natpmp_response::default();
        assert_eq!(client.send_public_address_request(), 2);
        let (_, from) = recv(&gateway);
        let mut bytes = reply(opcode, 0, &[1, 2, 3, 4]);
        bytes[0] = version;
        gateway.send_to(&bytes, from).unwrap();
        assert_eq!(
            read_until_settled(&mut client, &mut response),
            want,
            "version {version} opcode {opcode}"
        );
    }

    // a TCP mapping answer (130) while the public address (128) is pending: not an answer, the request stays pending
    let gateway = bind_gateway();
    let mut client = init_client();
    let mut response = natpmp_response::default();
    assert_eq!(client.send_public_address_request(), 2);
    let (_, from) = recv(&gateway);
    let mut tail = Vec::new();
    tail.extend_from_slice(&0u16.to_be_bytes());
    tail.extend_from_slice(&2u16.to_be_bytes());
    tail.extend_from_slice(&3u32.to_be_bytes());
    gateway.send_to(&reply(130, 0, &tail), from).unwrap();
    let start = Instant::now();
    let mut r = client.read_response_or_retry(&mut response);
    while r == NATPMP_TRYAGAIN && start.elapsed() < Duration::from_millis(100) {
        std::thread::sleep(Duration::from_millis(2));
        r = client.read_response_or_retry(&mut response);
    }
    // read_response returned 0 (private port 0 matches the zeroed pending request, natpmp.c:272) and the type check gave TRYAGAIN
    assert_eq!(response.kind, 2);
    // public port and lifetime are written only at natpmp.c:274-276, i.e. only when read_response returned 0
    assert_eq!(response.mapped_public_port, 2);
    assert_eq!(response.lifetime, 3);
    assert_eq!(r, NATPMP_TRYAGAIN, "natpmp.c:325");
    // ... and the real answer then completes it
    gateway
        .send_to(&reply(128, 0, &[192, 0, 2, 9]), from)
        .unwrap();
    assert_eq!(read_until_settled(&mut client, &mut response), 0);
    assert_eq!(response.public_address, Ipv4Addr::new(192, 0, 2, 9));
}

/// natpmp.c:272-281: a mapping reply for another private port than the pending request is an old reply and is ignored.
#[test]
fn natpmp_mapping_reply_for_another_private_port_is_ignored() {
    let _g = crate::shim::gtest::global_state_lock();
    let gateway = bind_gateway();
    let mut client = init_client();
    let mut response = natpmp_response::default();
    assert_eq!(
        client.send_new_port_mapping_request(NATPMP_PROTOCOL_TCP, 51413, 51413, 3600),
        12
    );
    let (_, from) = recv(&gateway);
    let mapping = |private: u16| {
        let mut tail = Vec::new();
        tail.extend_from_slice(&private.to_be_bytes());
        tail.extend_from_slice(&51413u16.to_be_bytes());
        tail.extend_from_slice(&3600u32.to_be_bytes());
        reply(130, 0, &tail)
    };
    gateway.send_to(&mapping(51414), from).unwrap();
    let start = Instant::now();
    let mut r = client.read_response_or_retry(&mut response);
    while r == NATPMP_TRYAGAIN && start.elapsed() < Duration::from_millis(100) {
        std::thread::sleep(Duration::from_millis(2));
        r = client.read_response_or_retry(&mut response);
    }
    assert_eq!(r, NATPMP_TRYAGAIN);
    gateway.send_to(&mapping(51413), from).unwrap();
    assert_eq!(read_until_settled(&mut client, &mut response), 0);
    assert_eq!(response.private_port, 51413);
}
