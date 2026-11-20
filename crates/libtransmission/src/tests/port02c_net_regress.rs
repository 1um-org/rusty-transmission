// PORT-02c (D-695, D-697): the evutil text-helper cases of libevent's test/regress_util.c as Rust data tables, run on the
// helpers in net.rs (evutil.c 1896-2243) and the socket helpers in sys_net.rs (evutil.c 318, 365, 454). Every row keeps
// the C table row and its expected result 1:1; the C line is the comment above the row. An expected value is never
// adjusted to the Rust output: a row that fails is a finding. Not migrated (reasons in
// docs/audit/batches/P02/C84-P02c-net-note.md): `sockaddr_predicates` (evutil_sockaddr_is_loopback_ is not ported),
// the scope-id column of `ipv6_parse_scope` (the Rust drops the scope id, as tr_address has no field for it), the
// `ss_family = 99` step of `sockaddr_port_format` (evutil_format_sockaddr_port_ is not ported), the NULL end rows.
use crate::net::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Status {
    Normal,
    Canonical,
    Bad,
}
use Status::*;

// regress_util.c:72-84 ipv4_entries[] (rows 77-82; row 83 is the NULL end marker)
const IPV4_ENTRIES: &[(&str, u32, Status)] = &[
    // regress_util.c:77: { "1.2.3.4", 0x01020304u, CANONICAL },
    ("1.2.3.4", 0x01020304, Canonical),
    // regress_util.c:78: { "255.255.255.255", 0xffffffffu, CANONICAL },
    ("255.255.255.255", 0xffffffff, Canonical),
    // regress_util.c:79: { "256.0.0.0", 0, BAD },
    ("256.0.0.0", 0, Bad),
    // regress_util.c:80: { "ABC", 0, BAD },
    ("ABC", 0, Bad),
    // regress_util.c:81: { "1.2.3.4.5", 0, BAD },
    ("1.2.3.4.5", 0, Bad),
    // regress_util.c:82: { "176.192.208.244", 0xb0c0d0f4, CANONICAL },
    ("176.192.208.244", 0xb0c0d0f4, Canonical),
];

// regress_util.c:86-114 ipv6_entries[] (rows 91-112; row 113 is the NULL end marker)
const IPV6_ENTRIES: &[(&str, [u32; 4], Status)] = &[
    // regress_util.c:91: { "::", { 0, 0, 0, 0, }, CANONICAL },
    ("::", [0, 0, 0, 0], Canonical),
    // regress_util.c:92: { "0:0:0:0:0:0:0:0", { 0, 0, 0, 0, }, NORMAL },
    ("0:0:0:0:0:0:0:0", [0, 0, 0, 0], Normal),
    // regress_util.c:93: { "::1", { 0, 0, 0, 1, }, CANONICAL },
    ("::1", [0, 0, 0, 1], Canonical),
    // regress_util.c:94: { "::1.2.3.4", { 0, 0, 0, 0x01020304, }, CANONICAL },
    ("::1.2.3.4", [0, 0, 0, 0x01020304], Canonical),
    // regress_util.c:95: { "ffff:1::", { 0xffff0001u, 0, 0, 0, }, CANONICAL },
    ("ffff:1::", [0xffff0001, 0, 0, 0], Canonical),
    // regress_util.c:96: { "ffff:0000::", { 0xffff0000u, 0, 0, 0, }, NORMAL },
    ("ffff:0000::", [0xffff0000, 0, 0, 0], Normal),
    // regress_util.c:97: { "ffff::1234", { 0xffff0000u, 0, 0, 0x1234, }, CANONICAL },
    ("ffff::1234", [0xffff0000, 0, 0, 0x1234], Canonical),
    // regress_util.c:98: { "0102::1.2.3.4", {0x01020000u, 0, 0, 0x01020304u }, NORMAL },
    ("0102::1.2.3.4", [0x01020000, 0, 0, 0x01020304], Normal),
    // regress_util.c:99: { "::9:c0a8:1:1", { 0, 0, 0x0009c0a8u, 0x00010001u }, CANONICAL },
    ("::9:c0a8:1:1", [0, 0, 0x0009c0a8, 0x00010001], Canonical),
    // regress_util.c:100: { "::ffff:1.2.3.4", { 0, 0, 0x000ffffu, 0x01020304u }, CANONICAL },
    ("::ffff:1.2.3.4", [0, 0, 0x000ffff, 0x01020304], Canonical),
    // regress_util.c:101: { "FFFF::", { 0xffff0000u, 0, 0, 0 }, NORMAL },
    ("FFFF::", [0xffff0000, 0, 0, 0], Normal),
    // regress_util.c:102: { "foobar.", { 0, 0, 0, 0 }, BAD },
    ("foobar.", [0, 0, 0, 0], Bad),
    // regress_util.c:103: { "foobar", { 0, 0, 0, 0 }, BAD },
    ("foobar", [0, 0, 0, 0], Bad),
    // regress_util.c:104: { "fo:obar", { 0, 0, 0, 0 }, BAD },
    ("fo:obar", [0, 0, 0, 0], Bad),
    // regress_util.c:105: { "ffff", { 0, 0, 0, 0 }, BAD },
    ("ffff", [0, 0, 0, 0], Bad),
    // regress_util.c:106: { "fffff::", { 0, 0, 0, 0 }, BAD },
    ("fffff::", [0, 0, 0, 0], Bad),
    // regress_util.c:107: { "fffff::", { 0, 0, 0, 0 }, BAD },
    ("fffff::", [0, 0, 0, 0], Bad),
    // regress_util.c:108: { "::1.0.1.1000", { 0, 0, 0, 0 }, BAD },
    ("::1.0.1.1000", [0, 0, 0, 0], Bad),
    // regress_util.c:109: { "1:2:33333:4::", { 0, 0, 0, 0 }, BAD },
    ("1:2:33333:4::", [0, 0, 0, 0], Bad),
    // regress_util.c:110: { "1:2:3:4:5:6:7:8:9", { 0, 0, 0, 0 }, BAD },
    ("1:2:3:4:5:6:7:8:9", [0, 0, 0, 0], Bad),
    // regress_util.c:111: { "1::2::3", { 0, 0, 0, 0 }, BAD },
    ("1::2::3", [0, 0, 0, 0], Bad),
    // regress_util.c:112: { ":::1", { 0, 0, 0, 0 }, BAD },
    (":::1", [0, 0, 0, 0], Bad),
];

// regress_util.c:214-226 ipv6_entries_scope[] (rows 220-224; row 225 is the NULL end marker); the fourth column is the
// scope id the C code returns through `indexp`
const IPV6_ENTRIES_SCOPE: &[(&str, [u32; 4], u32, Status)] = &[
    // regress_util.c:220: { "2001:DB8::", { 0x20010db8, 0, 0 }, 0, NORMAL },
    ("2001:DB8::", [0x20010db8, 0, 0, 0], 0, Normal),
    // regress_util.c:221: { "2001:DB8::%0", { 0x20010db8, 0, 0, 0 }, 0, NORMAL },
    ("2001:DB8::%0", [0x20010db8, 0, 0, 0], 0, Normal),
    // regress_util.c:222: { "2001:DB8::%1", { 0x20010db8, 0, 0, 0 }, 1, NORMAL },
    ("2001:DB8::%1", [0x20010db8, 0, 0, 0], 1, Normal),
    // regress_util.c:223: { "foobar.", { 0, 0, 0, 0 }, 0, BAD },
    ("foobar.", [0, 0, 0, 0], 0, Bad),
    // regress_util.c:224: { "2001:DB8::%does-not-exist", { 0, 0, 0, 0 }, 0, BAD },
    ("2001:DB8::%does-not-exist", [0, 0, 0, 0], 0, Bad),
];

// regress_util.c:273-290 sa_port_ents[] (rows 279-288; row 289 is the NULL end marker); family 4 = AF_INET, 6 = AF_INET6,
// 0 = the parse must fail
const SA_PORT_ENTS: &[(&str, u8, Option<&str>, i32)] = &[
    // regress_util.c:279: { "[ffff::1]:1000", AF_INET6, "ffff::1", 1000 },
    ("[ffff::1]:1000", 6, Some("ffff::1"), 1000),
    // regress_util.c:280: { "[ffff::1]", AF_INET6, "ffff::1", 0 },
    ("[ffff::1]", 6, Some("ffff::1"), 0),
    // regress_util.c:281: { "[ffff::1", 0, NULL, 0 },
    ("[ffff::1", 0, None, 0),
    // regress_util.c:282: { "[ffff::1]:65599", 0, NULL, 0 },
    ("[ffff::1]:65599", 0, None, 0),
    // regress_util.c:283: { "[ffff::1]:0", 0, NULL, 0 },
    ("[ffff::1]:0", 0, None, 0),
    // regress_util.c:284: { "[ffff::1]:-1", 0, NULL, 0 },
    ("[ffff::1]:-1", 0, None, 0),
    // regress_util.c:285: { "::1", AF_INET6, "::1", 0 },
    ("::1", 6, Some("::1"), 0),
    // regress_util.c:286: { "1:2::1", AF_INET6, "1:2::1", 0 },
    ("1:2::1", 6, Some("1:2::1"), 0),
    // regress_util.c:287: { "192.168.0.1:50", AF_INET, "192.168.0.1", 50 },
    ("192.168.0.1:50", 4, Some("192.168.0.1"), 50),
    // regress_util.c:288: { "1.2.3.4", AF_INET, "1.2.3.4", 0 },
    ("1.2.3.4", 4, Some("1.2.3.4"), 0),
];

fn written(addr: &tr_address) -> Option<String> {
    // regress_util.c:121 `char written[128]`
    let mut buf = [0u8; 128];
    inet_ntop(addr, &mut buf).map(|len| String::from_utf8_lossy(&buf[..len]).into_owned())
}

// regress_util.c:116-159 regress_ipv4_parse
#[test]
fn ipv4_parse() {
    let mut failures = Vec::new();
    for &(addr, res, status) in IPV4_ENTRIES {
        // regress_util.c:125 r = evutil_inet_pton(AF_INET, ent->addr, &in);
        let Some(octets) = inet_pton4(addr.as_bytes()) else {
            // regress_util.c:126-132
            if status != Bad {
                failures.push(format!("{addr} did not parse, but it's a good address!"));
            }
            continue;
        };
        // regress_util.c:133-136
        if status == Bad {
            failures.push(format!("{addr} parsed, but we expected an error"));
            continue;
        }
        // regress_util.c:137-142 ntohl(in.s_addr) != ent->res
        if u32::from_be_bytes(octets) != res {
            failures.push(format!(
                "{addr} parsed to {:x}, but we expected {res:x}",
                u32::from_be_bytes(octets)
            ));
            continue;
        }
        // regress_util.c:143-155 CANONICAL: evutil_inet_ntop(AF_INET, ...) writes the same text
        if status == Canonical {
            match written(&tr_address::from_v4_octets(octets)) {
                None => failures.push(format!("Tried to write out {addr}; got NULL.")),
                Some(w) if w != addr => {
                    failures.push(format!("Tried to write out {addr}; got {w}"))
                }
                Some(_) => {}
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

fn words_of(b: [u8; 16]) -> [u32; 4] {
    // regress_util.c:185-189 the four 32-bit words of s6_addr, big endian
    std::array::from_fn(|j| {
        u32::from_be_bytes([b[j * 4], b[j * 4 + 1], b[j * 4 + 2], b[j * 4 + 3]])
    })
}

// regress_util.c:161-212 regress_ipv6_parse
#[test]
fn ipv6_parse() {
    let mut failures = Vec::new();
    for &(addr, res, status) in IPV6_ENTRIES {
        // regress_util.c:172 r = evutil_inet_pton(AF_INET6, ent->addr, &in6);
        let Some(b) = inet_pton6(addr.as_bytes()) else {
            // regress_util.c:173-178
            if status != Bad {
                failures.push(format!("{addr} did not parse, but it's a good address!"));
            }
            continue;
        };
        // regress_util.c:179-182
        if status == Bad {
            failures.push(format!("{addr} parsed, but we expected an error"));
            continue;
        }
        // regress_util.c:183-194
        if words_of(b) != res {
            failures.push(format!("{addr} did not parse as expected."));
        }
        // regress_util.c:195-206 CANONICAL: evutil_inet_ntop(AF_INET6, ...) writes the same text
        if status == Canonical {
            match written(&tr_address::from_v6_octets(b)) {
                None => failures.push(format!("Tried to write out {addr}; got NULL.")),
                Some(w) if w != addr => {
                    failures.push(format!("Tried to write out {addr}; got {w}"))
                }
                Some(_) => {}
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

// regress_util.c:227-270 regress_ipv6_parse_scope (the scope-id comparison of lines 262-265 is not checked: the Rust
// helper drops the scope id, so the fourth column of the table is carried but unused)
#[test]
fn ipv6_parse_scope() {
    let mut failures = Vec::new();
    for &(addr, res, _scope, status) in IPV6_ENTRIES_SCOPE {
        // regress_util.c:238 r = evutil_inet_pton_scope(AF_INET6, ent->addr, &in6, &if_scope);
        let Some(b) = inet_pton6_scope(addr.as_bytes()) else {
            // regress_util.c:240-245
            if status != Bad {
                failures.push(format!("{addr} did not parse, but it's a good address!"));
            }
            continue;
        };
        // regress_util.c:246-249
        if status == Bad {
            failures.push(format!("{addr} parsed, but we expected an error"));
            continue;
        }
        // regress_util.c:250-261
        if words_of(b) != res {
            failures.push(format!("{addr} did not parse as expected."));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

// regress_util.c:292-345 regress_sockaddr_port_parse
#[test]
fn sockaddr_port_parse() {
    let mut failures = Vec::new();
    for &(parse, family, addr, port) in SA_PORT_ENTS {
        // regress_util.c:302 r = evutil_parse_sockaddr_port(ent->parse, (struct sockaddr*)&ss, &len);
        let got = parse_sockaddr_port(parse.as_bytes());
        let Some((got_addr, got_port)) = got else {
            // regress_util.c:303-306
            if family != 0 {
                failures.push(format!("Couldn't parse {parse}!"));
            }
            continue;
        };
        // regress_util.c:307-310
        if family == 0 {
            failures.push(format!("Shouldn't have been able to parse {parse}!"));
            continue;
        }
        let addr = addr.unwrap().as_bytes();
        if family == 4 {
            // regress_util.c:311-326: sin_family AF_INET, sin_port htons(ent->port), sin_addr from evutil_inet_pton
            match inet_pton4(addr) {
                None => failures.push(format!("Couldn't parse ipv4 target {parse}.")),
                Some(o) => {
                    if got_addr.v4_octets() != Some(o) || i32::from(got_port) != port {
                        failures.push(format!("Parse for {parse} was not as expected."));
                    }
                }
            }
        } else {
            // regress_util.c:327-343: sin6_family AF_INET6, sin6_port htons(ent->port), sin6_addr from evutil_inet_pton
            match inet_pton6(addr) {
                None => failures.push(format!("Couldn't parse ipv6 target {parse}.")),
                Some(o) => {
                    if got_addr.v6_octets() != Some(o) || i32::from(got_port) != port {
                        failures.push(format!("Parse for {parse} was not as expected."));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

// regress_util.c:348-382 regress_sockaddr_port_format. evutil_format_sockaddr_port_ is not ported; the text a parsed
// address and port print as is Transmission's own tr_socket_address::display_name (net.cc), which gives the same strings.
#[test]
fn sockaddr_port_format() {
    // regress_util.c:358-364
    let (addr, port) =
        parse_sockaddr_port(b"192.168.1.1:80").expect("regress_util.c:360 tt_int_op(r,==,0)");
    assert_eq!(
        tr_socket_address::display_name(&addr, tr_port::from_host(port)),
        b"192.168.1.1:80".to_vec()
    );
    // regress_util.c:367-373
    let (addr, port) =
        parse_sockaddr_port(b"[ff00::8010]:999").expect("regress_util.c:369 tt_int_op(r,==,0)");
    assert_eq!(
        tr_socket_address::display_name(&addr, tr_port::from_host(port)),
        b"[ff00::8010]:999".to_vec()
    );
    // regress_util.c:375-379 (ss.ss_family = 99, "<addr with socktype 99>"): not applicable, see the header comment
}

// regress.c:3115 `tt_assert(!evutil_make_socket_nonblocking(sock[i]))` (there on datagram sockets; here both ends of a
// socketpair, which regress.c:410-412 also does) for evutil.c:318, and the C contract that a bad descriptor fails: fcntl(F_GETFL) < 0 -> -1 (evutil.c:331-334)
#[test]
fn sys_make_socket_nonblocking_on_socketpair() {
    use std::os::fd::AsRawFd;
    let (a, b) = std::os::unix::net::UnixStream::pair().unwrap();
    for s in [&a, &b] {
        let fd = s.as_raw_fd();
        assert_eq!(crate::sys_net::sys_make_socket_nonblocking(fd), 0);
        assert_eq!(
            crate::sys_net::sys_make_socket_nonblocking(fd),
            0,
            "setting it twice is fine (evutil.c:335 skips the set)"
        );
    }
    // the descriptor really is non-blocking: a read with nothing pending returns WouldBlock instead of waiting
    let mut buf = [0u8; 1];
    let err = std::io::Read::read(&mut &a, &mut buf).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::WouldBlock);
    assert_eq!(crate::sys_net::sys_make_socket_nonblocking(-1), -1);
}

// evutil_make_listen_socket_reuseable (evutil.c:365-377): SO_REUSEADDR = 1; evutil_closesocket (evutil.c:454-461)
#[test]
fn sys_reuseable_and_close() {
    let fd = crate::sys_net::sys_socket_type(libc::AF_INET, libc::SOCK_STREAM);
    assert!(fd >= 0);
    let mut value = 0i32;
    let mut len = std::mem::size_of::<i32>() as libc::socklen_t;
    assert_eq!(
        crate::sys_net::sys_getsockopt_int(
            fd,
            libc::SOL_SOCKET,
            libc::SO_REUSEADDR,
            &mut value,
            &mut len
        ),
        0
    );
    assert_eq!(value, 0, "off before");
    assert_eq!(crate::sys_net::sys_make_listen_socket_reuseable(fd), 0);
    assert_eq!(
        crate::sys_net::sys_getsockopt_int(
            fd,
            libc::SOL_SOCKET,
            libc::SO_REUSEADDR,
            &mut value,
            &mut len
        ),
        0
    );
    assert_ne!(value, 0, "on after");
    crate::sys_net::sys_close(fd);
    // closed: race-free check on a private socketpair (a closed number may be reused by another test thread): the peer sees EOF
    let (a, b) = std::os::unix::net::UnixStream::pair().unwrap();
    crate::sys_net::sys_close(std::os::fd::IntoRawFd::into_raw_fd(a));
    let mut buf = [0u8; 1];
    assert_eq!(
        std::io::Read::read(&mut &b, &mut buf).unwrap(),
        0,
        "peer closed: EOF"
    );
    // a bad descriptor fails as setsockopt does
    assert_eq!(crate::sys_net::sys_make_listen_socket_reuseable(-1), -1);
}
