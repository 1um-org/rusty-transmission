// C97 (RW-31d, Q12) tests of sys_getaddrinfo, the native branch of libevent evutil_getaddrinfo. Each names the libevent C test
// (regress_util.c) whose case it reuses. Written for the Linux container (glibc); no name is resolved over the network.
use crate::sys_net::sys_getaddrinfo;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

const PASSIVE: i32 = libc::AI_PASSIVE;
// glibc <netdb.h> EAI_ADDRFAMILY (the libc crate does not export it)
const EAI_ADDRFAMILY: i32 = -9;

// test_evutil_getaddrinfo (regress_util.c): a numeric v4 host and port with SOCK_STREAM gives that address and port
// (here "127.0.0.1" "9091" with AI_PASSIVE, the RPC bind case)
#[test]
fn numeric_ipv4_host_and_port() {
    let r = sys_getaddrinfo(
        Some("127.0.0.1"),
        Some("9091"),
        libc::AF_UNSPEC,
        libc::SOCK_STREAM,
        PASSIVE,
    )
    .unwrap();
    assert_eq!(
        r,
        vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 9091)]
    );
}

// test_evutil_getaddrinfo (regress_util.c): a NULL node with AI_PASSIVE gives the wildcard address of the requested family
#[test]
fn null_node_passive_is_wildcard() {
    let r = sys_getaddrinfo(
        None,
        Some("9999"),
        libc::AF_INET,
        libc::SOCK_STREAM,
        PASSIVE,
    )
    .unwrap();
    assert_eq!(
        r,
        vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 9999)]
    );
    let r = sys_getaddrinfo(
        None,
        Some("9998"),
        libc::AF_INET6,
        libc::SOCK_STREAM,
        PASSIVE,
    )
    .unwrap();
    assert_eq!(
        r,
        vec![SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), 9998)]
    );
    let r = sys_getaddrinfo(
        None,
        Some("9997"),
        libc::AF_UNSPEC,
        libc::SOCK_STREAM,
        PASSIVE,
    )
    .unwrap();
    assert!(
        !r.is_empty()
            && r.iter()
                .all(|a| a.ip().is_unspecified() && a.port() == 9997)
    );
}

// test_evutil_getaddrinfo (regress_util.c): evutil_getaddrinfo("1001:b0b::f00f", "4321", ...) gives that v6 address
#[test]
fn numeric_ipv6_host() {
    let r = sys_getaddrinfo(
        Some("1001:b0b::f00f"),
        Some("4321"),
        libc::AF_UNSPEC,
        libc::SOCK_STREAM,
        0,
    )
    .unwrap();
    assert_eq!(
        r,
        vec![SocketAddr::new("1001:b0b::f00f".parse().unwrap(), 4321)]
    );
}

// test_evutil_getaddrinfo_AI_ADDRCONFIG (regress_util.c): "127.0.0.1" "80" with AI_PASSIVE|AI_ADDRCONFIG resolves; "::1" only on a
// host with a non-loopback IPv6 address. glibc otherwise refuses it (W18); both outcomes are accepted and this host's is printed.
#[test]
fn addrconfig_ipv4_and_loopback_ipv6() {
    let flags = PASSIVE | libc::AI_ADDRCONFIG;
    match sys_getaddrinfo(
        Some("127.0.0.1"),
        Some("80"),
        libc::AF_UNSPEC,
        libc::SOCK_STREAM,
        flags,
    ) {
        Ok(v) => assert_eq!(
            v,
            vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 80)]
        ),
        Err(e) => assert!(
            e == EAI_ADDRFAMILY || e == libc::EAI_NONAME,
            "unexpected {e}"
        ),
    }
    match sys_getaddrinfo(
        Some("::1"),
        Some("80"),
        libc::AF_UNSPEC,
        libc::SOCK_STREAM,
        flags,
    ) {
        Ok(v) => {
            eprintln!("::1 with AI_ADDRCONFIG: accepted (host has a non-loopback IPv6 address)");
            assert_eq!(
                v,
                vec![SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), 80)]
            );
        }
        Err(e) => {
            eprintln!(
                "::1 with AI_ADDRCONFIG: refused, code {e} (glibc: no non-loopback IPv6 address)"
            );
            assert!(
                e == EAI_ADDRFAMILY || e == libc::EAI_NONAME,
                "unexpected {e}"
            );
        }
    }
    // without AI_ADDRCONFIG the literal always resolves
    let v = sys_getaddrinfo(
        Some("::1"),
        Some("80"),
        libc::AF_UNSPEC,
        libc::SOCK_STREAM,
        PASSIVE,
    )
    .unwrap();
    assert_eq!(
        v,
        vec![SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), 80)]
    );
}

// test_evutil_getaddrinfo (regress_util.c, the failing-name cases; its "www.google.com" case needs the network and is skipped):
// a non-literal with AI_NUMERICHOST is EAI_NONAME, an unknown service is an EAI code, an embedded NUL names nothing
#[test]
fn invalid_names_return_eai_codes() {
    let e = sys_getaddrinfo(
        Some("not an address"),
        Some("80"),
        libc::AF_UNSPEC,
        libc::SOCK_STREAM,
        libc::AI_NUMERICHOST,
    )
    .unwrap_err();
    assert_eq!(e, libc::EAI_NONAME);
    let e = sys_getaddrinfo(
        Some("127.0.0.1"),
        Some("nosuchservice-xyz"),
        libc::AF_UNSPEC,
        libc::SOCK_STREAM,
        0,
    )
    .unwrap_err();
    assert!(e == libc::EAI_SERVICE || e == libc::EAI_NONAME, "got {e}");
    assert_eq!(
        sys_getaddrinfo(Some("a\0b"), None, libc::AF_UNSPEC, 0, 0).unwrap_err(),
        libc::EAI_NONAME
    );
}

// test_evutil_getaddrinfo (regress_util.c): "1.2.3.4" with a NULL service gives port 0
#[test]
fn null_service_gives_port_zero() {
    let r = sys_getaddrinfo(Some("1.2.3.4"), None, libc::AF_UNSPEC, libc::SOCK_STREAM, 0).unwrap();
    assert_eq!(
        r,
        vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::new(1, 2, 3, 4)), 0)]
    );
}
