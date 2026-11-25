// RW-31d phase 2, stage S1: the HTTP/1.1 codec paths of libevent's evhttp that Transmission's RPC server uses, ported
// 1:1 (D-695; design docs/audit/batches/C90/RW-31d-design.md r3 sections 1.2 and 7 S1, with the changes of
// docs/audit/batches/C97/RW-31d-design-recheck.md). Each Rust block has the C lines it ports above it as `//|` comments
// and every block names its source file with an `//@ upstream:` line (libevent 2.2 as vendored in
// upstream/third-party/libevent: http.c, buffer.c, evutil.c, evutil_time.c). `[no-equivalent: ...]` names C lines
// that have no Rust counterpart here and why; `[gap: Rust-only]` marks Rust that stands in for a libc call the C makes.
//
// Scope: the request side of a server connection (line reader, request line, headers, body length, body by method,
// chunk and trailer readers) and the response side of a reply (head rules, error page, reason table, Date), plus
// evhttp_request_get_host and the URI check. The connection state machine, the listener and the loop integration are
// stage S2 (rpc_conn.rs); nothing here is wired into rpc_server.rs yet (stage S3). No unsafe.
//
// Model of the C data: an `evbuffer` is a Vec<u8> whose bytes are removed from the front as evbuffer_remove and
// evbuffer_drain do. A `char *` that the C reads as a NUL-terminated string is a byte slice cut at its first NUL
// (`cstr`). Where a C parser writes '\0' over a delimiter of its own copy, the Rust does the same on a NUL-terminated
// Vec<u8> and reads it with `at` (0 past the end, as the C reads the terminator). The functions that call back into
// the connection in C (evhttp_connection_done, evhttp_connection_fail_, evhttp_send_error from evhttp_get_body) return
// a `ReadAction` instead, so that the S2 state machine performs the call; the evcon->state assignments are made on
// the `EvconState` the caller passes in.
//
// make_addrinfo (http.c 4429-4456) and bind_socket/create_bind_socket_nonblock (4390-4478) are ported below with the
// native branch of evutil_getaddrinfo as `crate::sys_net::sys_getaddrinfo` (design r4 1.2 item 21, S1g; wired at S2).

// ---- Rust-only support: the C library behaviour the ported code relies on ----

// [gap: Rust-only] the NUL-terminated view of a C `char *`: the bytes before the first NUL
pub(crate) fn cstr(s: &[u8]) -> &[u8] {
    match s.iter().position(|&c| c == 0) {
        Some(n) => &s[..n],
        None => s,
    }
}

// [gap: Rust-only] s[i] of a NUL-terminated C buffer: 0 before the start or at/after the end (the terminator)
fn at(s: &[u8], i: isize) -> u8 {
    if i < 0 {
        return 0;
    }
    s.get(i as usize).copied().unwrap_or(0)
}

// [gap: Rust-only] a NUL-terminated copy of s (cut at its first NUL), the buffer mm_strdup would make
fn c_buf(s: &[u8]) -> Vec<u8> {
    let mut b = cstr(s).to_vec();
    b.push(0);
    b
}

// [gap: Rust-only] strdup(p) of a NUL-terminated buffer: the bytes from p to the next NUL
fn strdup_at(b: &[u8], p: isize) -> Vec<u8> {
    cstr(&b[p as usize..]).to_vec()
}

// [gap: Rust-only] strchr(set, c) != NULL for a string literal set: strchr also finds the terminator, so c == '\0'
// is "in" every set
fn strchr_set(set: &[u8], c: u8) -> bool {
    c == 0 || set.contains(&c)
}

// [gap: Rust-only] C isspace() in the "C" locale
fn c_isspace(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

// [gap: Rust-only] the digit value of c in base 10 or 16 (strtoll's digit set), or None
fn c_digit(c: u8, base: u32) -> Option<u32> {
    let d = match c {
        b'0'..=b'9' => u32::from(c - b'0'),
        b'a'..=b'z' => u32::from(c - b'a') + 10,
        b'A'..=b'Z' => u32::from(c - b'A') + 10,
        _ => return None,
    };
    (d < base).then_some(d)
}

// [gap: Rust-only] libc strtoll(s, &endp, base) for base 10 and 16 (glibc and BSD agree): leading isspace, an
// optional sign, for base 16 an optional "0x"/"0X" that is skipped only when a hex digit follows, then digits.
// Saturates at the long long limits (ERANGE) and still consumes every digit. Returns the value and the index endp
// points at: 0 (endp = s) when no digit was converted.
fn c_strtoll(s: &[u8], base: u32) -> (i64, usize) {
    let s = cstr(s);
    let mut i = 0;
    while i < s.len() && c_isspace(s[i]) {
        i += 1;
    }
    let neg = at(s, i as isize) == b'-';
    if at(s, i as isize) == b'-' || at(s, i as isize) == b'+' {
        i += 1;
    }
    if base == 16
        && at(s, i as isize) == b'0'
        && (at(s, i as isize + 1) | 0x20) == b'x'
        && c_digit(at(s, i as isize + 2), 16).is_some()
    {
        i += 2;
    }
    let start = i;
    let limit: u128 = if neg { 1u128 << 63 } else { i64::MAX as u128 };
    let mut acc: u128 = 0;
    while i < s.len() {
        let Some(d) = c_digit(s[i], base) else { break };
        acc = (acc * u128::from(base) + u128::from(d)).min(limit);
        i += 1;
    }
    if i == start {
        return (0, 0);
    }
    let v = if neg {
        (acc as i128).wrapping_neg() as i64
    } else {
        acc as i64
    };
    (v, i)
}

// [gap: Rust-only] one `%d` conversion of sscanf at s[i..]: leading isspace, an optional sign, at least one digit.
// The value is strtol's (saturating at the 64-bit long limits) stored into an int (truncated, as glibc and BSD do).
// Returns the value and the index after the digits, or None when there is no digit (the conversion fails).
pub(crate) fn c_scan_d(s: &[u8], mut i: usize) -> Option<(i32, usize)> {
    while i < s.len() && c_isspace(s[i]) {
        i += 1;
    }
    let neg = at(s, i as isize) == b'-';
    if at(s, i as isize) == b'-' || at(s, i as isize) == b'+' {
        i += 1;
    }
    let start = i;
    let limit: u128 = if neg { 1u128 << 63 } else { i64::MAX as u128 };
    let mut acc: u128 = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        acc = (acc * 10 + u128::from(s[i] - b'0')).min(limit);
        i += 1;
    }
    if i == start {
        return None;
    }
    let v = if neg {
        (acc as i128).wrapping_neg() as i64
    } else {
        acc as i64
    };
    Some((v as i32, i))
}

// ---- evutil.c: string helpers ----
//@ upstream: third-party/libevent/evutil.c
// [no-equivalent: third-party/libevent/evutil.c 1-2312: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| /*
//|  * Copyright (c) 2007-2012 Niels Provos and Nick Mathewson
//|  *
//|  * Redistribution and use in source and binary forms, with or without
//|  * modification, are permitted provided that the following conditions
//|  * are met:
//|  * 1. Redistributions of source code must retain the above copyright
//|  *    notice, this list of conditions and the following disclaimer.
//|  * 2. Redistributions in binary form must reproduce the above copyright
//|  *    notice, this list of conditions and the following disclaimer in the
//|  *    documentation and/or other materials provided with the distribution.
//|  * 3. The name of the author may not be used to endorse or promote products
//|  *    derived from this software without specific prior written permission.
//|  *
//|  * THIS SOFTWARE IS PROVIDED BY THE AUTHOR ``AS IS'' AND ANY EXPRESS OR
//|  * IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES
//|  * OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED.
//|  * IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY DIRECT, INDIRECT,
//|  * INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT
//|  * NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
//|  * DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
//|  * THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
//|  * (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
//|  * THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//|  */
//|
//| #include "event2/event-config.h"
//| #include "evconfig-private.h"
//|
//| #ifdef _WIN32
//| #include <winsock2.h>
//| #include <winerror.h>
//| #include <ws2tcpip.h>
//| #define WIN32_LEAN_AND_MEAN
//| #include <windows.h>
//| #undef WIN32_LEAN_AND_MEAN
//| #include <io.h>
//| #include <tchar.h>
//| #include <process.h>
//| #undef _WIN32_WINNT
//| /* For structs needed by GetAdaptersAddresses */
//| #define _WIN32_WINNT 0x0501
//| #include <iphlpapi.h>
//| #include <netioapi.h>
//| #endif
//|
//| #include <sys/types.h>
//| #ifdef EVENT__HAVE_SYS_SOCKET_H
//| #include <sys/socket.h>
//| #endif
//| #ifdef EVENT__HAVE_UNISTD_H
//| #include <unistd.h>
//| #endif
//| #ifdef EVENT__HAVE_FCNTL_H
//| #include <fcntl.h>
//| #endif
//| #ifdef EVENT__HAVE_STDLIB_H
//| #include <stdlib.h>
//| #endif
//| #include <errno.h>
//| #include <limits.h>
//| #include <stdio.h>
//| #include <string.h>
//| #ifdef EVENT__HAVE_NETINET_IN_H
//| #include <netinet/in.h>
//| #endif
//| #ifdef EVENT__HAVE_NETINET_IN6_H
//| #include <netinet/in6.h>
//| #endif
//| #ifdef EVENT__HAVE_NETINET_TCP_H
//| #include <netinet/tcp.h>
//| #endif
//| #ifdef EVENT__HAVE_ARPA_INET_H
//| #include <arpa/inet.h>
//| #endif
//| #include <time.h>
//| #include <sys/stat.h>
//| #ifndef _WIN32
//| #include <net/if.h>
//| #endif
//| #ifdef EVENT__HAVE_IFADDRS_H
//| #include <ifaddrs.h>
//| #endif
//|
//| #include "event2/util.h"
//| #include "util-internal.h"
//| #include "log-internal.h"
//| #include "mm-internal.h"
//| #include "evthread-internal.h"
//|
//| #include "strlcpy-internal.h"
//| #include "ipv6-internal.h"
//|
//| #ifdef _WIN32
//| #define HT_NO_CACHE_HASH_VALUES
//| #include "ht-internal.h"
//| #define open _open
//| #define read _read
//| #define close _close
//| #ifndef fstat
//| #define fstat _fstati64
//| #endif
//| #ifndef stat
//| #define stat _stati64
//| #endif
//| #define mode_t int
//| #endif
//|
//| int
//| evutil_open_closeonexec_(const char *pathname, int flags, unsigned mode)
//| {
//| 	int fd;
//|
//| #ifdef O_CLOEXEC
//| 	fd = open(pathname, flags|O_CLOEXEC, (mode_t)mode);
//| 	if (fd >= 0 || errno == EINVAL)
//| 		return fd;
//| 	/* If we got an EINVAL, fall through and try without O_CLOEXEC */
//| #endif
//| 	fd = open(pathname, flags, (mode_t)mode);
//| 	if (fd < 0)
//| 		return -1;
//|
//| #if defined(FD_CLOEXEC)
//| 	if (fcntl(fd, F_SETFD, FD_CLOEXEC) < 0) {
//| 		close(fd);
//| 		return -1;
//| 	}
//| #endif
//|
//| 	return fd;
//| }
//|
//| /**
//|    Read the contents of 'filename' into a newly allocated NUL-terminated
//|    string.  Set *content_out to hold this string, and *len_out to hold its
//|    length (not including the appended NUL).  If 'is_binary', open the file in
//|    binary mode.
//|
//|    Returns 0 on success, -1 if the open fails, and -2 for all other failures.
//|
//|    Used internally only; may go away in a future version.
//|  */
//| int
//| evutil_read_file_(const char *filename, char **content_out, size_t *len_out,
//|     int is_binary)
//| {
//| 	int fd, r;
//| 	struct stat st;
//| 	char *mem;
//| 	size_t read_so_far=0;
//| 	int mode = O_RDONLY;
//|
//| 	EVUTIL_ASSERT(content_out);
//| 	EVUTIL_ASSERT(len_out);
//| 	*content_out = NULL;
//| 	*len_out = 0;
//|
//| #ifdef O_BINARY
//| 	if (is_binary)
//| 		mode |= O_BINARY;
//| #endif
//|
//| 	fd = evutil_open_closeonexec_(filename, mode, 0);
//| 	if (fd < 0)
//| 		return -1;
//| 	if (fstat(fd, &st) || st.st_size < 0 ||
//| 	    st.st_size > EV_SSIZE_MAX-1 ) {
//| 		close(fd);
//| 		return -2;
//| 	}
//| 	mem = mm_malloc((size_t)st.st_size + 1);
//| 	if (!mem) {
//| 		close(fd);
//| 		return -2;
//| 	}
//| 	read_so_far = 0;
//| #ifdef _WIN32
//| #define N_TO_READ(x) ((x) > INT_MAX) ? INT_MAX : ((int)(x))
//| #else
//| #define N_TO_READ(x) (x)
//| #endif
//| 	while ((r = read(fd, mem+read_so_far, N_TO_READ(st.st_size - read_so_far))) > 0) {
//| 		read_so_far += r;
//| 		if (read_so_far >= (size_t)st.st_size)
//| 			break;
//| 		EVUTIL_ASSERT(read_so_far < (size_t)st.st_size);
//| 	}
//| 	close(fd);
//| 	if (r < 0) {
//| 		mm_free(mem);
//| 		return -2;
//| 	}
//| 	mem[read_so_far] = 0;
//|
//| 	*len_out = read_so_far;
//| 	*content_out = mem;
//| 	return 0;
//| }
//|
//| int
//| evutil_socketpair(int family, int type, int protocol, evutil_socket_t fd[2])
//| {
//| #ifndef _WIN32
//| 	return socketpair(family, type, protocol, fd);
//| #else
//| 	return evutil_ersatz_socketpair_(family, type, protocol, fd);
//| #endif
//| }
//|
//| int
//| evutil_ersatz_socketpair_(int family, int type, int protocol,
//|     evutil_socket_t fd[2])
//| {
//| 	/* This code is originally from Tor.  Used with permission. */
//|
//| 	/* This socketpair does not work when localhost is down. So
//| 	 * it's really not the same thing at all. But it's close enough
//| 	 * for now, and really, when localhost is down sometimes, we
//| 	 * have other problems too.
//| 	 */
//| #ifdef _WIN32
//| #define ERR(e) WSA##e
//| #else
//| #define ERR(e) e
//| #endif
//| 	evutil_socket_t listener = -1;
//| 	evutil_socket_t connector = -1;
//| 	evutil_socket_t acceptor = -1;
//| 	struct sockaddr_in listen_addr;
//| 	struct sockaddr_in connect_addr;
//| 	ev_socklen_t size;
//| 	int saved_errno = -1;
//| 	int family_test;
//|
//| 	family_test = family != AF_INET;
//| #ifdef AF_UNIX
//| 	family_test = family_test && (family != AF_UNIX);
//| #endif
//| 	if (protocol || family_test) {
//| 		EVUTIL_SET_SOCKET_ERROR(ERR(EAFNOSUPPORT));
//| 		return -1;
//| 	}
//|
//| 	if (!fd) {
//| 		EVUTIL_SET_SOCKET_ERROR(ERR(EINVAL));
//| 		return -1;
//| 	}
//|
//| 	listener = socket(AF_INET, type, 0);
//| 	if (listener < 0)
//| 		return -1;
//| 	memset(&listen_addr, 0, sizeof(listen_addr));
//| 	listen_addr.sin_family = AF_INET;
//| 	listen_addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
//| 	listen_addr.sin_port = 0;	/* kernel chooses port.	 */
//| 	if (bind(listener, (struct sockaddr *) &listen_addr, sizeof (listen_addr))
//| 		== -1)
//| 		goto tidy_up_and_fail;
//| 	if (listen(listener, 1) == -1)
//| 		goto tidy_up_and_fail;
//|
//| 	connector = socket(AF_INET, type, 0);
//| 	if (connector < 0)
//| 		goto tidy_up_and_fail;
//|
//| 	memset(&connect_addr, 0, sizeof(connect_addr));
//|
//| 	/* We want to find out the port number to connect to.  */
//| 	size = sizeof(connect_addr);
//| 	if (getsockname(listener, (struct sockaddr *) &connect_addr, &size) == -1)
//| 		goto tidy_up_and_fail;
//| 	if (size != sizeof (connect_addr))
//| 		goto abort_tidy_up_and_fail;
//| 	if (connect(connector, (struct sockaddr *) &connect_addr,
//| 				sizeof(connect_addr)) == -1)
//| 		goto tidy_up_and_fail;
//|
//| 	size = sizeof(listen_addr);
//| 	acceptor = accept(listener, (struct sockaddr *) &listen_addr, &size);
//| 	if (acceptor < 0)
//| 		goto tidy_up_and_fail;
//| 	if (size != sizeof(listen_addr))
//| 		goto abort_tidy_up_and_fail;
//| 	/* Now check we are talking to ourself by matching port and host on the
//| 	   two sockets.	 */
//| 	if (getsockname(connector, (struct sockaddr *) &connect_addr, &size) == -1)
//| 		goto tidy_up_and_fail;
//| 	if (size != sizeof (connect_addr)
//| 		|| listen_addr.sin_family != connect_addr.sin_family
//| 		|| listen_addr.sin_addr.s_addr != connect_addr.sin_addr.s_addr
//| 		|| listen_addr.sin_port != connect_addr.sin_port)
//| 		goto abort_tidy_up_and_fail;
//| 	evutil_closesocket(listener);
//| 	fd[0] = connector;
//| 	fd[1] = acceptor;
//|
//| 	return 0;
//|
//|  abort_tidy_up_and_fail:
//| 	saved_errno = ERR(ECONNABORTED);
//|  tidy_up_and_fail:
//| 	if (saved_errno < 0)
//| 		saved_errno = EVUTIL_SOCKET_ERROR();
//| 	if (listener != -1)
//| 		evutil_closesocket(listener);
//| 	if (connector != -1)
//| 		evutil_closesocket(connector);
//| 	if (acceptor != -1)
//| 		evutil_closesocket(acceptor);
//|
//| 	EVUTIL_SET_SOCKET_ERROR(saved_errno);
//| 	return -1;
//| #undef ERR
//| }
//|
//| int
//| evutil_make_socket_nonblocking(evutil_socket_t fd)
//| {
//| #ifdef _WIN32
//| 	{
//| 		unsigned long nonblocking = 1;
//| 		if (ioctlsocket(fd, FIONBIO, &nonblocking) == SOCKET_ERROR) {
//| 			event_sock_warn(fd, "fcntl(%d, F_GETFL)", (int)fd);
//| 			return -1;
//| 		}
//| 	}
//| #else
//| 	{
//| 		int flags;
//| 		if ((flags = fcntl(fd, F_GETFL, NULL)) < 0) {
//| 			event_warn("fcntl(%d, F_GETFL)", fd);
//| 			return -1;
//| 		}
//| 		if (!(flags & O_NONBLOCK)) {
//| 			if (fcntl(fd, F_SETFL, flags | O_NONBLOCK) == -1) {
//| 				event_warn("fcntl(%d, F_SETFL)", fd);
//| 				return -1;
//| 			}
//| 		}
//| 	}
//| #endif
//| 	return 0;
//| }
//|
//| /* Faster version of evutil_make_socket_nonblocking for internal use.
//|  *
//|  * Requires that no F_SETFL flags were previously set on the fd.
//|  */
//| static int
//| evutil_fast_socket_nonblocking(evutil_socket_t fd)
//| {
//| #ifdef _WIN32
//| 	return evutil_make_socket_nonblocking(fd);
//| #else
//| 	if (fcntl(fd, F_SETFL, O_NONBLOCK) == -1) {
//| 		event_warn("fcntl(%d, F_SETFL)", fd);
//| 		return -1;
//| 	}
//| 	return 0;
//| #endif
//| }
//|
//| int
//| evutil_make_listen_socket_reuseable(evutil_socket_t sock)
//| {
//| #if defined(SO_REUSEADDR) && !defined(_WIN32)
//| 	int one = 1;
//| 	/* REUSEADDR on Unix means, "don't hang on to this address after the
//| 	 * listener is closed."  On Windows, though, it means "don't keep other
//| 	 * processes from binding to this address while we're using it. */
//| 	return setsockopt(sock, SOL_SOCKET, SO_REUSEADDR, (void*) &one,
//| 	    (ev_socklen_t)sizeof(one));
//| #else
//| 	return 0;
//| #endif
//| }
//|
//| int
//| evutil_make_listen_socket_reuseable_port(evutil_socket_t sock)
//| {
//| #if defined __linux__ && defined(SO_REUSEPORT)
//| 	int one = 1;
//| 	/* REUSEPORT on Linux 3.9+ means, "Multiple servers (processes or
//| 	 * threads) can bind to the same port if they each set the option. */
//| 	return setsockopt(sock, SOL_SOCKET, SO_REUSEPORT, (void*) &one,
//| 	    (ev_socklen_t)sizeof(one));
//| #else
//| 	return 0;
//| #endif
//| }
//|
//| int
//| evutil_make_listen_socket_ipv6only(evutil_socket_t sock)
//| {
//| #if defined(IPV6_V6ONLY)
//| 	int one = 1;
//| 	return setsockopt(sock, IPPROTO_IPV6, IPV6_V6ONLY, (void*) &one,
//| 	    (ev_socklen_t)sizeof(one));
//| #endif
//| 	return 0;
//| }
//|
//| int
//| evutil_make_tcp_listen_socket_deferred(evutil_socket_t sock)
//| {
//| #if defined(EVENT__HAVE_NETINET_TCP_H) && defined(TCP_DEFER_ACCEPT)
//| 	int one = 1;
//|
//| 	/* TCP_DEFER_ACCEPT tells the kernel to call defer accept() only after data
//| 	 * has arrived and ready to read */
//| 	return setsockopt(sock, IPPROTO_TCP, TCP_DEFER_ACCEPT, &one,
//| 		(ev_socklen_t)sizeof(one));
//| #endif
//| 	return 0;
//| }
//|
//| int
//| evutil_make_socket_closeonexec(evutil_socket_t fd)
//| {
//| #if !defined(_WIN32) && defined(EVENT__HAVE_SETFD)
//| 	int flags;
//| 	if ((flags = fcntl(fd, F_GETFD, NULL)) < 0) {
//| 		event_warn("fcntl(%d, F_GETFD)", fd);
//| 		return -1;
//| 	}
//| 	if (!(flags & FD_CLOEXEC)) {
//| 		if (fcntl(fd, F_SETFD, flags | FD_CLOEXEC) == -1) {
//| 			event_warn("fcntl(%d, F_SETFD)", fd);
//| 			return -1;
//| 		}
//| 	}
//| #endif
//| 	return 0;
//| }
//|
//| /* Faster version of evutil_make_socket_closeonexec for internal use.
//|  *
//|  * Requires that no F_SETFD flags were previously set on the fd.
//|  */
//| static int
//| evutil_fast_socket_closeonexec(evutil_socket_t fd)
//| {
//| #if !defined(_WIN32) && defined(EVENT__HAVE_SETFD)
//| 	if (fcntl(fd, F_SETFD, FD_CLOEXEC) == -1) {
//| 		event_warn("fcntl(%d, F_SETFD)", fd);
//| 		return -1;
//| 	}
//| #endif
//| 	return 0;
//| }
//|
//| int
//| evutil_closesocket(evutil_socket_t sock)
//| {
//| #ifndef _WIN32
//| 	return close(sock);
//| #else
//| 	return closesocket(sock);
//| #endif
//| }
//|
//| ev_int64_t
//| evutil_strtoll(const char *s, char **endptr, int base)
//| {
//| #ifdef EVENT__HAVE_STRTOLL
//| 	return (ev_int64_t)strtoll(s, endptr, base);
//| #elif EVENT__SIZEOF_LONG == 8
//| 	return (ev_int64_t)strtol(s, endptr, base);
//| #elif defined(_WIN32) && defined(_MSC_VER) && _MSC_VER < 1300
//| 	/* XXXX on old versions of MS APIs, we only support base
//| 	 * 10. */
//| 	ev_int64_t r;
//| 	if (base != 10)
//| 		return 0;
//| 	r = (ev_int64_t) _atoi64(s);
//| 	while (isspace(*s))
//| 		++s;
//| 	if (*s == '-')
//| 		++s;
//| 	while (isdigit(*s))
//| 		++s;
//| 	if (endptr)
//| 		*endptr = (char*) s;
//| 	return r;
//| #elif defined(_WIN32)
//| 	return (ev_int64_t) _strtoi64(s, endptr, base);
//| #elif defined(EVENT__SIZEOF_LONG_LONG) && EVENT__SIZEOF_LONG_LONG == 8
//| 	long long r;
//| 	int n;
//| 	if (base != 10 && base != 16)
//| 		return 0;
//| 	if (base == 10) {
//| 		n = sscanf(s, "%lld", &r);
//| 	} else {
//| 		unsigned long long ru=0;
//| 		n = sscanf(s, "%llx", &ru);
//| 		if (ru > EV_INT64_MAX)
//| 			return 0;
//| 		r = (long long) ru;
//| 	}
//| 	if (n != 1)
//| 		return 0;
//| 	while (EVUTIL_ISSPACE_(*s))
//| 		++s;
//| 	if (*s == '-')
//| 		++s;
//| 	if (base == 10) {
//| 		while (EVUTIL_ISDIGIT_(*s))
//| 			++s;
//| 	} else {
//| 		while (EVUTIL_ISXDIGIT_(*s))
//| 			++s;
//| 	}
//| 	if (endptr)
//| 		*endptr = (char*) s;
//| 	return r;
//| #else
//| #error "I don't know how to parse 64-bit integers."
//| #endif
//| }
//|
//| #ifdef _WIN32
//| int
//| evutil_socket_geterror(evutil_socket_t sock)
//| {
//| 	int optval, optvallen=sizeof(optval);
//| 	int err = WSAGetLastError();
//| 	if (err == WSAEWOULDBLOCK && sock >= 0) {
//| 		if (getsockopt(sock, SOL_SOCKET, SO_ERROR, (void*)&optval,
//| 					   &optvallen))
//| 			return err;
//| 		if (optval)
//| 			return optval;
//| 	}
//| 	return err;
//| }
//| #endif
//|
//| /* XXX we should use an enum here. */
//| /* 2 for connection refused, 1 for connected, 0 for not yet, -1 for error. */
//| int
//| evutil_socket_connect_(evutil_socket_t *fd_ptr, const struct sockaddr *sa, int socklen)
//| {
//| 	int made_fd = 0;
//|
//| 	if (*fd_ptr < 0) {
//| 		if ((*fd_ptr = socket(sa->sa_family, SOCK_STREAM, 0)) < 0)
//| 			goto err;
//| 		made_fd = 1;
//| 		if (evutil_make_socket_nonblocking(*fd_ptr) < 0) {
//| 			goto err;
//| 		}
//| 	}
//|
//| 	if (connect(*fd_ptr, sa, socklen) < 0) {
//| 		int e = evutil_socket_geterror(*fd_ptr);
//| 		if (EVUTIL_ERR_CONNECT_RETRIABLE(e))
//| 			return 0;
//| 		if (EVUTIL_ERR_CONNECT_REFUSED(e))
//| 			return 2;
//| 		goto err;
//| 	} else {
//| 		return 1;
//| 	}
//|
//| err:
//| 	if (made_fd) {
//| 		evutil_closesocket(*fd_ptr);
//| 		*fd_ptr = -1;
//| 	}
//| 	return -1;
//| }
//|
//| /* Check whether a socket on which we called connect() is done
//|    connecting. Return 1 for connected, 0 for not yet, -1 for error.  In the
//|    error case, set the current socket errno to the error that happened during
//|    the connect operation. */
//| int
//| evutil_socket_finished_connecting_(evutil_socket_t fd)
//| {
//| 	int e;
//| 	ev_socklen_t elen = sizeof(e);
//|
//| 	if (getsockopt(fd, SOL_SOCKET, SO_ERROR, (void*)&e, &elen) < 0)
//| 		return -1;
//|
//| 	if (e) {
//| 		if (EVUTIL_ERR_CONNECT_RETRIABLE(e))
//| 			return 0;
//| 		EVUTIL_SET_SOCKET_ERROR(e);
//| 		return -1;
//| 	}
//|
//| 	return 1;
//| }
//|
//| #if (EVUTIL_AI_PASSIVE|EVUTIL_AI_CANONNAME|EVUTIL_AI_NUMERICHOST| \
//|      EVUTIL_AI_NUMERICSERV|EVUTIL_AI_V4MAPPED|EVUTIL_AI_ALL| \
//|      EVUTIL_AI_ADDRCONFIG) != \
//|     (EVUTIL_AI_PASSIVE^EVUTIL_AI_CANONNAME^EVUTIL_AI_NUMERICHOST^ \
//|      EVUTIL_AI_NUMERICSERV^EVUTIL_AI_V4MAPPED^EVUTIL_AI_ALL^ \
//|      EVUTIL_AI_ADDRCONFIG)
//| #error "Some of our EVUTIL_AI_* flags seem to overlap with system AI_* flags"
//| #endif
//|
//| /* We sometimes need to know whether we have an ipv4 address and whether we
//|    have an ipv6 address. If 'have_checked_interfaces', then we've already done
//|    the test.  If 'had_ipv4_address', then it turns out we had an ipv4 address.
//|    If 'had_ipv6_address', then it turns out we had an ipv6 address.   These are
//|    set by evutil_check_interfaces. */
//| static int have_checked_interfaces, had_ipv4_address, had_ipv6_address;
//|
//| /* True iff the IPv4 address 'addr', in host order, is in 127.0.0.0/8 */
//| static inline int evutil_v4addr_is_localhost(ev_uint32_t addr)
//| { return addr>>24 == 127; }
//|
//| /* True iff the IPv4 address 'addr', in host order, is link-local
//|  * 169.254.0.0/16 (RFC3927) */
//| static inline int evutil_v4addr_is_linklocal(ev_uint32_t addr)
//| { return ((addr & 0xffff0000U) == 0xa9fe0000U); }
//|
//| /* True iff the IPv4 address 'addr', in host order, is a class D
//|  * (multiclass) address.  */
//| static inline int evutil_v4addr_is_classd(ev_uint32_t addr)
//| { return ((addr>>24) & 0xf0) == 0xe0; }
//|
//| int
//| evutil_v4addr_is_local_(const struct in_addr *in)
//| {
//| 	const ev_uint32_t addr = ntohl(in->s_addr);
//| 	return addr == INADDR_ANY ||
//| 		evutil_v4addr_is_localhost(addr) ||
//| 		evutil_v4addr_is_linklocal(addr) ||
//| 		evutil_v4addr_is_classd(addr);
//| }
//| int
//| evutil_v6addr_is_local_(const struct in6_addr *in)
//| {
//| 	static const char ZEROES[] =
//| 		"\x00\x00\x00\x00\x00\x00\x00\x00"
//| 		"\x00\x00\x00\x00\x00\x00\x00\x00";
//|
//| 	const unsigned char *addr = (const unsigned char *)in->s6_addr;
//| 	return !memcmp(addr, ZEROES, 8) ||
//| 		((addr[0] & 0xfe) == 0xfc) ||
//| 		(addr[0] == 0xfe && (addr[1] & 0xc0) == 0x80) ||
//| 		(addr[0] == 0xfe && (addr[1] & 0xc0) == 0xc0) ||
//| 		(addr[0] == 0xff);
//| }
//|
//| static void
//| evutil_found_ifaddr(const struct sockaddr *sa)
//| {
//| 	if (sa->sa_family == AF_INET) {
//| 		const struct sockaddr_in *sin = (struct sockaddr_in *)sa;
//| 		if (!evutil_v4addr_is_local_(&sin->sin_addr)) {
//| 			event_debug(("Detected an IPv4 interface"));
//| 			had_ipv4_address = 1;
//| 		}
//| 	} else if (sa->sa_family == AF_INET6) {
//| 		const struct sockaddr_in6 *sin6 = (struct sockaddr_in6 *)sa;
//| 		if (!evutil_v6addr_is_local_(&sin6->sin6_addr)) {
//| 			event_debug(("Detected an IPv6 interface"));
//| 			had_ipv6_address = 1;
//| 		}
//| 	}
//| }
//|
//| #ifdef _WIN32
//| typedef ULONG (WINAPI *GetAdaptersAddresses_fn_t)(
//|               ULONG, ULONG, PVOID, PIP_ADAPTER_ADDRESSES, PULONG);
//| #endif
//|
//| static int
//| evutil_check_ifaddrs(void)
//| {
//| #if defined(EVENT__HAVE_GETIFADDRS)
//| 	/* Most free Unixy systems provide getifaddrs, which gives us a linked list
//| 	 * of struct ifaddrs. */
//| 	struct ifaddrs *ifa = NULL;
//| 	const struct ifaddrs *i;
//| 	if (getifaddrs(&ifa) < 0) {
//| 		event_warn("Unable to call getifaddrs()");
//| 		return -1;
//| 	}
//|
//| 	for (i = ifa; i; i = i->ifa_next) {
//| 		if (!i->ifa_addr)
//| 			continue;
//| 		evutil_found_ifaddr(i->ifa_addr);
//| 	}
//|
//| 	freeifaddrs(ifa);
//| 	return 0;
//| #elif defined(_WIN32)
//| 	/* Windows XP began to provide GetAdaptersAddresses. Windows 2000 had a
//| 	   "GetAdaptersInfo", but that's deprecated; let's just try
//| 	   GetAdaptersAddresses and fall back to connect+getsockname.
//| 	*/
//| 	HMODULE lib = evutil_load_windows_system_library_(TEXT("iphlpapi.dll"));
//| 	GetAdaptersAddresses_fn_t fn;
//| 	ULONG size, res;
//| 	IP_ADAPTER_ADDRESSES *addresses = NULL, *address;
//| 	int result = -1;
//|
//| #define FLAGS (GAA_FLAG_SKIP_ANYCAST | \
//|                GAA_FLAG_SKIP_MULTICAST | \
//|                GAA_FLAG_SKIP_DNS_SERVER)
//|
//| 	if (!lib)
//| 		goto done;
//|
//| 	if (!(fn = (GetAdaptersAddresses_fn_t) GetProcAddress(lib, "GetAdaptersAddresses")))
//| 		goto done;
//|
//| 	/* Guess how much space we need. */
//| 	size = 15*1024;
//| 	addresses = mm_malloc(size);
//| 	if (!addresses)
//| 		goto done;
//| 	res = fn(AF_UNSPEC, FLAGS, NULL, addresses, &size);
//| 	if (res == ERROR_BUFFER_OVERFLOW) {
//| 		/* we didn't guess that we needed enough space; try again */
//| 		mm_free(addresses);
//| 		addresses = mm_malloc(size);
//| 		if (!addresses)
//| 			goto done;
//| 		res = fn(AF_UNSPEC, FLAGS, NULL, addresses, &size);
//| 	}
//| 	if (res != NO_ERROR)
//| 		goto done;
//|
//| 	for (address = addresses; address; address = address->Next) {
//| 		IP_ADAPTER_UNICAST_ADDRESS *a;
//| 		for (a = address->FirstUnicastAddress; a; a = a->Next) {
//| 			/* Yes, it's a linked list inside a linked list */
//| 			struct sockaddr *sa = a->Address.lpSockaddr;
//| 			evutil_found_ifaddr(sa);
//| 		}
//| 	}
//|
//| 	result = 0;
//| done:
//| 	if (lib)
//| 		FreeLibrary(lib);
//| 	if (addresses)
//| 		mm_free(addresses);
//| 	return result;
//| #else
//| 	return -1;
//| #endif
//| }
//|
//| /* Test whether we have an ipv4 interface and an ipv6 interface.  Return 0 if
//|  * the test seemed successful. */
//| static int
//| evutil_check_interfaces(void)
//| {
//| 	evutil_socket_t fd = -1;
//| 	struct sockaddr_in sin, sin_out;
//| 	struct sockaddr_in6 sin6, sin6_out;
//| 	ev_socklen_t sin_out_len = sizeof(sin_out);
//| 	ev_socklen_t sin6_out_len = sizeof(sin6_out);
//| 	int r;
//| 	if (have_checked_interfaces)
//| 		return 0;
//|
//| 	/* From this point on we have done the ipv4/ipv6 interface check */
//| 	have_checked_interfaces = 1;
//|
//| 	if (evutil_check_ifaddrs() == 0) {
//| 		/* Use a nice sane interface, if this system has one. */
//| 		return 0;
//| 	}
//|
//| 	/* Ugh. There was no nice sane interface.  So to check whether we have
//| 	 * an interface open for a given protocol, will try to make a UDP
//| 	 * 'connection' to a remote host on the internet.  We don't actually
//| 	 * use it, so the address doesn't matter, but we want to pick one that
//| 	 * keep us from using a host- or link-local interface. */
//| 	memset(&sin, 0, sizeof(sin));
//| 	sin.sin_family = AF_INET;
//| 	sin.sin_port = htons(53);
//| 	r = evutil_inet_pton(AF_INET, "18.244.0.188", &sin.sin_addr);
//| 	EVUTIL_ASSERT(r);
//|
//| 	memset(&sin6, 0, sizeof(sin6));
//| 	sin6.sin6_family = AF_INET6;
//| 	sin6.sin6_port = htons(53);
//| 	r = evutil_inet_pton(AF_INET6, "2001:4860:b002::68", &sin6.sin6_addr);
//| 	EVUTIL_ASSERT(r);
//|
//| 	memset(&sin_out, 0, sizeof(sin_out));
//| 	memset(&sin6_out, 0, sizeof(sin6_out));
//|
//| 	/* XXX some errnos mean 'no address'; some mean 'not enough sockets'. */
//| 	if ((fd = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP)) >= 0 &&
//| 	    connect(fd, (struct sockaddr*)&sin, sizeof(sin)) == 0 &&
//| 	    getsockname(fd, (struct sockaddr*)&sin_out, &sin_out_len) == 0) {
//| 		/* We might have an IPv4 interface. */
//| 		evutil_found_ifaddr((struct sockaddr*) &sin_out);
//| 	}
//| 	if (fd >= 0)
//| 		evutil_closesocket(fd);
//|
//| 	if ((fd = socket(AF_INET6, SOCK_DGRAM, IPPROTO_UDP)) >= 0 &&
//| 	    connect(fd, (struct sockaddr*)&sin6, sizeof(sin6)) == 0 &&
//| 	    getsockname(fd, (struct sockaddr*)&sin6_out, &sin6_out_len) == 0) {
//| 		/* We might have an IPv6 interface. */
//| 		evutil_found_ifaddr((struct sockaddr*) &sin6_out);
//| 	}
//|
//| 	if (fd >= 0)
//| 		evutil_closesocket(fd);
//|
//| 	return 0;
//| }
//|
//| /* Internal addrinfo flag.  This one is set when we allocate the addrinfo from
//|  * inside libevent.  Otherwise, the built-in getaddrinfo() function allocated
//|  * it, and we should trust what they said.
//|  **/
//| #define EVUTIL_AI_LIBEVENT_ALLOCATED 0x80000000
//|
//| /* Helper: construct a new addrinfo containing the socket address in
//|  * 'sa', which must be a sockaddr_in or a sockaddr_in6.  Take the
//|  * socktype and protocol info from hints.  If they weren't set, then
//|  * allocate both a TCP and a UDP addrinfo.
//|  */
//| struct evutil_addrinfo *
//| evutil_new_addrinfo_(struct sockaddr *sa, ev_socklen_t socklen,
//|     const struct evutil_addrinfo *hints)
//| {
//| 	struct evutil_addrinfo *res;
//| 	EVUTIL_ASSERT(hints);
//|
//| 	if (hints->ai_socktype == 0 && hints->ai_protocol == 0) {
//| 		/* Indecisive user! Give them a UDP and a TCP. */
//| 		struct evutil_addrinfo *r1, *r2;
//| 		struct evutil_addrinfo tmp;
//| 		memcpy(&tmp, hints, sizeof(tmp));
//| 		tmp.ai_socktype = SOCK_STREAM; tmp.ai_protocol = IPPROTO_TCP;
//| 		r1 = evutil_new_addrinfo_(sa, socklen, &tmp);
//| 		if (!r1)
//| 			return NULL;
//| 		tmp.ai_socktype = SOCK_DGRAM; tmp.ai_protocol = IPPROTO_UDP;
//| 		r2 = evutil_new_addrinfo_(sa, socklen, &tmp);
//| 		if (!r2) {
//| 			evutil_freeaddrinfo(r1);
//| 			return NULL;
//| 		}
//| 		r1->ai_next = r2;
//| 		return r1;
//| 	}
//|
//| 	/* We're going to allocate extra space to hold the sockaddr. */
//| 	res = mm_calloc(1,sizeof(struct evutil_addrinfo)+socklen);
//| 	if (!res)
//| 		return NULL;
//| 	res->ai_addr = (struct sockaddr*)
//| 	    (((char*)res) + sizeof(struct evutil_addrinfo));
//| 	memcpy(res->ai_addr, sa, socklen);
//| 	res->ai_addrlen = socklen;
//| 	res->ai_family = sa->sa_family; /* Same or not? XXX */
//| 	res->ai_flags = EVUTIL_AI_LIBEVENT_ALLOCATED;
//| 	res->ai_socktype = hints->ai_socktype;
//| 	res->ai_protocol = hints->ai_protocol;
//|
//| 	return res;
//| }
//|
//| /* Append the addrinfo 'append' to the end of 'first', and return the start of
//|  * the list.  Either element can be NULL, in which case we return the element
//|  * that is not NULL. */
//| struct evutil_addrinfo *
//| evutil_addrinfo_append_(struct evutil_addrinfo *first,
//|     struct evutil_addrinfo *append)
//| {
//| 	struct evutil_addrinfo *ai = first;
//| 	if (!ai)
//| 		return append;
//| 	while (ai->ai_next)
//| 		ai = ai->ai_next;
//| 	ai->ai_next = append;
//|
//| 	return first;
//| }
//|
//| static int
//| parse_numeric_servname(const char *servname)
//| {
//| 	int n;
//| 	char *endptr=NULL;
//| 	n = (int) strtol(servname, &endptr, 10);
//| 	if (n>=0 && n <= 65535 && servname[0] && endptr && !endptr[0])
//| 		return n;
//| 	else
//| 		return -1;
//| }
//|
//| /** Parse a service name in 'servname', which can be a decimal port.
//|  * Return the port number, or -1 on error.
//|  */
//| static int
//| evutil_parse_servname(const char *servname, const char *protocol,
//|     const struct evutil_addrinfo *hints)
//| {
//| 	int n = parse_numeric_servname(servname);
//| 	if (n>=0)
//| 		return n;
//| #if defined(EVENT__HAVE_GETSERVBYNAME) || defined(_WIN32)
//| 	if (!(hints->ai_flags & EVUTIL_AI_NUMERICSERV)) {
//| 		struct servent *ent = getservbyname(servname, protocol);
//| 		if (ent) {
//| 			return ntohs(ent->s_port);
//| 		}
//| 	}
//| #endif
//| 	return -1;
//| }
//|
//| /* Return a string corresponding to a protocol number that we can pass to
//|  * getservyname.  */
//| static const char *
//| evutil_unparse_protoname(int proto)
//| {
//| 	switch (proto) {
//| 	case 0:
//| 		return NULL;
//| 	case IPPROTO_TCP:
//| 		return "tcp";
//| 	case IPPROTO_UDP:
//| 		return "udp";
//| #ifdef IPPROTO_SCTP
//| 	case IPPROTO_SCTP:
//| 		return "sctp";
//| #endif
//| 	default:
//| #ifdef EVENT__HAVE_GETPROTOBYNUMBER
//| 		{
//| 			struct protoent *ent = getprotobynumber(proto);
//| 			if (ent)
//| 				return ent->p_name;
//| 		}
//| #endif
//| 		return NULL;
//| 	}
//| }
//|
//| static void
//| evutil_getaddrinfo_infer_protocols(struct evutil_addrinfo *hints)
//| {
//| 	/* If we can guess the protocol from the socktype, do so. */
//| 	if (!hints->ai_protocol && hints->ai_socktype) {
//| 		if (hints->ai_socktype == SOCK_DGRAM)
//| 			hints->ai_protocol = IPPROTO_UDP;
//| 		else if (hints->ai_socktype == SOCK_STREAM)
//| 			hints->ai_protocol = IPPROTO_TCP;
//| 	}
//|
//| 	/* Set the socktype if it isn't set. */
//| 	if (!hints->ai_socktype && hints->ai_protocol) {
//| 		if (hints->ai_protocol == IPPROTO_UDP)
//| 			hints->ai_socktype = SOCK_DGRAM;
//| 		else if (hints->ai_protocol == IPPROTO_TCP)
//| 			hints->ai_socktype = SOCK_STREAM;
//| #ifdef IPPROTO_SCTP
//| 		else if (hints->ai_protocol == IPPROTO_SCTP)
//| 			hints->ai_socktype = SOCK_STREAM;
//| #endif
//| 	}
//| }
//|
//| #if AF_UNSPEC != PF_UNSPEC
//| #error "I cannot build on a system where AF_UNSPEC != PF_UNSPEC"
//| #endif
//|
//| /** Implements the part of looking up hosts by name that's common to both
//|  * the blocking and nonblocking resolver:
//|  *   - Adjust 'hints' to have a reasonable socktype and protocol.
//|  *   - Look up the port based on 'servname', and store it in *portnum,
//|  *   - Handle the nodename==NULL case
//|  *   - Handle some invalid arguments cases.
//|  *   - Handle the cases where nodename is an IPv4 or IPv6 address.
//|  *
//|  * If we need the resolver to look up the hostname, we return
//|  * EVUTIL_EAI_NEED_RESOLVE.  Otherwise, we can completely implement
//|  * getaddrinfo: we return 0 or an appropriate EVUTIL_EAI_* error, and
//|  * set *res as getaddrinfo would.
//|  */
//| int
//| evutil_getaddrinfo_common_(const char *nodename, const char *servname,
//|     struct evutil_addrinfo *hints, struct evutil_addrinfo **res, int *portnum)
//| {
//| 	int port = 0;
//| 	unsigned int if_index;
//| 	const char *pname;
//|
//| 	if (nodename == NULL && servname == NULL)
//| 		return EVUTIL_EAI_NONAME;
//|
//| 	/* We only understand 3 families */
//| 	if (hints->ai_family != PF_UNSPEC && hints->ai_family != PF_INET &&
//| 	    hints->ai_family != PF_INET6)
//| 		return EVUTIL_EAI_FAMILY;
//|
//| 	evutil_getaddrinfo_infer_protocols(hints);
//|
//| 	/* Look up the port number and protocol, if possible. */
//| 	pname = evutil_unparse_protoname(hints->ai_protocol);
//| 	if (servname) {
//| 		/* XXXX We could look at the protocol we got back from
//| 		 * getservbyname, but it doesn't seem too useful. */
//| 		port = evutil_parse_servname(servname, pname, hints);
//| 		if (port < 0) {
//| 			return EVUTIL_EAI_NONAME;
//| 		}
//| 	}
//|
//| 	/* If we have no node name, then we're supposed to bind to 'any' and
//| 	 * connect to localhost. */
//| 	if (nodename == NULL) {
//| 		struct evutil_addrinfo *res4=NULL, *res6=NULL;
//| 		if (hints->ai_family != PF_INET) { /* INET6 or UNSPEC. */
//| 			struct sockaddr_in6 sin6;
//| 			memset(&sin6, 0, sizeof(sin6));
//| 			sin6.sin6_family = AF_INET6;
//| 			sin6.sin6_port = htons(port);
//| 			if (hints->ai_flags & EVUTIL_AI_PASSIVE) {
//| 				/* Bind to :: */
//| 			} else {
//| 				/* connect to ::1 */
//| 				sin6.sin6_addr.s6_addr[15] = 1;
//| 			}
//| 			res6 = evutil_new_addrinfo_((struct sockaddr*)&sin6,
//| 			    sizeof(sin6), hints);
//| 			if (!res6)
//| 				return EVUTIL_EAI_MEMORY;
//| 		}
//|
//| 		if (hints->ai_family != PF_INET6) { /* INET or UNSPEC */
//| 			struct sockaddr_in sin;
//| 			memset(&sin, 0, sizeof(sin));
//| 			sin.sin_family = AF_INET;
//| 			sin.sin_port = htons(port);
//| 			if (hints->ai_flags & EVUTIL_AI_PASSIVE) {
//| 				/* Bind to 0.0.0.0 */
//| 			} else {
//| 				/* connect to 127.0.0.1 */
//| 				sin.sin_addr.s_addr = htonl(0x7f000001);
//| 			}
//| 			res4 = evutil_new_addrinfo_((struct sockaddr*)&sin,
//| 			    sizeof(sin), hints);
//| 			if (!res4) {
//| 				if (res6)
//| 					evutil_freeaddrinfo(res6);
//| 				return EVUTIL_EAI_MEMORY;
//| 			}
//| 		}
//| 		*res = evutil_addrinfo_append_(res4, res6);
//| 		return 0;
//| 	}
//|
//| 	/* If we can, we should try to parse the hostname without resolving
//| 	 * it. */
//| 	/* Try ipv6. */
//| 	if (hints->ai_family == PF_INET6 || hints->ai_family == PF_UNSPEC) {
//| 		struct sockaddr_in6 sin6;
//| 		memset(&sin6, 0, sizeof(sin6));
//| 		if (1 == evutil_inet_pton_scope(
//| 			AF_INET6, nodename, &sin6.sin6_addr, &if_index)) {
//| 			/* Got an ipv6 address. */
//| 			sin6.sin6_family = AF_INET6;
//| 			sin6.sin6_port = htons(port);
//| 			sin6.sin6_scope_id = if_index;
//| 			*res = evutil_new_addrinfo_((struct sockaddr*)&sin6,
//| 			    sizeof(sin6), hints);
//| 			if (!*res)
//| 				return EVUTIL_EAI_MEMORY;
//| 			return 0;
//| 		}
//| 	}
//|
//| 	/* Try ipv4. */
//| 	if (hints->ai_family == PF_INET || hints->ai_family == PF_UNSPEC) {
//| 		struct sockaddr_in sin;
//| 		memset(&sin, 0, sizeof(sin));
//| 		if (1==evutil_inet_pton(AF_INET, nodename, &sin.sin_addr)) {
//| 			/* Got an ipv4 address. */
//| 			sin.sin_family = AF_INET;
//| 			sin.sin_port = htons(port);
//| 			*res = evutil_new_addrinfo_((struct sockaddr*)&sin,
//| 			    sizeof(sin), hints);
//| 			if (!*res)
//| 				return EVUTIL_EAI_MEMORY;
//| 			return 0;
//| 		}
//| 	}
//|
//|
//| 	/* If we have reached this point, we definitely need to do a DNS
//| 	 * lookup. */
//| 	if ((hints->ai_flags & EVUTIL_AI_NUMERICHOST)) {
//| 		/* If we're not allowed to do one, then say so. */
//| 		return EVUTIL_EAI_NONAME;
//| 	}
//| 	*portnum = port;
//| 	return EVUTIL_EAI_NEED_RESOLVE;
//| }
//|
//| #ifdef EVENT__HAVE_GETADDRINFO
//| #define USE_NATIVE_GETADDRINFO
//| #endif
//|
//| #ifdef USE_NATIVE_GETADDRINFO
//| /* A mask of all the flags that we declare, so we can clear them before calling
//|  * the native getaddrinfo */
//| static const unsigned int ALL_NONNATIVE_AI_FLAGS =
//| #ifndef AI_PASSIVE
//|     EVUTIL_AI_PASSIVE |
//| #endif
//| #ifndef AI_CANONNAME
//|     EVUTIL_AI_CANONNAME |
//| #endif
//| #ifndef AI_NUMERICHOST
//|     EVUTIL_AI_NUMERICHOST |
//| #endif
//| #ifndef AI_NUMERICSERV
//|     EVUTIL_AI_NUMERICSERV |
//| #endif
//| #ifndef AI_ADDRCONFIG
//|     EVUTIL_AI_ADDRCONFIG |
//| #endif
//| #ifndef AI_ALL
//|     EVUTIL_AI_ALL |
//| #endif
//| #ifndef AI_V4MAPPED
//|     EVUTIL_AI_V4MAPPED |
//| #endif
//|     EVUTIL_AI_LIBEVENT_ALLOCATED;
//|
//| static const unsigned int ALL_NATIVE_AI_FLAGS =
//| #ifdef AI_PASSIVE
//|     AI_PASSIVE |
//| #endif
//| #ifdef AI_CANONNAME
//|     AI_CANONNAME |
//| #endif
//| #ifdef AI_NUMERICHOST
//|     AI_NUMERICHOST |
//| #endif
//| #ifdef AI_NUMERICSERV
//|     AI_NUMERICSERV |
//| #endif
//| #ifdef AI_ADDRCONFIG
//|     AI_ADDRCONFIG |
//| #endif
//| #ifdef AI_ALL
//|     AI_ALL |
//| #endif
//| #ifdef AI_V4MAPPED
//|     AI_V4MAPPED |
//| #endif
//|     0;
//| #endif
//|
//| #ifndef USE_NATIVE_GETADDRINFO
//| /* Helper for systems with no getaddrinfo(): make one or more addrinfos out of
//|  * a struct hostent.
//|  */
//| static struct evutil_addrinfo *
//| addrinfo_from_hostent(const struct hostent *ent,
//|     int port, const struct evutil_addrinfo *hints)
//| {
//| 	int i;
//| 	struct sockaddr_in sin;
//| 	struct sockaddr_in6 sin6;
//| 	struct sockaddr *sa;
//| 	int socklen;
//| 	struct evutil_addrinfo *res=NULL, *ai;
//| 	void *addrp;
//|
//| 	if (ent->h_addrtype == PF_INET) {
//| 		memset(&sin, 0, sizeof(sin));
//| 		sin.sin_family = AF_INET;
//| 		sin.sin_port = htons(port);
//| 		sa = (struct sockaddr *)&sin;
//| 		socklen = sizeof(struct sockaddr_in);
//| 		addrp = &sin.sin_addr;
//| 		if (ent->h_length != sizeof(sin.sin_addr)) {
//| 			event_warnx("Weird h_length from gethostbyname");
//| 			return NULL;
//| 		}
//| 	} else if (ent->h_addrtype == PF_INET6) {
//| 		memset(&sin6, 0, sizeof(sin6));
//| 		sin6.sin6_family = AF_INET6;
//| 		sin6.sin6_port = htons(port);
//| 		sa = (struct sockaddr *)&sin6;
//| 		socklen = sizeof(struct sockaddr_in6);
//| 		addrp = &sin6.sin6_addr;
//| 		if (ent->h_length != sizeof(sin6.sin6_addr)) {
//| 			event_warnx("Weird h_length from gethostbyname");
//| 			return NULL;
//| 		}
//| 	} else
//| 		return NULL;
//|
//| 	for (i = 0; ent->h_addr_list[i]; ++i) {
//| 		memcpy(addrp, ent->h_addr_list[i], ent->h_length);
//| 		ai = evutil_new_addrinfo_(sa, socklen, hints);
//| 		if (!ai) {
//| 			evutil_freeaddrinfo(res);
//| 			return NULL;
//| 		}
//| 		res = evutil_addrinfo_append_(res, ai);
//| 	}
//|
//| 	if (res && ((hints->ai_flags & EVUTIL_AI_CANONNAME) && ent->h_name)) {
//| 		res->ai_canonname = mm_strdup(ent->h_name);
//| 		if (res->ai_canonname == NULL) {
//| 			evutil_freeaddrinfo(res);
//| 			return NULL;
//| 		}
//| 	}
//|
//| 	return res;
//| }
//| #endif
//|
//| /* If the EVUTIL_AI_ADDRCONFIG flag is set on hints->ai_flags, and
//|  * hints->ai_family is PF_UNSPEC, then revise the value of hints->ai_family so
//|  * that we'll only get addresses we could maybe connect to.
//|  */
//| void
//| evutil_adjust_hints_for_addrconfig_(struct evutil_addrinfo *hints)
//| {
//| 	if (!(hints->ai_flags & EVUTIL_AI_ADDRCONFIG))
//| 		return;
//| 	if (hints->ai_family != PF_UNSPEC)
//| 		return;
//| 	evutil_check_interfaces();
//| 	if (had_ipv4_address && !had_ipv6_address) {
//| 		hints->ai_family = PF_INET;
//| 	} else if (!had_ipv4_address && had_ipv6_address) {
//| 		hints->ai_family = PF_INET6;
//| 	}
//| }
//|
//| #ifdef USE_NATIVE_GETADDRINFO
//| static int need_numeric_port_hack_=0;
//| static int need_socktype_protocol_hack_=0;
//| static int tested_for_getaddrinfo_hacks=0;
//|
//| /* Some older BSDs (like OpenBSD up to 4.6) used to believe that
//|    giving a numeric port without giving an ai_socktype was verboten.
//|    We test for this so we can apply an appropriate workaround.  If it
//|    turns out that the bug is present, then:
//|
//|     - If nodename==NULL and servname is numeric, we build an answer
//|       ourselves using evutil_getaddrinfo_common_().
//|
//|     - If nodename!=NULL and servname is numeric, then we set
//|       servname=NULL when calling getaddrinfo, and post-process the
//|       result to set the ports on it.
//|
//|    We test for this bug at runtime, since otherwise we can't have the
//|    same binary run on multiple BSD versions.
//|
//|    - Some versions of Solaris believe that it's nice to leave to protocol
//|      field set to 0.  We test for this so we can apply an appropriate
//|      workaround.
//| */
//| static struct evutil_addrinfo *ai_find_protocol(struct evutil_addrinfo *ai)
//| {
//| 	while (ai) {
//| 		if (ai->ai_protocol)
//| 			return ai;
//| 		ai = ai->ai_next;
//| 	}
//| 	return NULL;
//| }
//| static void
//| test_for_getaddrinfo_hacks(void)
//| {
//| 	int r, r2;
//| 	struct evutil_addrinfo *ai=NULL, *ai2=NULL, *ai3=NULL;
//| 	struct evutil_addrinfo hints;
//|
//| 	memset(&hints,0,sizeof(hints));
//| 	hints.ai_family = PF_UNSPEC;
//| 	hints.ai_flags =
//| #ifdef AI_NUMERICHOST
//| 	    AI_NUMERICHOST |
//| #endif
//| #ifdef AI_NUMERICSERV
//| 	    AI_NUMERICSERV |
//| #endif
//| 	    0;
//| 	r = getaddrinfo("1.2.3.4", "80", &hints, &ai);
//| 	getaddrinfo("1.2.3.4", NULL, &hints, &ai3);
//| 	hints.ai_socktype = SOCK_STREAM;
//| 	r2 = getaddrinfo("1.2.3.4", "80", &hints, &ai2);
//| 	if (r2 == 0 && r != 0) {
//| 		need_numeric_port_hack_=1;
//| 	}
//| 	if (!ai_find_protocol(ai2) || !ai_find_protocol(ai3)) {
//| 		need_socktype_protocol_hack_=1;
//| 	}
//|
//| 	if (ai)
//| 		freeaddrinfo(ai);
//| 	if (ai2)
//| 		freeaddrinfo(ai2);
//| 	if (ai3)
//| 		freeaddrinfo(ai3);
//| 	tested_for_getaddrinfo_hacks=1;
//| }
//|
//| static inline int
//| need_numeric_port_hack(void)
//| {
//| 	if (!tested_for_getaddrinfo_hacks)
//| 		test_for_getaddrinfo_hacks();
//| 	return need_numeric_port_hack_;
//| }
//|
//| static inline int
//| need_socktype_protocol_hack(void)
//| {
//| 	if (!tested_for_getaddrinfo_hacks)
//| 		test_for_getaddrinfo_hacks();
//| 	return need_socktype_protocol_hack_;
//| }
//|
//| static void
//| apply_numeric_port_hack(int port, struct evutil_addrinfo **ai)
//| {
//| 	/* Now we run through the list and set the ports on all of the
//| 	 * results where ports would make sense. */
//| 	for ( ; *ai; ai = &(*ai)->ai_next) {
//| 		struct sockaddr *sa = (*ai)->ai_addr;
//| 		if (sa && sa->sa_family == AF_INET) {
//| 			struct sockaddr_in *sin = (struct sockaddr_in*)sa;
//| 			sin->sin_port = htons(port);
//| 		} else if (sa && sa->sa_family == AF_INET6) {
//| 			struct sockaddr_in6 *sin6 = (struct sockaddr_in6*)sa;
//| 			sin6->sin6_port = htons(port);
//| 		} else {
//| 			/* A numeric port makes no sense here; remove this one
//| 			 * from the list. */
//| 			struct evutil_addrinfo *victim = *ai;
//| 			*ai = victim->ai_next;
//| 			victim->ai_next = NULL;
//| 			freeaddrinfo(victim);
//| 		}
//| 	}
//| }
//|
//| static int
//| apply_socktype_protocol_hack(struct evutil_addrinfo *ai)
//| {
//| 	struct evutil_addrinfo *ai_new;
//| 	for (; ai; ai = ai->ai_next) {
//| 		evutil_getaddrinfo_infer_protocols(ai);
//| 		if (ai->ai_socktype || ai->ai_protocol)
//| 			continue;
//| 		ai_new = mm_malloc(sizeof(*ai_new));
//| 		if (!ai_new)
//| 			return -1;
//| 		memcpy(ai_new, ai, sizeof(*ai_new));
//| 		ai->ai_socktype = SOCK_STREAM;
//| 		ai->ai_protocol = IPPROTO_TCP;
//| 		ai_new->ai_socktype = SOCK_DGRAM;
//| 		ai_new->ai_protocol = IPPROTO_UDP;
//|
//| 		ai_new->ai_next = ai->ai_next;
//| 		ai->ai_next = ai_new;
//| 	}
//| 	return 0;
//| }
//| #endif
//|
//| int
//| evutil_getaddrinfo(const char *nodename, const char *servname,
//|     const struct evutil_addrinfo *hints_in, struct evutil_addrinfo **res)
//| {
//| #ifdef USE_NATIVE_GETADDRINFO
//| 	struct evutil_addrinfo hints;
//| 	int portnum=-1, need_np_hack, err;
//|
//| 	if (hints_in) {
//| 		memcpy(&hints, hints_in, sizeof(hints));
//| 	} else {
//| 		memset(&hints, 0, sizeof(hints));
//| 		hints.ai_family = PF_UNSPEC;
//| 	}
//|
//| #ifndef AI_ADDRCONFIG
//| 	/* Not every system has AI_ADDRCONFIG, so fake it. */
//| 	if (hints.ai_family == PF_UNSPEC &&
//| 	    (hints.ai_flags & EVUTIL_AI_ADDRCONFIG)) {
//| 		evutil_adjust_hints_for_addrconfig_(&hints);
//| 	}
//| #endif
//|
//| #ifndef AI_NUMERICSERV
//| 	/* Not every system has AI_NUMERICSERV, so fake it. */
//| 	if (hints.ai_flags & EVUTIL_AI_NUMERICSERV) {
//| 		if (servname && parse_numeric_servname(servname)<0)
//| 			return EVUTIL_EAI_NONAME;
//| 	}
//| #endif
//|
//| 	/* Enough operating systems handle enough common non-resolve
//| 	 * cases here weirdly enough that we are better off just
//| 	 * overriding them.  For example:
//| 	 *
//| 	 * - Windows doesn't like to infer the protocol from the
//| 	 *   socket type, or fill in socket or protocol types much at
//| 	 *   all.  It also seems to do its own broken implicit
//| 	 *   always-on version of AI_ADDRCONFIG that keeps it from
//| 	 *   ever resolving even a literal IPv6 address when
//| 	 *   ai_addrtype is PF_UNSPEC.
//| 	 */
//| #ifdef _WIN32
//| 	{
//| 		int tmp_port;
//| 		err = evutil_getaddrinfo_common_(nodename,servname,&hints,
//| 		    res, &tmp_port);
//| 		if (err == 0 ||
//| 		    err == EVUTIL_EAI_MEMORY ||
//| 		    err == EVUTIL_EAI_NONAME)
//| 			return err;
//| 		/* If we make it here, the system getaddrinfo can
//| 		 * have a crack at it. */
//| 	}
//| #endif
//|
//| 	/* See documentation for need_numeric_port_hack above.*/
//| 	need_np_hack = need_numeric_port_hack() && servname && !hints.ai_socktype
//| 	    && ((portnum=parse_numeric_servname(servname)) >= 0);
//| 	if (need_np_hack) {
//| 		if (!nodename)
//| 			return evutil_getaddrinfo_common_(
//| 				NULL,servname,&hints, res, &portnum);
//| 		servname = NULL;
//| 	}
//|
//| 	if (need_socktype_protocol_hack()) {
//| 		evutil_getaddrinfo_infer_protocols(&hints);
//| 	}
//|
//| 	/* Make sure that we didn't actually steal any AI_FLAGS values that
//| 	 * the system is using.  (This is a constant expression, and should ge
//| 	 * optimized out.)
//| 	 *
//| 	 * XXXX Turn this into a compile-time failure rather than a run-time
//| 	 * failure.
//| 	 */
//| 	EVUTIL_ASSERT((ALL_NONNATIVE_AI_FLAGS & ALL_NATIVE_AI_FLAGS) == 0);
//|
//| 	/* Clear any flags that only libevent understands. */
//| 	hints.ai_flags &= ~ALL_NONNATIVE_AI_FLAGS;
//|
//| 	err = getaddrinfo(nodename, servname, &hints, res);
//| 	if (need_np_hack)
//| 		apply_numeric_port_hack(portnum, res);
//|
//| 	if (need_socktype_protocol_hack()) {
//| 		if (apply_socktype_protocol_hack(*res) < 0) {
//| 			evutil_freeaddrinfo(*res);
//| 			*res = NULL;
//| 			return EVUTIL_EAI_MEMORY;
//| 		}
//| 	}
//| 	return err;
//| #else
//| 	int port=0, err;
//| 	struct hostent *ent = NULL;
//| 	struct evutil_addrinfo hints;
//|
//| 	if (hints_in) {
//| 		memcpy(&hints, hints_in, sizeof(hints));
//| 	} else {
//| 		memset(&hints, 0, sizeof(hints));
//| 		hints.ai_family = PF_UNSPEC;
//| 	}
//|
//| 	evutil_adjust_hints_for_addrconfig_(&hints);
//|
//| 	err = evutil_getaddrinfo_common_(nodename, servname, &hints, res, &port);
//| 	if (err != EVUTIL_EAI_NEED_RESOLVE) {
//| 		/* We either succeeded or failed.  No need to continue */
//| 		return err;
//| 	}
//|
//| 	err = 0;
//| 	/* Use any of the various gethostbyname_r variants as available. */
//| 	{
//| #ifdef EVENT__HAVE_GETHOSTBYNAME_R_6_ARG
//| 		/* This one is what glibc provides. */
//| 		char buf[2048];
//| 		struct hostent hostent;
//| 		int r;
//| 		r = gethostbyname_r(nodename, &hostent, buf, sizeof(buf), &ent,
//| 		    &err);
//| #elif defined(EVENT__HAVE_GETHOSTBYNAME_R_5_ARG)
//| 		char buf[2048];
//| 		struct hostent hostent;
//| 		ent = gethostbyname_r(nodename, &hostent, buf, sizeof(buf),
//| 		    &err);
//| #elif defined(EVENT__HAVE_GETHOSTBYNAME_R_3_ARG)
//| 		struct hostent_data data;
//| 		struct hostent hostent;
//| 		memset(&data, 0, sizeof(data));
//| 		err = gethostbyname_r(nodename, &hostent, &data);
//| 		ent = err ? NULL : &hostent;
//| #else
//| 		/* fall back to gethostbyname. */
//| 		/* XXXX This needs a lock everywhere but Windows. */
//| 		ent = gethostbyname(nodename);
//| #ifdef _WIN32
//| 		err = WSAGetLastError();
//| #else
//| 		err = h_errno;
//| #endif
//| #endif
//|
//| 		/* Now we have either ent or err set. */
//| 		if (!ent) {
//| 			/* XXX is this right for windows ? */
//| 			switch (err) {
//| 			case TRY_AGAIN:
//| 				return EVUTIL_EAI_AGAIN;
//| 			case NO_RECOVERY:
//| 			default:
//| 				return EVUTIL_EAI_FAIL;
//| 			case HOST_NOT_FOUND:
//| 				return EVUTIL_EAI_NONAME;
//| 			case NO_ADDRESS:
//| #if NO_DATA != NO_ADDRESS
//| 			case NO_DATA:
//| #endif
//| 				return EVUTIL_EAI_NODATA;
//| 			}
//| 		}
//|
//| 		if (ent->h_addrtype != hints.ai_family &&
//| 		    hints.ai_family != PF_UNSPEC) {
//| 			/* This wasn't the type we were hoping for.  Too bad
//| 			 * we never had a chance to ask gethostbyname for what
//| 			 * we wanted. */
//| 			return EVUTIL_EAI_NONAME;
//| 		}
//|
//| 		/* Make sure we got _some_ answers. */
//| 		if (ent->h_length == 0)
//| 			return EVUTIL_EAI_NODATA;
//|
//| 		/* If we got an address type we don't know how to make a
//| 		   sockaddr for, give up. */
//| 		if (ent->h_addrtype != PF_INET && ent->h_addrtype != PF_INET6)
//| 			return EVUTIL_EAI_FAMILY;
//|
//| 		*res = addrinfo_from_hostent(ent, port, &hints);
//| 		if (! *res)
//| 			return EVUTIL_EAI_MEMORY;
//| 	}
//|
//| 	return 0;
//| #endif
//| }
//|
//| void
//| evutil_freeaddrinfo(struct evutil_addrinfo *ai)
//| {
//| #ifdef EVENT__HAVE_GETADDRINFO
//| 	if (!(ai->ai_flags & EVUTIL_AI_LIBEVENT_ALLOCATED)) {
//| 		freeaddrinfo(ai);
//| 		return;
//| 	}
//| #endif
//| 	while (ai) {
//| 		struct evutil_addrinfo *next = ai->ai_next;
//| 		if (ai->ai_canonname)
//| 			mm_free(ai->ai_canonname);
//| 		mm_free(ai);
//| 		ai = next;
//| 	}
//| }
//|
//| static evdns_getaddrinfo_fn evdns_getaddrinfo_impl = NULL;
//| static evdns_getaddrinfo_cancel_fn evdns_getaddrinfo_cancel_impl = NULL;
//|
//| void
//| evutil_set_evdns_getaddrinfo_fn_(evdns_getaddrinfo_fn fn)
//| {
//| 	if (!evdns_getaddrinfo_impl)
//| 		evdns_getaddrinfo_impl = fn;
//| }
//| void
//| evutil_set_evdns_getaddrinfo_cancel_fn_(evdns_getaddrinfo_cancel_fn fn)
//| {
//| 	if (!evdns_getaddrinfo_cancel_impl)
//| 		evdns_getaddrinfo_cancel_impl = fn;
//| }
//|
//| /* Internal helper function: act like evdns_getaddrinfo if dns_base is set;
//|  * otherwise do a blocking resolve and pass the result to the callback in the
//|  * way that evdns_getaddrinfo would.
//|  */
//| struct evdns_getaddrinfo_request *evutil_getaddrinfo_async_(
//|     struct evdns_base *dns_base,
//|     const char *nodename, const char *servname,
//|     const struct evutil_addrinfo *hints_in,
//|     void (*cb)(int, struct evutil_addrinfo *, void *), void *arg)
//| {
//| 	if (dns_base && evdns_getaddrinfo_impl) {
//| 		return evdns_getaddrinfo_impl(
//| 			dns_base, nodename, servname, hints_in, cb, arg);
//| 	} else {
//| 		struct evutil_addrinfo *ai=NULL;
//| 		int err;
//| 		err = evutil_getaddrinfo(nodename, servname, hints_in, &ai);
//| 		cb(err, ai, arg);
//| 		return NULL;
//| 	}
//| }
//|
//| void evutil_getaddrinfo_cancel_async_(struct evdns_getaddrinfo_request *data)
//| {
//| 	if (evdns_getaddrinfo_cancel_impl && data) {
//| 		evdns_getaddrinfo_cancel_impl(data);
//| 	}
//| }
//|
//| const char *
//| evutil_gai_strerror(int err)
//| {
//| 	/* As a sneaky side-benefit, this case statement will get most
//| 	 * compilers to tell us if any of the error codes we defined
//| 	 * conflict with the platform's native error codes. */
//| 	switch (err) {
//| 	case EVUTIL_EAI_CANCEL:
//| 		return "Request canceled";
//| 	case 0:
//| 		return "No error";
//|
//| 	case EVUTIL_EAI_ADDRFAMILY:
//| 		return "address family for nodename not supported";
//| 	case EVUTIL_EAI_AGAIN:
//| 		return "temporary failure in name resolution";
//| 	case EVUTIL_EAI_BADFLAGS:
//| 		return "invalid value for ai_flags";
//| 	case EVUTIL_EAI_FAIL:
//| 		return "non-recoverable failure in name resolution";
//| 	case EVUTIL_EAI_FAMILY:
//| 		return "ai_family not supported";
//| 	case EVUTIL_EAI_MEMORY:
//| 		return "memory allocation failure";
//| 	case EVUTIL_EAI_NODATA:
//| 		return "no address associated with nodename";
//| 	case EVUTIL_EAI_NONAME:
//| 		return "nodename nor servname provided, or not known";
//| 	case EVUTIL_EAI_SERVICE:
//| 		return "servname not supported for ai_socktype";
//| 	case EVUTIL_EAI_SOCKTYPE:
//| 		return "ai_socktype not supported";
//| 	case EVUTIL_EAI_SYSTEM:
//| 		return "system error";
//| 	default:
//| #if defined(USE_NATIVE_GETADDRINFO) && defined(_WIN32)
//| 		return gai_strerrorA(err);
//| #elif defined(USE_NATIVE_GETADDRINFO)
//| 		return gai_strerror(err);
//| #else
//| 		return "Unknown error code";
//| #endif
//| 	}
//| }
//|
//| #ifdef _WIN32
//| /* destructively remove a trailing line terminator from s */
//| static void
//| chomp (char *s)
//| {
//| 	size_t len;
//| 	if (s && (len = strlen (s)) > 0 && s[len - 1] == '\n') {
//| 		s[--len] = 0;
//| 		if (len > 0 && s[len - 1] == '\r')
//| 			s[--len] = 0;
//| 	}
//| }
//|
//| /* FormatMessage returns allocated strings, but evutil_socket_error_to_string
//|  * is supposed to return a string which is good indefinitely without having
//|  * to be freed.  To make this work without leaking memory, we cache the
//|  * string the first time FormatMessage is called on a particular error
//|  * code, and then return the cached string on subsequent calls with the
//|  * same code.  The strings aren't freed until libevent_global_shutdown
//|  * (or never).  We use a linked list to cache the errors, because we
//|  * only expect there to be a few dozen, and that should be fast enough.
//|  */
//|
//| struct cached_sock_errs_entry {
//| 	HT_ENTRY(cached_sock_errs_entry) node;
//| 	DWORD code;
//| 	char *msg; /* allocated with LocalAlloc; free with LocalFree */
//| };
//|
//| static inline unsigned
//| hash_cached_sock_errs(const struct cached_sock_errs_entry *e)
//| {
//| 	/* Use Murmur3's 32-bit finalizer as an integer hash function */
//| 	DWORD h = e->code;
//| 	h ^= h >> 16;
//| 	h *= 0x85ebca6b;
//| 	h ^= h >> 13;
//| 	h *= 0xc2b2ae35;
//| 	h ^= h >> 16;
//| 	return h;
//| }
//|
//| static inline int
//| eq_cached_sock_errs(const struct cached_sock_errs_entry *a,
//| 		    const struct cached_sock_errs_entry *b)
//| {
//| 	return a->code == b->code;
//| }
//|
//| #ifndef EVENT__DISABLE_THREAD_SUPPORT
//| static void *windows_socket_errors_lock_ = NULL;
//| #endif
//|
//| static HT_HEAD(cached_sock_errs_map, cached_sock_errs_entry)
//|      windows_socket_errors = HT_INITIALIZER();
//|
//| HT_PROTOTYPE(cached_sock_errs_map,
//| 	     cached_sock_errs_entry,
//| 	     node,
//| 	     hash_cached_sock_errs,
//| 	     eq_cached_sock_errs);
//|
//| HT_GENERATE(cached_sock_errs_map,
//| 	    cached_sock_errs_entry,
//| 	    node,
//| 	    hash_cached_sock_errs,
//| 	    eq_cached_sock_errs,
//| 	    0.5,
//| 	    mm_malloc,
//| 	    mm_realloc,
//| 	    mm_free);
//|
//| /** Equivalent to strerror, but for windows socket errors. */
//| const char *
//| evutil_socket_error_to_string(int errcode)
//| {
//| 	struct cached_sock_errs_entry *errs, *newerr, find;
//| 	char *msg = NULL;
//|
//| 	EVLOCK_LOCK(windows_socket_errors_lock_, 0);
//|
//| 	find.code = errcode;
//| 	errs = HT_FIND(cached_sock_errs_map, &windows_socket_errors, &find);
//| 	if (errs) {
//| 		msg = errs->msg;
//| 		goto done;
//| 	}
//|
//| 	if (0 != FormatMessageA(FORMAT_MESSAGE_FROM_SYSTEM |
//| 			       FORMAT_MESSAGE_IGNORE_INSERTS |
//| 			       FORMAT_MESSAGE_ALLOCATE_BUFFER,
//| 			       NULL, errcode, 0, (char *)&msg, 0, NULL))
//| 		chomp (msg);	/* because message has trailing newline */
//| 	else {
//| 		size_t len = 50;
//| 		/* use LocalAlloc because FormatMessage does */
//| 		msg = LocalAlloc(LMEM_FIXED, len);
//| 		if (!msg) {
//| 			msg = (char *)"LocalAlloc failed during Winsock error";
//| 			goto done;
//| 		}
//| 		evutil_snprintf(msg, len, "winsock error 0x%08x", errcode);
//| 	}
//|
//| 	newerr = (struct cached_sock_errs_entry *)
//| 		mm_malloc(sizeof (struct cached_sock_errs_entry));
//|
//| 	if (!newerr) {
//| 		LocalFree(msg);
//| 		msg = (char *)"malloc failed during Winsock error";
//| 		goto done;
//| 	}
//|
//| 	newerr->code = errcode;
//| 	newerr->msg = msg;
//| 	HT_INSERT(cached_sock_errs_map, &windows_socket_errors, newerr);
//|
//|  done:
//| 	EVLOCK_UNLOCK(windows_socket_errors_lock_, 0);
//|
//| 	return msg;
//| }
//|
//| #ifndef EVENT__DISABLE_THREAD_SUPPORT
//| int
//| evutil_global_setup_locks_(const int enable_locks)
//| {
//| 	EVTHREAD_SETUP_GLOBAL_LOCK(windows_socket_errors_lock_, 0);
//| 	return 0;
//| }
//| #endif
//|
//| static void
//| evutil_free_sock_err_globals(void)
//| {
//| 	struct cached_sock_errs_entry **errs, *tofree;
//|
//| 	for (errs = HT_START(cached_sock_errs_map, &windows_socket_errors)
//| 		     ; errs; ) {
//| 		tofree = *errs;
//| 		errs = HT_NEXT_RMV(cached_sock_errs_map,
//| 				   &windows_socket_errors,
//| 				   errs);
//| 		LocalFree(tofree->msg);
//| 		mm_free(tofree);
//| 	}
//|
//| 	HT_CLEAR(cached_sock_errs_map, &windows_socket_errors);
//|
//| #ifndef EVENT__DISABLE_THREAD_SUPPORT
//| 	if (windows_socket_errors_lock_ != NULL) {
//| 		EVTHREAD_FREE_LOCK(windows_socket_errors_lock_, 0);
//| 		windows_socket_errors_lock_ = NULL;
//| 	}
//| #endif
//| }
//|
//| #else
//|
//| #ifndef EVENT__DISABLE_THREAD_SUPPORT
//| int
//| evutil_global_setup_locks_(const int enable_locks)
//| {
//| 	return 0;
//| }
//| #endif
//|
//| static void
//| evutil_free_sock_err_globals(void)
//| {
//| }
//|
//| #endif
//|
//| int
//| evutil_snprintf(char *buf, size_t buflen, const char *format, ...)
//| {
//| 	int r;
//| 	va_list ap;
//| 	va_start(ap, format);
//| 	r = evutil_vsnprintf(buf, buflen, format, ap);
//| 	va_end(ap);
//| 	return r;
//| }
//|
//| int
//| evutil_vsnprintf(char *buf, size_t buflen, const char *format, va_list ap)
//| {
//| 	int r;
//| 	if (!buflen)
//| 		return 0;
//| #if (defined(_MSC_VER) && _MSC_VER < 1900) || (defined(WIN32) && (!defined(__USE_MINGW_ANSI_STDIO) || (__USE_MINGW_ANSI_STDIO + 0) == 0))
//| 	r = _vsnprintf(buf, buflen, format, ap);
//| 	if (r < 0)
//| 		r = _vscprintf(format, ap);
//| #elif defined(sgi)
//| 	/* Make sure we always use the correct vsnprintf on IRIX */
//| 	extern int      _xpg5_vsnprintf(char * __restrict,
//| 		__SGI_LIBC_NAMESPACE_QUALIFIER size_t,
//| 		const char * __restrict, /* va_list */ char *);
//|
//| 	r = _xpg5_vsnprintf(buf, buflen, format, ap);
//| #else
//| 	r = vsnprintf(buf, buflen, format, ap);
//| #endif
//| 	buf[buflen-1] = '\0';
//| 	return r;
//| }
//|
//| #define USE_INTERNAL_NTOP
//| #define USE_INTERNAL_PTON
//|
//| const char *
//| evutil_inet_ntop(int af, const void *src, char *dst, size_t len)
//| {
//| #if defined(EVENT__HAVE_INET_NTOP) && !defined(USE_INTERNAL_NTOP)
//| 	return inet_ntop(af, src, dst, len);
//| #else
//| 	if (af == AF_INET) {
//| 		const struct in_addr *in = src;
//| 		const ev_uint32_t a = ntohl(in->s_addr);
//| 		int r;
//| 		r = evutil_snprintf(dst, len, "%d.%d.%d.%d",
//| 		    (int)(ev_uint8_t)((a>>24)&0xff),
//| 		    (int)(ev_uint8_t)((a>>16)&0xff),
//| 		    (int)(ev_uint8_t)((a>>8 )&0xff),
//| 		    (int)(ev_uint8_t)((a    )&0xff));
//| 		if (r<0||(size_t)r>=len)
//| 			return NULL;
//| 		else
//| 			return dst;
//| #ifdef AF_INET6
//| 	} else if (af == AF_INET6) {
//| 		const struct in6_addr *addr = src;
//| 		char buf[64], *cp;
//| 		int longestGapLen = 0, longestGapPos = -1, i,
//| 			curGapPos = -1, curGapLen = 0;
//| 		ev_uint16_t words[8];
//| 		for (i = 0; i < 8; ++i) {
//| 			words[i] =
//| 			    (((ev_uint16_t)addr->s6_addr[2*i])<<8) + addr->s6_addr[2*i+1];
//| 		}
//| 		if (words[0] == 0 && words[1] == 0 && words[2] == 0 && words[3] == 0 &&
//| 		    words[4] == 0 && ((words[5] == 0 && words[6] && words[7]) ||
//| 			(words[5] == 0xffff))) {
//| 			/* This is an IPv4 address. */
//| 			if (words[5] == 0) {
//| 				evutil_snprintf(buf, sizeof(buf), "::%d.%d.%d.%d",
//| 				    addr->s6_addr[12], addr->s6_addr[13],
//| 				    addr->s6_addr[14], addr->s6_addr[15]);
//| 			} else {
//| 				evutil_snprintf(buf, sizeof(buf), "::%x:%d.%d.%d.%d", words[5],
//| 				    addr->s6_addr[12], addr->s6_addr[13],
//| 				    addr->s6_addr[14], addr->s6_addr[15]);
//| 			}
//| 			if (strlen(buf) > len)
//| 				return NULL;
//| 			strlcpy(dst, buf, len);
//| 			return dst;
//| 		}
//| 		i = 0;
//| 		while (i < 8) {
//| 			if (words[i] == 0) {
//| 				curGapPos = i++;
//| 				curGapLen = 1;
//| 				while (i<8 && words[i] == 0) {
//| 					++i; ++curGapLen;
//| 				}
//| 				if (curGapLen > longestGapLen) {
//| 					longestGapPos = curGapPos;
//| 					longestGapLen = curGapLen;
//| 				}
//| 			} else {
//| 				++i;
//| 			}
//| 		}
//| 		if (longestGapLen<=1)
//| 			longestGapPos = -1;
//|
//| 		cp = buf;
//| 		for (i = 0; i < 8; ++i) {
//| 			if (words[i] == 0 && longestGapPos == i) {
//| 				if (i == 0)
//| 					*cp++ = ':';
//| 				*cp++ = ':';
//| 				while (i < 8 && words[i] == 0)
//| 					++i;
//| 				--i; /* to compensate for loop increment. */
//| 			} else {
//| 				evutil_snprintf(cp,
//| 								sizeof(buf)-(cp-buf), "%x", (unsigned)words[i]);
//| 				cp += strlen(cp);
//| 				if (i != 7)
//| 					*cp++ = ':';
//| 			}
//| 		}
//| 		*cp = '\0';
//| 		if (strlen(buf) > len)
//| 			return NULL;
//| 		strlcpy(dst, buf, len);
//| 		return dst;
//| #endif
//| 	} else {
//| 		return NULL;
//| 	}
//| #endif
//| }
//|
//| int
//| evutil_inet_pton_scope(int af, const char *src, void *dst, unsigned *indexp)
//| {
//| 	int r;
//| 	unsigned if_index;
//| 	char *check, *cp, *tmp_src;
//|
//| 	*indexp = 0; /* Reasonable default */
//|
//| 	/* Bail out if not IPv6 */
//| 	if (af != AF_INET6)
//| 		return evutil_inet_pton(af, src, dst);
//|
//| 	cp = strchr(src, '%');
//|
//| 	/* Bail out if no zone ID */
//| 	if (cp == NULL)
//| 		return evutil_inet_pton(af, src, dst);
//|
//| 	if_index = if_nametoindex(cp + 1);
//| 	if (if_index == 0) {
//| 		/* Could be numeric */
//| 		if_index = strtoul(cp + 1, &check, 10);
//| 		if (check[0] != '\0')
//| 			return 0;
//| 	}
//| 	*indexp = if_index;
//| 	tmp_src = mm_strdup(src);
//| 	cp = strchr(tmp_src, '%');
//| 	*cp = '\0';
//| 	r = evutil_inet_pton(af, tmp_src, dst);
//| 	free(tmp_src);
//| 	return r;
//| }
//|
//| int
//| evutil_inet_pton(int af, const char *src, void *dst)
//| {
//| #if defined(EVENT__HAVE_INET_PTON) && !defined(USE_INTERNAL_PTON)
//| 	return inet_pton(af, src, dst);
//| #else
//| 	if (af == AF_INET) {
//| 		unsigned a,b,c,d;
//| 		char more;
//| 		struct in_addr *addr = dst;
//| 		if (sscanf(src, "%u.%u.%u.%u%c", &a,&b,&c,&d,&more) != 4)
//| 			return 0;
//| 		if (a > 255) return 0;
//| 		if (b > 255) return 0;
//| 		if (c > 255) return 0;
//| 		if (d > 255) return 0;
//| 		addr->s_addr = htonl((a<<24) | (b<<16) | (c<<8) | d);
//| 		return 1;
//| #ifdef AF_INET6
//| 	} else if (af == AF_INET6) {
//| 		struct in6_addr *out = dst;
//| 		ev_uint16_t words[8];
//| 		int gapPos = -1, i, setWords=0;
//| 		const char *dot = strchr(src, '.');
//| 		const char *eow; /* end of words. */
//| 		if (dot == src)
//| 			return 0;
//| 		else if (!dot)
//| 			eow = src+strlen(src);
//| 		else {
//| 			unsigned byte1,byte2,byte3,byte4;
//| 			char more;
//| 			for (eow = dot-1; eow >= src && EVUTIL_ISDIGIT_(*eow); --eow)
//| 				;
//| 			++eow;
//|
//| 			/* We use "scanf" because some platform inet_aton()s are too lax
//| 			 * about IPv4 addresses of the form "1.2.3" */
//| 			if (sscanf(eow, "%u.%u.%u.%u%c",
//| 					   &byte1,&byte2,&byte3,&byte4,&more) != 4)
//| 				return 0;
//|
//| 			if (byte1 > 255 ||
//| 			    byte2 > 255 ||
//| 			    byte3 > 255 ||
//| 			    byte4 > 255)
//| 				return 0;
//|
//| 			words[6] = (byte1<<8) | byte2;
//| 			words[7] = (byte3<<8) | byte4;
//| 			setWords += 2;
//| 		}
//|
//| 		i = 0;
//| 		while (src < eow) {
//| 			if (i > 7)
//| 				return 0;
//| 			if (EVUTIL_ISXDIGIT_(*src)) {
//| 				char *next;
//| 				long r = strtol(src, &next, 16);
//| 				if (next > 4+src)
//| 					return 0;
//| 				if (next == src)
//| 					return 0;
//| 				if (r<0 || r>65536)
//| 					return 0;
//|
//| 				words[i++] = (ev_uint16_t)r;
//| 				setWords++;
//| 				src = next;
//| 				if (*src != ':' && src != eow)
//| 					return 0;
//| 				++src;
//| 			} else if (*src == ':' && i > 0 && gapPos==-1) {
//| 				gapPos = i;
//| 				++src;
//| 			} else if (*src == ':' && i == 0 && src[1] == ':' && gapPos==-1) {
//| 				gapPos = i;
//| 				src += 2;
//| 			} else {
//| 				return 0;
//| 			}
//| 		}
//|
//| 		if (setWords > 8 ||
//| 			(setWords == 8 && gapPos != -1) ||
//| 			(setWords < 8 && gapPos == -1))
//| 			return 0;
//|
//| 		if (gapPos >= 0) {
//| 			int nToMove = setWords - (dot ? 2 : 0) - gapPos;
//| 			int gapLen = 8 - setWords;
//| 			/* assert(nToMove >= 0); */
//| 			if (nToMove < 0)
//| 				return -1; /* should be impossible */
//| 			memmove(&words[gapPos+gapLen], &words[gapPos],
//| 					sizeof(ev_uint16_t)*nToMove);
//| 			memset(&words[gapPos], 0, sizeof(ev_uint16_t)*gapLen);
//| 		}
//| 		for (i = 0; i < 8; ++i) {
//| 			out->s6_addr[2*i  ] = words[i] >> 8;
//| 			out->s6_addr[2*i+1] = words[i] & 0xff;
//| 		}
//|
//| 		return 1;
//| #endif
//| 	} else {
//| 		return -1;
//| 	}
//| #endif
//| }
//|
//| int
//| evutil_parse_sockaddr_port(const char *ip_as_string, struct sockaddr *out, int *outlen)
//| {
//| 	int port;
//| 	unsigned int if_index;
//| 	char buf[128];
//| 	const char *cp, *addr_part, *port_part;
//| 	int is_ipv6;
//| 	/* recognized formats are:
//| 	 * [ipv6]:port
//| 	 * ipv6
//| 	 * [ipv6]
//| 	 * ipv4:port
//| 	 * ipv4
//| 	 */
//|
//| 	cp = strchr(ip_as_string, ':');
//| 	if (*ip_as_string == '[') {
//| 		size_t len;
//| 		if (!(cp = strchr(ip_as_string, ']'))) {
//| 			return -1;
//| 		}
//| 		len = ( cp-(ip_as_string + 1) );
//| 		if (len > sizeof(buf)-1) {
//| 			return -1;
//| 		}
//| 		memcpy(buf, ip_as_string+1, len);
//| 		buf[len] = '\0';
//| 		addr_part = buf;
//| 		if (cp[1] == ':')
//| 			port_part = cp+2;
//| 		else
//| 			port_part = NULL;
//| 		is_ipv6 = 1;
//| 	} else if (cp && strchr(cp+1, ':')) {
//| 		is_ipv6 = 1;
//| 		addr_part = ip_as_string;
//| 		port_part = NULL;
//| 	} else if (cp) {
//| 		is_ipv6 = 0;
//| 		if (cp - ip_as_string > (int)sizeof(buf)-1) {
//| 			return -1;
//| 		}
//| 		memcpy(buf, ip_as_string, cp-ip_as_string);
//| 		buf[cp-ip_as_string] = '\0';
//| 		addr_part = buf;
//| 		port_part = cp+1;
//| 	} else {
//| 		addr_part = ip_as_string;
//| 		port_part = NULL;
//| 		is_ipv6 = 0;
//| 	}
//|
//| 	if (port_part == NULL) {
//| 		port = 0;
//| 	} else {
//| 		port = atoi(port_part);
//| 		if (port <= 0 || port > 65535) {
//| 			return -1;
//| 		}
//| 	}
//|
//| 	if (!addr_part)
//| 		return -1; /* Should be impossible. */
//| #ifdef AF_INET6
//| 	if (is_ipv6)
//| 	{
//| 		struct sockaddr_in6 sin6;
//| 		memset(&sin6, 0, sizeof(sin6));
//| #ifdef EVENT__HAVE_STRUCT_SOCKADDR_IN6_SIN6_LEN
//| 		sin6.sin6_len = sizeof(sin6);
//| #endif
//| 		sin6.sin6_family = AF_INET6;
//| 		sin6.sin6_port = htons(port);
//| 		if (1 != evutil_inet_pton_scope(
//| 			AF_INET6, addr_part, &sin6.sin6_addr, &if_index)) {
//| 			return -1;
//| 		}
//| 		if ((int)sizeof(sin6) > *outlen)
//| 			return -1;
//| 		sin6.sin6_scope_id = if_index;
//| 		memset(out, 0, *outlen);
//| 		memcpy(out, &sin6, sizeof(sin6));
//| 		*outlen = sizeof(sin6);
//| 		return 0;
//| 	}
//| 	else
//| #endif
//| 	{
//| 		struct sockaddr_in sin;
//| 		memset(&sin, 0, sizeof(sin));
//| #ifdef EVENT__HAVE_STRUCT_SOCKADDR_IN_SIN_LEN
//| 		sin.sin_len = sizeof(sin);
//| #endif
//| 		sin.sin_family = AF_INET;
//| 		sin.sin_port = htons(port);
//| 		if (1 != evutil_inet_pton(AF_INET, addr_part, &sin.sin_addr))
//| 			return -1;
//| 		if ((int)sizeof(sin) > *outlen)
//| 			return -1;
//| 		memset(out, 0, *outlen);
//| 		memcpy(out, &sin, sizeof(sin));
//| 		*outlen = sizeof(sin);
//| 		return 0;
//| 	}
//| }
//|
//| const char *
//| evutil_format_sockaddr_port_(const struct sockaddr *sa, char *out, size_t outlen)
//| {
//| 	char b[128];
//| 	const char *res=NULL;
//| 	int port;
//| 	if (sa->sa_family == AF_INET) {
//| 		const struct sockaddr_in *sin = (const struct sockaddr_in*)sa;
//| 		res = evutil_inet_ntop(AF_INET, &sin->sin_addr,b,sizeof(b));
//| 		port = ntohs(sin->sin_port);
//| 		if (res) {
//| 			evutil_snprintf(out, outlen, "%s:%d", b, port);
//| 			return out;
//| 		}
//| 	} else if (sa->sa_family == AF_INET6) {
//| 		const struct sockaddr_in6 *sin6 = (const struct sockaddr_in6*)sa;
//| 		res = evutil_inet_ntop(AF_INET6, &sin6->sin6_addr,b,sizeof(b));
//| 		port = ntohs(sin6->sin6_port);
//| 		if (res) {
//| 			evutil_snprintf(out, outlen, "[%s]:%d", b, port);
//| 			return out;
//| 		}
//| 	}
//|
//| 	evutil_snprintf(out, outlen, "<addr with socktype %d>",
//| 	    (int)sa->sa_family);
//| 	return out;
//| }
//|
//| int
//| evutil_sockaddr_cmp(const struct sockaddr *sa1, const struct sockaddr *sa2,
//|     int include_port)
//| {
//| 	int r;
//| 	if (0 != (r = (sa1->sa_family - sa2->sa_family)))
//| 		return r;
//|
//| 	if (sa1->sa_family == AF_INET) {
//| 		const struct sockaddr_in *sin1, *sin2;
//| 		sin1 = (const struct sockaddr_in *)sa1;
//| 		sin2 = (const struct sockaddr_in *)sa2;
//| 		if (sin1->sin_addr.s_addr < sin2->sin_addr.s_addr)
//| 			return -1;
//| 		else if (sin1->sin_addr.s_addr > sin2->sin_addr.s_addr)
//| 			return 1;
//| 		else if (include_port &&
//| 		    (r = ((int)sin1->sin_port - (int)sin2->sin_port)))
//| 			return r;
//| 		else
//| 			return 0;
//| 	}
//| #ifdef AF_INET6
//| 	else if (sa1->sa_family == AF_INET6) {
//| 		const struct sockaddr_in6 *sin1, *sin2;
//| 		sin1 = (const struct sockaddr_in6 *)sa1;
//| 		sin2 = (const struct sockaddr_in6 *)sa2;
//| 		if ((r = memcmp(sin1->sin6_addr.s6_addr, sin2->sin6_addr.s6_addr, 16)))
//| 			return r;
//| 		else if (include_port &&
//| 		    (r = ((int)sin1->sin6_port - (int)sin2->sin6_port)))
//| 			return r;
//| 		else
//| 			return 0;
//| 	}
//| #endif
//| 	return 1;
//| }
//|
//| /* Tables to implement ctypes-replacement EVUTIL_IS*() functions.  Each table
//|  * has 256 bits to look up whether a character is in some set or not.  This
//|  * fails on non-ASCII platforms, but so does every other place where we
//|  * take a char and write it onto the network.
//|  **/
// EVUTIL_ISALPHA_/ISALNUM_/ISXDIGIT_/ISDIGIT_ (evutil.c 2318-2325) are the ASCII classes, false for bytes >= 0x80: the
// u8::is_ascii_* methods have the same sets.
//| static const ev_uint32_t EVUTIL_ISALPHA_TABLE[8] =
//|   { 0, 0, 0x7fffffe, 0x7fffffe, 0, 0, 0, 0 };
//| static const ev_uint32_t EVUTIL_ISALNUM_TABLE[8] =
//|   { 0, 0x3ff0000, 0x7fffffe, 0x7fffffe, 0, 0, 0, 0 };
// [no-equivalent: third-party/libevent/evutil.c 2322-2322: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| static const ev_uint32_t EVUTIL_ISSPACE_TABLE[8] = { 0x3e00, 0x1, 0, 0, 0, 0, 0, 0 };
//| static const ev_uint32_t EVUTIL_ISXDIGIT_TABLE[8] =
//|   { 0, 0x3ff0000, 0x7e, 0x7e, 0, 0, 0, 0 };
//| static const ev_uint32_t EVUTIL_ISDIGIT_TABLE[8] = { 0, 0x3ff0000, 0, 0, 0, 0, 0, 0 };
fn EVUTIL_ISALPHA_(c: u8) -> bool {
    c.is_ascii_alphabetic()
}
fn EVUTIL_ISALNUM_(c: u8) -> bool {
    c.is_ascii_alphanumeric()
}
fn EVUTIL_ISXDIGIT_(c: u8) -> bool {
    c.is_ascii_hexdigit()
}
fn EVUTIL_ISDIGIT_(c: u8) -> bool {
    c.is_ascii_digit()
}
// [no-equivalent: evutil.c 2322, 2326-2382 (the other tables, the TOUPPER table and IMPL_CTYPE_FN): EVUTIL_TOLOWER_TABLE maps exactly 'A'-'Z' to 'a'-'z', which is u8::to_ascii_lowercase]
// [no-equivalent: third-party/libevent/evutil.c 2326-2382: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| static const ev_uint32_t EVUTIL_ISPRINT_TABLE[8] =
//|   { 0, 0xffffffff, 0xffffffff, 0x7fffffff, 0, 0, 0, 0x0 };
//| static const ev_uint32_t EVUTIL_ISUPPER_TABLE[8] = { 0, 0, 0x7fffffe, 0, 0, 0, 0, 0 };
//| static const ev_uint32_t EVUTIL_ISLOWER_TABLE[8] = { 0, 0, 0, 0x7fffffe, 0, 0, 0, 0 };
//| /* Upper-casing and lowercasing tables to map characters to upper/lowercase
//|  * equivalents. */
//| static const unsigned char EVUTIL_TOUPPER_TABLE[256] = {
//|   0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,
//|   16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,
//|   32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,
//|   48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,
//|   64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,
//|   80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,
//|   96,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,
//|   80,81,82,83,84,85,86,87,88,89,90,123,124,125,126,127,
//|   128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,
//|   144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,
//|   160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,
//|   176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,
//|   192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,
//|   208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,
//|   224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,
//|   240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,
//| };
//| static const unsigned char EVUTIL_TOLOWER_TABLE[256] = {
//|   0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,
//|   16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,
//|   32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,
//|   48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,
//|   64,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,
//|   112,113,114,115,116,117,118,119,120,121,122,91,92,93,94,95,
//|   96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,
//|   112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,
//|   128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,
//|   144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,
//|   160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,
//|   176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,
//|   192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,
//|   208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,
//|   224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,
//|   240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,
//| };
//|
//| #define IMPL_CTYPE_FN(name)						\
//| 	int EVUTIL_##name##_(char c) {					\
//| 		ev_uint8_t u = c;					\
//| 		return !!(EVUTIL_##name##_TABLE[(u >> 5) & 7] & (1U << (u & 31))); \
//| 	}
//| IMPL_CTYPE_FN(ISALPHA)
//| IMPL_CTYPE_FN(ISALNUM)
//| IMPL_CTYPE_FN(ISSPACE)
//| IMPL_CTYPE_FN(ISDIGIT)
//| IMPL_CTYPE_FN(ISXDIGIT)
//| IMPL_CTYPE_FN(ISPRINT)
//| IMPL_CTYPE_FN(ISLOWER)
//| IMPL_CTYPE_FN(ISUPPER)
//|
//| char EVUTIL_TOLOWER_(char c)
//| {
//| 	return ((char)EVUTIL_TOLOWER_TABLE[(ev_uint8_t)c]);
// [no-equivalent: third-party/libevent/evutil.c 2386-2389: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| }
//| char EVUTIL_TOUPPER_(char c)
//| {
//| 	return ((char)EVUTIL_TOUPPER_TABLE[(ev_uint8_t)c]);
//| }
fn EVUTIL_TOLOWER_(c: u8) -> u8 {
    c.to_ascii_lowercase()
}
//| int
//| evutil_ascii_strcasecmp(const char *s1, const char *s2)
//| {
// Both arguments are C strings (cut at their first NUL). The sign of a non-zero result is that of an unsigned char
// compare; every caller here tests the result against 0 only.
pub(crate) fn evutil_ascii_strcasecmp(s1: &[u8], s2: &[u8]) -> i32 {
    //| 	char c1, c2;
    //| 	while (1) {
    let (mut i1, mut i2) = (0isize, 0isize);
    loop {
        //| 		c1 = EVUTIL_TOLOWER_(*s1++);
        //| 		c2 = EVUTIL_TOLOWER_(*s2++);
        let c1 = EVUTIL_TOLOWER_(at(s1, i1));
        i1 += 1;
        let c2 = EVUTIL_TOLOWER_(at(s2, i2));
        i2 += 1;
        //| 		if (c1 < c2)
        //| 			return -1;
        //| 		else if (c1 > c2)
        //| 			return 1;
        //| 		else if (c1 == 0)
        //| 			return 0;
        if c1 < c2 {
            return -1;
        } else if c1 > c2 {
            return 1;
        } else if c1 == 0 {
            return 0;
        }
        //| 	}
        //| }
    }
}
//| int evutil_ascii_strncasecmp(const char *s1, const char *s2, size_t n)
//| {
pub(crate) fn evutil_ascii_strncasecmp(s1: &[u8], s2: &[u8], n: usize) -> i32 {
    //| 	char c1, c2;
    //| 	while (n--) {
    let mut n = n;
    let (mut i1, mut i2) = (0isize, 0isize);
    while n > 0 {
        n -= 1;
        //| 		c1 = EVUTIL_TOLOWER_(*s1++);
        //| 		c2 = EVUTIL_TOLOWER_(*s2++);
        let c1 = EVUTIL_TOLOWER_(at(s1, i1));
        i1 += 1;
        let c2 = EVUTIL_TOLOWER_(at(s2, i2));
        i2 += 1;
        //| 		if (c1 < c2)
        //| 			return -1;
        //| 		else if (c1 > c2)
        //| 			return 1;
        //| 		else if (c1 == 0)
        //| 			return 0;
        if c1 < c2 {
            return -1;
        } else if c1 > c2 {
            return 1;
        } else if c1 == 0 {
            return 0;
        }
        //| 	}
    }
    //| 	return 0;
    //| }
    0
}
//|
//| void
//| evutil_rtrim_lws_(char *str)
//| {
// On a NUL-terminated buffer `str` from index `s`: overwrites trailing SP/HT with NUL.
fn evutil_rtrim_lws_(str: &mut [u8], s: usize) {
    //| 	char *cp;
    //|
    //| 	if (str == NULL)
    //| 		return;
    //|
    //| 	if ((cp = strchr(str, '\0')) == NULL || (cp == str))
    //| 		return;
    // [no-equivalent: the NULL check: `str` is a buffer]
    let mut cp = s + cstr(&str[s..]).len();
    if cp == s {
        return;
    }
    //|
    //| 	--cp;
    cp -= 1;
    //|
    //| 	while (*cp == ' ' || *cp == '\t') {
    while str[cp] == b' ' || str[cp] == b'\t' {
        //| 		*cp = '\0';
        //| 		if (cp == str)
        //| 			break;
        //| 		--cp;
        str[cp] = 0;
        if cp == s {
            break;
        }
        cp -= 1;
        //| 	}
        //| }
    }
}
//|
//> ev_int64_t
//> evutil_strtoll(const char *s, char **endptr, int base)
// [no-equivalent: third-party/libevent/evutil.c 2443-2444: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| static int
//| evutil_issetugid(void)
//| {
// [no-equivalent: third-party/libevent/evutil.c 2446-2765: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| #ifdef EVENT__HAVE_ISSETUGID
//| 	return issetugid();
//| #else
//|
//| #ifdef EVENT__HAVE_GETEUID
//| 	if (getuid() != geteuid())
//| 		return 1;
//| #endif
//| #ifdef EVENT__HAVE_GETEGID
//| 	if (getgid() != getegid())
//| 		return 1;
//| #endif
//| 	return 0;
//| #endif
//| }
//|
//| const char *
//| evutil_getenv_(const char *varname)
//| {
//| 	if (evutil_issetugid())
//| 		return NULL;
//|
//| 	return getenv(varname);
//| }
//|
//| ev_uint32_t
//| evutil_weakrand_seed_(struct evutil_weakrand_state *state, ev_uint32_t seed)
//| {
//| 	if (seed == 0) {
//| 		struct timeval tv;
//| 		evutil_gettimeofday(&tv, NULL);
//| 		seed = (ev_uint32_t)tv.tv_sec + (ev_uint32_t)tv.tv_usec;
//| #ifdef _WIN32
//| 		seed += (ev_uint32_t) _getpid();
//| #else
//| 		seed += (ev_uint32_t) getpid();
//| #endif
//| 	}
//| 	state->seed = seed;
//| 	return seed;
//| }
//|
//| ev_int32_t
//| evutil_weakrand_(struct evutil_weakrand_state *state)
//| {
//| 	/* This RNG implementation is a linear congruential generator, with
//| 	 * modulus 2^31, multiplier 1103515245, and addend 12345.  It's also
//| 	 * used by OpenBSD, and by Glibc's TYPE_0 RNG.
//| 	 *
//| 	 * The linear congruential generator is not an industrial-strength
//| 	 * RNG!  It's fast, but it can have higher-order patterns.  Notably,
//| 	 * the low bits tend to have periodicity.
//| 	 */
//| 	state->seed = ((state->seed) * 1103515245 + 12345) & 0x7fffffff;
//| 	return (ev_int32_t)(state->seed);
//| }
//|
//| ev_int32_t
//| evutil_weakrand_range_(struct evutil_weakrand_state *state, ev_int32_t top)
//| {
//| 	ev_int32_t divisor, result;
//|
//| 	/* We can't just do weakrand() % top, since the low bits of the LCG
//| 	 * are less random than the high ones.  (Specifically, since the LCG
//| 	 * modulus is 2^N, every 2^m for m<N will divide the modulus, and so
//| 	 * therefore the low m bits of the LCG will have period 2^m.) */
//| 	divisor = EVUTIL_WEAKRAND_MAX / top;
//| 	do {
//| 		result = evutil_weakrand_(state) / divisor;
//| 	} while (result >= top);
//| 	return result;
//| }
//|
//| /**
//|  * Volatile pointer to memset: we use this to keep the compiler from
//|  * eliminating our call to memset.
//|  */
//| void * (*volatile evutil_memset_volatile_)(void *, int, size_t) = memset;
//|
//| void
//| evutil_memclear_(void *mem, size_t len)
//| {
//| 	evutil_memset_volatile_(mem, 0, len);
//| }
//|
//| int
//| evutil_sockaddr_is_loopback_(const struct sockaddr *addr)
//| {
//| 	static const char LOOPBACK_S6[16] =
//| 	    "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\1";
//| 	if (addr->sa_family == AF_INET) {
//| 		struct sockaddr_in *sin = (struct sockaddr_in *)addr;
//| 		return (ntohl(sin->sin_addr.s_addr) & 0xff000000) == 0x7f000000;
//| 	} else if (addr->sa_family == AF_INET6) {
//| 		struct sockaddr_in6 *sin6 = (struct sockaddr_in6 *)addr;
//| 		return !memcmp(sin6->sin6_addr.s6_addr, LOOPBACK_S6, 16);
//| 	}
//| 	return 0;
//| }
//|
//| int
//| evutil_hex_char_to_int_(char c)
//| {
//| 	switch(c)
//| 	{
//| 		case '0': return 0;
//| 		case '1': return 1;
//| 		case '2': return 2;
//| 		case '3': return 3;
//| 		case '4': return 4;
//| 		case '5': return 5;
//| 		case '6': return 6;
//| 		case '7': return 7;
//| 		case '8': return 8;
//| 		case '9': return 9;
//| 		case 'A': case 'a': return 10;
//| 		case 'B': case 'b': return 11;
//| 		case 'C': case 'c': return 12;
//| 		case 'D': case 'd': return 13;
//| 		case 'E': case 'e': return 14;
//| 		case 'F': case 'f': return 15;
//| 	}
//| 	return -1;
//| }
//|
//| #ifdef _WIN32
//| HMODULE
//| evutil_load_windows_system_library_(const TCHAR *library_name)
//| {
//|   TCHAR path[MAX_PATH];
//|   unsigned n;
//|   n = GetSystemDirectory(path, MAX_PATH);
//|   if (n == 0 || n + _tcslen(library_name) + 2 >= MAX_PATH)
//|     return 0;
//|   _tcscat(path, TEXT("\\"));
//|   _tcscat(path, library_name);
//|   return LoadLibrary(path);
//| }
//| #endif
//|
//| /* Internal wrapper around 'socket' to provide Linux-style support for
//|  * syscall-saving methods where available.
//|  *
//|  * In addition to regular socket behavior, you can use a bitwise or to set the
//|  * flags EVUTIL_SOCK_NONBLOCK and EVUTIL_SOCK_CLOEXEC in the 'type' argument,
//|  * to make the socket nonblocking or close-on-exec with as few syscalls as
//|  * possible.
//|  */
//| evutil_socket_t
//| evutil_socket_(int domain, int type, int protocol)
//| {
//| 	evutil_socket_t r;
//| #if defined(SOCK_NONBLOCK) && defined(SOCK_CLOEXEC)
//| 	r = socket(domain, type, protocol);
//| 	if (r >= 0)
//| 		return r;
//| 	else if ((type & (SOCK_NONBLOCK|SOCK_CLOEXEC)) == 0)
//| 		return -1;
//| #endif
//| #define SOCKET_TYPE_MASK (~(EVUTIL_SOCK_NONBLOCK|EVUTIL_SOCK_CLOEXEC))
//| 	r = socket(domain, type & SOCKET_TYPE_MASK, protocol);
//| 	if (r < 0)
//| 		return -1;
//| 	if (type & EVUTIL_SOCK_NONBLOCK) {
//| 		if (evutil_fast_socket_nonblocking(r) < 0) {
//| 			evutil_closesocket(r);
//| 			return -1;
//| 		}
//| 	}
//| 	if (type & EVUTIL_SOCK_CLOEXEC) {
//| 		if (evutil_fast_socket_closeonexec(r) < 0) {
//| 			evutil_closesocket(r);
//| 			return -1;
//| 		}
//| 	}
//| 	return r;
//| }
//|
//| /* Internal wrapper around 'accept' or 'accept4' to provide Linux-style
//|  * support for syscall-saving methods where available.
//|  *
//|  * In addition to regular accept behavior, you can set one or more of flags
//|  * EVUTIL_SOCK_NONBLOCK and EVUTIL_SOCK_CLOEXEC in the 'flags' argument, to
//|  * make the socket nonblocking or close-on-exec with as few syscalls as
//|  * possible.
//|  */
//| evutil_socket_t
//| evutil_accept4_(evutil_socket_t sockfd, struct sockaddr *addr,
//|     ev_socklen_t *addrlen, int flags)
//| {
//| 	evutil_socket_t result;
//| #if defined(EVENT__HAVE_ACCEPT4) && defined(SOCK_CLOEXEC) && defined(SOCK_NONBLOCK)
//| 	result = accept4(sockfd, addr, addrlen, flags);
//| 	if (result >= 0 || (errno != EINVAL && errno != ENOSYS)) {
//| 		/* A nonnegative result means that we succeeded, so return.
//| 		 * Failing with EINVAL means that an option wasn't supported,
//| 		 * and failing with ENOSYS means that the syscall wasn't
//| 		 * there: in those cases we want to fall back.  Otherwise, we
//| 		 * got a real error, and we should return. */
//| 		return result;
//| 	}
//| #endif
//| 	result = accept(sockfd, addr, addrlen);
//| 	if (result < 0)
//| 		return result;
//|
//| 	if (flags & EVUTIL_SOCK_CLOEXEC) {
//| 		if (evutil_fast_socket_closeonexec(result) < 0) {
//| 			evutil_closesocket(result);
//| 			return -1;
//| 		}
//| 	}
//| 	if (flags & EVUTIL_SOCK_NONBLOCK) {
//| 		if (evutil_fast_socket_nonblocking(result) < 0) {
//| 			evutil_closesocket(result);
//| 			return -1;
//| 		}
//| 	}
//| 	return result;
//| }
//|
//| /* Internal function: Set fd[0] and fd[1] to a pair of fds such that writes on
//|  * fd[1] get read from fd[0].  Make both fds nonblocking and close-on-exec.
//|  * Return 0 on success, -1 on failure.
//|  */
//| int
//| evutil_make_internal_pipe_(evutil_socket_t fd[2])
//| {
//| 	/*
//| 	  Making the second socket nonblocking is a bit subtle, given that we
//| 	  ignore any EAGAIN returns when writing to it, and you don't usally
//| 	  do that for a nonblocking socket. But if the kernel gives us EAGAIN,
//| 	  then there's no need to add any more data to the buffer, since
//| 	  the main thread is already either about to wake up and drain it,
//| 	  or woken up and in the process of draining it.
//| 	*/
//|
//| #if defined(EVENT__HAVE_PIPE2)
//| 	if (pipe2(fd, O_NONBLOCK|O_CLOEXEC) == 0)
//| 		return 0;
//| #endif
//| #if defined(EVENT__HAVE_PIPE)
//| 	if (pipe(fd) == 0) {
//| 		if (evutil_fast_socket_nonblocking(fd[0]) < 0 ||
//| 		    evutil_fast_socket_nonblocking(fd[1]) < 0 ||
//| 		    evutil_fast_socket_closeonexec(fd[0]) < 0 ||
//| 		    evutil_fast_socket_closeonexec(fd[1]) < 0) {
//| 			close(fd[0]);
//| 			close(fd[1]);
//| 			fd[0] = fd[1] = -1;
//| 			return -1;
//| 		}
//| 		return 0;
//| 	} else {
//| 		event_warn("%s: pipe", __func__);
//| 	}
//| #endif
//|
//| #ifdef _WIN32
//| #define LOCAL_SOCKETPAIR_AF AF_INET
//| #else
//| #define LOCAL_SOCKETPAIR_AF AF_UNIX
//| #endif
//| 	if (evutil_socketpair(LOCAL_SOCKETPAIR_AF, SOCK_STREAM, 0, fd) == 0) {
//| 		if (evutil_fast_socket_nonblocking(fd[0]) < 0 ||
//| 		    evutil_fast_socket_nonblocking(fd[1]) < 0 ||
//| 		    evutil_fast_socket_closeonexec(fd[0]) < 0 ||
//| 		    evutil_fast_socket_closeonexec(fd[1]) < 0) {
//| 			evutil_closesocket(fd[0]);
//| 			evutil_closesocket(fd[1]);
//| 			fd[0] = fd[1] = -1;
//| 			return -1;
//| 		}
//| 		return 0;
//| 	}
//| 	fd[0] = fd[1] = -1;
//| 	return -1;
//| }
//|
//| /* Wrapper around eventfd on systems that provide it.  Unlike the system
//|  * eventfd, it always supports EVUTIL_EFD_CLOEXEC and EVUTIL_EFD_NONBLOCK as
//|  * flags.  Returns -1 on error or if eventfd is not supported.
//|  */
//| evutil_socket_t
//| evutil_eventfd_(unsigned initval, int flags)
//| {
//| #if defined(EVENT__HAVE_EVENTFD) && defined(EVENT__HAVE_SYS_EVENTFD_H)
//| 	int r;
//| #if defined(EFD_CLOEXEC) && defined(EFD_NONBLOCK)
//| 	r = eventfd(initval, flags);
//| 	if (r >= 0 || flags == 0)
//| 		return r;
//| #endif
//| 	r = eventfd(initval, 0);
//| 	if (r < 0)
//| 		return r;
//| 	if (flags & EVUTIL_EFD_CLOEXEC) {
//| 		if (evutil_fast_socket_closeonexec(r) < 0) {
//| 			evutil_closesocket(r);
//| 			return -1;
//| 		}
//| 	}
//| 	if (flags & EVUTIL_EFD_NONBLOCK) {
//| 		if (evutil_fast_socket_nonblocking(r) < 0) {
//| 			evutil_closesocket(r);
//| 			return -1;
//| 		}
//| 	}
//| 	return r;
//| #else
//| 	return -1;
//| #endif
//| }
//|
//| void
//| evutil_free_globals_(void)
//| {
//| 	evutil_free_secure_rng_globals_();
//| 	evutil_free_sock_err_globals();
//| }
//> #ifdef EVENT__HAVE_STRTOLL
//> 	return (ev_int64_t)strtoll(s, endptr, base);
// [no-equivalent: the strtol, _atoi64, _strtoi64 and sscanf branches (evutil.c 468-...): EVENT__HAVE_STRTOLL is set on Linux and macOS]
// Returns the value and the index *endptr points at.
pub(crate) fn evutil_strtoll(s: &[u8], base: u32) -> (i64, usize) {
    c_strtoll(s, base)
}

// ---- evutil_time.c: the RFC 1123 date ----
//@ upstream: third-party/libevent/evutil_time.c
// The fields of `struct tm` that evutil_date_rfc1123 reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Tm {
    pub(crate) tm_sec: i32,
    pub(crate) tm_min: i32,
    pub(crate) tm_hour: i32,
    pub(crate) tm_mday: i32,
    pub(crate) tm_mon: i32,
    pub(crate) tm_year: i32,
    pub(crate) tm_wday: i32,
}

// [gap: Rust-only] gmtime_r(&t, &tm) for the fields above: proleptic Gregorian calendar, UTC, no leap seconds (as
// glibc and macOS). Days to civil date: H. Hinnant's days_from_civil inverse.
pub(crate) fn gmtime(t: i64) -> Tm {
    let days = t.div_euclid(86_400);
    let secs = t.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    Tm {
        tm_sec: (secs % 60) as i32,
        tm_min: (secs / 60 % 60) as i32,
        tm_hour: (secs / 3600) as i32,
        tm_mday: d as i32,
        tm_mon: (m - 1) as i32,
        tm_year: (y - 1900) as i32,
        tm_wday: (days + 4).rem_euclid(7) as i32,
    }
}

// [no-equivalent: third-party/libevent/evutil_time.c 1-182: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| /*
//|  * Copyright (c) 2007-2012 Niels Provos and Nick Mathewson
//|  *
//|  * Redistribution and use in source and binary forms, with or without
//|  * modification, are permitted provided that the following conditions
//|  * are met:
//|  * 1. Redistributions of source code must retain the above copyright
//|  *    notice, this list of conditions and the following disclaimer.
//|  * 2. Redistributions in binary form must reproduce the above copyright
//|  *    notice, this list of conditions and the following disclaimer in the
//|  *    documentation and/or other materials provided with the distribution.
//|  * 3. The name of the author may not be used to endorse or promote products
//|  *    derived from this software without specific prior written permission.
//|  *
//|  * THIS SOFTWARE IS PROVIDED BY THE AUTHOR ``AS IS'' AND ANY EXPRESS OR
//|  * IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES
//|  * OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED.
//|  * IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY DIRECT, INDIRECT,
//|  * INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT
//|  * NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
//|  * DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
//|  * THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
//|  * (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
//|  * THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//|  */
//|
//| #include "event2/event-config.h"
//| #include "evconfig-private.h"
//|
//| #ifdef _WIN32
//| #include <winsock2.h>
//| #define WIN32_LEAN_AND_MEAN
//| #include <windows.h>
//| #undef WIN32_LEAN_AND_MEAN
//| #endif
//|
//| #include <sys/types.h>
//| #ifdef EVENT__HAVE_STDLIB_H
//| #include <stdlib.h>
//| #endif
//| #include <errno.h>
//| #include <limits.h>
//| #ifndef EVENT__HAVE_GETTIMEOFDAY
//| #include <sys/timeb.h>
//| #endif
//| #if !defined(EVENT__HAVE_NANOSLEEP) && !defined(EVENT__HAVE_USLEEP) && \
//| 	!defined(_WIN32)
//| #include <sys/select.h>
//| #endif
//| #include <time.h>
//| #include <sys/stat.h>
//| #include <string.h>
//|
//| /** evutil_usleep_() */
//| #if defined(_WIN32)
//| #elif defined(EVENT__HAVE_NANOSLEEP)
//| #elif defined(EVENT__HAVE_USLEEP)
//| #include <unistd.h>
//| #endif
//|
//| #include "event2/util.h"
//| #include "util-internal.h"
//| #include "log-internal.h"
//| #include "mm-internal.h"
//|
//| #ifndef EVENT__HAVE_GETTIMEOFDAY
//| /* No gettimeofday; this must be windows. */
//|
//| typedef void (WINAPI *GetSystemTimePreciseAsFileTime_fn_t) (LPFILETIME);
//|
//| int
//| evutil_gettimeofday(struct timeval *tv, struct timezone *tz)
//| {
//| #ifdef _MSC_VER
//| #define U64_LITERAL(n) n##ui64
//| #else
//| #define U64_LITERAL(n) n##llu
//| #endif
//|
//| 	/* Conversion logic taken from Tor, which in turn took it
//| 	 * from Perl.  GetSystemTimeAsFileTime returns its value as
//| 	 * an unaligned (!) 64-bit value containing the number of
//| 	 * 100-nanosecond intervals since 1 January 1601 UTC. */
//| #define EPOCH_BIAS U64_LITERAL(116444736000000000)
//| #define UNITS_PER_SEC U64_LITERAL(10000000)
//| #define USEC_PER_SEC U64_LITERAL(1000000)
//| #define UNITS_PER_USEC U64_LITERAL(10)
//| 	union {
//| 		FILETIME ft_ft;
//| 		ev_uint64_t ft_64;
//| 	} ft;
//|
//| 	if (tv == NULL)
//| 		return -1;
//|
//| 	static GetSystemTimePreciseAsFileTime_fn_t GetSystemTimePreciseAsFileTime_fn = NULL;
//| 	static int check_precise = 1;
//|
//| 	if (EVUTIL_UNLIKELY(check_precise)) {
//| 		HMODULE h = evutil_load_windows_system_library_(TEXT("kernel32.dll"));
//| 		if (h != NULL)
//| 			GetSystemTimePreciseAsFileTime_fn =
//| 				(GetSystemTimePreciseAsFileTime_fn_t)
//| 					GetProcAddress(h, "GetSystemTimePreciseAsFileTime");
//| 		check_precise = 0;
//| 	}
//|
//| 	if (GetSystemTimePreciseAsFileTime_fn != NULL)
//| 		GetSystemTimePreciseAsFileTime_fn(&ft.ft_ft);
//| 	else
//| 		GetSystemTimeAsFileTime(&ft.ft_ft);
//|
//| 	if (EVUTIL_UNLIKELY(ft.ft_64 < EPOCH_BIAS)) {
//| 		/* Time before the unix epoch. */
//| 		return -1;
//| 	}
//| 	ft.ft_64 -= EPOCH_BIAS;
//| 	tv->tv_sec = (long) (ft.ft_64 / UNITS_PER_SEC);
//| 	tv->tv_usec = (long) ((ft.ft_64 / UNITS_PER_USEC) % USEC_PER_SEC);
//| 	return 0;
//| }
//| #endif
//|
//| #define MAX_SECONDS_IN_MSEC_LONG \
//| 	(((LONG_MAX) - 999) / 1000)
//|
//| long
//| evutil_tv_to_msec_(const struct timeval *tv)
//| {
//| 	if (tv->tv_usec > 1000000 || tv->tv_sec > MAX_SECONDS_IN_MSEC_LONG)
//| 		return -1;
//|
//| 	return (tv->tv_sec * 1000) + ((tv->tv_usec + 999) / 1000);
//| }
//|
//| /*
//|   Replacement for usleep on platforms that don't have one.  Not guaranteed to
//|   be any more finegrained than 1 msec.
//|  */
//| void
//| evutil_usleep_(const struct timeval *tv)
//| {
//| 	if (!tv)
//| 		return;
//| #if defined(_WIN32)
//| 	{
//| 		__int64 usec;
//| 		LARGE_INTEGER li;
//| 		HANDLE timer;
//|
//| 		usec = tv->tv_sec * 1000000LL + tv->tv_usec;
//| 		if (!usec)
//| 			return;
//|
//| 		li.QuadPart = -10LL * usec;
//| 		timer = CreateWaitableTimer(NULL, TRUE, NULL);
//| 		if (!timer)
//| 			return;
//|
//| 		SetWaitableTimer(timer, &li, 0, NULL, NULL, 0);
//| 		WaitForSingleObject(timer, INFINITE);
//| 		CloseHandle(timer);
//| 	}
//| #elif defined(EVENT__HAVE_NANOSLEEP)
//| 	{
//| 		struct timespec ts;
//| 		ts.tv_sec = tv->tv_sec;
//| 		ts.tv_nsec = tv->tv_usec*1000;
//| 		nanosleep(&ts, NULL);
//| 	}
//| #elif defined(EVENT__HAVE_USLEEP)
//| 	/* Some systems don't like to usleep more than 999999 usec */
//| 	sleep(tv->tv_sec);
//| 	usleep(tv->tv_usec);
//| #else
//| 	{
//| 		struct timeval tv2 = *tv;
//| 		select(0, NULL, NULL, NULL, &tv2);
//| 	}
//| #endif
//| }
//|
//| int
//| evutil_date_rfc1123(char *date, const size_t datelen, const struct tm *tm)
//| {
//| 	static const char *DAYS[] =
//| 		{ "Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat" };
//| 	static const char *MONTHS[] =
//| 		{ "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec" };
// Returns what evutil_snprintf returns (the full length of the date) and the bytes it wrote into a buffer of
// `datelen` bytes (at most datelen - 1 of them, NUL not included).
pub(crate) fn evutil_date_rfc1123(datelen: usize, tm: Option<&Tm>) -> (i32, Vec<u8>) {
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    //|
    //| 	time_t t = time(NULL);
    // [gap: Rust-only] time(NULL) from SystemTime (seconds since the epoch, negative before it)
    let t: i64 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64),
    };
    //|
    //| #if defined(EVENT__HAVE__GMTIME64_S) || !defined(_WIN32)
    //| 	struct tm sys;
    //| #endif
    //|
    //| 	/* If `tm` is null, set system's current time. */
    //| 	if (tm == NULL) {
    //| #if !defined(_WIN32)
    let sys: Tm;
    let tm = match tm {
        Some(tm) => tm,
        None => {
            //| 		gmtime_r(&t, &sys);
            //| 		tm = &sys;
            //| 		/** detect _gmtime64()/_gmtime64_s() */
            sys = gmtime(t);
            &sys
        }
    };
    // [no-equivalent: evutil_time.c 203-215 (the _WIN32 branches)]
    // [no-equivalent: third-party/libevent/evutil_time.c 203-215: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
    //| #elif defined(EVENT__HAVE__GMTIME64_S)
    //| 		errno_t err;
    //| 		err = _gmtime64_s(&sys, &t);
    //| 		if (err) {
    //| 			event_errx(1, "Invalid argument to _gmtime64_s");
    //| 		} else {
    //| 			tm = &sys;
    //| 		}
    //| #elif defined(EVENT__HAVE__GMTIME64)
    //| 		tm = _gmtime64(&t);
    //| #else
    //| 		tm = gmtime(&t);
    //| #endif
    //| 	}
    //|
    //| 	return evutil_snprintf(
    //| 		date, datelen, "%s, %02d %s %4d %02d:%02d:%02d GMT",
    //| 		DAYS[tm->tm_wday], tm->tm_mday, MONTHS[tm->tm_mon],
    //| 		1900 + tm->tm_year, tm->tm_hour, tm->tm_min, tm->tm_sec);
    // [no-equivalent: third-party/libevent/evutil_time.c 222-621: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
    //| }
    //|
    //| /*
    //|    This function assumes it's called repeatedly with a
    //|    not-actually-so-monotonic time source whose outputs are in 'tv'. It
    //|    implements a trivial ratcheting mechanism so that the values never go
    //|    backwards.
    //|  */
    //| static void
    //| adjust_monotonic_time(struct evutil_monotonic_timer *base,
    //|     struct timeval *tv)
    //| {
    //| 	evutil_timeradd(tv, &base->adjust_monotonic_clock, tv);
    //|
    //| 	if (evutil_timercmp(tv, &base->last_time, <)) {
    //| 		/* Guess it wasn't monotonic after all. */
    //| 		struct timeval adjust;
    //| 		evutil_timersub(&base->last_time, tv, &adjust);
    //| 		evutil_timeradd(&adjust, &base->adjust_monotonic_clock,
    //| 		    &base->adjust_monotonic_clock);
    //| 		*tv = base->last_time;
    //| 	}
    //| 	base->last_time = *tv;
    //| }
    //|
    //| /*
    //|    Allocate a new struct evutil_monotonic_timer
    //|  */
    //| struct evutil_monotonic_timer *
    //| evutil_monotonic_timer_new(void)
    //| {
    //|   struct evutil_monotonic_timer *p = NULL;
    //|
    //|   p = mm_malloc(sizeof(*p));
    //|   if (!p) goto done;
    //|
    //|   memset(p, 0, sizeof(*p));
    //|
    //|  done:
    //|   return p;
    //| }
    //|
    //| /*
    //|    Free a struct evutil_monotonic_timer
    //|  */
    //| void
    //| evutil_monotonic_timer_free(struct evutil_monotonic_timer *timer)
    //| {
    //|   if (timer) {
    //|     mm_free(timer);
    //|   }
    //| }
    //|
    //| /*
    //|    Set up a struct evutil_monotonic_timer for initial use
    //|  */
    //| int
    //| evutil_configure_monotonic_time(struct evutil_monotonic_timer *timer,
    //|                                 int flags)
    //| {
    //|   return evutil_configure_monotonic_time_(timer, flags);
    //| }
    //|
    //| /*
    //|    Query the current monotonic time
    //|  */
    //| int
    //| evutil_gettime_monotonic(struct evutil_monotonic_timer *timer,
    //|                          struct timeval *tp)
    //| {
    //|   return evutil_gettime_monotonic_(timer, tp);
    //| }
    //|
    //|
    //| #if defined(HAVE_POSIX_MONOTONIC)
    //| /* =====
    //|    The POSIX clock_gettime() interface provides a few ways to get at a
    //|    monotonic clock.  CLOCK_MONOTONIC is most widely supported.  Linux also
    //|    provides a CLOCK_MONOTONIC_COARSE with accuracy of about 1-4 msec.
    //|
    //|    On all platforms I'm aware of, CLOCK_MONOTONIC really is monotonic.
    //|    Platforms don't agree about whether it should jump on a sleep/resume.
    //|  */
    //|
    //| int
    //| evutil_configure_monotonic_time_(struct evutil_monotonic_timer *base,
    //|     int flags)
    //| {
    //| 	/* CLOCK_MONOTONIC exists on FreeBSD, Linux, and Solaris.  You need to
    //| 	 * check for it at runtime, because some older kernel versions won't
    //| 	 * have it working. */
    //| #ifdef CLOCK_MONOTONIC_COARSE
    //| 	const int precise = flags & EV_MONOT_PRECISE;
    //| #endif
    //| 	const int fallback = flags & EV_MONOT_FALLBACK;
    //| 	struct timespec	ts;
    //|
    //| #ifdef CLOCK_MONOTONIC_COARSE
    //| 	if (CLOCK_MONOTONIC_COARSE < 0) {
    //| 		/* Technically speaking, nothing keeps CLOCK_* from being
    //| 		 * negative (as far as I know). This check and the one below
    //| 		 * make sure that it's safe for us to use -1 as an "unset"
    //| 		 * value. */
    //| 		event_errx(1,"I didn't expect CLOCK_MONOTONIC_COARSE to be < 0");
    //| 	}
    //| 	if (! precise && ! fallback) {
    //| 		if (clock_gettime(CLOCK_MONOTONIC_COARSE, &ts) == 0) {
    //| 			base->monotonic_clock = CLOCK_MONOTONIC_COARSE;
    //| 			return 0;
    //| 		}
    //| 	}
    //| #endif
    //| 	if (!fallback && clock_gettime(CLOCK_MONOTONIC, &ts) == 0) {
    //| 		base->monotonic_clock = CLOCK_MONOTONIC;
    //| 		return 0;
    //| 	}
    //|
    //| 	if (CLOCK_MONOTONIC < 0) {
    //| 		event_errx(1,"I didn't expect CLOCK_MONOTONIC to be < 0");
    //| 	}
    //|
    //| 	base->monotonic_clock = -1;
    //| 	return 0;
    //| }
    //|
    //| int
    //| evutil_gettime_monotonic_(struct evutil_monotonic_timer *base,
    //|     struct timeval *tp)
    //| {
    //| 	struct timespec ts;
    //|
    //| 	if (base->monotonic_clock < 0) {
    //| 		if (evutil_gettimeofday(tp, NULL) < 0)
    //| 			return -1;
    //| 		adjust_monotonic_time(base, tp);
    //| 		return 0;
    //| 	}
    //|
    //| 	if (clock_gettime(base->monotonic_clock, &ts) == -1)
    //| 		return -1;
    //| 	tp->tv_sec = ts.tv_sec;
    //| 	tp->tv_usec = ts.tv_nsec / 1000;
    //|
    //| 	return 0;
    //| }
    //| #endif
    //|
    //| #if defined(HAVE_MACH_MONOTONIC)
    //| /* ======
    //|    Apple is a little late to the POSIX party.  And why not?  Instead of
    //|    clock_gettime(), they provide mach_absolute_time().  Its units are not
    //|    fixed; we need to use mach_timebase_info() to get the right functions to
    //|    convert its units into nanoseconds.
    //|
    //|    To all appearances, mach_absolute_time() seems to be honest-to-goodness
    //|    monotonic.  Whether it stops during sleep or not is unspecified in
    //|    principle, and dependent on CPU architecture in practice.
    //|  */
    //|
    //| int
    //| evutil_configure_monotonic_time_(struct evutil_monotonic_timer *base,
    //|     int flags)
    //| {
    //| 	const int fallback = flags & EV_MONOT_FALLBACK;
    //| 	struct mach_timebase_info mi;
    //| 	memset(base, 0, sizeof(*base));
    //| 	/* OSX has mach_absolute_time() */
    //| 	if (!fallback &&
    //| 	    mach_timebase_info(&mi) == 0 &&
    //| 	    mach_absolute_time() != 0) {
    //| 		/* mach_timebase_info tells us how to convert
    //| 		 * mach_absolute_time() into nanoseconds, but we
    //| 		 * want to use microseconds instead. */
    //| 		mi.denom *= 1000;
    //| 		memcpy(&base->mach_timebase_units, &mi, sizeof(mi));
    //| 	} else {
    //| 		base->mach_timebase_units.numer = 0;
    //| 	}
    //| 	return 0;
    //| }
    //|
    //| int
    //| evutil_gettime_monotonic_(struct evutil_monotonic_timer *base,
    //|     struct timeval *tp)
    //| {
    //| 	ev_uint64_t abstime, usec;
    //| 	if (base->mach_timebase_units.numer == 0) {
    //| 		if (evutil_gettimeofday(tp, NULL) < 0)
    //| 			return -1;
    //| 		adjust_monotonic_time(base, tp);
    //| 		return 0;
    //| 	}
    //|
    //| 	abstime = mach_absolute_time();
    //| 	usec = (abstime * base->mach_timebase_units.numer)
    //| 	    / (base->mach_timebase_units.denom);
    //| 	tp->tv_sec = usec / 1000000;
    //| 	tp->tv_usec = usec % 1000000;
    //|
    //| 	return 0;
    //| }
    //| #endif
    //|
    //| #if defined(HAVE_WIN32_MONOTONIC)
    //| /* =====
    //|    Turn we now to Windows.  Want monontonic time on Windows?
    //|
    //|    Windows has QueryPerformanceCounter(), which gives time most high-
    //|    resolution time.  It's a pity it's not so monotonic in practice; it's
    //|    also got some fun bugs, especially: with older Windowses, under
    //|    virtualizations, with funny hardware, on multiprocessor systems, and so
    //|    on.  PEP418 [1] has a nice roundup of the issues here.
    //|
    //|    There's GetTickCount64() on Vista and later, which gives a number of 1-msec
    //|    ticks since startup.  The accuracy here might be as bad as 10-20 msec, I
    //|    hear.  There's an undocumented function (NtSetTimerResolution) that
    //|    allegedly increases the accuracy. Good luck!
    //|
    //|    There's also GetTickCount(), which is only 32 bits, but seems to be
    //|    supported on pre-Vista versions of Windows.  Apparently, you can coax
    //|    another 14 bits out of it, giving you 2231 years before rollover.
    //|
    //|    The less said about timeGetTime() the better.
    //|
    //|    "We don't care.  We don't have to.  We're the Phone Company."
    //|             -- Lily Tomlin, SNL
    //|
    //|    Our strategy, if precise timers are turned off, is to just use the best
    //|    GetTickCount equivalent available.  If we've been asked for precise timing,
    //|    then we mostly[2] assume that GetTickCount is monotonic, and correct
    //|    GetPerformanceCounter to approximate it.
    //|
    //|    [1] http://www.python.org/dev/peps/pep-0418
    //|    [2] Of course, we feed the Windows stuff into adjust_monotonic_time()
    //|        anyway, just in case it isn't.
    //|
    //|  */
    //| /*
    //|     Parts of our logic in the win32 timer code here are closely based on
    //|     BitTorrent's libUTP library.  That code is subject to the following
    //|     license:
    //|
    //|       Copyright (c) 2010 BitTorrent, Inc.
    //|
    //|       Permission is hereby granted, free of charge, to any person obtaining a
    //|       copy of this software and associated documentation files (the
    //|       "Software"), to deal in the Software without restriction, including
    //|       without limitation the rights to use, copy, modify, merge, publish,
    //|       distribute, sublicense, and/or sell copies of the Software, and to
    //|       permit persons to whom the Software is furnished to do so, subject to
    //|       the following conditions:
    //|
    //|       The above copyright notice and this permission notice shall be included
    //|       in all copies or substantial portions of the Software.
    //|
    //|       THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
    //|       OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
    //|       MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
    //|       NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
    //|       LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
    //|       OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
    //|       WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
    //| */
    //|
    //| static ev_uint64_t
    //| evutil_GetTickCount_(struct evutil_monotonic_timer *base)
    //| {
    //| 	if (base->GetTickCount64_fn) {
    //| 		/* Let's just use GetTickCount64 if we can. */
    //| 		return base->GetTickCount64_fn();
    //| 	} else if (base->GetTickCount_fn) {
    //| 		/* Greg Hazel assures me that this works, that BitTorrent has
    //| 		 * done it for years, and this it won't turn around and
    //| 		 * bite us.  He says they found it on some game programmers'
    //| 		 * forum some time around 2007.
    //| 		 */
    //| 		ev_uint64_t v = base->GetTickCount_fn();
    //| 		return (DWORD)v | ((v >> 18) & 0xFFFFFFFF00000000);
    //| 	} else {
    //| 		/* Here's the fallback implementation. We have to use
    //| 		 * GetTickCount() with its given signature, so we only get
    //| 		 * 32 bits worth of milliseconds, which will roll ove every
    //| 		 * 49 days or so.  */
    //| 		DWORD ticks = GetTickCount();
    //| 		if (ticks < base->last_tick_count) {
    //| 			base->adjust_tick_count += ((ev_uint64_t)1) << 32;
    //| 		}
    //| 		base->last_tick_count = ticks;
    //| 		return ticks + base->adjust_tick_count;
    //| 	}
    //| }
    //|
    //| int
    //| evutil_configure_monotonic_time_(struct evutil_monotonic_timer *base,
    //|     int flags)
    //| {
    //| 	const int precise = flags & EV_MONOT_PRECISE;
    //| 	const int fallback = flags & EV_MONOT_FALLBACK;
    //| 	HANDLE h;
    //| 	memset(base, 0, sizeof(*base));
    //|
    //| 	h = evutil_load_windows_system_library_(TEXT("kernel32.dll"));
    //| 	if (h != NULL && !fallback) {
    //| 		base->GetTickCount64_fn = (ev_GetTickCount_func)GetProcAddress(h, "GetTickCount64");
    //| 		base->GetTickCount_fn = (ev_GetTickCount_func)GetProcAddress(h, "GetTickCount");
    //| 	}
    //|
    //| 	base->first_tick = base->last_tick_count = evutil_GetTickCount_(base);
    //| 	if (precise && !fallback) {
    //| 		LARGE_INTEGER freq;
    //| 		if (QueryPerformanceFrequency(&freq)) {
    //| 			LARGE_INTEGER counter;
    //| 			QueryPerformanceCounter(&counter);
    //| 			base->first_counter = counter.QuadPart;
    //| 			base->usec_per_count = 1.0e6 / freq.QuadPart;
    //| 			base->use_performance_counter = 1;
    //| 		}
    //| 	}
    //|
    //| 	return 0;
    //| }
    //|
    //| static inline ev_int64_t
    //| abs64(ev_int64_t i)
    //| {
    //| 	return i < 0 ? -i : i;
    //| }
    //|
    //|
    //| int
    //| evutil_gettime_monotonic_(struct evutil_monotonic_timer *base,
    //|     struct timeval *tp)
    //| {
    //| 	ev_uint64_t ticks = evutil_GetTickCount_(base);
    //| 	if (base->use_performance_counter) {
    //| 		/* Here's a trick we took from BitTorrent's libutp, at Greg
    //| 		 * Hazel's recommendation.  We use QueryPerformanceCounter for
    //| 		 * our high-resolution timer, but use GetTickCount*() to keep
    //| 		 * it sane, and adjust_monotonic_time() to keep it monotonic.
    //| 		 */
    //| 		LARGE_INTEGER counter;
    //| 		ev_int64_t counter_elapsed, counter_usec_elapsed, ticks_elapsed;
    //| 		QueryPerformanceCounter(&counter);
    //| 		counter_elapsed = (ev_int64_t)
    //| 		    (counter.QuadPart - base->first_counter);
    //| 		ticks_elapsed = ticks - base->first_tick;
    //| 		/* TODO: This may upset VC6. If you need this to work with
    //| 		 * VC6, please supply an appropriate patch. */
    //| 		counter_usec_elapsed = (ev_int64_t)
    //| 		    (counter_elapsed * base->usec_per_count);
    //|
    //| 		if (abs64(ticks_elapsed*1000 - counter_usec_elapsed) > 1000000) {
    //| 			/* It appears that the QueryPerformanceCounter()
    //| 			 * result is more than 1 second away from
    //| 			 * GetTickCount() result. Let's adjust it to be as
    //| 			 * accurate as we can; adjust_monotnonic_time() below
    //| 			 * will keep it monotonic. */
    //| 			counter_usec_elapsed = ticks_elapsed * 1000;
    //| 			base->first_counter = (ev_uint64_t) (counter.QuadPart - counter_usec_elapsed / base->usec_per_count);
    //| 		}
    //| 		tp->tv_sec = (time_t) (counter_usec_elapsed / 1000000);
    //| 		tp->tv_usec = counter_usec_elapsed % 1000000;
    //|
    //| 	} else {
    //| 		/* We're just using GetTickCount(). */
    //| 		tp->tv_sec = (time_t) (ticks / 1000);
    //| 		tp->tv_usec = (ticks % 1000) * 1000;
    //| 	}
    //| 	adjust_monotonic_time(base, tp);
    //|
    //| 	return 0;
    //| }
    //| #endif
    //|
    //| #if defined(HAVE_FALLBACK_MONOTONIC)
    //| /* =====
    //|    And if none of the other options work, let's just use gettimeofday(), and
    //|    ratchet it forward so that it acts like a monotonic timer, whether it
    //|    wants to or not.
    //|  */
    //|
    //| int
    //| evutil_configure_monotonic_time_(struct evutil_monotonic_timer *base,
    //|     int precise)
    //| {
    //| 	memset(base, 0, sizeof(*base));
    //| 	return 0;
    //| }
    //|
    //| int
    //| evutil_gettime_monotonic_(struct evutil_monotonic_timer *base,
    //|     struct timeval *tp)
    //| {
    //| 	if (evutil_gettimeofday(tp, NULL) < 0)
    //| 		return -1;
    //| 	adjust_monotonic_time(base, tp);
    //| 	return 0;
    //|
    //| }
    //| #endif
    let full = format!(
        "{}, {:02} {} {:4} {:02}:{:02}:{:02} GMT",
        DAYS[tm.tm_wday as usize],
        tm.tm_mday,
        MONTHS[tm.tm_mon as usize],
        1900 + tm.tm_year,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    )
    .into_bytes();
    // snprintf: writes at most datelen - 1 bytes (and the NUL), returns the length it would have written
    let written = full.len().min(datelen.saturating_sub(1));
    (full.len() as i32, full[..written].to_vec())
}

// ---- buffer.c: evbuffer_readln(EVBUFFER_EOL_CRLF) ----
//@ upstream: third-party/libevent/buffer.c
// The only end-of-line style evhttp uses on a server connection is EVBUFFER_EOL_CRLF: the line ends at the first
// '\n'; one '\r' directly before it is cut as well. Returns the line (n_read_out is its length) and removes the line
// and its end-of-line bytes from `buffer`, or None (nothing removed) when there is no '\n' yet.
//> char *
//> evbuffer_readln(struct evbuffer *buffer, size_t *n_read_out,
//> 		enum evbuffer_eol_style eol_style)
// [no-equivalent: third-party/libevent/buffer.c 1-157: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| /*
//|  * Copyright (c) 2002-2007 Niels Provos <provos@citi.umich.edu>
//|  * Copyright (c) 2007-2012 Niels Provos and Nick Mathewson
//|  *
//|  * Redistribution and use in source and binary forms, with or without
//|  * modification, are permitted provided that the following conditions
//|  * are met:
//|  * 1. Redistributions of source code must retain the above copyright
//|  *    notice, this list of conditions and the following disclaimer.
//|  * 2. Redistributions in binary form must reproduce the above copyright
//|  *    notice, this list of conditions and the following disclaimer in the
//|  *    documentation and/or other materials provided with the distribution.
//|  * 3. The name of the author may not be used to endorse or promote products
//|  *    derived from this software without specific prior written permission.
//|  *
//|  * THIS SOFTWARE IS PROVIDED BY THE AUTHOR ``AS IS'' AND ANY EXPRESS OR
//|  * IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES
//|  * OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED.
//|  * IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY DIRECT, INDIRECT,
//|  * INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT
//|  * NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
//|  * DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
//|  * THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
//|  * (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
//|  * THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//|  */
//|
//| #include "event2/event-config.h"
//| #include "evconfig-private.h"
//|
//| #ifdef _WIN32
//| #include <winsock2.h>
//| #include <windows.h>
//| #include <io.h>
//| #endif
//|
//| #ifdef EVENT__HAVE_VASPRINTF
//| /* If we have vasprintf, we need to define _GNU_SOURCE before we include
//|  * stdio.h.  This comes from evconfig-private.h.
//|  */
//| #endif
//|
//| #include <sys/types.h>
//|
//| #ifdef EVENT__HAVE_SYS_TIME_H
//| #include <sys/time.h>
//| #endif
//|
//| #ifdef EVENT__HAVE_SYS_SOCKET_H
//| #include <sys/socket.h>
//| #endif
//|
//| #ifdef EVENT__HAVE_SYS_UIO_H
//| #include <sys/uio.h>
//| #endif
//|
//| #ifdef EVENT__HAVE_SYS_IOCTL_H
//| #include <sys/ioctl.h>
//| #endif
//|
//| #ifdef EVENT__HAVE_SYS_MMAN_H
//| #include <sys/mman.h>
//| #endif
//|
//| #ifdef EVENT__HAVE_SYS_SENDFILE_H
//| #include <sys/sendfile.h>
//| #endif
//| #ifdef EVENT__HAVE_SYS_STAT_H
//| #include <sys/stat.h>
//| #endif
//|
//|
//| #include <errno.h>
//| #include <stdio.h>
//| #include <stdlib.h>
//| #include <string.h>
//| #ifdef EVENT__HAVE_STDARG_H
//| #include <stdarg.h>
//| #endif
//| #ifdef EVENT__HAVE_UNISTD_H
//| #include <unistd.h>
//| #endif
//| #include <limits.h>
//|
//| #include "event2/event.h"
//| #include "event2/buffer.h"
//| #include "event2/buffer_compat.h"
//| #include "event2/bufferevent.h"
//| #include "event2/bufferevent_compat.h"
//| #include "event2/bufferevent_struct.h"
//| #include "event2/thread.h"
//| #include "log-internal.h"
//| #include "mm-internal.h"
//| #include "util-internal.h"
//| #include "evthread-internal.h"
//| #include "evbuffer-internal.h"
//| #include "bufferevent-internal.h"
//| #include "event-internal.h"
//|
//| /* some systems do not have MAP_FAILED */
//| #ifndef MAP_FAILED
//| #define MAP_FAILED	((void *)-1)
//| #endif
//|
//| /* send file support */
//| #if defined(EVENT__HAVE_SYS_SENDFILE_H) && defined(EVENT__HAVE_SENDFILE) && defined(__linux__)
//| #define USE_SENDFILE		1
//| #define SENDFILE_IS_LINUX	1
//| #elif defined(EVENT__HAVE_SENDFILE) && defined(__FreeBSD__)
//| #define USE_SENDFILE		1
//| #define SENDFILE_IS_FREEBSD	1
//| #elif defined(EVENT__HAVE_SENDFILE) && defined(__APPLE__)
//| #define USE_SENDFILE		1
//| #define SENDFILE_IS_MACOSX	1
//| #elif defined(EVENT__HAVE_SENDFILE) && defined(__sun__) && defined(__svr4__)
//| #define USE_SENDFILE		1
//| #define SENDFILE_IS_SOLARIS	1
//| #endif
//|
//| /* Mask of user-selectable callback flags. */
//| #define EVBUFFER_CB_USER_FLAGS	    0xffff
//| /* Mask of all internal-use-only flags. */
//| #define EVBUFFER_CB_INTERNAL_FLAGS  0xffff0000
//|
//| /* Flag set if the callback is using the cb_obsolete function pointer  */
//| #define EVBUFFER_CB_OBSOLETE	       0x00040000
//|
//| /* evbuffer_chain support */
//| #define CHAIN_SPACE_PTR(ch) ((ch)->buffer + (ch)->misalign + (ch)->off)
//| #define CHAIN_SPACE_LEN(ch) ((ch)->flags & EVBUFFER_IMMUTABLE ? \
//| 	    0 : (ch)->buffer_len - ((ch)->misalign + (ch)->off))
//|
//| #define CHAIN_PINNED(ch)  (((ch)->flags & EVBUFFER_MEM_PINNED_ANY) != 0)
//| #define CHAIN_PINNED_R(ch)  (((ch)->flags & EVBUFFER_MEM_PINNED_R) != 0)
//|
//| /* evbuffer_ptr support */
//| #define PTR_NOT_FOUND(ptr) do {			\
//| 	(ptr)->pos = -1;					\
//| 	(ptr)->internal_.chain = NULL;		\
//| 	(ptr)->internal_.pos_in_chain = 0;	\
//| } while (0)
//|
//| static void evbuffer_chain_align(struct evbuffer_chain *chain);
//| static int evbuffer_chain_should_realign(struct evbuffer_chain *chain,
//|     size_t datalen);
//| static void evbuffer_deferred_callback(struct event_callback *cb, void *arg);
//| static int evbuffer_ptr_memcmp(const struct evbuffer *buf,
//|     const struct evbuffer_ptr *pos, const char *mem, size_t len);
//| static struct evbuffer_chain *evbuffer_expand_singlechain(struct evbuffer *buf,
//|     size_t datlen);
//| static int evbuffer_ptr_subtract(struct evbuffer *buf, struct evbuffer_ptr *pos,
//|     size_t howfar);
//| static int evbuffer_file_segment_materialize(struct evbuffer_file_segment *seg);
//| static inline void evbuffer_chain_incref(struct evbuffer_chain *chain);
//|
//| static struct evbuffer_chain *
//| evbuffer_chain_new(size_t size)
//| {
//> 	struct evbuffer_ptr it;
//> 	char *line;
//> 	size_t n_to_copy=0, extra_drain=0;
//> 	char *result = NULL;
// [no-equivalent: third-party/libevent/buffer.c 159-609: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| 	struct evbuffer_chain *chain;
//| 	size_t to_alloc;
//|
//| 	if (size > EVBUFFER_CHAIN_MAX - EVBUFFER_CHAIN_SIZE)
//| 		return (NULL);
//|
//| 	size += EVBUFFER_CHAIN_SIZE;
//|
//| 	/* get the next largest memory that can hold the buffer */
//| 	if (size < EVBUFFER_CHAIN_MAX / 2) {
//| 		to_alloc = MIN_BUFFER_SIZE;
//| 		while (to_alloc < size) {
//| 			to_alloc <<= 1;
//| 		}
//| 	} else {
//| 		to_alloc = size;
//| 	}
//|
//| 	/* we get everything in one chunk */
//| 	if ((chain = mm_malloc(to_alloc)) == NULL)
//| 		return (NULL);
//|
//| 	memset(chain, 0, EVBUFFER_CHAIN_SIZE);
//|
//| 	chain->buffer_len = to_alloc - EVBUFFER_CHAIN_SIZE;
//|
//| 	/* this way we can manipulate the buffer to different addresses,
//| 	 * which is required for mmap for example.
//| 	 */
//| 	chain->buffer = EVBUFFER_CHAIN_EXTRA(unsigned char, chain);
//|
//| 	chain->refcnt = 1;
//|
//| 	return (chain);
//| }
//|
//| static inline void
//| evbuffer_chain_free(struct evbuffer_chain *chain)
//| {
//| 	EVUTIL_ASSERT(chain->refcnt > 0);
//| 	if (--chain->refcnt > 0) {
//| 		/* chain is still referenced by other chains */
//| 		return;
//| 	}
//|
//| 	if (CHAIN_PINNED(chain)) {
//| 		/* will get freed once no longer dangling */
//| 		chain->refcnt++;
//| 		chain->flags |= EVBUFFER_DANGLING;
//| 		return;
//| 	}
//|
//| 	/* safe to release chain, it's either a referencing
//| 	 * chain or all references to it have been freed */
//| 	if (chain->flags & EVBUFFER_REFERENCE) {
//| 		struct evbuffer_chain_reference *info =
//| 		    EVBUFFER_CHAIN_EXTRA(
//| 			    struct evbuffer_chain_reference,
//| 			    chain);
//| 		if (info->cleanupfn)
//| 			(*info->cleanupfn)(chain->buffer,
//| 			    chain->buffer_len,
//| 			    info->extra);
//| 	}
//| 	if (chain->flags & EVBUFFER_FILESEGMENT) {
//| 		struct evbuffer_chain_file_segment *info =
//| 		    EVBUFFER_CHAIN_EXTRA(
//| 			    struct evbuffer_chain_file_segment,
//| 			    chain);
//| 		if (info->segment) {
//| #ifdef _WIN32
//| 			if (info->segment->is_mapping)
//| 				UnmapViewOfFile(chain->buffer);
//| #endif
//| 			evbuffer_file_segment_free(info->segment);
//| 		}
//| 	}
//| 	if (chain->flags & EVBUFFER_MULTICAST) {
//| 		struct evbuffer_multicast_parent *info =
//| 		    EVBUFFER_CHAIN_EXTRA(
//| 			    struct evbuffer_multicast_parent,
//| 			    chain);
//| 		/* referencing chain is being freed, decrease
//| 		 * refcounts of source chain and associated
//| 		 * evbuffer (which get freed once both reach
//| 		 * zero) */
//| 		EVUTIL_ASSERT(info->source != NULL);
//| 		EVUTIL_ASSERT(info->parent != NULL);
//| 		EVBUFFER_LOCK(info->source);
//| 		evbuffer_chain_free(info->parent);
//| 		evbuffer_decref_and_unlock_(info->source);
//| 	}
//|
//| 	mm_free(chain);
//| }
//|
//| static void
//| evbuffer_free_all_chains(struct evbuffer_chain *chain)
//| {
//| 	struct evbuffer_chain *next;
//| 	for (; chain; chain = next) {
//| 		next = chain->next;
//| 		evbuffer_chain_free(chain);
//| 	}
//| }
//|
//| #ifndef NDEBUG
//| static int
//| evbuffer_chains_all_empty(struct evbuffer_chain *chain)
//| {
//| 	for (; chain; chain = chain->next) {
//| 		if (chain->off)
//| 			return 0;
//| 	}
//| 	return 1;
//| }
//| #else
//| /* The definition is needed for EVUTIL_ASSERT, which uses sizeof to avoid
//| "unused variable" warnings. */
//| static inline int evbuffer_chains_all_empty(struct evbuffer_chain *chain) {
//| 	return 1;
//| }
//| #endif
//|
//| /* Free all trailing chains in 'buf' that are neither pinned nor empty, prior
//|  * to replacing them all with a new chain.  Return a pointer to the place
//|  * where the new chain will go.
//|  *
//|  * Internal; requires lock.  The caller must fix up buf->last and buf->first
//|  * as needed; they might have been freed.
//|  */
//| static struct evbuffer_chain **
//| evbuffer_free_trailing_empty_chains(struct evbuffer *buf)
//| {
//| 	struct evbuffer_chain **ch = buf->last_with_datap;
//| 	/* Find the first victim chain.  It might be *last_with_datap */
//| 	while ((*ch) && ((*ch)->off != 0 || CHAIN_PINNED(*ch)))
//| 		ch = &(*ch)->next;
//| 	if (*ch) {
//| 		EVUTIL_ASSERT(evbuffer_chains_all_empty(*ch));
//| 		evbuffer_free_all_chains(*ch);
//| 		*ch = NULL;
//| 	}
//| 	return ch;
//| }
//|
//| /* Add a single chain 'chain' to the end of 'buf', freeing trailing empty
//|  * chains as necessary.  Requires lock.  Does not schedule callbacks.
//|  */
//| static void
//| evbuffer_chain_insert(struct evbuffer *buf,
//|     struct evbuffer_chain *chain)
//| {
//| 	ASSERT_EVBUFFER_LOCKED(buf);
//| 	if (*buf->last_with_datap == NULL) {
//| 		/* There are no chains data on the buffer at all. */
//| 		EVUTIL_ASSERT(buf->last_with_datap == &buf->first);
//| 		EVUTIL_ASSERT(buf->first == NULL);
//| 		buf->first = buf->last = chain;
//| 	} else {
//| 		struct evbuffer_chain **chp;
//| 		chp = evbuffer_free_trailing_empty_chains(buf);
//| 		*chp = chain;
//| 		if (chain->off)
//| 			buf->last_with_datap = chp;
//| 		buf->last = chain;
//| 	}
//| 	buf->total_len += chain->off;
//| }
//|
//| static inline struct evbuffer_chain *
//| evbuffer_chain_insert_new(struct evbuffer *buf, size_t datlen)
//| {
//| 	struct evbuffer_chain *chain;
//| 	if ((chain = evbuffer_chain_new(datlen)) == NULL)
//| 		return NULL;
//| 	evbuffer_chain_insert(buf, chain);
//| 	return chain;
//| }
//|
//| void
//| evbuffer_chain_pin_(struct evbuffer_chain *chain, unsigned flag)
//| {
//| 	EVUTIL_ASSERT((chain->flags & flag) == 0);
//| 	chain->flags |= flag;
//| }
//|
//| void
//| evbuffer_chain_unpin_(struct evbuffer_chain *chain, unsigned flag)
//| {
//| 	EVUTIL_ASSERT((chain->flags & flag) != 0);
//| 	chain->flags &= ~flag;
//| 	if (chain->flags & EVBUFFER_DANGLING)
//| 		evbuffer_chain_free(chain);
//| }
//|
//| static inline void
//| evbuffer_chain_incref(struct evbuffer_chain *chain)
//| {
//|     ++chain->refcnt;
//| }
//|
//| struct evbuffer *
//| evbuffer_new(void)
//| {
//| 	struct evbuffer *buffer;
//|
//| 	buffer = mm_calloc(1, sizeof(struct evbuffer));
//| 	if (buffer == NULL)
//| 		return (NULL);
//|
//| 	LIST_INIT(&buffer->callbacks);
//| 	buffer->refcnt = 1;
//| 	buffer->last_with_datap = &buffer->first;
//|
//| 	return (buffer);
//| }
//|
//| int
//| evbuffer_set_flags(struct evbuffer *buf, ev_uint64_t flags)
//| {
//| 	EVBUFFER_LOCK(buf);
//| 	buf->flags |= (ev_uint32_t)flags;
//| 	EVBUFFER_UNLOCK(buf);
//| 	return 0;
//| }
//|
//| int
//| evbuffer_clear_flags(struct evbuffer *buf, ev_uint64_t flags)
//| {
//| 	EVBUFFER_LOCK(buf);
//| 	buf->flags &= ~(ev_uint32_t)flags;
//| 	EVBUFFER_UNLOCK(buf);
//| 	return 0;
//| }
//|
//| void
//| evbuffer_incref_(struct evbuffer *buf)
//| {
//| 	EVBUFFER_LOCK(buf);
//| 	++buf->refcnt;
//| 	EVBUFFER_UNLOCK(buf);
//| }
//|
//| void
//| evbuffer_incref_and_lock_(struct evbuffer *buf)
//| {
//| 	EVBUFFER_LOCK(buf);
//| 	++buf->refcnt;
//| }
//|
//| int
//| evbuffer_defer_callbacks(struct evbuffer *buffer, struct event_base *base)
//| {
//| 	EVBUFFER_LOCK(buffer);
//| 	buffer->cb_queue = base;
//| 	buffer->deferred_cbs = 1;
//| 	event_deferred_cb_init_(&buffer->deferred,
//| 	    event_base_get_npriorities(base) / 2,
//| 	    evbuffer_deferred_callback, buffer);
//| 	EVBUFFER_UNLOCK(buffer);
//| 	return 0;
//| }
//|
//| int
//| evbuffer_enable_locking(struct evbuffer *buf, void *lock)
//| {
//| #ifdef EVENT__DISABLE_THREAD_SUPPORT
//| 	return -1;
//| #else
//| 	if (buf->lock)
//| 		return -1;
//|
//| 	if (!lock) {
//| 		EVTHREAD_ALLOC_LOCK(lock, EVTHREAD_LOCKTYPE_RECURSIVE);
//| 		if (!lock)
//| 			return -1;
//| 		buf->lock = lock;
//| 		buf->own_lock = 1;
//| 	} else {
//| 		buf->lock = lock;
//| 		buf->own_lock = 0;
//| 	}
//|
//| 	return 0;
//| #endif
//| }
//|
//| void
//| evbuffer_set_parent_(struct evbuffer *buf, struct bufferevent *bev)
//| {
//| 	EVBUFFER_LOCK(buf);
//| 	buf->parent = bev;
//| 	EVBUFFER_UNLOCK(buf);
//| }
//|
//| static void
//| evbuffer_run_callbacks(struct evbuffer *buffer, int running_deferred)
//| {
//| 	struct evbuffer_cb_entry *cbent, *next;
//| 	struct evbuffer_cb_info info;
//| 	size_t new_size;
//| 	ev_uint32_t mask, masked_val;
//| 	int clear = 1;
//|
//| 	if (running_deferred) {
//| 		mask = EVBUFFER_CB_NODEFER|EVBUFFER_CB_ENABLED;
//| 		masked_val = EVBUFFER_CB_ENABLED;
//| 	} else if (buffer->deferred_cbs) {
//| 		mask = EVBUFFER_CB_NODEFER|EVBUFFER_CB_ENABLED;
//| 		masked_val = EVBUFFER_CB_NODEFER|EVBUFFER_CB_ENABLED;
//| 		/* Don't zero-out n_add/n_del, since the deferred callbacks
//| 		   will want to see them. */
//| 		clear = 0;
//| 	} else {
//| 		mask = EVBUFFER_CB_ENABLED;
//| 		masked_val = EVBUFFER_CB_ENABLED;
//| 	}
//|
//| 	ASSERT_EVBUFFER_LOCKED(buffer);
//|
//| 	if (LIST_EMPTY(&buffer->callbacks)) {
//| 		buffer->n_add_for_cb = buffer->n_del_for_cb = 0;
//| 		return;
//| 	}
//| 	if (buffer->n_add_for_cb == 0 && buffer->n_del_for_cb == 0)
//| 		return;
//|
//| 	new_size = buffer->total_len;
//| 	info.orig_size = new_size + buffer->n_del_for_cb - buffer->n_add_for_cb;
//| 	info.n_added = buffer->n_add_for_cb;
//| 	info.n_deleted = buffer->n_del_for_cb;
//| 	if (clear) {
//| 		buffer->n_add_for_cb = 0;
//| 		buffer->n_del_for_cb = 0;
//| 	}
//| 	for (cbent = LIST_FIRST(&buffer->callbacks);
//| 	     cbent != LIST_END(&buffer->callbacks);
//| 	     cbent = next) {
//| 		/* Get the 'next' pointer now in case this callback decides
//| 		 * to remove itself or something. */
//| 		next = LIST_NEXT(cbent, next);
//|
//| 		if ((cbent->flags & mask) != masked_val)
//| 			continue;
//|
//| 		if ((cbent->flags & EVBUFFER_CB_OBSOLETE))
//| 			cbent->cb.cb_obsolete(buffer,
//| 			    info.orig_size, new_size, cbent->cbarg);
//| 		else
//| 			cbent->cb.cb_func(buffer, &info, cbent->cbarg);
//| 	}
//| }
//|
//| void
//| evbuffer_invoke_callbacks_(struct evbuffer *buffer)
//| {
//| 	if (LIST_EMPTY(&buffer->callbacks)) {
//| 		buffer->n_add_for_cb = buffer->n_del_for_cb = 0;
//| 		return;
//| 	}
//|
//| 	if (buffer->deferred_cbs) {
//| 		if (event_deferred_cb_schedule_(buffer->cb_queue, &buffer->deferred)) {
//| 			evbuffer_incref_and_lock_(buffer);
//| 			if (buffer->parent)
//| 				bufferevent_incref_(buffer->parent);
//| 			EVBUFFER_UNLOCK(buffer);
//| 		}
//| 	}
//|
//| 	evbuffer_run_callbacks(buffer, 0);
//| }
//|
//| static void
//| evbuffer_deferred_callback(struct event_callback *cb, void *arg)
//| {
//| 	struct bufferevent *parent = NULL;
//| 	struct evbuffer *buffer = arg;
//|
//| 	/* XXXX It would be better to run these callbacks without holding the
//| 	 * lock */
//| 	EVBUFFER_LOCK(buffer);
//| 	parent = buffer->parent;
//| 	evbuffer_run_callbacks(buffer, 1);
//| 	evbuffer_decref_and_unlock_(buffer);
//| 	if (parent)
//| 		bufferevent_decref_(parent);
//| }
//|
//| static void
//| evbuffer_remove_all_callbacks(struct evbuffer *buffer)
//| {
//| 	struct evbuffer_cb_entry *cbent;
//|
//| 	while ((cbent = LIST_FIRST(&buffer->callbacks))) {
//| 		LIST_REMOVE(cbent, next);
//| 		mm_free(cbent);
//| 	}
//| }
//|
//| void
//| evbuffer_decref_and_unlock_(struct evbuffer *buffer)
//| {
//| 	struct evbuffer_chain *chain, *next;
//| 	ASSERT_EVBUFFER_LOCKED(buffer);
//|
//| 	EVUTIL_ASSERT(buffer->refcnt > 0);
//|
//| 	if (--buffer->refcnt > 0) {
//| 		EVBUFFER_UNLOCK(buffer);
//| 		return;
//| 	}
//|
//| 	for (chain = buffer->first; chain != NULL; chain = next) {
//| 		next = chain->next;
//| 		evbuffer_chain_free(chain);
//| 	}
//| 	evbuffer_remove_all_callbacks(buffer);
//| 	if (buffer->deferred_cbs)
//| 		event_deferred_cb_cancel_(buffer->cb_queue, &buffer->deferred);
//|
//| 	EVBUFFER_UNLOCK(buffer);
//| 	if (buffer->own_lock)
//| 		EVTHREAD_FREE_LOCK(buffer->lock, EVTHREAD_LOCKTYPE_RECURSIVE);
//| 	mm_free(buffer);
//| }
//|
//| void
//| evbuffer_free(struct evbuffer *buffer)
//| {
//| 	EVBUFFER_LOCK(buffer);
//| 	evbuffer_decref_and_unlock_(buffer);
//| }
//|
//| void
//| evbuffer_lock(struct evbuffer *buf)
//| {
//| 	EVBUFFER_LOCK(buf);
//| }
//|
//| void
//| evbuffer_unlock(struct evbuffer *buf)
//| {
//| 	EVBUFFER_UNLOCK(buf);
//| }
//|
//| size_t
//| evbuffer_get_length(const struct evbuffer *buffer)
//| {
//| 	size_t result;
//|
pub(crate) fn evbuffer_readln_crlf(buffer: &mut Vec<u8>) -> Option<Vec<u8>> {
    //| 	EVBUFFER_LOCK(buffer);
    //|
    //> 	if (buffer->freeze_start) {
    // [no-equivalent: third-party/libevent/buffer.c 613-648: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
    //| 	result = (buffer->total_len);
    //|
    //| 	EVBUFFER_UNLOCK(buffer);
    //|
    //| 	return result;
    //| }
    //|
    //| size_t
    //| evbuffer_get_contiguous_space(const struct evbuffer *buf)
    //| {
    //| 	struct evbuffer_chain *chain;
    //| 	size_t result;
    //|
    //| 	EVBUFFER_LOCK(buf);
    //| 	chain = buf->first;
    //| 	result = (chain != NULL ? chain->off : 0);
    //| 	EVBUFFER_UNLOCK(buf);
    //|
    //| 	return result;
    //| }
    //|
    //| size_t
    //| evbuffer_add_iovec(struct evbuffer * buf, struct evbuffer_iovec * vec, int n_vec) {
    //| 	int n;
    //| 	size_t res;
    //| 	size_t to_alloc;
    //|
    //| 	EVBUFFER_LOCK(buf);
    //|
    //| 	res = to_alloc = 0;
    //|
    //| 	for (n = 0; n < n_vec; n++) {
    //| 		to_alloc += vec[n].iov_len;
    //| 	}
    //|
    //| 	if (evbuffer_expand_fast_(buf, to_alloc, 2) < 0) {
    //| 		goto done;
    //| 	}
    // [no-equivalent: the lock and freeze_start: a Vec has neither]
    //|
    //> 	it = evbuffer_search_eol(buffer, NULL, &extra_drain, eol_style);
    //> 	if (it.pos < 0)
    // [no-equivalent: third-party/libevent/buffer.c 652-678: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
    //| 	for (n = 0; n < n_vec; n++) {
    //| 		/* XXX each 'add' call here does a bunch of setup that's
    //| 		 * obviated by evbuffer_expand_fast_, and some cleanup that we
    //| 		 * would like to do only once.  Instead we should just extract
    //| 		 * the part of the code that's needed. */
    //|
    //| 		if (evbuffer_add(buf, vec[n].iov_base, vec[n].iov_len) < 0) {
    //| 			goto done;
    //| 		}
    //|
    //| 		res += vec[n].iov_len;
    //| 	}
    //|
    //| done:
    //|     EVBUFFER_UNLOCK(buf);
    //|     return res;
    //| }
    //|
    //| int
    //| evbuffer_reserve_space(struct evbuffer *buf, ev_ssize_t size,
    //|     struct evbuffer_iovec *vec, int n_vecs)
    //| {
    //| 	struct evbuffer_chain *chain, **chainp;
    //| 	int n = -1;
    //|
    //| 	EVBUFFER_LOCK(buf);
    //| 	if (buf->freeze_end)
    //| 		goto done;
    //> 	n_to_copy = it.pos;
    // evbuffer_search_eol(buffer, NULL, &extra_drain, EVBUFFER_EOL_CRLF), buffer.c 1596-1684, its CRLF case:
    // [no-equivalent: third-party/libevent/buffer.c 680-1638: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
    //| 	if (n_vecs < 1)
    //| 		goto done;
    //| 	if (n_vecs == 1) {
    //| 		if ((chain = evbuffer_expand_singlechain(buf, size)) == NULL)
    //| 			goto done;
    //|
    //| 		vec[0].iov_base = (void *)CHAIN_SPACE_PTR(chain);
    //| 		vec[0].iov_len = (size_t)CHAIN_SPACE_LEN(chain);
    //| 		EVUTIL_ASSERT(size<0 || (size_t)vec[0].iov_len >= (size_t)size);
    //| 		n = 1;
    //| 	} else {
    //| 		if (evbuffer_expand_fast_(buf, size, n_vecs)<0)
    //| 			goto done;
    //| 		n = evbuffer_read_setup_vecs_(buf, size, vec, n_vecs,
    //| 				&chainp, 0);
    //| 	}
    //|
    //| done:
    //| 	EVBUFFER_UNLOCK(buf);
    //| 	return n;
    //|
    //| }
    //|
    //| static int
    //| advance_last_with_data(struct evbuffer *buf)
    //| {
    //| 	int n = 0;
    //| 	struct evbuffer_chain **chainp = buf->last_with_datap;
    //|
    //| 	ASSERT_EVBUFFER_LOCKED(buf);
    //|
    //| 	if (!*chainp)
    //| 		return 0;
    //|
    //| 	while ((*chainp)->next) {
    //| 		chainp = &(*chainp)->next;
    //| 		if ((*chainp)->off)
    //| 			buf->last_with_datap = chainp;
    //| 		++n;
    //| 	}
    //| 	return n;
    //| }
    //|
    //| int
    //| evbuffer_commit_space(struct evbuffer *buf,
    //|     struct evbuffer_iovec *vec, int n_vecs)
    //| {
    //| 	struct evbuffer_chain *chain, **firstchainp, **chainp;
    //| 	int result = -1;
    //| 	size_t added = 0;
    //| 	int i;
    //|
    //| 	EVBUFFER_LOCK(buf);
    //|
    //| 	if (buf->freeze_end)
    //| 		goto done;
    //| 	if (n_vecs == 0) {
    //| 		result = 0;
    //| 		goto done;
    //| 	} else if (n_vecs == 1 &&
    //| 	    (buf->last && vec[0].iov_base == (void *)CHAIN_SPACE_PTR(buf->last))) {
    //| 		/* The user only got or used one chain; it might not
    //| 		 * be the first one with space in it. */
    //| 		if ((size_t)vec[0].iov_len > (size_t)CHAIN_SPACE_LEN(buf->last))
    //| 			goto done;
    //| 		buf->last->off += vec[0].iov_len;
    //| 		added = vec[0].iov_len;
    //| 		if (added)
    //| 			advance_last_with_data(buf);
    //| 		goto okay;
    //| 	}
    //|
    //| 	/* Advance 'firstchain' to the first chain with space in it. */
    //| 	firstchainp = buf->last_with_datap;
    //| 	if (!*firstchainp)
    //| 		goto done;
    //| 	if (CHAIN_SPACE_LEN(*firstchainp) == 0) {
    //| 		firstchainp = &(*firstchainp)->next;
    //| 	}
    //|
    //| 	chain = *firstchainp;
    //| 	/* pass 1: make sure that the pointers and lengths of vecs[] are in
    //| 	 * bounds before we try to commit anything. */
    //| 	for (i=0; i<n_vecs; ++i) {
    //| 		if (!chain)
    //| 			goto done;
    //| 		if (vec[i].iov_base != (void *)CHAIN_SPACE_PTR(chain) ||
    //| 		    (size_t)vec[i].iov_len > CHAIN_SPACE_LEN(chain))
    //| 			goto done;
    //| 		chain = chain->next;
    //| 	}
    //| 	/* pass 2: actually adjust all the chains. */
    //| 	chainp = firstchainp;
    //| 	for (i=0; i<n_vecs; ++i) {
    //| 		(*chainp)->off += vec[i].iov_len;
    //| 		added += vec[i].iov_len;
    //| 		if (vec[i].iov_len) {
    //| 			buf->last_with_datap = chainp;
    //| 		}
    //| 		chainp = &(*chainp)->next;
    //| 	}
    //|
    //| okay:
    //| 	buf->total_len += added;
    //| 	buf->n_add_for_cb += added;
    //| 	result = 0;
    //| 	evbuffer_invoke_callbacks_(buf);
    //|
    //| done:
    //| 	EVBUFFER_UNLOCK(buf);
    //| 	return result;
    //| }
    //|
    //| static inline int
    //| HAS_PINNED_R(struct evbuffer *buf)
    //| {
    //| 	return (buf->last && CHAIN_PINNED_R(buf->last));
    //| }
    //|
    //| static inline void
    //| ZERO_CHAIN(struct evbuffer *dst)
    //| {
    //| 	ASSERT_EVBUFFER_LOCKED(dst);
    //| 	dst->first = NULL;
    //| 	dst->last = NULL;
    //| 	dst->last_with_datap = &(dst)->first;
    //| 	dst->total_len = 0;
    //| }
    //|
    //| /* Prepares the contents of src to be moved to another buffer by removing
    //|  * read-pinned chains. The first pinned chain is saved in first, and the
    //|  * last in last. If src has no read-pinned chains, first and last are set
    //|  * to NULL. */
    //| static int
    //| PRESERVE_PINNED(struct evbuffer *src, struct evbuffer_chain **first,
    //| 		struct evbuffer_chain **last)
    //| {
    //| 	struct evbuffer_chain *chain, **pinned;
    //|
    //| 	ASSERT_EVBUFFER_LOCKED(src);
    //|
    //| 	if (!HAS_PINNED_R(src)) {
    //| 		*first = *last = NULL;
    //| 		return 0;
    //| 	}
    //|
    //| 	pinned = src->last_with_datap;
    //| 	if (!CHAIN_PINNED_R(*pinned))
    //| 		pinned = &(*pinned)->next;
    //| 	EVUTIL_ASSERT(CHAIN_PINNED_R(*pinned));
    //| 	chain = *first = *pinned;
    //| 	*last = src->last;
    //|
    //| 	/* If there's data in the first pinned chain, we need to allocate
    //| 	 * a new chain and copy the data over. */
    //| 	if (chain->off) {
    //| 		struct evbuffer_chain *tmp;
    //|
    //| 		EVUTIL_ASSERT(pinned == src->last_with_datap);
    //| 		tmp = evbuffer_chain_new(chain->off);
    //| 		if (!tmp)
    //| 			return -1;
    //| 		memcpy(tmp->buffer, chain->buffer + chain->misalign,
    //| 			chain->off);
    //| 		tmp->off = chain->off;
    //| 		*src->last_with_datap = tmp;
    //| 		src->last = tmp;
    //| 		chain->misalign += chain->off;
    //| 		chain->off = 0;
    //| 	} else {
    //| 		src->last = *src->last_with_datap;
    //| 		*pinned = NULL;
    //| 	}
    //|
    //| 	return 0;
    //| }
    //|
    //| static inline void
    //| RESTORE_PINNED(struct evbuffer *src, struct evbuffer_chain *pinned,
    //| 		struct evbuffer_chain *last)
    //| {
    //| 	ASSERT_EVBUFFER_LOCKED(src);
    //|
    //| 	if (!pinned) {
    //| 		ZERO_CHAIN(src);
    //| 		return;
    //| 	}
    //|
    //| 	src->first = pinned;
    //| 	src->last = last;
    //| 	src->last_with_datap = &src->first;
    //| 	src->total_len = 0;
    //| }
    //|
    //| static inline void
    //| COPY_CHAIN(struct evbuffer *dst, struct evbuffer *src)
    //| {
    //| 	ASSERT_EVBUFFER_LOCKED(dst);
    //| 	ASSERT_EVBUFFER_LOCKED(src);
    //| 	dst->first = src->first;
    //| 	if (src->last_with_datap == &src->first)
    //| 		dst->last_with_datap = &dst->first;
    //| 	else
    //| 		dst->last_with_datap = src->last_with_datap;
    //| 	dst->last = src->last;
    //| 	dst->total_len = src->total_len;
    //| }
    //|
    //| static void
    //| APPEND_CHAIN(struct evbuffer *dst, struct evbuffer *src)
    //| {
    //| 	struct evbuffer_chain **chp;
    //|
    //| 	ASSERT_EVBUFFER_LOCKED(dst);
    //| 	ASSERT_EVBUFFER_LOCKED(src);
    //|
    //| 	chp = evbuffer_free_trailing_empty_chains(dst);
    //| 	*chp = src->first;
    //|
    //| 	if (src->last_with_datap == &src->first)
    //| 		dst->last_with_datap = chp;
    //| 	else
    //| 		dst->last_with_datap = src->last_with_datap;
    //| 	dst->last = src->last;
    //| 	dst->total_len += src->total_len;
    //| }
    //|
    //| static inline void
    //| APPEND_CHAIN_MULTICAST(struct evbuffer *dst, struct evbuffer *src)
    //| {
    //| 	struct evbuffer_chain *tmp;
    //| 	struct evbuffer_chain *chain = src->first;
    //| 	struct evbuffer_multicast_parent *extra;
    //|
    //| 	ASSERT_EVBUFFER_LOCKED(dst);
    //| 	ASSERT_EVBUFFER_LOCKED(src);
    //|
    //| 	for (; chain; chain = chain->next) {
    //| 		if (!chain->off || chain->flags & EVBUFFER_DANGLING) {
    //| 			/* skip empty chains */
    //| 			continue;
    //| 		}
    //|
    //| 		tmp = evbuffer_chain_new(sizeof(struct evbuffer_multicast_parent));
    //| 		if (!tmp) {
    //| 			event_warn("%s: out of memory", __func__);
    //| 			return;
    //| 		}
    //| 		extra = EVBUFFER_CHAIN_EXTRA(struct evbuffer_multicast_parent, tmp);
    //| 		/* reference evbuffer containing source chain so it
    //| 		 * doesn't get released while the chain is still
    //| 		 * being referenced to */
    //| 		evbuffer_incref_(src);
    //| 		extra->source = src;
    //| 		/* reference source chain which now becomes immutable */
    //| 		evbuffer_chain_incref(chain);
    //| 		extra->parent = chain;
    //| 		chain->flags |= EVBUFFER_IMMUTABLE;
    //| 		tmp->buffer_len = chain->buffer_len;
    //| 		tmp->misalign = chain->misalign;
    //| 		tmp->off = chain->off;
    //| 		tmp->flags |= EVBUFFER_MULTICAST|EVBUFFER_IMMUTABLE;
    //| 		tmp->buffer = chain->buffer;
    //| 		evbuffer_chain_insert(dst, tmp);
    //| 	}
    //| }
    //|
    //| static void
    //| PREPEND_CHAIN(struct evbuffer *dst, struct evbuffer *src)
    //| {
    //| 	ASSERT_EVBUFFER_LOCKED(dst);
    //| 	ASSERT_EVBUFFER_LOCKED(src);
    //| 	src->last->next = dst->first;
    //| 	dst->first = src->first;
    //| 	dst->total_len += src->total_len;
    //| 	if (*dst->last_with_datap == NULL) {
    //| 		if (src->last_with_datap == &(src)->first)
    //| 			dst->last_with_datap = &dst->first;
    //| 		else
    //| 			dst->last_with_datap = src->last_with_datap;
    //| 	} else if (dst->last_with_datap == &dst->first) {
    //| 		dst->last_with_datap = &src->last->next;
    //| 	}
    //| }
    //|
    //| int
    //| evbuffer_add_buffer(struct evbuffer *outbuf, struct evbuffer *inbuf)
    //| {
    //| 	struct evbuffer_chain *pinned, *last;
    //| 	size_t in_total_len, out_total_len;
    //| 	int result = 0;
    //|
    //| 	EVBUFFER_LOCK2(inbuf, outbuf);
    //| 	in_total_len = inbuf->total_len;
    //| 	out_total_len = outbuf->total_len;
    //|
    //| 	if (in_total_len == 0 || outbuf == inbuf)
    //| 		goto done;
    //|
    //| 	if (outbuf->freeze_end || inbuf->freeze_start) {
    //| 		result = -1;
    //| 		goto done;
    //| 	}
    //|
    //| 	if (PRESERVE_PINNED(inbuf, &pinned, &last) < 0) {
    //| 		result = -1;
    //| 		goto done;
    //| 	}
    //|
    //| 	if (out_total_len == 0) {
    //| 		/* There might be an empty chain at the start of outbuf; free
    //| 		 * it. */
    //| 		evbuffer_free_all_chains(outbuf->first);
    //| 		COPY_CHAIN(outbuf, inbuf);
    //| 	} else {
    //| 		APPEND_CHAIN(outbuf, inbuf);
    //| 	}
    //|
    //| 	RESTORE_PINNED(inbuf, pinned, last);
    //|
    //| 	inbuf->n_del_for_cb += in_total_len;
    //| 	outbuf->n_add_for_cb += in_total_len;
    //|
    //| 	evbuffer_invoke_callbacks_(inbuf);
    //| 	evbuffer_invoke_callbacks_(outbuf);
    //|
    //| done:
    //| 	EVBUFFER_UNLOCK2(inbuf, outbuf);
    //| 	return result;
    //| }
    //|
    //| int
    //| evbuffer_add_buffer_reference(struct evbuffer *outbuf, struct evbuffer *inbuf)
    //| {
    //| 	size_t in_total_len, out_total_len;
    //| 	struct evbuffer_chain *chain;
    //| 	int result = 0;
    //|
    //| 	EVBUFFER_LOCK2(inbuf, outbuf);
    //| 	in_total_len = inbuf->total_len;
    //| 	out_total_len = outbuf->total_len;
    //| 	chain = inbuf->first;
    //|
    //| 	if (in_total_len == 0)
    //| 		goto done;
    //|
    //| 	if (outbuf->freeze_end || outbuf == inbuf) {
    //| 		result = -1;
    //| 		goto done;
    //| 	}
    //|
    //| 	for (; chain; chain = chain->next) {
    //| 		if ((chain->flags & (EVBUFFER_FILESEGMENT|EVBUFFER_SENDFILE|EVBUFFER_MULTICAST)) != 0) {
    //| 			/* chain type can not be referenced */
    //| 			result = -1;
    //| 			goto done;
    //| 		}
    //| 	}
    //|
    //| 	if (out_total_len == 0) {
    //| 		/* There might be an empty chain at the start of outbuf; free
    //| 		 * it. */
    //| 		evbuffer_free_all_chains(outbuf->first);
    //| 	}
    //| 	APPEND_CHAIN_MULTICAST(outbuf, inbuf);
    //|
    //| 	outbuf->n_add_for_cb += in_total_len;
    //| 	evbuffer_invoke_callbacks_(outbuf);
    //|
    //| done:
    //| 	EVBUFFER_UNLOCK2(inbuf, outbuf);
    //| 	return result;
    //| }
    //|
    //| int
    //| evbuffer_prepend_buffer(struct evbuffer *outbuf, struct evbuffer *inbuf)
    //| {
    //| 	struct evbuffer_chain *pinned, *last;
    //| 	size_t in_total_len, out_total_len;
    //| 	int result = 0;
    //|
    //| 	EVBUFFER_LOCK2(inbuf, outbuf);
    //|
    //| 	in_total_len = inbuf->total_len;
    //| 	out_total_len = outbuf->total_len;
    //|
    //| 	if (!in_total_len || inbuf == outbuf)
    //| 		goto done;
    //|
    //| 	if (outbuf->freeze_start || inbuf->freeze_start) {
    //| 		result = -1;
    //| 		goto done;
    //| 	}
    //|
    //| 	if (PRESERVE_PINNED(inbuf, &pinned, &last) < 0) {
    //| 		result = -1;
    //| 		goto done;
    //| 	}
    //|
    //| 	if (out_total_len == 0) {
    //| 		/* There might be an empty chain at the start of outbuf; free
    //| 		 * it. */
    //| 		evbuffer_free_all_chains(outbuf->first);
    //| 		COPY_CHAIN(outbuf, inbuf);
    //| 	} else {
    //| 		PREPEND_CHAIN(outbuf, inbuf);
    //| 	}
    //|
    //| 	RESTORE_PINNED(inbuf, pinned, last);
    //|
    //| 	inbuf->n_del_for_cb += in_total_len;
    //| 	outbuf->n_add_for_cb += in_total_len;
    //|
    //| 	evbuffer_invoke_callbacks_(inbuf);
    //| 	evbuffer_invoke_callbacks_(outbuf);
    //| done:
    //| 	EVBUFFER_UNLOCK2(inbuf, outbuf);
    //| 	return result;
    //| }
    //|
    //| int
    //| evbuffer_drain(struct evbuffer *buf, size_t len)
    //| {
    //| 	struct evbuffer_chain *chain, *next;
    //| 	size_t remaining, old_len;
    //| 	int result = 0;
    //|
    //| 	EVBUFFER_LOCK(buf);
    //| 	old_len = buf->total_len;
    //|
    //| 	if (old_len == 0)
    //| 		goto done;
    //|
    //| 	if (buf->freeze_start) {
    //| 		result = -1;
    //| 		goto done;
    //| 	}
    //|
    //| 	if (len >= old_len && !HAS_PINNED_R(buf)) {
    //| 		len = old_len;
    //| 		for (chain = buf->first; chain != NULL; chain = next) {
    //| 			next = chain->next;
    //| 			evbuffer_chain_free(chain);
    //| 		}
    //|
    //| 		ZERO_CHAIN(buf);
    //| 	} else {
    //| 		if (len >= old_len)
    //| 			len = old_len;
    //|
    //| 		buf->total_len -= len;
    //| 		remaining = len;
    //| 		for (chain = buf->first;
    //| 		     remaining >= chain->off;
    //| 		     chain = next) {
    //| 			next = chain->next;
    //| 			remaining -= chain->off;
    //|
    //| 			if (chain == *buf->last_with_datap) {
    //| 				buf->last_with_datap = &buf->first;
    //| 			}
    //| 			if (&chain->next == buf->last_with_datap)
    //| 				buf->last_with_datap = &buf->first;
    //|
    //| 			if (CHAIN_PINNED_R(chain)) {
    //| 				EVUTIL_ASSERT(remaining == 0);
    //| 				chain->misalign += chain->off;
    //| 				chain->off = 0;
    //| 				break;
    //| 			} else
    //| 				evbuffer_chain_free(chain);
    //| 		}
    //|
    //| 		buf->first = chain;
    //| 		EVUTIL_ASSERT(remaining <= chain->off);
    //| 		chain->misalign += remaining;
    //| 		chain->off -= remaining;
    //| 	}
    //|
    //| 	buf->n_del_for_cb += len;
    //| 	/* Tell someone about changes in this buffer */
    //| 	evbuffer_invoke_callbacks_(buf);
    //|
    //| done:
    //| 	EVBUFFER_UNLOCK(buf);
    //| 	return result;
    //| }
    //|
    //| /* Reads data from an event buffer and drains the bytes read */
    //| int
    //| evbuffer_remove(struct evbuffer *buf, void *data_out, size_t datlen)
    //| {
    //| 	ev_ssize_t n;
    //| 	EVBUFFER_LOCK(buf);
    //| 	n = evbuffer_copyout_from(buf, NULL, data_out, datlen);
    //| 	if (n > 0) {
    //| 		if (evbuffer_drain(buf, n)<0)
    //| 			n = -1;
    //| 	}
    //| 	EVBUFFER_UNLOCK(buf);
    //| 	return (int)n;
    //| }
    //|
    //| ev_ssize_t
    //| evbuffer_copyout(struct evbuffer *buf, void *data_out, size_t datlen)
    //| {
    //| 	return evbuffer_copyout_from(buf, NULL, data_out, datlen);
    //| }
    //|
    //| ev_ssize_t
    //| evbuffer_copyout_from(struct evbuffer *buf, const struct evbuffer_ptr *pos,
    //|     void *data_out, size_t datlen)
    //| {
    //| 	/*XXX fails badly on sendfile case. */
    //| 	struct evbuffer_chain *chain;
    //| 	char *data = data_out;
    //| 	size_t nread;
    //| 	ev_ssize_t result = 0;
    //| 	size_t pos_in_chain;
    //|
    //| 	EVBUFFER_LOCK(buf);
    //|
    //| 	if (pos) {
    //| 		if (datlen > (size_t)(EV_SSIZE_MAX - pos->pos)) {
    //| 			result = -1;
    //| 			goto done;
    //| 		}
    //| 		chain = pos->internal_.chain;
    //| 		pos_in_chain = pos->internal_.pos_in_chain;
    //| 		if (datlen + pos->pos > buf->total_len)
    //| 			datlen = buf->total_len - pos->pos;
    //| 	} else {
    //| 		chain = buf->first;
    //| 		pos_in_chain = 0;
    //| 		if (datlen > buf->total_len)
    //| 			datlen = buf->total_len;
    //| 	}
    //|
    //|
    //| 	if (datlen == 0)
    //| 		goto done;
    //|
    //| 	if (buf->freeze_start) {
    //| 		result = -1;
    //| 		goto done;
    //| 	}
    //|
    //| 	nread = datlen;
    //|
    //| 	while (datlen && datlen >= chain->off - pos_in_chain) {
    //| 		size_t copylen = chain->off - pos_in_chain;
    //| 		memcpy(data,
    //| 		    chain->buffer + chain->misalign + pos_in_chain,
    //| 		    copylen);
    //| 		data += copylen;
    //| 		datlen -= copylen;
    //|
    //| 		chain = chain->next;
    //| 		pos_in_chain = 0;
    //| 		EVUTIL_ASSERT(chain || datlen==0);
    //| 	}
    //|
    //| 	if (datlen) {
    //| 		EVUTIL_ASSERT(chain);
    //| 		EVUTIL_ASSERT(datlen+pos_in_chain <= chain->off);
    //|
    //| 		memcpy(data, chain->buffer + chain->misalign + pos_in_chain,
    //| 		    datlen);
    //| 	}
    //|
    //| 	result = nread;
    //| done:
    //| 	EVBUFFER_UNLOCK(buf);
    //| 	return result;
    //| }
    //|
    //| /* reads data from the src buffer to the dst buffer, avoids memcpy as
    //|  * possible. */
    //| /*  XXXX should return ev_ssize_t */
    //| int
    //| evbuffer_remove_buffer(struct evbuffer *src, struct evbuffer *dst,
    //|     size_t datlen)
    //| {
    //| 	/*XXX We should have an option to force this to be zero-copy.*/
    //|
    //| 	/*XXX can fail badly on sendfile case. */
    //| 	struct evbuffer_chain *chain, *previous;
    //| 	size_t nread = 0;
    //| 	int result;
    //|
    //| 	EVBUFFER_LOCK2(src, dst);
    //|
    //| 	chain = previous = src->first;
    //|
    //| 	if (datlen == 0 || dst == src) {
    //| 		result = 0;
    //| 		goto done;
    //| 	}
    //|
    //| 	if (dst->freeze_end || src->freeze_start) {
    //| 		result = -1;
    //| 		goto done;
    //| 	}
    //|
    //| 	/* short-cut if there is no more data buffered */
    //| 	if (datlen >= src->total_len) {
    //| 		datlen = src->total_len;
    //| 		evbuffer_add_buffer(dst, src);
    //| 		result = (int)datlen; /*XXXX should return ev_ssize_t*/
    //| 		goto done;
    //| 	}
    //|
    //| 	/* removes chains if possible */
    //| 	while (chain->off <= datlen) {
    //| 		/* We can't remove the last with data from src unless we
    //| 		 * remove all chains, in which case we would have done the if
    //| 		 * block above */
    //| 		EVUTIL_ASSERT(chain != *src->last_with_datap);
    //| 		nread += chain->off;
    //| 		datlen -= chain->off;
    //| 		previous = chain;
    //| 		if (src->last_with_datap == &chain->next)
    //| 			src->last_with_datap = &src->first;
    //| 		chain = chain->next;
    //| 	}
    //|
    //| 	if (chain != src->first) {
    //| 		/* we can remove the chain */
    //| 		struct evbuffer_chain **chp;
    //| 		chp = evbuffer_free_trailing_empty_chains(dst);
    //|
    //| 		if (dst->first == NULL) {
    //| 			dst->first = src->first;
    //| 		} else {
    //| 			*chp = src->first;
    //| 		}
    //| 		dst->last = previous;
    //| 		previous->next = NULL;
    //| 		src->first = chain;
    //| 		advance_last_with_data(dst);
    //|
    //| 		dst->total_len += nread;
    //| 		dst->n_add_for_cb += nread;
    //| 	}
    //|
    //| 	/* we know that there is more data in the src buffer than
    //| 	 * we want to read, so we manually drain the chain */
    //| 	evbuffer_add(dst, chain->buffer + chain->misalign, datlen);
    //| 	chain->misalign += datlen;
    //| 	chain->off -= datlen;
    //| 	nread += datlen;
    //|
    //| 	/* You might think we would want to increment dst->n_add_for_cb
    //| 	 * here too.  But evbuffer_add above already took care of that.
    //| 	 */
    //| 	src->total_len -= nread;
    //| 	src->n_del_for_cb += nread;
    //|
    //| 	if (nread) {
    //| 		evbuffer_invoke_callbacks_(dst);
    //| 		evbuffer_invoke_callbacks_(src);
    //| 	}
    //| 	result = (int)nread;/*XXXX should change return type */
    //|
    //| done:
    //| 	EVBUFFER_UNLOCK2(src, dst);
    //| 	return result;
    //| }
    //|
    //| unsigned char *
    //| evbuffer_pullup(struct evbuffer *buf, ev_ssize_t size)
    //| {
    //| 	struct evbuffer_chain *chain, *next, *tmp, *last_with_data;
    //| 	unsigned char *buffer, *result = NULL;
    //| 	ev_ssize_t remaining;
    //| 	int removed_last_with_data = 0;
    //| 	int removed_last_with_datap = 0;
    //|
    //| 	EVBUFFER_LOCK(buf);
    //|
    //| 	chain = buf->first;
    //|
    //| 	if (size < 0)
    //| 		size = buf->total_len;
    //| 	/* if size > buf->total_len, we cannot guarantee to the user that she
    //| 	 * is going to have a long enough buffer afterwards; so we return
    //| 	 * NULL */
    //| 	if (size == 0 || (size_t)size > buf->total_len)
    //| 		goto done;
    //|
    //| 	/* No need to pull up anything; the first size bytes are
    //| 	 * already here. */
    //| 	if (chain->off >= (size_t)size) {
    //| 		result = chain->buffer + chain->misalign;
    //| 		goto done;
    //| 	}
    //|
    //| 	/* Make sure that none of the chains we need to copy from is pinned. */
    //| 	remaining = size - chain->off;
    //| 	EVUTIL_ASSERT(remaining >= 0);
    //| 	for (tmp=chain->next; tmp; tmp=tmp->next) {
    //| 		if (CHAIN_PINNED(tmp))
    //| 			goto done;
    //| 		if (tmp->off >= (size_t)remaining)
    //| 			break;
    //| 		remaining -= tmp->off;
    //| 	}
    //|
    //| 	if (CHAIN_PINNED(chain)) {
    //| 		size_t old_off = chain->off;
    //| 		if (CHAIN_SPACE_LEN(chain) < size - chain->off) {
    //| 			/* not enough room at end of chunk. */
    //| 			goto done;
    //| 		}
    //| 		buffer = CHAIN_SPACE_PTR(chain);
    //| 		tmp = chain;
    //| 		tmp->off = size;
    //| 		size -= old_off;
    //| 		chain = chain->next;
    //| 	} else if (chain->buffer_len - chain->misalign >= (size_t)size) {
    //| 		/* already have enough space in the first chain */
    //| 		size_t old_off = chain->off;
    //| 		buffer = chain->buffer + chain->misalign + chain->off;
    //| 		tmp = chain;
    //| 		tmp->off = size;
    //| 		size -= old_off;
    //| 		chain = chain->next;
    //| 	} else {
    //| 		if ((tmp = evbuffer_chain_new(size)) == NULL) {
    //| 			event_warn("%s: out of memory", __func__);
    //| 			goto done;
    //| 		}
    //| 		buffer = tmp->buffer;
    //| 		tmp->off = size;
    //| 		buf->first = tmp;
    //| 	}
    //|
    //| 	/* TODO(niels): deal with buffers that point to NULL like sendfile */
    //|
    //| 	/* Copy and free every chunk that will be entirely pulled into tmp */
    //| 	last_with_data = *buf->last_with_datap;
    //| 	for (; chain != NULL && (size_t)size >= chain->off; chain = next) {
    //| 		next = chain->next;
    //|
    //| 		if (chain->buffer) {
    //| 			memcpy(buffer, chain->buffer + chain->misalign, chain->off);
    //| 			size -= chain->off;
    //| 			buffer += chain->off;
    //| 		}
    //| 		if (chain == last_with_data)
    //| 			removed_last_with_data = 1;
    //| 		if (&chain->next == buf->last_with_datap)
    //| 			removed_last_with_datap = 1;
    //|
    //| 		evbuffer_chain_free(chain);
    //| 	}
    //|
    //| 	if (chain != NULL) {
    //| 		memcpy(buffer, chain->buffer + chain->misalign, size);
    //| 		chain->misalign += size;
    //| 		chain->off -= size;
    //| 	} else {
    //| 		buf->last = tmp;
    //| 	}
    //|
    //| 	tmp->next = chain;
    //|
    //| 	if (removed_last_with_data) {
    //| 		buf->last_with_datap = &buf->first;
    //| 	} else if (removed_last_with_datap) {
    //| 		if (buf->first->next && buf->first->next->off)
    //| 			buf->last_with_datap = &buf->first->next;
    //| 		else
    //| 			buf->last_with_datap = &buf->first;
    //| 	}
    //|
    //| 	result = (tmp->buffer + tmp->misalign);
    //|
    //| done:
    //| 	EVBUFFER_UNLOCK(buf);
    //| 	return result;
    //| }
    //|
    //| /*
    //|  * Reads a line terminated by either '\r\n', '\n\r' or '\r' or '\n'.
    //|  * The returned buffer needs to be freed by the called.
    //|  */
    //| char *
    //| evbuffer_readline(struct evbuffer *buffer)
    //| {
    //| 	return evbuffer_readln(buffer, NULL, EVBUFFER_EOL_ANY);
    //| }
    //|
    //| static inline ev_ssize_t
    //| evbuffer_strchr(struct evbuffer_ptr *it, const char chr)
    //| {
    //| 	struct evbuffer_chain *chain = it->internal_.chain;
    //| 	size_t i = it->internal_.pos_in_chain;
    //| 	while (chain != NULL) {
    //| 		char *buffer = (char *)chain->buffer + chain->misalign;
    //| 		char *cp = memchr(buffer+i, chr, chain->off-i);
    //| 		if (cp) {
    //| 			it->internal_.chain = chain;
    //| 			it->internal_.pos_in_chain = cp - buffer;
    //| 			it->pos += (cp - buffer - i);
    //| 			return it->pos;
    //| 		}
    //| 		it->pos += chain->off - i;
    //| 		i = 0;
    //| 		chain = chain->next;
    //| 	}
    //|
    //| 	return (-1);
    //| }
    //|
    //| static inline char *
    //| find_eol_char(char *s, size_t len)
    //| {
    //| #define CHUNK_SZ 128
    //| 	/* Lots of benchmarking found this approach to be faster in practice
    //| 	 * than doing two memchrs over the whole buffer, doin a memchr on each
    //| 	 * char of the buffer, or trying to emulate memchr by hand. */
    //| 	char *s_end, *cr, *lf;
    //| 	s_end = s+len;
    //| 	while (s < s_end) {
    //| 		size_t chunk = (s + CHUNK_SZ < s_end) ? CHUNK_SZ : (s_end - s);
    //| 		cr = memchr(s, '\r', chunk);
    //| 		lf = memchr(s, '\n', chunk);
    //| 		if (cr) {
    //| 			if (lf && lf < cr)
    //| 				return lf;
    //| 			return cr;
    //| 		} else if (lf) {
    //| 			return lf;
    //| 		}
    //| 		s += CHUNK_SZ;
    //| 	}
    //|
    //| 	return NULL;
    //| #undef CHUNK_SZ
    //| }
    //|
    //| static ev_ssize_t
    //| evbuffer_find_eol_char(struct evbuffer_ptr *it)
    //| {
    //| 	struct evbuffer_chain *chain = it->internal_.chain;
    //| 	size_t i = it->internal_.pos_in_chain;
    //| 	while (chain != NULL) {
    //| 		char *buffer = (char *)chain->buffer + chain->misalign;
    //| 		char *cp = find_eol_char(buffer+i, chain->off-i);
    //| 		if (cp) {
    //| 			it->internal_.chain = chain;
    //| 			it->internal_.pos_in_chain = cp - buffer;
    //| 			it->pos += (cp - buffer) - i;
    //| 			return it->pos;
    //| 		}
    //| 		it->pos += chain->off - i;
    //| 		i = 0;
    //| 		chain = chain->next;
    //| 	}
    //|
    //| 	return (-1);
    //| }
    //|
    //| static inline size_t
    //| evbuffer_strspn(
    //| 	struct evbuffer_ptr *ptr, const char *chrset)
    //| {
    //| 	size_t count = 0;
    //| 	struct evbuffer_chain *chain = ptr->internal_.chain;
    //| 	size_t i = ptr->internal_.pos_in_chain;
    //|
    //| 	if (!chain)
    //| 		return 0;
    //|
    //| 	while (1) {
    //| 		char *buffer = (char *)chain->buffer + chain->misalign;
    //| 		for (; i < chain->off; ++i) {
    //| 			const char *p = chrset;
    //| 			while (*p) {
    //| 				if (buffer[i] == *p++)
    //| 					goto next;
    //| 			}
    //| 			ptr->internal_.chain = chain;
    //| 			ptr->internal_.pos_in_chain = i;
    //| 			ptr->pos += count;
    //| 			return count;
    //| 		next:
    //| 			++count;
    //| 		}
    //| 		i = 0;
    //|
    //| 		if (! chain->next) {
    //| 			ptr->internal_.chain = chain;
    //| 			ptr->internal_.pos_in_chain = i;
    //| 			ptr->pos += count;
    //| 			return count;
    //| 		}
    //|
    //| 		chain = chain->next;
    //| 	}
    //| }
    //|
    //|
    //| static inline int
    //| evbuffer_getchr(struct evbuffer_ptr *it)
    //| {
    //| 	struct evbuffer_chain *chain = it->internal_.chain;
    //| 	size_t off = it->internal_.pos_in_chain;
    //|
    //| 	if (chain == NULL)
    //| 		return -1;
    //|
    //| 	return (unsigned char)chain->buffer[chain->misalign + off];
    //| }
    //|
    //| struct evbuffer_ptr
    //| evbuffer_search_eol(struct evbuffer *buffer,
    //|     struct evbuffer_ptr *start, size_t *eol_len_out,
    //|     enum evbuffer_eol_style eol_style)
    //| {
    //| 	struct evbuffer_ptr it, it2;
    //| 	size_t extra_drain = 0;
    //| 	int ok = 0;
    //|
    //| 	/* Avoid locking in trivial edge cases */
    //| 	if (start && start->internal_.chain == NULL) {
    //| 		PTR_NOT_FOUND(&it);
    //| 		if (eol_len_out)
    //| 			*eol_len_out = extra_drain;
    //| 		return it;
    //| 	}
    //|
    //| 	EVBUFFER_LOCK(buffer);
    //|
    //| 	if (start) {
    //| 		memcpy(&it, start, sizeof(it));
    //| 	} else {
    //| 		it.pos = 0;
    //| 		it.internal_.chain = buffer->first;
    //| 		it.internal_.pos_in_chain = 0;
    //| 	}
    //|
    //| 	/* the eol_style determines our first stop character and how many
    //| 	 * characters we are going to drain afterwards. */
    //| 	switch (eol_style) {
    //| 	case EVBUFFER_EOL_ANY:
    //| 		if (evbuffer_find_eol_char(&it) < 0)
    //| 			goto done;
    //| 		memcpy(&it2, &it, sizeof(it));
    //| 		extra_drain = evbuffer_strspn(&it2, "\r\n");
    //| 		break;
    //| 	case EVBUFFER_EOL_CRLF_STRICT: {
    //| 		it = evbuffer_search(buffer, "\r\n", 2, &it);
    //| 		if (it.pos < 0)
    //| 			goto done;
    //| 		extra_drain = 2;
    //| 		break;
    //| 	}
    //| 	case EVBUFFER_EOL_CRLF: {
    //| 		ev_ssize_t start_pos = it.pos;
    //| 		/* Look for a LF ... */
    //| 		if (evbuffer_strchr(&it, '\n') < 0)
    //| 			goto done;
    //| 		extra_drain = 1;
    let lf = buffer.iter().position(|&c| c == b'\n')?;
    let mut pos = lf;
    let mut extra_drain = 1;
    //| 		/* ... optionally preceeded by a CR. */
    //| 		if (it.pos == start_pos)
    //| 			break; /* If the first character is \n, don't back up */
    if pos != 0 {
        //| 		/* This potentially does an extra linear walk over the first
        //| 		 * few chains.  Probably, that's not too expensive unless you
        //| 		 * have a really pathological setup. */
        //| 		memcpy(&it2, &it, sizeof(it));
        //| 		if (evbuffer_ptr_subtract(buffer, &it2, 1)<0)
        //| 			break;
        //| 		if (evbuffer_getchr(&it2) == '\r') {
        //| 			memcpy(&it, &it2, sizeof(it));
        //| 			extra_drain = 2;
        //| 		}
        if buffer[pos - 1] == b'\r' {
            pos -= 1;
            extra_drain = 2;
        }
    }
    //| 		break;
    //| 	}
    let n_to_copy = pos;
    // [no-equivalent: third-party/libevent/buffer.c 1660-1704: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
    //| 	case EVBUFFER_EOL_LF:
    //| 		if (evbuffer_strchr(&it, '\n') < 0)
    //| 			goto done;
    //| 		extra_drain = 1;
    //| 		break;
    //| 	case EVBUFFER_EOL_NUL:
    //| 		if (evbuffer_strchr(&it, '\0') < 0)
    //| 			goto done;
    //| 		extra_drain = 1;
    //| 		break;
    //| 	default:
    //| 		goto done;
    //| 	}
    //|
    //| 	ok = 1;
    //| done:
    //| 	EVBUFFER_UNLOCK(buffer);
    //|
    //| 	if (!ok)
    //| 		PTR_NOT_FOUND(&it);
    //| 	if (eol_len_out)
    //| 		*eol_len_out = extra_drain;
    //|
    //| 	return it;
    //| }
    //|
    //| char *
    //| evbuffer_readln(struct evbuffer *buffer, size_t *n_read_out,
    //| 		enum evbuffer_eol_style eol_style)
    //| {
    //| 	struct evbuffer_ptr it;
    //| 	char *line;
    //| 	size_t n_to_copy=0, extra_drain=0;
    //| 	char *result = NULL;
    //|
    //| 	EVBUFFER_LOCK(buffer);
    //|
    //| 	if (buffer->freeze_start) {
    //| 		goto done;
    //| 	}
    //|
    //| 	it = evbuffer_search_eol(buffer, NULL, &extra_drain, eol_style);
    //| 	if (it.pos < 0)
    //| 		goto done;
    //| 	n_to_copy = it.pos;
    //|
    //| 	if ((line = mm_malloc(n_to_copy+1)) == NULL) {
    //| 		event_warn("%s: out of memory", __func__);
    //| 		goto done;
    //| 	}
    //|
    //| 	evbuffer_remove(buffer, line, n_to_copy);
    //| 	line[n_to_copy] = '\0';
    //|
    //| 	evbuffer_drain(buffer, extra_drain);
    //| 	result = line;
    // [no-equivalent: the mm_malloc failure branch]
    let line: Vec<u8> = buffer[..n_to_copy].to_vec();
    // [deviation: rpc_http.002] Vec::drain moves the rest of the buffer, O(n) per drain where evbuffer_drain is O(1), see S1 review N7
    buffer.drain(..n_to_copy + extra_drain);
    //| done:
    //| 	EVBUFFER_UNLOCK(buffer);
    //|
    //| 	if (n_read_out)
    //| 		*n_read_out = result ? n_to_copy : 0;
    //|
    //| 	return result;
    //| }
    // [no-equivalent: third-party/libevent/buffer.c 1724-3467: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
    //|
    //| #define EVBUFFER_CHAIN_MAX_AUTO_SIZE 4096
    //|
    //| /* Adds data to an event buffer */
    //|
    //| int
    //| evbuffer_add(struct evbuffer *buf, const void *data_in, size_t datlen)
    //| {
    //| 	struct evbuffer_chain *chain, *tmp;
    //| 	const unsigned char *data = data_in;
    //| 	size_t remain, to_alloc;
    //| 	int result = -1;
    //|
    //| 	EVBUFFER_LOCK(buf);
    //|
    //| 	if (buf->freeze_end) {
    //| 		goto done;
    //| 	}
    //| 	/* Prevent buf->total_len overflow */
    //| 	if (datlen > EV_SIZE_MAX - buf->total_len) {
    //| 		goto done;
    //| 	}
    //|
    //| 	if (*buf->last_with_datap == NULL) {
    //| 		chain = buf->last;
    //| 	} else {
    //| 		chain = *buf->last_with_datap;
    //| 	}
    //|
    //| 	/* If there are no chains allocated for this buffer, allocate one
    //| 	 * big enough to hold all the data. */
    //| 	if (chain == NULL) {
    //| 		chain = evbuffer_chain_new(datlen);
    //| 		if (!chain)
    //| 			goto done;
    //| 		evbuffer_chain_insert(buf, chain);
    //| 	}
    //|
    //| 	if ((chain->flags & EVBUFFER_IMMUTABLE) == 0) {
    //| 		/* Always true for mutable buffers */
    //| 		EVUTIL_ASSERT(chain->misalign >= 0 &&
    //| 		    (ev_uint64_t)chain->misalign <= EVBUFFER_CHAIN_MAX);
    //| 		remain = chain->buffer_len - (size_t)chain->misalign - chain->off;
    //| 		if (remain >= datlen) {
    //| 			/* there's enough space to hold all the data in the
    //| 			 * current last chain */
    //| 			memcpy(chain->buffer + chain->misalign + chain->off,
    //| 			    data, datlen);
    //| 			chain->off += datlen;
    //| 			buf->total_len += datlen;
    //| 			buf->n_add_for_cb += datlen;
    //| 			goto out;
    //| 		} else if (!CHAIN_PINNED(chain) &&
    //| 		    evbuffer_chain_should_realign(chain, datlen)) {
    //| 			/* we can fit the data into the misalignment */
    //| 			evbuffer_chain_align(chain);
    //|
    //| 			memcpy(chain->buffer + chain->off, data, datlen);
    //| 			chain->off += datlen;
    //| 			buf->total_len += datlen;
    //| 			buf->n_add_for_cb += datlen;
    //| 			goto out;
    //| 		}
    //| 	} else {
    //| 		/* we cannot write any data to the last chain */
    //| 		remain = 0;
    //| 	}
    //|
    //| 	/* we need to add another chain */
    //| 	to_alloc = chain->buffer_len;
    //| 	if (to_alloc <= EVBUFFER_CHAIN_MAX_AUTO_SIZE/2)
    //| 		to_alloc <<= 1;
    //| 	if (datlen > to_alloc)
    //| 		to_alloc = datlen;
    //| 	tmp = evbuffer_chain_new(to_alloc);
    //| 	if (tmp == NULL)
    //| 		goto done;
    //|
    //| 	if (remain) {
    //| 		memcpy(chain->buffer + chain->misalign + chain->off,
    //| 		    data, remain);
    //| 		chain->off += remain;
    //| 		buf->total_len += remain;
    //| 		buf->n_add_for_cb += remain;
    //| 	}
    //|
    //| 	data += remain;
    //| 	datlen -= remain;
    //|
    //| 	memcpy(tmp->buffer, data, datlen);
    //| 	tmp->off = datlen;
    //| 	evbuffer_chain_insert(buf, tmp);
    //| 	buf->n_add_for_cb += datlen;
    //|
    //| out:
    //| 	evbuffer_invoke_callbacks_(buf);
    //| 	result = 0;
    //| done:
    //| 	EVBUFFER_UNLOCK(buf);
    //| 	return result;
    //| }
    //|
    //| int
    //| evbuffer_prepend(struct evbuffer *buf, const void *data, size_t datlen)
    //| {
    //| 	struct evbuffer_chain *chain, *tmp;
    //| 	int result = -1;
    //|
    //| 	EVBUFFER_LOCK(buf);
    //|
    //| 	if (datlen == 0) {
    //| 		result = 0;
    //| 		goto done;
    //| 	}
    //| 	if (buf->freeze_start) {
    //| 		goto done;
    //| 	}
    //| 	if (datlen > EV_SIZE_MAX - buf->total_len) {
    //| 		goto done;
    //| 	}
    //|
    //| 	chain = buf->first;
    //|
    //| 	if (chain == NULL) {
    //| 		chain = evbuffer_chain_new(datlen);
    //| 		if (!chain)
    //| 			goto done;
    //| 		evbuffer_chain_insert(buf, chain);
    //| 	}
    //|
    //| 	/* we cannot touch immutable buffers */
    //| 	if ((chain->flags & EVBUFFER_IMMUTABLE) == 0) {
    //| 		/* Always true for mutable buffers */
    //| 		EVUTIL_ASSERT(chain->misalign >= 0 &&
    //| 		    (ev_uint64_t)chain->misalign <= EVBUFFER_CHAIN_MAX);
    //|
    //| 		/* If this chain is empty, we can treat it as
    //| 		 * 'empty at the beginning' rather than 'empty at the end' */
    //| 		if (chain->off == 0)
    //| 			chain->misalign = chain->buffer_len;
    //|
    //| 		if ((size_t)chain->misalign >= datlen) {
    //| 			/* we have enough space to fit everything */
    //| 			memcpy(chain->buffer + chain->misalign - datlen,
    //| 			    data, datlen);
    //| 			chain->off += datlen;
    //| 			chain->misalign -= datlen;
    //| 			buf->total_len += datlen;
    //| 			buf->n_add_for_cb += datlen;
    //| 			goto out;
    //| 		} else if (chain->misalign) {
    //| 			/* we can only fit some of the data. */
    //| 			memcpy(chain->buffer,
    //| 			    (char*)data + datlen - chain->misalign,
    //| 			    (size_t)chain->misalign);
    //| 			chain->off += (size_t)chain->misalign;
    //| 			buf->total_len += (size_t)chain->misalign;
    //| 			buf->n_add_for_cb += (size_t)chain->misalign;
    //| 			datlen -= (size_t)chain->misalign;
    //| 			chain->misalign = 0;
    //| 		}
    //| 	}
    //|
    //| 	/* we need to add another chain */
    //| 	if ((tmp = evbuffer_chain_new(datlen)) == NULL)
    //| 		goto done;
    //| 	buf->first = tmp;
    //| 	if (buf->last_with_datap == &buf->first && chain->off)
    //| 		buf->last_with_datap = &tmp->next;
    //|
    //| 	tmp->next = chain;
    //|
    //| 	tmp->off = datlen;
    //| 	EVUTIL_ASSERT(datlen <= tmp->buffer_len);
    //| 	tmp->misalign = tmp->buffer_len - datlen;
    //|
    //| 	memcpy(tmp->buffer + tmp->misalign, data, datlen);
    //| 	buf->total_len += datlen;
    //| 	buf->n_add_for_cb += datlen;
    //|
    //| out:
    //| 	evbuffer_invoke_callbacks_(buf);
    //| 	result = 0;
    //| done:
    //| 	EVBUFFER_UNLOCK(buf);
    //| 	return result;
    //| }
    //|
    //| /** Helper: realigns the memory in chain->buffer so that misalign is 0. */
    //| static void
    //| evbuffer_chain_align(struct evbuffer_chain *chain)
    //| {
    //| 	EVUTIL_ASSERT(!(chain->flags & EVBUFFER_IMMUTABLE));
    //| 	EVUTIL_ASSERT(!(chain->flags & EVBUFFER_MEM_PINNED_ANY));
    //| 	memmove(chain->buffer, chain->buffer + chain->misalign, chain->off);
    //| 	chain->misalign = 0;
    //| }
    //|
    //| #define MAX_TO_COPY_IN_EXPAND 4096
    //| #define MAX_TO_REALIGN_IN_EXPAND 2048
    //|
    //| /** Helper: return true iff we should realign chain to fit datalen bytes of
    //|     data in it. */
    //| static int
    //| evbuffer_chain_should_realign(struct evbuffer_chain *chain,
    //|     size_t datlen)
    //| {
    //| 	return chain->buffer_len - chain->off >= datlen &&
    //| 	    (chain->off < chain->buffer_len / 2) &&
    //| 	    (chain->off <= MAX_TO_REALIGN_IN_EXPAND);
    //| }
    //|
    //| /* Expands the available space in the event buffer to at least datlen, all in
    //|  * a single chunk.  Return that chunk. */
    //| static struct evbuffer_chain *
    //| evbuffer_expand_singlechain(struct evbuffer *buf, size_t datlen)
    //| {
    //| 	struct evbuffer_chain *chain, **chainp;
    //| 	struct evbuffer_chain *result = NULL;
    //| 	ASSERT_EVBUFFER_LOCKED(buf);
    //|
    //| 	chainp = buf->last_with_datap;
    //|
    //| 	/* XXX If *chainp is no longer writeable, but has enough space in its
    //| 	 * misalign, this might be a bad idea: we could still use *chainp, not
    //| 	 * (*chainp)->next. */
    //| 	if (*chainp && CHAIN_SPACE_LEN(*chainp) == 0)
    //| 		chainp = &(*chainp)->next;
    //|
    //| 	/* 'chain' now points to the first chain with writable space (if any)
    //| 	 * We will either use it, realign it, replace it, or resize it. */
    //| 	chain = *chainp;
    //|
    //| 	if (chain == NULL ||
    //| 	    (chain->flags & (EVBUFFER_IMMUTABLE|EVBUFFER_MEM_PINNED_ANY))) {
    //| 		/* We can't use the last_with_data chain at all.  Just add a
    //| 		 * new one that's big enough. */
    //| 		goto insert_new;
    //| 	}
    //|
    //| 	/* If we can fit all the data, then we don't have to do anything */
    //| 	if (CHAIN_SPACE_LEN(chain) >= datlen) {
    //| 		result = chain;
    //| 		goto ok;
    //| 	}
    //|
    //| 	/* If the chain is completely empty, just replace it by adding a new
    //| 	 * empty chain. */
    //| 	if (chain->off == 0) {
    //| 		goto insert_new;
    //| 	}
    //|
    //| 	/* If the misalignment plus the remaining space fulfills our data
    //| 	 * needs, we could just force an alignment to happen.  Afterwards, we
    //| 	 * have enough space.  But only do this if we're saving a lot of space
    //| 	 * and not moving too much data.  Otherwise the space savings are
    //| 	 * probably offset by the time lost in copying.
    //| 	 */
    //| 	if (evbuffer_chain_should_realign(chain, datlen)) {
    //| 		evbuffer_chain_align(chain);
    //| 		result = chain;
    //| 		goto ok;
    //| 	}
    //|
    //| 	/* At this point, we can either resize the last chunk with space in
    //| 	 * it, use the next chunk after it, or   If we add a new chunk, we waste
    //| 	 * CHAIN_SPACE_LEN(chain) bytes in the former last chunk.  If we
    //| 	 * resize, we have to copy chain->off bytes.
    //| 	 */
    //|
    //| 	/* Would expanding this chunk be affordable and worthwhile? */
    //| 	if (CHAIN_SPACE_LEN(chain) < chain->buffer_len / 8 ||
    //| 	    chain->off > MAX_TO_COPY_IN_EXPAND ||
    //| 		datlen >= (EVBUFFER_CHAIN_MAX - chain->off)) {
    //| 		/* It's not worth resizing this chain. Can the next one be
    //| 		 * used? */
    //| 		if (chain->next && CHAIN_SPACE_LEN(chain->next) >= datlen) {
    //| 			/* Yes, we can just use the next chain (which should
    //| 			 * be empty. */
    //| 			result = chain->next;
    //| 			goto ok;
    //| 		} else {
    //| 			/* No; append a new chain (which will free all
    //| 			 * terminal empty chains.) */
    //| 			goto insert_new;
    //| 		}
    //| 	} else {
    //| 		/* Okay, we're going to try to resize this chain: Not doing so
    //| 		 * would waste at least 1/8 of its current allocation, and we
    //| 		 * can do so without having to copy more than
    //| 		 * MAX_TO_COPY_IN_EXPAND bytes. */
    //| 		/* figure out how much space we need */
    //| 		size_t length = chain->off + datlen;
    //| 		struct evbuffer_chain *tmp = evbuffer_chain_new(length);
    //| 		if (tmp == NULL)
    //| 			goto err;
    //|
    //| 		/* copy the data over that we had so far */
    //| 		tmp->off = chain->off;
    //| 		memcpy(tmp->buffer, chain->buffer + chain->misalign,
    //| 		    chain->off);
    //| 		/* fix up the list */
    //| 		EVUTIL_ASSERT(*chainp == chain);
    //| 		result = *chainp = tmp;
    //|
    //| 		if (buf->last == chain)
    //| 			buf->last = tmp;
    //|
    //| 		tmp->next = chain->next;
    //| 		evbuffer_chain_free(chain);
    //| 		goto ok;
    //| 	}
    //|
    //| insert_new:
    //| 	result = evbuffer_chain_insert_new(buf, datlen);
    //| 	if (!result)
    //| 		goto err;
    //| ok:
    //| 	EVUTIL_ASSERT(result);
    //| 	EVUTIL_ASSERT(CHAIN_SPACE_LEN(result) >= datlen);
    //| err:
    //| 	return result;
    //| }
    //|
    //| /* Make sure that datlen bytes are available for writing in the last n
    //|  * chains.  Never copies or moves data. */
    //| int
    //| evbuffer_expand_fast_(struct evbuffer *buf, size_t datlen, int n)
    //| {
    //| 	struct evbuffer_chain *chain = buf->last, *tmp, *next;
    //| 	size_t avail;
    //| 	int used;
    //|
    //| 	ASSERT_EVBUFFER_LOCKED(buf);
    //| 	EVUTIL_ASSERT(n >= 2);
    //|
    //| 	if (chain == NULL || (chain->flags & EVBUFFER_IMMUTABLE)) {
    //| 		/* There is no last chunk, or we can't touch the last chunk.
    //| 		 * Just add a new chunk. */
    //| 		chain = evbuffer_chain_new(datlen);
    //| 		if (chain == NULL)
    //| 			return (-1);
    //|
    //| 		evbuffer_chain_insert(buf, chain);
    //| 		return (0);
    //| 	}
    //|
    //| 	used = 0; /* number of chains we're using space in. */
    //| 	avail = 0; /* how much space they have. */
    //| 	/* How many bytes can we stick at the end of buffer as it is?  Iterate
    //| 	 * over the chains at the end of the buffer, tring to see how much
    //| 	 * space we have in the first n. */
    //| 	for (chain = *buf->last_with_datap; chain; chain = chain->next) {
    //| 		if (chain->off) {
    //| 			size_t space = (size_t) CHAIN_SPACE_LEN(chain);
    //| 			EVUTIL_ASSERT(chain == *buf->last_with_datap);
    //| 			if (space) {
    //| 				avail += space;
    //| 				++used;
    //| 			}
    //| 		} else {
    //| 			/* No data in chain; realign it. */
    //| 			chain->misalign = 0;
    //| 			avail += chain->buffer_len;
    //| 			++used;
    //| 		}
    //| 		if (avail >= datlen) {
    //| 			/* There is already enough space.  Just return */
    //| 			return (0);
    //| 		}
    //| 		if (used == n)
    //| 			break;
    //| 	}
    //|
    //| 	/* There wasn't enough space in the first n chains with space in
    //| 	 * them. Either add a new chain with enough space, or replace all
    //| 	 * empty chains with one that has enough space, depending on n. */
    //| 	if (used < n) {
    //| 		/* The loop ran off the end of the chains before it hit n
    //| 		 * chains; we can add another. */
    //| 		EVUTIL_ASSERT(chain == NULL);
    //|
    //| 		tmp = evbuffer_chain_new(datlen - avail);
    //| 		if (tmp == NULL)
    //| 			return (-1);
    //|
    //| 		buf->last->next = tmp;
    //| 		buf->last = tmp;
    //| 		/* (we would only set last_with_data if we added the first
    //| 		 * chain. But if the buffer had no chains, we would have
    //| 		 * just allocated a new chain earlier) */
    //| 		return (0);
    //| 	} else {
    //| 		/* Nuke _all_ the empty chains. */
    //| 		int rmv_all = 0; /* True iff we removed last_with_data. */
    //| 		chain = *buf->last_with_datap;
    //| 		if (!chain->off) {
    //| 			EVUTIL_ASSERT(chain == buf->first);
    //| 			rmv_all = 1;
    //| 			avail = 0;
    //| 		} else {
    //| 			/* can't overflow, since only mutable chains have
    //| 			 * huge misaligns. */
    //| 			avail = (size_t) CHAIN_SPACE_LEN(chain);
    //| 			chain = chain->next;
    //| 		}
    //|
    //|
    //| 		for (; chain; chain = next) {
    //| 			next = chain->next;
    //| 			EVUTIL_ASSERT(chain->off == 0);
    //| 			evbuffer_chain_free(chain);
    //| 		}
    //| 		EVUTIL_ASSERT(datlen >= avail);
    //| 		tmp = evbuffer_chain_new(datlen - avail);
    //| 		if (tmp == NULL) {
    //| 			if (rmv_all) {
    //| 				ZERO_CHAIN(buf);
    //| 			} else {
    //| 				buf->last = *buf->last_with_datap;
    //| 				(*buf->last_with_datap)->next = NULL;
    //| 			}
    //| 			return (-1);
    //| 		}
    //|
    //| 		if (rmv_all) {
    //| 			buf->first = buf->last = tmp;
    //| 			buf->last_with_datap = &buf->first;
    //| 		} else {
    //| 			(*buf->last_with_datap)->next = tmp;
    //| 			buf->last = tmp;
    //| 		}
    //| 		return (0);
    //| 	}
    //| }
    //|
    //| int
    //| evbuffer_expand(struct evbuffer *buf, size_t datlen)
    //| {
    //| 	struct evbuffer_chain *chain;
    //|
    //| 	EVBUFFER_LOCK(buf);
    //| 	chain = evbuffer_expand_singlechain(buf, datlen);
    //| 	EVBUFFER_UNLOCK(buf);
    //| 	return chain ? 0 : -1;
    //| }
    //|
    //| /*
    //|  * Reads data from a file descriptor into a buffer.
    //|  */
    //|
    //| #if defined(EVENT__HAVE_SYS_UIO_H) || defined(_WIN32)
    //| #define USE_IOVEC_IMPL
    //| #endif
    //|
    //| #ifdef USE_IOVEC_IMPL
    //|
    //| #ifdef EVENT__HAVE_SYS_UIO_H
    //| /* number of iovec we use for writev, fragmentation is going to determine
    //|  * how much we end up writing */
    //|
    //| #define DEFAULT_WRITE_IOVEC 128
    //|
    //| #if defined(UIO_MAXIOV) && UIO_MAXIOV < DEFAULT_WRITE_IOVEC
    //| #define NUM_WRITE_IOVEC UIO_MAXIOV
    //| #elif defined(IOV_MAX) && IOV_MAX < DEFAULT_WRITE_IOVEC
    //| #define NUM_WRITE_IOVEC IOV_MAX
    //| #else
    //| #define NUM_WRITE_IOVEC DEFAULT_WRITE_IOVEC
    //| #endif
    //|
    //| #define IOV_TYPE struct iovec
    //| #define IOV_PTR_FIELD iov_base
    //| #define IOV_LEN_FIELD iov_len
    //| #define IOV_LEN_TYPE size_t
    //| #else
    //| #define NUM_WRITE_IOVEC 16
    //| #define IOV_TYPE WSABUF
    //| #define IOV_PTR_FIELD buf
    //| #define IOV_LEN_FIELD len
    //| #define IOV_LEN_TYPE unsigned long
    //| #endif
    //| #endif
    //| #define NUM_READ_IOVEC 4
    //|
    //| #define EVBUFFER_MAX_READ	4096
    //|
    //| /** Helper function to figure out which space to use for reading data into
    //|     an evbuffer.  Internal use only.
    //|
    //|     @param buf The buffer to read into
    //|     @param howmuch How much we want to read.
    //|     @param vecs An array of two or more iovecs or WSABUFs.
    //|     @param n_vecs_avail The length of vecs
    //|     @param chainp A pointer to a variable to hold the first chain we're
    //|       reading into.
    //|     @param exact Boolean: if true, we do not provide more than 'howmuch'
    //|       space in the vectors, even if more space is available.
    //|     @return The number of buffers we're using.
    //|  */
    //| int
    //| evbuffer_read_setup_vecs_(struct evbuffer *buf, ev_ssize_t howmuch,
    //|     struct evbuffer_iovec *vecs, int n_vecs_avail,
    //|     struct evbuffer_chain ***chainp, int exact)
    //| {
    //| 	struct evbuffer_chain *chain;
    //| 	struct evbuffer_chain **firstchainp;
    //| 	size_t so_far;
    //| 	int i;
    //| 	ASSERT_EVBUFFER_LOCKED(buf);
    //|
    //| 	if (howmuch < 0)
    //| 		return -1;
    //|
    //| 	so_far = 0;
    //| 	/* Let firstchain be the first chain with any space on it */
    //| 	firstchainp = buf->last_with_datap;
    //| 	EVUTIL_ASSERT(*firstchainp);
    //| 	if (CHAIN_SPACE_LEN(*firstchainp) == 0) {
    //| 		firstchainp = &(*firstchainp)->next;
    //| 	}
    //|
    //| 	chain = *firstchainp;
    //| 	EVUTIL_ASSERT(chain);
    //| 	for (i = 0; i < n_vecs_avail && so_far < (size_t)howmuch; ++i) {
    //| 		size_t avail = (size_t) CHAIN_SPACE_LEN(chain);
    //| 		if (avail > (howmuch - so_far) && exact)
    //| 			avail = howmuch - so_far;
    //| 		vecs[i].iov_base = (void *)CHAIN_SPACE_PTR(chain);
    //| 		vecs[i].iov_len = avail;
    //| 		so_far += avail;
    //| 		chain = chain->next;
    //| 	}
    //|
    //| 	*chainp = firstchainp;
    //| 	return i;
    //| }
    //|
    //| static int
    //| get_n_bytes_readable_on_socket(evutil_socket_t fd)
    //| {
    //| #if defined(FIONREAD) && defined(_WIN32)
    //| 	unsigned long lng = EVBUFFER_MAX_READ;
    //| 	if (ioctlsocket(fd, FIONREAD, &lng) < 0)
    //| 		return -1;
    //| 	/* Can overflow, but mostly harmlessly. XXXX */
    //| 	return (int)lng;
    //| #elif defined(FIONREAD)
    //| 	int n = EVBUFFER_MAX_READ;
    //| 	if (ioctl(fd, FIONREAD, &n) < 0)
    //| 		return -1;
    //| 	return n;
    //| #else
    //| 	return EVBUFFER_MAX_READ;
    //| #endif
    //| }
    //|
    //| /* TODO(niels): should this function return ev_ssize_t and take ev_ssize_t
    //|  * as howmuch? */
    //| int
    //| evbuffer_read(struct evbuffer *buf, evutil_socket_t fd, int howmuch)
    //| {
    //| 	struct evbuffer_chain **chainp;
    //| 	int n;
    //| 	int result;
    //|
    //| #ifdef USE_IOVEC_IMPL
    //| 	int nvecs, i, remaining;
    //| #else
    //| 	struct evbuffer_chain *chain;
    //| 	unsigned char *p;
    //| #endif
    //|
    //| 	EVBUFFER_LOCK(buf);
    //|
    //| 	if (buf->freeze_end) {
    //| 		result = -1;
    //| 		goto done;
    //| 	}
    //|
    //| 	n = get_n_bytes_readable_on_socket(fd);
    //| 	if (n <= 0 || n > EVBUFFER_MAX_READ)
    //| 		n = EVBUFFER_MAX_READ;
    //| 	if (howmuch < 0 || howmuch > n)
    //| 		howmuch = n;
    //|
    //| #ifdef USE_IOVEC_IMPL
    //| 	/* Since we can use iovecs, we're willing to use the last
    //| 	 * NUM_READ_IOVEC chains. */
    //| 	if (evbuffer_expand_fast_(buf, howmuch, NUM_READ_IOVEC) == -1) {
    //| 		result = -1;
    //| 		goto done;
    //| 	} else {
    //| 		IOV_TYPE vecs[NUM_READ_IOVEC];
    //| #ifdef EVBUFFER_IOVEC_IS_NATIVE_
    //| 		nvecs = evbuffer_read_setup_vecs_(buf, howmuch, vecs,
    //| 		    NUM_READ_IOVEC, &chainp, 1);
    //| #else
    //| 		/* We aren't using the native struct iovec.  Therefore,
    //| 		   we are on win32. */
    //| 		struct evbuffer_iovec ev_vecs[NUM_READ_IOVEC];
    //| 		nvecs = evbuffer_read_setup_vecs_(buf, howmuch, ev_vecs, 2,
    //| 		    &chainp, 1);
    //|
    //| 		for (i=0; i < nvecs; ++i)
    //| 			WSABUF_FROM_EVBUFFER_IOV(&vecs[i], &ev_vecs[i]);
    //| #endif
    //|
    //| #ifdef _WIN32
    //| 		{
    //| 			DWORD bytesRead;
    //| 			DWORD flags=0;
    //| 			if (WSARecv(fd, vecs, nvecs, &bytesRead, &flags, NULL, NULL)) {
    //| 				/* The read failed. It might be a close,
    //| 				 * or it might be an error. */
    //| 				if (WSAGetLastError() == WSAECONNABORTED)
    //| 					n = 0;
    //| 				else
    //| 					n = -1;
    //| 			} else
    //| 				n = bytesRead;
    //| 		}
    //| #else
    //| 		n = readv(fd, vecs, nvecs);
    //| #endif
    //| 	}
    //|
    //| #else /*!USE_IOVEC_IMPL*/
    //| 	/* If we don't have FIONREAD, we might waste some space here */
    //| 	/* XXX we _will_ waste some space here if there is any space left
    //| 	 * over on buf->last. */
    //| 	if ((chain = evbuffer_expand_singlechain(buf, howmuch)) == NULL) {
    //| 		result = -1;
    //| 		goto done;
    //| 	}
    //|
    //| 	/* We can append new data at this point */
    //| 	p = chain->buffer + chain->misalign + chain->off;
    //|
    //| #ifndef _WIN32
    //| 	n = read(fd, p, howmuch);
    //| #else
    //| 	n = recv(fd, p, howmuch, 0);
    //| #endif
    //| #endif /* USE_IOVEC_IMPL */
    //|
    //| 	if (n == -1) {
    //| 		result = -1;
    //| 		goto done;
    //| 	}
    //| 	if (n == 0) {
    //| 		result = 0;
    //| 		goto done;
    //| 	}
    //|
    //| #ifdef USE_IOVEC_IMPL
    //| 	remaining = n;
    //| 	for (i=0; i < nvecs; ++i) {
    //| 		/* can't overflow, since only mutable chains have
    //| 		 * huge misaligns. */
    //| 		size_t space = (size_t) CHAIN_SPACE_LEN(*chainp);
    //| 		/* XXXX This is a kludge that can waste space in perverse
    //| 		 * situations. */
    //| 		if (space > EVBUFFER_CHAIN_MAX)
    //| 			space = EVBUFFER_CHAIN_MAX;
    //| 		if ((ev_ssize_t)space < remaining) {
    //| 			(*chainp)->off += space;
    //| 			remaining -= (int)space;
    //| 		} else {
    //| 			(*chainp)->off += remaining;
    //| 			buf->last_with_datap = chainp;
    //| 			break;
    //| 		}
    //| 		chainp = &(*chainp)->next;
    //| 	}
    //| #else
    //| 	chain->off += n;
    //| 	advance_last_with_data(buf);
    //| #endif
    //| 	buf->total_len += n;
    //| 	buf->n_add_for_cb += n;
    //|
    //| 	/* Tell someone about changes in this buffer */
    //| 	evbuffer_invoke_callbacks_(buf);
    //| 	result = n;
    //| done:
    //| 	EVBUFFER_UNLOCK(buf);
    //| 	return result;
    //| }
    //|
    //| #ifdef USE_IOVEC_IMPL
    //| static inline int
    //| evbuffer_write_iovec(struct evbuffer *buffer, evutil_socket_t fd,
    //|     ev_ssize_t howmuch)
    //| {
    //| 	IOV_TYPE iov[NUM_WRITE_IOVEC];
    //| 	struct evbuffer_chain *chain = buffer->first;
    //| 	int n, i = 0;
    //|
    //| 	if (howmuch < 0)
    //| 		return -1;
    //|
    //| 	ASSERT_EVBUFFER_LOCKED(buffer);
    //| 	/* XXX make this top out at some maximal data length?  if the
    //| 	 * buffer has (say) 1MB in it, split over 128 chains, there's
    //| 	 * no way it all gets written in one go. */
    //| 	while (chain != NULL && i < NUM_WRITE_IOVEC && howmuch) {
    //| #ifdef USE_SENDFILE
    //| 		/* we cannot write the file info via writev */
    //| 		if (chain->flags & EVBUFFER_SENDFILE)
    //| 			break;
    //| #endif
    //| 		iov[i].IOV_PTR_FIELD = (void *) (chain->buffer + chain->misalign);
    //| 		if ((size_t)howmuch >= chain->off) {
    //| 			/* XXXcould be problematic when windows supports mmap*/
    //| 			iov[i++].IOV_LEN_FIELD = (IOV_LEN_TYPE)chain->off;
    //| 			howmuch -= chain->off;
    //| 		} else {
    //| 			/* XXXcould be problematic when windows supports mmap*/
    //| 			iov[i++].IOV_LEN_FIELD = (IOV_LEN_TYPE)howmuch;
    //| 			break;
    //| 		}
    //| 		chain = chain->next;
    //| 	}
    //| 	if (! i)
    //| 		return 0;
    //|
    //| #ifdef _WIN32
    //| 	{
    //| 		DWORD bytesSent;
    //| 		if (WSASend(fd, iov, i, &bytesSent, 0, NULL, NULL))
    //| 			n = -1;
    //| 		else
    //| 			n = bytesSent;
    //| 	}
    //| #else
    //| 	n = writev(fd, iov, i);
    //| #endif
    //| 	return (n);
    //| }
    //| #endif
    //|
    //| #ifdef USE_SENDFILE
    //| static inline int
    //| evbuffer_write_sendfile(struct evbuffer *buffer, evutil_socket_t dest_fd,
    //|     ev_ssize_t howmuch)
    //| {
    //| 	struct evbuffer_chain *chain = buffer->first;
    //| 	struct evbuffer_chain_file_segment *info =
    //| 	    EVBUFFER_CHAIN_EXTRA(struct evbuffer_chain_file_segment,
    //| 		chain);
    //| 	const int source_fd = info->segment->fd;
    //| #if defined(SENDFILE_IS_MACOSX) || defined(SENDFILE_IS_FREEBSD)
    //| 	int res;
    //| 	ev_off_t len = chain->off;
    //| #elif defined(SENDFILE_IS_LINUX) || defined(SENDFILE_IS_SOLARIS)
    //| 	ev_ssize_t res;
    //| 	off_t offset = chain->misalign;
    //| #endif
    //|
    //| 	ASSERT_EVBUFFER_LOCKED(buffer);
    //|
    //| #if defined(SENDFILE_IS_MACOSX)
    //| 	res = sendfile(source_fd, dest_fd, chain->misalign, &len, NULL, 0);
    //| 	if (res == -1 && !EVUTIL_ERR_RW_RETRIABLE(errno))
    //| 		return (-1);
    //|
    //| 	return (len);
    //| #elif defined(SENDFILE_IS_FREEBSD)
    //| 	res = sendfile(source_fd, dest_fd, chain->misalign, chain->off, NULL, &len, 0);
    //| 	if (res == -1 && !EVUTIL_ERR_RW_RETRIABLE(errno))
    //| 		return (-1);
    //|
    //| 	return (len);
    //| #elif defined(SENDFILE_IS_LINUX)
    //| 	/* TODO(niels): implement splice */
    //| 	res = sendfile(dest_fd, source_fd, &offset, chain->off);
    //| 	if (res == -1 && EVUTIL_ERR_RW_RETRIABLE(errno)) {
    //| 		/* if this is EAGAIN or EINTR return 0; otherwise, -1 */
    //| 		return (0);
    //| 	}
    //| 	return (res);
    //| #elif defined(SENDFILE_IS_SOLARIS)
    //| 	{
    //| 		const off_t offset_orig = offset;
    //| 		res = sendfile(dest_fd, source_fd, &offset, chain->off);
    //| 		if (res == -1 && EVUTIL_ERR_RW_RETRIABLE(errno)) {
    //| 			if (offset - offset_orig)
    //| 				return offset - offset_orig;
    //| 			/* if this is EAGAIN or EINTR and no bytes were
    //| 			 * written, return 0 */
    //| 			return (0);
    //| 		}
    //| 		return (res);
    //| 	}
    //| #endif
    //| }
    //| #endif
    //|
    //| int
    //| evbuffer_write_atmost(struct evbuffer *buffer, evutil_socket_t fd,
    //|     ev_ssize_t howmuch)
    //| {
    //| 	int n = -1;
    //|
    //| 	EVBUFFER_LOCK(buffer);
    //|
    //| 	if (buffer->freeze_start) {
    //| 		goto done;
    //| 	}
    //|
    //| 	if (howmuch < 0 || (size_t)howmuch > buffer->total_len)
    //| 		howmuch = buffer->total_len;
    //|
    //| 	if (howmuch > 0) {
    //| #ifdef USE_SENDFILE
    //| 		struct evbuffer_chain *chain = buffer->first;
    //| 		if (chain != NULL && (chain->flags & EVBUFFER_SENDFILE))
    //| 			n = evbuffer_write_sendfile(buffer, fd, howmuch);
    //| 		else {
    //| #endif
    //| #ifdef USE_IOVEC_IMPL
    //| 		n = evbuffer_write_iovec(buffer, fd, howmuch);
    //| #elif defined(_WIN32)
    //| 		/* XXX(nickm) Don't disable this code until we know if
    //| 		 * the WSARecv code above works. */
    //| 		void *p = evbuffer_pullup(buffer, howmuch);
    //| 		EVUTIL_ASSERT(p || !howmuch);
    //| 		n = send(fd, p, howmuch, 0);
    //| #else
    //| 		void *p = evbuffer_pullup(buffer, howmuch);
    //| 		EVUTIL_ASSERT(p || !howmuch);
    //| 		n = write(fd, p, howmuch);
    //| #endif
    //| #ifdef USE_SENDFILE
    //| 		}
    //| #endif
    //| 	}
    //|
    //| 	if (n > 0)
    //| 		evbuffer_drain(buffer, n);
    //|
    //| done:
    //| 	EVBUFFER_UNLOCK(buffer);
    //| 	return (n);
    //| }
    //|
    //| int
    //| evbuffer_write(struct evbuffer *buffer, evutil_socket_t fd)
    //| {
    //| 	return evbuffer_write_atmost(buffer, fd, -1);
    //| }
    //|
    //| unsigned char *
    //| evbuffer_find(struct evbuffer *buffer, const unsigned char *what, size_t len)
    //| {
    //| 	unsigned char *search;
    //| 	struct evbuffer_ptr ptr;
    //|
    //| 	EVBUFFER_LOCK(buffer);
    //|
    //| 	ptr = evbuffer_search(buffer, (const char *)what, len, NULL);
    //| 	if (ptr.pos < 0) {
    //| 		search = NULL;
    //| 	} else {
    //| 		search = evbuffer_pullup(buffer, ptr.pos + len);
    //| 		if (search)
    //| 			search += ptr.pos;
    //| 	}
    //| 	EVBUFFER_UNLOCK(buffer);
    //| 	return search;
    //| }
    //|
    //| /* Subract <b>howfar</b> from the position of <b>pos</b> within
    //|  * <b>buf</b>. Returns 0 on success, -1 on failure.
    //|  *
    //|  * This isn't exposed yet, because of potential inefficiency issues.
    //|  * Maybe it should be. */
    //| static int
    //| evbuffer_ptr_subtract(struct evbuffer *buf, struct evbuffer_ptr *pos,
    //|     size_t howfar)
    //| {
    //| 	if (pos->pos < 0)
    //| 		return -1;
    //| 	if (howfar > (size_t)pos->pos)
    //| 		return -1;
    //| 	if (pos->internal_.chain && howfar <= pos->internal_.pos_in_chain) {
    //| 		pos->internal_.pos_in_chain -= howfar;
    //| 		pos->pos -= howfar;
    //| 		return 0;
    //| 	} else {
    //| 		const size_t newpos = pos->pos - howfar;
    //| 		/* Here's the inefficient part: it walks over the
    //| 		 * chains until we hit newpos. */
    //| 		return evbuffer_ptr_set(buf, pos, newpos, EVBUFFER_PTR_SET);
    //| 	}
    //| }
    //|
    //| int
    //| evbuffer_ptr_set(struct evbuffer *buf, struct evbuffer_ptr *pos,
    //|     size_t position, enum evbuffer_ptr_how how)
    //| {
    //| 	size_t left = position;
    //| 	struct evbuffer_chain *chain = NULL;
    //| 	int result = 0;
    //|
    //| 	EVBUFFER_LOCK(buf);
    //|
    //| 	switch (how) {
    //| 	case EVBUFFER_PTR_SET:
    //| 		chain = buf->first;
    //| 		pos->pos = position;
    //| 		position = 0;
    //| 		break;
    //| 	case EVBUFFER_PTR_ADD:
    //| 		/* this avoids iterating over all previous chains if
    //| 		   we just want to advance the position */
    //| 		if (pos->pos < 0 || EV_SIZE_MAX - position < (size_t)pos->pos) {
    //| 			EVBUFFER_UNLOCK(buf);
    //| 			return -1;
    //| 		}
    //| 		chain = pos->internal_.chain;
    //| 		pos->pos += position;
    //| 		position = pos->internal_.pos_in_chain;
    //| 		break;
    //| 	}
    //|
    //| 	EVUTIL_ASSERT(EV_SIZE_MAX - left >= position);
    //| 	while (chain && position + left >= chain->off) {
    //| 		left -= chain->off - position;
    //| 		chain = chain->next;
    //| 		position = 0;
    //| 	}
    //| 	if (chain) {
    //| 		pos->internal_.chain = chain;
    //| 		pos->internal_.pos_in_chain = position + left;
    //| 	} else if (left == 0) {
    //| 		/* The first byte in the (nonexistent) chain after the last chain */
    //| 		pos->internal_.chain = NULL;
    //| 		pos->internal_.pos_in_chain = 0;
    //| 	} else {
    //| 		PTR_NOT_FOUND(pos);
    //| 		result = -1;
    //| 	}
    //|
    //| 	EVBUFFER_UNLOCK(buf);
    //|
    //| 	return result;
    //| }
    //|
    //| /**
    //|    Compare the bytes in buf at position pos to the len bytes in mem.  Return
    //|    less than 0, 0, or greater than 0 as memcmp.
    //|  */
    //| static int
    //| evbuffer_ptr_memcmp(const struct evbuffer *buf, const struct evbuffer_ptr *pos,
    //|     const char *mem, size_t len)
    //| {
    //| 	struct evbuffer_chain *chain;
    //| 	size_t position;
    //| 	int r;
    //|
    //| 	ASSERT_EVBUFFER_LOCKED(buf);
    //|
    //| 	if (pos->pos < 0 ||
    //| 	    EV_SIZE_MAX - len < (size_t)pos->pos ||
    //| 	    pos->pos + len > buf->total_len)
    //| 		return -1;
    //|
    //| 	chain = pos->internal_.chain;
    //| 	position = pos->internal_.pos_in_chain;
    //| 	while (len && chain) {
    //| 		size_t n_comparable;
    //| 		if (len + position > chain->off)
    //| 			n_comparable = chain->off - position;
    //| 		else
    //| 			n_comparable = len;
    //| 		r = memcmp(chain->buffer + chain->misalign + position, mem,
    //| 		    n_comparable);
    //| 		if (r)
    //| 			return r;
    //| 		mem += n_comparable;
    //| 		len -= n_comparable;
    //| 		position = 0;
    //| 		chain = chain->next;
    //| 	}
    //|
    //| 	return 0;
    //| }
    //|
    //| struct evbuffer_ptr
    //| evbuffer_search(struct evbuffer *buffer, const char *what, size_t len, const struct evbuffer_ptr *start)
    //| {
    //| 	return evbuffer_search_range(buffer, what, len, start, NULL);
    //| }
    //|
    //| struct evbuffer_ptr
    //| evbuffer_search_range(struct evbuffer *buffer, const char *what, size_t len, const struct evbuffer_ptr *start, const struct evbuffer_ptr *end)
    //| {
    //| 	struct evbuffer_ptr pos;
    //| 	struct evbuffer_chain *chain, *last_chain = NULL;
    //| 	const unsigned char *p;
    //| 	char first;
    //|
    //| 	EVBUFFER_LOCK(buffer);
    //|
    //| 	if (start) {
    //| 		memcpy(&pos, start, sizeof(pos));
    //| 		chain = pos.internal_.chain;
    //| 	} else {
    //| 		pos.pos = 0;
    //| 		chain = pos.internal_.chain = buffer->first;
    //| 		pos.internal_.pos_in_chain = 0;
    //| 	}
    //|
    //| 	if (end)
    //| 		last_chain = end->internal_.chain;
    //|
    //| 	if (!len || len > EV_SSIZE_MAX)
    //| 		goto done;
    //|
    //| 	first = what[0];
    //|
    //| 	while (chain) {
    //| 		const unsigned char *start_at =
    //| 		    chain->buffer + chain->misalign +
    //| 		    pos.internal_.pos_in_chain;
    //| 		p = memchr(start_at, first,
    //| 		    chain->off - pos.internal_.pos_in_chain);
    //| 		if (p) {
    //| 			pos.pos += p - start_at;
    //| 			pos.internal_.pos_in_chain += p - start_at;
    //| 			if (!evbuffer_ptr_memcmp(buffer, &pos, what, len)) {
    //| 				if (end && pos.pos + (ev_ssize_t)len > end->pos)
    //| 					goto not_found;
    //| 				else
    //| 					goto done;
    //| 			}
    //| 			++pos.pos;
    //| 			++pos.internal_.pos_in_chain;
    //| 			if (pos.internal_.pos_in_chain == chain->off) {
    //| 				chain = pos.internal_.chain = chain->next;
    //| 				pos.internal_.pos_in_chain = 0;
    //| 			}
    //| 		} else {
    //| 			if (chain == last_chain)
    //| 				goto not_found;
    //| 			pos.pos += chain->off - pos.internal_.pos_in_chain;
    //| 			chain = pos.internal_.chain = chain->next;
    //| 			pos.internal_.pos_in_chain = 0;
    //| 		}
    //| 	}
    //|
    //| not_found:
    //| 	PTR_NOT_FOUND(&pos);
    //| done:
    //| 	EVBUFFER_UNLOCK(buffer);
    //| 	return pos;
    //| }
    //|
    //| int
    //| evbuffer_peek(struct evbuffer *buffer, ev_ssize_t len,
    //|     struct evbuffer_ptr *start_at,
    //|     struct evbuffer_iovec *vec, int n_vec)
    //| {
    //| 	struct evbuffer_chain *chain;
    //| 	int idx = 0;
    //| 	ev_ssize_t len_so_far = 0;
    //|
    //| 	/* Avoid locking in trivial edge cases */
    //| 	if (start_at && start_at->internal_.chain == NULL)
    //| 		return 0;
    //|
    //| 	EVBUFFER_LOCK(buffer);
    //|
    //| 	if (start_at) {
    //| 		chain = start_at->internal_.chain;
    //| 		len_so_far = chain->off
    //| 		    - start_at->internal_.pos_in_chain;
    //| 		idx = 1;
    //| 		if (n_vec > 0) {
    //| 			vec[0].iov_base = (void *)(chain->buffer + chain->misalign
    //| 			    + start_at->internal_.pos_in_chain);
    //| 			vec[0].iov_len = len_so_far;
    //| 		}
    //| 		chain = chain->next;
    //| 	} else {
    //| 		chain = buffer->first;
    //| 	}
    //|
    //| 	if (n_vec == 0 && len < 0) {
    //| 		/* If no vectors are provided and they asked for "everything",
    //| 		 * pretend they asked for the actual available amount. */
    //| 		len = buffer->total_len;
    //| 		if (start_at) {
    //| 			len -= start_at->pos;
    //| 		}
    //| 	}
    //|
    //| 	while (chain) {
    //| 		if (len >= 0 && len_so_far >= len)
    //| 			break;
    //| 		if (idx<n_vec) {
    //| 			vec[idx].iov_base = (void *)(chain->buffer + chain->misalign);
    //| 			vec[idx].iov_len = chain->off;
    //| 		} else if (len<0) {
    //| 			break;
    //| 		}
    //| 		++idx;
    //| 		len_so_far += chain->off;
    //| 		chain = chain->next;
    //| 	}
    //|
    //| 	EVBUFFER_UNLOCK(buffer);
    //|
    //| 	return idx;
    //| }
    //|
    //|
    //| int
    //| evbuffer_add_vprintf(struct evbuffer *buf, const char *fmt, va_list ap)
    //| {
    //| 	char *buffer;
    //| 	size_t space;
    //| 	int sz, result = -1;
    //| 	va_list aq;
    //| 	struct evbuffer_chain *chain;
    //|
    //|
    //| 	EVBUFFER_LOCK(buf);
    //|
    //| 	if (buf->freeze_end) {
    //| 		goto done;
    //| 	}
    //|
    //| 	/* make sure that at least some space is available */
    //| 	if ((chain = evbuffer_expand_singlechain(buf, 64)) == NULL)
    //| 		goto done;
    //|
    //| 	for (;;) {
    //| #if 0
    //| 		size_t used = chain->misalign + chain->off;
    //| 		buffer = (char *)chain->buffer + chain->misalign + chain->off;
    //| 		EVUTIL_ASSERT(chain->buffer_len >= used);
    //| 		space = chain->buffer_len - used;
    //| #endif
    //| 		buffer = (char*) CHAIN_SPACE_PTR(chain);
    //| 		space = (size_t) CHAIN_SPACE_LEN(chain);
    //|
    //| #ifndef va_copy
    //| #define	va_copy(dst, src)	memcpy(&(dst), &(src), sizeof(va_list))
    //| #endif
    //| 		va_copy(aq, ap);
    //|
    //| 		sz = evutil_vsnprintf(buffer, space, fmt, aq);
    //|
    //| 		va_end(aq);
    //|
    //| 		if (sz < 0)
    //| 			goto done;
    //| 		if (INT_MAX >= EVBUFFER_CHAIN_MAX &&
    //| 		    (size_t)sz >= EVBUFFER_CHAIN_MAX)
    //| 			goto done;
    //| 		if ((size_t)sz < space) {
    //| 			chain->off += sz;
    //| 			buf->total_len += sz;
    //| 			buf->n_add_for_cb += sz;
    //|
    //| 			advance_last_with_data(buf);
    //| 			evbuffer_invoke_callbacks_(buf);
    //| 			result = sz;
    //| 			goto done;
    //| 		}
    //| 		if ((chain = evbuffer_expand_singlechain(buf, sz + 1)) == NULL)
    //| 			goto done;
    //| 	}
    //| 	/* NOTREACHED */
    //|
    //| done:
    //| 	EVBUFFER_UNLOCK(buf);
    //| 	return result;
    //| }
    //|
    //| int
    //| evbuffer_add_printf(struct evbuffer *buf, const char *fmt, ...)
    //| {
    //| 	int res = -1;
    //| 	va_list ap;
    //|
    //| 	va_start(ap, fmt);
    //| 	res = evbuffer_add_vprintf(buf, fmt, ap);
    //| 	va_end(ap);
    //|
    //| 	return (res);
    //| }
    //|
    //| int
    //| evbuffer_add_reference(struct evbuffer *outbuf,
    //|     const void *data, size_t datlen,
    //|     evbuffer_ref_cleanup_cb cleanupfn, void *extra)
    //| {
    //| 	struct evbuffer_chain *chain;
    //| 	struct evbuffer_chain_reference *info;
    //| 	int result = -1;
    //|
    //| 	chain = evbuffer_chain_new(sizeof(struct evbuffer_chain_reference));
    //| 	if (!chain)
    //| 		return (-1);
    //| 	chain->flags |= EVBUFFER_REFERENCE | EVBUFFER_IMMUTABLE;
    //| 	chain->buffer = (unsigned char *)data;
    //| 	chain->buffer_len = datlen;
    //| 	chain->off = datlen;
    //|
    //| 	info = EVBUFFER_CHAIN_EXTRA(struct evbuffer_chain_reference, chain);
    //| 	info->cleanupfn = cleanupfn;
    //| 	info->extra = extra;
    //|
    //| 	EVBUFFER_LOCK(outbuf);
    //| 	if (outbuf->freeze_end) {
    //| 		/* don't call chain_free; we do not want to actually invoke
    //| 		 * the cleanup function */
    //| 		mm_free(chain);
    //| 		goto done;
    //| 	}
    //| 	evbuffer_chain_insert(outbuf, chain);
    //| 	outbuf->n_add_for_cb += datlen;
    //|
    //| 	evbuffer_invoke_callbacks_(outbuf);
    //|
    //| 	result = 0;
    //| done:
    //| 	EVBUFFER_UNLOCK(outbuf);
    //|
    //| 	return result;
    //| }
    //|
    //| /* TODO(niels): we may want to add to automagically convert to mmap, in
    //|  * case evbuffer_remove() or evbuffer_pullup() are being used.
    //|  */
    //| struct evbuffer_file_segment *
    //| evbuffer_file_segment_new(
    //| 	int fd, ev_off_t offset, ev_off_t length, unsigned flags)
    //| {
    //| 	struct evbuffer_file_segment *seg =
    //| 	    mm_calloc(sizeof(struct evbuffer_file_segment), 1);
    //| 	if (!seg)
    //| 		return NULL;
    //| 	seg->refcnt = 1;
    //| 	seg->fd = fd;
    //| 	seg->flags = flags;
    //| 	seg->file_offset = offset;
    //| 	seg->cleanup_cb = NULL;
    //| 	seg->cleanup_cb_arg = NULL;
    //| #ifdef _WIN32
    //| #ifndef lseek
    //| #define lseek _lseeki64
    //| #endif
    //| #ifndef fstat
    //| #define fstat _fstat
    //| #endif
    //| #ifndef stat
    //| #define stat _stat
    //| #endif
    //| #endif
    //| 	if (length == -1) {
    //| 		struct stat st;
    //| 		if (fstat(fd, &st) < 0)
    //| 			goto err;
    //| 		length = st.st_size;
    //| 	}
    //| 	seg->length = length;
    //|
    //| 	if (offset < 0 || length < 0 ||
    //| 	    ((ev_uint64_t)length > EVBUFFER_CHAIN_MAX) ||
    //| 	    (ev_uint64_t)offset > (ev_uint64_t)(EVBUFFER_CHAIN_MAX - length))
    //| 		goto err;
    //|
    //| #if defined(USE_SENDFILE)
    //| 	if (!(flags & EVBUF_FS_DISABLE_SENDFILE)) {
    //| 		seg->can_sendfile = 1;
    //| 		goto done;
    //| 	}
    //| #endif
    //|
    //| 	if (evbuffer_file_segment_materialize(seg)<0)
    //| 		goto err;
    //|
    //| #if defined(USE_SENDFILE)
    //| done:
    //| #endif
    //| 	if (!(flags & EVBUF_FS_DISABLE_LOCKING)) {
    //| 		EVTHREAD_ALLOC_LOCK(seg->lock, 0);
    //| 	}
    //| 	return seg;
    //| err:
    //| 	mm_free(seg);
    //| 	return NULL;
    //| }
    //|
    //| #ifdef EVENT__HAVE_MMAP
    //| static long
    //| get_page_size(void)
    //| {
    //| #ifdef SC_PAGE_SIZE
    //| 	return sysconf(SC_PAGE_SIZE);
    //| #elif defined(_SC_PAGE_SIZE)
    //| 	return sysconf(_SC_PAGE_SIZE);
    //| #else
    //| 	return 1;
    //| #endif
    //| }
    //| #endif
    //|
    //| /* DOCDOC */
    //| /* Requires lock */
    //| static int
    //| evbuffer_file_segment_materialize(struct evbuffer_file_segment *seg)
    //| {
    //| 	const unsigned flags = seg->flags;
    //| 	const int fd = seg->fd;
    //| 	const ev_off_t length = seg->length;
    //| 	const ev_off_t offset = seg->file_offset;
    //|
    //| 	if (seg->contents)
    //| 		return 0; /* already materialized */
    //|
    //| #if defined(EVENT__HAVE_MMAP)
    //| 	if (!(flags & EVBUF_FS_DISABLE_MMAP)) {
    //| 		off_t offset_rounded = 0, offset_leftover = 0;
    //| 		void *mapped;
    //| 		if (offset) {
    //| 			/* mmap implementations don't generally like us
    //| 			 * to have an offset that isn't a round  */
    //| 			long page_size = get_page_size();
    //| 			if (page_size == -1)
    //| 				goto err;
    //| 			offset_leftover = offset % page_size;
    //| 			offset_rounded = offset - offset_leftover;
    //| 		}
    //| 		mapped = mmap(NULL, length + offset_leftover,
    //| 		    PROT_READ,
    //| #ifdef MAP_NOCACHE
    //| 		    MAP_NOCACHE | /* ??? */
    //| #endif
    //| #ifdef MAP_FILE
    //| 		    MAP_FILE |
    //| #endif
    //| 		    MAP_PRIVATE,
    //| 		    fd, offset_rounded);
    //| 		if (mapped == MAP_FAILED) {
    //| 			event_warn("%s: mmap(%d, %d, %zu) failed",
    //| 			    __func__, fd, 0, (size_t)(offset + length));
    //| 		} else {
    //| 			seg->mapping = mapped;
    //| 			seg->contents = (char*)mapped+offset_leftover;
    //| 			seg->mmap_offset = 0;
    //| 			seg->is_mapping = 1;
    //| 			goto done;
    //| 		}
    //| 	}
    //| #endif
    //| #ifdef _WIN32
    //| 	if (!(flags & EVBUF_FS_DISABLE_MMAP)) {
    //| 		intptr_t h = _get_osfhandle(fd);
    //| 		HANDLE m;
    //| 		ev_uint64_t total_size = length+offset;
    //| 		if ((HANDLE)h == INVALID_HANDLE_VALUE)
    //| 			goto err;
    //| 		m = CreateFileMapping((HANDLE)h, NULL, PAGE_READONLY,
    //| 		    (total_size >> 32), total_size & 0xfffffffful,
    //| 		    NULL);
    //| 		if (m != INVALID_HANDLE_VALUE) { /* Does h leak? */
    //| 			seg->mapping_handle = m;
    //| 			seg->mmap_offset = offset;
    //| 			seg->is_mapping = 1;
    //| 			goto done;
    //| 		}
    //| 	}
    //| #endif
    //| 	{
    //| 		ev_off_t start_pos = lseek(fd, 0, SEEK_CUR), pos;
    //| 		ev_off_t read_so_far = 0;
    //| 		char *mem;
    //| 		int e;
    //| 		ev_ssize_t n = 0;
    //| 		if (!(mem = mm_malloc(length)))
    //| 			goto err;
    //| 		if (start_pos < 0) {
    //| 			mm_free(mem);
    //| 			goto err;
    //| 		}
    //| 		if (lseek(fd, offset, SEEK_SET) < 0) {
    //| 			mm_free(mem);
    //| 			goto err;
    //| 		}
    //| 		while (read_so_far < length) {
    //| 			n = read(fd, mem+read_so_far, length-read_so_far);
    //| 			if (n <= 0)
    //| 				break;
    //| 			read_so_far += n;
    //| 		}
    //|
    //| 		e = errno;
    //| 		pos = lseek(fd, start_pos, SEEK_SET);
    //| 		if (n < 0 || (n == 0 && length > read_so_far)) {
    //| 			mm_free(mem);
    //| 			errno = e;
    //| 			goto err;
    //| 		} else if (pos < 0) {
    //| 			mm_free(mem);
    //| 			goto err;
    //| 		}
    //|
    //| 		seg->contents = mem;
    //| 	}
    //|
    //| done:
    //| 	return 0;
    //| err:
    //| 	return -1;
    //| }
    //|
    //| void evbuffer_file_segment_add_cleanup_cb(struct evbuffer_file_segment *seg,
    //| 	evbuffer_file_segment_cleanup_cb cb, void* arg)
    //| {
    //| 	EVUTIL_ASSERT(seg->refcnt > 0);
    //| 	seg->cleanup_cb = cb;
    //| 	seg->cleanup_cb_arg = arg;
    //| }
    //|
    //| void
    //| evbuffer_file_segment_free(struct evbuffer_file_segment *seg)
    //| {
    //| 	int refcnt;
    //| 	EVLOCK_LOCK(seg->lock, 0);
    //| 	refcnt = --seg->refcnt;
    //| 	EVLOCK_UNLOCK(seg->lock, 0);
    //| 	if (refcnt > 0)
    //| 		return;
    //| 	EVUTIL_ASSERT(refcnt == 0);
    //|
    //| 	if (seg->is_mapping) {
    //| #ifdef _WIN32
    //| 		CloseHandle(seg->mapping_handle);
    //| #elif defined (EVENT__HAVE_MMAP)
    //| 		off_t offset_leftover;
    //| 		offset_leftover = seg->file_offset % get_page_size();
    //| 		if (munmap(seg->mapping, seg->length + offset_leftover) == -1)
    //| 			event_warn("%s: munmap failed", __func__);
    //| #endif
    //| 	} else if (seg->contents) {
    //| 		mm_free(seg->contents);
    //| 	}
    //|
    //| 	if ((seg->flags & EVBUF_FS_CLOSE_ON_FREE) && seg->fd >= 0) {
    //| 		close(seg->fd);
    //| 	}
    //|
    //| 	if (seg->cleanup_cb) {
    //| 		(*seg->cleanup_cb)((struct evbuffer_file_segment const*)seg,
    //| 		    seg->flags, seg->cleanup_cb_arg);
    //| 		seg->cleanup_cb = NULL;
    //| 		seg->cleanup_cb_arg = NULL;
    //| 	}
    //|
    //| 	EVTHREAD_FREE_LOCK(seg->lock, 0);
    //| 	mm_free(seg);
    //| }
    //|
    //| int
    //| evbuffer_add_file_segment(struct evbuffer *buf,
    //|     struct evbuffer_file_segment *seg, ev_off_t offset, ev_off_t length)
    //| {
    //| 	struct evbuffer_chain *chain;
    //| 	struct evbuffer_chain_file_segment *extra;
    //| 	int can_use_sendfile = 0;
    //|
    //| 	EVBUFFER_LOCK(buf);
    //| 	EVLOCK_LOCK(seg->lock, 0);
    //| 	if (buf->flags & EVBUFFER_FLAG_DRAINS_TO_FD) {
    //| 		can_use_sendfile = 1;
    //| 	} else {
    //| 		if (!seg->contents) {
    //| 			if (evbuffer_file_segment_materialize(seg)<0) {
    //| 				EVLOCK_UNLOCK(seg->lock, 0);
    //| 				EVBUFFER_UNLOCK(buf);
    //| 				return -1;
    //| 			}
    //| 		}
    //| 	}
    //| 	EVLOCK_UNLOCK(seg->lock, 0);
    //|
    //| 	if (buf->freeze_end)
    //| 		goto err;
    //|
    //| 	if (length < 0) {
    //| 		if (offset > seg->length)
    //| 			goto err;
    //| 		length = seg->length - offset;
    //| 	}
    //|
    //| 	/* Can we actually add this? */
    //| 	if (offset+length > seg->length)
    //| 		goto err;
    //|
    //| 	chain = evbuffer_chain_new(sizeof(struct evbuffer_chain_file_segment));
    //| 	if (!chain)
    //| 		goto err;
    //| 	extra = EVBUFFER_CHAIN_EXTRA(struct evbuffer_chain_file_segment, chain);
    //|
    //| 	chain->flags |= EVBUFFER_IMMUTABLE|EVBUFFER_FILESEGMENT;
    //| 	if (can_use_sendfile && seg->can_sendfile) {
    //| 		chain->flags |= EVBUFFER_SENDFILE;
    //| 		chain->misalign = seg->file_offset + offset;
    //| 		chain->off = length;
    //| 		chain->buffer_len = chain->misalign + length;
    //| 	} else if (seg->is_mapping) {
    //| #ifdef _WIN32
    //| 		ev_uint64_t total_offset = seg->mmap_offset+offset;
    //| 		ev_uint64_t offset_rounded=0, offset_remaining=0;
    //| 		LPVOID data;
    //| 		if (total_offset) {
    //| 			SYSTEM_INFO si;
    //| 			memset(&si, 0, sizeof(si)); /* cargo cult */
    //| 			GetSystemInfo(&si);
    //| 			offset_remaining = total_offset % si.dwAllocationGranularity;
    //| 			offset_rounded = total_offset - offset_remaining;
    //| 		}
    //| 		data = MapViewOfFile(
    //| 			seg->mapping_handle,
    //| 			FILE_MAP_READ,
    //| 			offset_rounded >> 32,
    //| 			offset_rounded & 0xfffffffful,
    //| 			length + offset_remaining);
    //| 		if (data == NULL) {
    //| 			mm_free(chain);
    //| 			goto err;
    //| 		}
    //| 		chain->buffer = (unsigned char*) data;
    //| 		chain->buffer_len = length+offset_remaining;
    //| 		chain->misalign = offset_remaining;
    //| 		chain->off = length;
    //| #else
    //| 		chain->buffer = (unsigned char*)(seg->contents + offset);
    //| 		chain->buffer_len = length;
    //| 		chain->off = length;
    //| #endif
    //| 	} else {
    //| 		chain->buffer = (unsigned char*)(seg->contents + offset);
    //| 		chain->buffer_len = length;
    //| 		chain->off = length;
    //| 	}
    //|
    //| 	EVLOCK_LOCK(seg->lock, 0);
    //| 	++seg->refcnt;
    //| 	EVLOCK_UNLOCK(seg->lock, 0);
    //| 	extra->segment = seg;
    //| 	buf->n_add_for_cb += length;
    //| 	evbuffer_chain_insert(buf, chain);
    //|
    //| 	evbuffer_invoke_callbacks_(buf);
    //|
    //| 	EVBUFFER_UNLOCK(buf);
    //|
    //| 	return 0;
    //| err:
    //| 	EVBUFFER_UNLOCK(buf);
    //| 	evbuffer_file_segment_free(seg); /* Lowers the refcount */
    //| 	return -1;
    //| }
    //|
    //| int
    //| evbuffer_add_file(struct evbuffer *buf, int fd, ev_off_t offset, ev_off_t length)
    //| {
    //| 	struct evbuffer_file_segment *seg;
    //| 	unsigned flags = EVBUF_FS_CLOSE_ON_FREE;
    //| 	int r;
    //|
    //| 	seg = evbuffer_file_segment_new(fd, offset, length, flags);
    //| 	if (!seg)
    //| 		return -1;
    //| 	r = evbuffer_add_file_segment(buf, seg, 0, length);
    //| 	if (r == 0)
    //| 		evbuffer_file_segment_free(seg);
    //| 	return r;
    //| }
    //|
    //| int
    //| evbuffer_setcb(struct evbuffer *buffer, evbuffer_cb cb, void *cbarg)
    //| {
    //| 	EVBUFFER_LOCK(buffer);
    //|
    //| 	if (!LIST_EMPTY(&buffer->callbacks))
    //| 		evbuffer_remove_all_callbacks(buffer);
    //|
    //| 	if (cb) {
    //| 		struct evbuffer_cb_entry *ent =
    //| 		    evbuffer_add_cb(buffer, NULL, cbarg);
    //| 		if (!ent) {
    //| 			EVBUFFER_UNLOCK(buffer);
    //| 			return -1;
    //| 		}
    //| 		ent->cb.cb_obsolete = cb;
    //| 		ent->flags |= EVBUFFER_CB_OBSOLETE;
    //| 	}
    //| 	EVBUFFER_UNLOCK(buffer);
    //| 	return 0;
    //| }
    //|
    //| struct evbuffer_cb_entry *
    //| evbuffer_add_cb(struct evbuffer *buffer, evbuffer_cb_func cb, void *cbarg)
    //| {
    //| 	struct evbuffer_cb_entry *e;
    //| 	if (! (e = mm_calloc(1, sizeof(struct evbuffer_cb_entry))))
    //| 		return NULL;
    //| 	EVBUFFER_LOCK(buffer);
    //| 	e->cb.cb_func = cb;
    //| 	e->cbarg = cbarg;
    //| 	e->flags = EVBUFFER_CB_ENABLED;
    //| 	LIST_INSERT_HEAD(&buffer->callbacks, e, next);
    //| 	EVBUFFER_UNLOCK(buffer);
    //| 	return e;
    //| }
    //|
    //| int
    //| evbuffer_remove_cb_entry(struct evbuffer *buffer,
    //| 			 struct evbuffer_cb_entry *ent)
    //| {
    //| 	EVBUFFER_LOCK(buffer);
    //| 	LIST_REMOVE(ent, next);
    //| 	EVBUFFER_UNLOCK(buffer);
    //| 	mm_free(ent);
    //| 	return 0;
    //| }
    //|
    //| int
    //| evbuffer_remove_cb(struct evbuffer *buffer, evbuffer_cb_func cb, void *cbarg)
    //| {
    //| 	struct evbuffer_cb_entry *cbent;
    //| 	int result = -1;
    //| 	EVBUFFER_LOCK(buffer);
    //| 	LIST_FOREACH(cbent, &buffer->callbacks, next) {
    //| 		if (cb == cbent->cb.cb_func && cbarg == cbent->cbarg) {
    //| 			result = evbuffer_remove_cb_entry(buffer, cbent);
    //| 			goto done;
    //| 		}
    //| 	}
    //| done:
    //| 	EVBUFFER_UNLOCK(buffer);
    //| 	return result;
    //| }
    //|
    //| int
    //| evbuffer_cb_set_flags(struct evbuffer *buffer,
    //| 		      struct evbuffer_cb_entry *cb, ev_uint32_t flags)
    //| {
    //| 	/* the user isn't allowed to mess with these. */
    //| 	flags &= ~EVBUFFER_CB_INTERNAL_FLAGS;
    //| 	EVBUFFER_LOCK(buffer);
    //| 	cb->flags |= flags;
    //| 	EVBUFFER_UNLOCK(buffer);
    //| 	return 0;
    //| }
    //|
    //| int
    //| evbuffer_cb_clear_flags(struct evbuffer *buffer,
    //| 		      struct evbuffer_cb_entry *cb, ev_uint32_t flags)
    //| {
    //| 	/* the user isn't allowed to mess with these. */
    //| 	flags &= ~EVBUFFER_CB_INTERNAL_FLAGS;
    //| 	EVBUFFER_LOCK(buffer);
    //| 	cb->flags &= ~flags;
    //| 	EVBUFFER_UNLOCK(buffer);
    //| 	return 0;
    //| }
    //|
    //| int
    //| evbuffer_freeze(struct evbuffer *buffer, int start)
    //| {
    //| 	EVBUFFER_LOCK(buffer);
    //| 	if (start)
    //| 		buffer->freeze_start = 1;
    //| 	else
    //| 		buffer->freeze_end = 1;
    //| 	EVBUFFER_UNLOCK(buffer);
    //| 	return 0;
    //| }
    //|
    //| int
    //| evbuffer_unfreeze(struct evbuffer *buffer, int start)
    //| {
    //| 	EVBUFFER_LOCK(buffer);
    //| 	if (start)
    //| 		buffer->freeze_start = 0;
    //| 	else
    //| 		buffer->freeze_end = 0;
    //| 	EVBUFFER_UNLOCK(buffer);
    //| 	return 0;
    //| }
    //|
    //| #if 0
    //| void
    //| evbuffer_cb_suspend(struct evbuffer *buffer, struct evbuffer_cb_entry *cb)
    //| {
    //| 	if (!(cb->flags & EVBUFFER_CB_SUSPENDED)) {
    //| 		cb->size_before_suspend = evbuffer_get_length(buffer);
    //| 		cb->flags |= EVBUFFER_CB_SUSPENDED;
    //| 	}
    //| }
    //|
    //| void
    //| evbuffer_cb_unsuspend(struct evbuffer *buffer, struct evbuffer_cb_entry *cb)
    //| {
    //| 	if ((cb->flags & EVBUFFER_CB_SUSPENDED)) {
    //| 		unsigned call = (cb->flags & EVBUFFER_CB_CALL_ON_UNSUSPEND);
    //| 		size_t sz = cb->size_before_suspend;
    //| 		cb->flags &= ~(EVBUFFER_CB_SUSPENDED|
    //| 			       EVBUFFER_CB_CALL_ON_UNSUSPEND);
    //| 		cb->size_before_suspend = 0;
    //| 		if (call && (cb->flags & EVBUFFER_CB_ENABLED)) {
    //| 			cb->cb(buffer, sz, evbuffer_get_length(buffer), cb->cbarg);
    //| 		}
    //| 	}
    //| }
    //| #endif
    //|
    //| int
    //| evbuffer_get_callbacks_(struct evbuffer *buffer, struct event_callback **cbs,
    //|     int max_cbs)
    //| {
    //| 	int r = 0;
    //| 	EVBUFFER_LOCK(buffer);
    //| 	if (buffer->deferred_cbs) {
    //| 		if (max_cbs < 1) {
    //| 			r = -1;
    //| 			goto done;
    //| 		}
    //| 		cbs[0] = &buffer->deferred;
    //| 		r = 1;
    //| 	}
    //| done:
    //| 	EVBUFFER_UNLOCK(buffer);
    //| 	return r;
    //| }
    Some(line)
}

// ---- http.c ----
//@ upstream: third-party/libevent/http.c
// enum evhttp_cmd_type (include/event2/http.h 492-502) and EVHTTP_REQ_UNKNOWN_ (http-internal.h 34)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Method {
    Get,
    Post,
    Head,
    Put,
    Delete,
    Options,
    Trace,
    Connect,
    Patch,
    Unknown,
}
impl Method {
    // the enum evhttp_cmd_type value (a bit), as evhttp_set_allowed_methods and evhttp_handle_request test it
    pub(crate) const fn bits(self) -> u32 {
        match self {
            Method::Get => 1 << 0,
            Method::Post => 1 << 1,
            Method::Head => 1 << 2,
            Method::Put => 1 << 3,
            Method::Delete => 1 << 4,
            Method::Options => 1 << 5,
            Method::Trace => 1 << 6,
            Method::Connect => 1 << 7,
            Method::Patch => 1 << 8,
            Method::Unknown => 1 << 15,
        }
    }
}
// the methods Transmission's server allows (rpc_server.rs: evhttp_set_allowed_methods(GET | POST | OPTIONS))
pub(crate) const RPC_ALLOWED_METHODS: u32 =
    Method::Get.bits() | Method::Post.bits() | Method::Options.bits();

// flags of struct evhttp_request (include/event2/http_struct.h 71-75)
pub(crate) const EVHTTP_REQ_OWN_CONNECTION: u32 = 0x0001;
pub(crate) const EVHTTP_PROXY_REQUEST: u32 = 0x0002;

// enum message_read_status (http-internal.h 21-27)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MessageReadStatus {
    AllDataRead,
    MoreDataExpected,
    DataCorrupted,
    RequestCanceled,
    DataTooLong,
}

// enum evhttp_request_error (include/event2/http.h 574-599)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EvhttpRequestError {
    Timeout,
    Eof,
    InvalidHeader,
    BufferError,
    RequestCancel,
    DataTooLong,
}

// enum evhttp_request_kind (http-internal.h)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EvhttpRequestKind {
    Request,
    Response,
}

// The reading states of enum evhttp_connection_state (http-internal.h) that the read path sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EvconState {
    ReadingFirstline,
    ReadingHeaders,
    ReadingBody,
    ReadingTrailer,
}

// What a read step leaves for the connection to do (the C calls it from inside the read path).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReadAction {
    // return: wait for more input in the state the step left
    More,
    // evhttp_connection_done(evcon): the request is complete (reading off); evhttp_handle_request runs next
    Done,
    // evhttp_connection_fail_(evcon, error)
    Fail(EvhttpRequestError),
    // evhttp_send_error(req, code, NULL)
    SendError(i32),
    // evhttp_request_free_auto(req) after REQUEST_CANCELED
    Canceled,
}

// The connection limits a server connection gets from struct evhttp (evhttp_new_object, http.c 3678-3679: the
// headers limit EV_SIZE_MAX, the body limit EV_SIZE_MAX); Transmission never changes them. The body limit goes through
// evhttp_set_max_body_size(ev_ssize_t), so EV_SIZE_MAX arrives as -1 and becomes EV_UINT64_MAX (http.c 3893-3898):
//> void
//> evhttp_set_max_body_size(struct evhttp* http, ev_ssize_t max_body_size)
// [no-equivalent: third-party/libevent/http.c 1-129: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| /*
//|  * Copyright (c) 2002-2007 Niels Provos <provos@citi.umich.edu>
//|  * Copyright (c) 2007-2012 Niels Provos and Nick Mathewson
//|  *
//|  * Redistribution and use in source and binary forms, with or without
//|  * modification, are permitted provided that the following conditions
//|  * are met:
//|  * 1. Redistributions of source code must retain the above copyright
//|  *    notice, this list of conditions and the following disclaimer.
//|  * 2. Redistributions in binary form must reproduce the above copyright
//|  *    notice, this list of conditions and the following disclaimer in the
//|  *    documentation and/or other materials provided with the distribution.
//|  * 3. The name of the author may not be used to endorse or promote products
//|  *    derived from this software without specific prior written permission.
//|  *
//|  * THIS SOFTWARE IS PROVIDED BY THE AUTHOR ``AS IS'' AND ANY EXPRESS OR
//|  * IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES
//|  * OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED.
//|  * IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY DIRECT, INDIRECT,
//|  * INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT
//|  * NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
//|  * DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
//|  * THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
//|  * (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
//|  * THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//|  */
//|
//| #include "event2/event-config.h"
//| #include "evconfig-private.h"
//|
//| #ifdef EVENT__HAVE_SYS_PARAM_H
//| #include <sys/param.h>
//| #endif
//| #ifdef EVENT__HAVE_SYS_TYPES_H
//| #include <sys/types.h>
//| #endif
//|
//| #ifdef HAVE_SYS_IOCCOM_H
//| #include <sys/ioccom.h>
//| #endif
//| #ifdef EVENT__HAVE_SYS_RESOURCE_H
//| #include <sys/resource.h>
//| #endif
//| #ifdef EVENT__HAVE_SYS_TIME_H
//| #include <sys/time.h>
//| #endif
//| #ifdef EVENT__HAVE_SYS_WAIT_H
//| #include <sys/wait.h>
//| #endif
//|
//| #ifndef _WIN32
//| #include <sys/socket.h>
//| #include <sys/stat.h>
//| #else /* _WIN32 */
//| #include <winsock2.h>
//| #include <ws2tcpip.h>
//| #endif /* _WIN32 */
//|
//| #ifdef EVENT__HAVE_SYS_UN_H
//| #include <sys/un.h>
//| #endif
//| #ifdef EVENT__HAVE_AFUNIX_H
//| #include <afunix.h>
//| #endif
//|
//| #include <sys/queue.h>
//|
//| #ifdef EVENT__HAVE_NETINET_IN_H
//| #include <netinet/in.h>
//| #endif
//| #ifdef EVENT__HAVE_ARPA_INET_H
//| #include <arpa/inet.h>
//| #endif
//| #ifdef EVENT__HAVE_NETDB_H
//| #include <netdb.h>
//| #endif
//|
//| #ifdef _WIN32
//| #include <winsock2.h>
//| #endif
//|
//| #include <errno.h>
//| #include <stdio.h>
//| #include <stdlib.h>
//| #include <string.h>
//| #ifndef _WIN32
//| #include <syslog.h>
//| #endif /* !_WIN32 */
//| #include <signal.h>
//| #ifdef EVENT__HAVE_UNISTD_H
//| #include <unistd.h>
//| #endif
//| #ifdef EVENT__HAVE_FCNTL_H
//| #include <fcntl.h>
//| #endif
//|
//| #undef timeout_pending
//| #undef timeout_initialized
//|
//| #include "strlcpy-internal.h"
//| #include "event2/http.h"
//| #include "event2/event.h"
//| #include "event2/buffer.h"
//| #include "event2/bufferevent.h"
//| #include "event2/http_struct.h"
//| #include "event2/http_compat.h"
//| #include "event2/util.h"
//| #include "event2/listener.h"
//| #include "log-internal.h"
//| #include "util-internal.h"
//| #include "http-internal.h"
//| #include "mm-internal.h"
//| #include "bufferevent-internal.h"
//|
//| #ifndef EVENT__HAVE_GETNAMEINFO
//| #define NI_MAXSERV 32
//| #define NI_MAXHOST 1025
//|
//| #ifndef NI_NUMERICHOST
//| #define NI_NUMERICHOST 1
//| #endif
//|
//| #ifndef NI_NUMERICSERV
//| #define NI_NUMERICSERV 2
//| #endif
//|
//| static int
//| fake_getnameinfo(const struct sockaddr *sa, size_t salen, char *host,
//| 	size_t hostlen, char *serv, size_t servlen, int flags)
//| {
//> 	if (max_body_size < 0)
//> 		http->default_max_body_size = EV_UINT64_MAX;
//> 	else
//> 		http->default_max_body_size = max_body_size;
// [no-equivalent: third-party/libevent/http.c 131-161: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| 	struct sockaddr_in *sin = (struct sockaddr_in *)sa;
//|
//| 	if (serv != NULL) {
//| 		char tmpserv[16];
//| 		evutil_snprintf(tmpserv, sizeof(tmpserv),
//| 		    "%d", ntohs(sin->sin_port));
//| 		if (strlcpy(serv, tmpserv, servlen) >= servlen)
//| 			return (-1);
//| 	}
//|
//| 	if (host != NULL) {
//| 		if (flags & NI_NUMERICHOST) {
//| 			if (strlcpy(host, inet_ntoa(sin->sin_addr),
//| 			    hostlen) >= hostlen)
//| 				return (-1);
//| 			else
//| 				return (0);
//| 		} else {
//| 			struct hostent *hp;
//| 			hp = gethostbyaddr((char *)&sin->sin_addr,
//| 			    sizeof(struct in_addr), AF_INET);
//| 			if (hp == NULL)
//| 				return (-2);
//|
//| 			if (strlcpy(host, hp->h_name, hostlen) >= hostlen)
//| 				return (-1);
//| 			else
//| 				return (0);
//| 		}
//| 	}
//| 	return (0);
//| }
// and the connection copies it into its ev_uint64_t max_body_size (http.c 4261).
pub(crate) const MAX_HEADERS_SIZE: usize = usize::MAX;
pub(crate) const MAX_BODY_SIZE: u64 = u64::MAX;
// http.c 3680: evhttp_set_default_content_type(http, "text/html; charset=ISO-8859-1")
pub(crate) const DEFAULT_CONTENT_TYPE: &[u8] = b"text/html; charset=ISO-8859-1";
pub(crate) const HTTP_NOTIMPLEMENTED: i32 = 501;
pub(crate) const HTTP_EXPECTATIONFAILED: i32 = 417;
pub(crate) const HTTP_BADREQUEST: i32 = 400;
pub(crate) const HTTP_ENTITYTOOLARGE: i32 = 413;
pub(crate) const HTTP_NOCONTENT: i32 = 204;
pub(crate) const HTTP_NOTMODIFIED: i32 = 304;

// struct evkeyvalq: the header list, in insertion order. Keys and values hold no NUL (mm_strdup copies C strings).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Evkeyvalq(pub(crate) Vec<(Vec<u8>, Vec<u8>)>);

// The fields of struct evhttp_request (http_struct.h) that the codec reads or writes.
#[derive(Debug, Clone)]
pub(crate) struct EvhttpRequest {
    pub(crate) flags: u32,
    pub(crate) input_headers: Evkeyvalq,
    pub(crate) output_headers: Evkeyvalq,
    pub(crate) kind: EvhttpRequestKind,
    // None is the 0 of a calloc'd request before the request line set it
    pub(crate) type_: Option<Method>,
    pub(crate) headers_size: usize,
    pub(crate) body_size: usize,
    pub(crate) uri: Option<Vec<u8>>,
    pub(crate) uri_elems: Option<EvhttpUri>,
    pub(crate) host_cache: Option<Vec<u8>>,
    pub(crate) major: i32,
    pub(crate) minor: i32,
    pub(crate) response_code: i32,
    pub(crate) response_code_line: Option<Vec<u8>>,
    pub(crate) input_buffer: Vec<u8>,
    pub(crate) ntoread: i64,
    pub(crate) chunked: bool,
    pub(crate) userdone: bool,
    pub(crate) output_buffer: Vec<u8>,
}

impl EvhttpRequest {
    // evhttp_request_new (http.c 3984-4029: calloc, kind EVHTTP_RESPONSE) as evhttp_associate_new_request_with_connection
    // makes it for a server connection (http.c 4290-4314: EVHTTP_REQ_OWN_CONNECTION, userdone 1, kind EVHTTP_REQUEST)
    pub(crate) fn new_incoming() -> Self {
        EvhttpRequest {
            flags: EVHTTP_REQ_OWN_CONNECTION,
            input_headers: Evkeyvalq::default(),
            output_headers: Evkeyvalq::default(),
            kind: EvhttpRequestKind::Request,
            type_: None,
            headers_size: 0,
            body_size: 0,
            uri: None,
            uri_elems: None,
            host_cache: None,
            major: 0,
            minor: 0,
            response_code: 0,
            response_code_line: None,
            input_buffer: Vec::new(),
            ntoread: 0,
            chunked: false,
            userdone: true,
            output_buffer: Vec::new(),
        }
    }
}

// [no-equivalent: third-party/libevent/http.c 163-165: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| #endif
//|
//| #define REQ_VERSION_BEFORE(req, major_v, minor_v)			\
//| 	((req)->major < (major_v) ||					\
//| 	    ((req)->major == (major_v) && (req)->minor < (minor_v)))
//|
//| #define REQ_VERSION_ATLEAST(req, major_v, minor_v)			\
//| 	((req)->major > (major_v) ||					\
//| 	    ((req)->major == (major_v) && (req)->minor >= (minor_v)))
fn REQ_VERSION_BEFORE(req: &EvhttpRequest, major_v: i32, minor_v: i32) -> bool {
    req.major < major_v || (req.major == major_v && req.minor < minor_v)
}
fn REQ_VERSION_ATLEAST(req: &EvhttpRequest, major_v: i32, minor_v: i32) -> bool {
    req.major > major_v || (req.major == major_v && req.minor >= minor_v)
}

// [no-equivalent: third-party/libevent/http.c 173-348: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| #ifndef MIN
//| #define MIN(a,b) (((a)<(b))?(a):(b))
//| #endif
//|
//| extern int debug;
//|
//| static evutil_socket_t create_bind_socket_nonblock(struct evutil_addrinfo *, int reuse);
//| static evutil_socket_t bind_socket(const char *, ev_uint16_t, int reuse);
//| static void name_from_addr(struct sockaddr *, ev_socklen_t, char **, char **);
//| static struct evhttp_uri *evhttp_uri_parse_authority(char *source_uri);
//| static int evhttp_associate_new_request_with_connection(
//| 	struct evhttp_connection *evcon);
//| static void evhttp_connection_start_detectclose(
//| 	struct evhttp_connection *evcon);
//| static void evhttp_connection_stop_detectclose(
//| 	struct evhttp_connection *evcon);
//| static void evhttp_request_dispatch(struct evhttp_connection* evcon);
//| static void evhttp_read_firstline(struct evhttp_connection *evcon,
//| 				  struct evhttp_request *req);
//| static void evhttp_read_header(struct evhttp_connection *evcon,
//|     struct evhttp_request *req);
//| static int evhttp_add_header_internal(struct evkeyvalq *headers,
//|     const char *key, const char *value);
//| static const char *evhttp_response_phrase_internal(int code);
//| static void evhttp_get_request(struct evhttp *, evutil_socket_t, struct sockaddr *, ev_socklen_t);
//| static void evhttp_write_buffer(struct evhttp_connection *,
//|     void (*)(struct evhttp_connection *, void *), void *);
//| static void evhttp_make_header(struct evhttp_connection *, struct evhttp_request *);
//|
//| /* callbacks for bufferevent */
//| static void evhttp_read_cb(struct bufferevent *, void *);
//| static void evhttp_write_cb(struct bufferevent *, void *);
//| static void evhttp_error_cb(struct bufferevent *bufev, short what, void *arg);
//| static int evhttp_find_vhost(struct evhttp *http, struct evhttp **outhttp,
//| 		  const char *hostname);
//|
//| #ifndef EVENT__HAVE_STRSEP
//| /* strsep replacement for platforms that lack it.  Only works if
//|  * del is one character long. */
//| static char *
//| strsep(char **s, const char *del)
//| {
//| 	char *d, *tok;
//| 	EVUTIL_ASSERT(strlen(del) == 1);
//| 	if (!s || !*s)
//| 		return NULL;
//| 	tok = *s;
//| 	d = strstr(tok, del);
//| 	if (d) {
//| 		*d = '\0';
//| 		*s = d + 1;
//| 	} else
//| 		*s = NULL;
//| 	return tok;
//| }
//| #endif
//|
//| static size_t
//| html_replace(const char ch, const char **escaped)
//| {
//| 	switch (ch) {
//| 	case '<':
//| 		*escaped = "&lt;";
//| 		return 4;
//| 	case '>':
//| 		*escaped = "&gt;";
//| 		return 4;
//| 	case '"':
//| 		*escaped = "&quot;";
//| 		return 6;
//| 	case '\'':
//| 		*escaped = "&#039;";
//| 		return 6;
//| 	case '&':
//| 		*escaped = "&amp;";
//| 		return 5;
//| 	default:
//| 		break;
//| 	}
//|
//| 	return 1;
//| }
//|
//| /*
//|  * Replaces <, >, ", ' and & with &lt;, &gt;, &quot;,
//|  * &#039; and &amp; correspondingly.
//|  *
//|  * The returned string needs to be freed by the caller.
//|  */
//|
//| char *
//| evhttp_htmlescape(const char *html)
//| {
//| 	size_t i;
//| 	size_t new_size = 0, old_size = 0;
//| 	char *escaped_html, *p;
//|
//| 	if (html == NULL)
//| 		return (NULL);
//|
//| 	old_size = strlen(html);
//| 	for (i = 0; i < old_size; ++i) {
//| 		const char *replaced = NULL;
//| 		const size_t replace_size = html_replace(html[i], &replaced);
//| 		if (replace_size > EV_SIZE_MAX - new_size) {
//| 			event_warn("%s: html_replace overflow", __func__);
//| 			return (NULL);
//| 		}
//| 		new_size += replace_size;
//| 	}
//|
//| 	if (new_size == EV_SIZE_MAX)
//| 		return (NULL);
//| 	p = escaped_html = mm_malloc(new_size + 1);
//| 	if (escaped_html == NULL) {
//| 		event_warn("%s: malloc(%lu)", __func__,
//| 		           (unsigned long)(new_size + 1));
//| 		return (NULL);
//| 	}
//| 	for (i = 0; i < old_size; ++i) {
//| 		const char *replaced = &html[i];
//| 		const size_t len = html_replace(html[i], &replaced);
//| 		memcpy(p, replaced, len);
//| 		p += len;
//| 	}
//|
//| 	*p = '\0';
//|
//| 	return (escaped_html);
//| }
//|
//| /** Given an evhttp_cmd_type, returns a constant string containing the
//|  * equivalent HTTP command, or NULL if the evhttp_command_type is
//|  * unrecognized. */
//| static const char *
//| evhttp_method(enum evhttp_cmd_type type)
//| {
//| 	const char *method;
//|
//| 	switch (type) {
//| 	case EVHTTP_REQ_GET:
//| 		method = "GET";
//| 		break;
//| 	case EVHTTP_REQ_POST:
//| 		method = "POST";
//| 		break;
//| 	case EVHTTP_REQ_HEAD:
//| 		method = "HEAD";
//| 		break;
//| 	case EVHTTP_REQ_PUT:
//| 		method = "PUT";
//| 		break;
//| 	case EVHTTP_REQ_DELETE:
//| 		method = "DELETE";
//| 		break;
//| 	case EVHTTP_REQ_OPTIONS:
//| 		method = "OPTIONS";
//| 		break;
//| 	case EVHTTP_REQ_TRACE:
//| 		method = "TRACE";
//| 		break;
//| 	case EVHTTP_REQ_CONNECT:
//| 		method = "CONNECT";
//| 		break;
//| 	case EVHTTP_REQ_PATCH:
//| 		method = "PATCH";
//| 		break;
//| 	default:
//| 		method = NULL;
//| 		break;
//| 	}
//|
//| 	return (method);
//| }
//|
//| /**
//|  * Determines if a response should have a body.
//|  * Follows the rules in RFC 2616 section 4.3.
//|  * @return 1 if the response MUST have a body; 0 if the response MUST NOT have
//|  *     a body.
//|  */
//| static int
//| evhttp_response_needs_body(struct evhttp_request *req)
//| {
pub(crate) fn evhttp_response_needs_body(req: &EvhttpRequest) -> bool {
    //| 	return (req->response_code != HTTP_NOCONTENT &&
    //| 		req->response_code != HTTP_NOTMODIFIED &&
    //| 		(req->response_code < 100 || req->response_code >= 200) &&
    //| 		req->type != EVHTTP_REQ_CONNECT &&
    //| 		req->type != EVHTTP_REQ_HEAD);
    //| }
    req.response_code != HTTP_NOCONTENT
        && req.response_code != HTTP_NOTMODIFIED
        && (req.response_code < 100 || req.response_code >= 200)
        && req.type_ != Some(Method::Connect)
        && req.type_ != Some(Method::Head)
}

// [no-equivalent: third-party/libevent/http.c 364-396: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /** Helper: called after we've added some data to an evcon's bufferevent's
//|  * output buffer.  Sets the evconn's writing-is-done callback, and puts
//|  * the bufferevent into writing mode.
//|  */
//| static void
//| evhttp_write_buffer(struct evhttp_connection *evcon,
//|     void (*cb)(struct evhttp_connection *, void *), void *arg)
//| {
//| 	event_debug(("%s: preparing to write buffer\n", __func__));
//|
//| 	/* Set call back */
//| 	evcon->cb = cb;
//| 	evcon->cb_arg = arg;
//|
//| 	/* Disable the read callback: we don't actually care about data;
//| 	 * we only care about close detection. (We don't disable reading --
//| 	 * EV_READ, since we *do* want to learn about any close events.) */
//| 	bufferevent_setcb(evcon->bufev,
//| 	    NULL, /*read*/
//| 	    evhttp_write_cb,
//| 	    evhttp_error_cb,
//| 	    evcon);
//|
//| 	bufferevent_enable(evcon->bufev, EV_READ|EV_WRITE);
//| }
//|
//| static void
//| evhttp_send_continue_done(struct evhttp_connection *evcon, void *arg)
//| {
//| 	bufferevent_disable(evcon->bufev, EV_WRITE);
//| }
//|
//| static void
//| evhttp_send_continue(struct evhttp_connection *evcon,
//| 			struct evhttp_request *req)
//| {
// Writes the interim 100 Continue line into the connection's output buffer `out`.
pub(crate) fn evhttp_send_continue(req: &EvhttpRequest, out: &mut Vec<u8>) {
    //| 	bufferevent_enable(evcon->bufev, EV_WRITE);
    //| 	evbuffer_add_printf(bufferevent_get_output(evcon->bufev),
    //| 			"HTTP/%d.%d 100 Continue\r\n\r\n",
    //| 			req->major, req->minor);
    out.extend_from_slice(
        format!("HTTP/{}.{} 100 Continue\r\n\r\n", req.major, req.minor).as_bytes(),
    );
    //| 	evcon->cb = evhttp_send_continue_done;
    //| 	evcon->cb_arg = NULL;
    //| 	bufferevent_setcb(evcon->bufev,
    //| 	    evhttp_read_cb,
    //| 	    evhttp_write_cb,
    //| 	    evhttp_error_cb,
    //| 	    evcon);
    //| }
    // [no-equivalent: the bufferevent write enable and callbacks: the S2 connection writes `out` and keeps reading]
}

// [no-equivalent: third-party/libevent/http.c 413-463: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /** Helper: returns true iff evconn is in any connected state. */
//| static int
//| evhttp_connected(struct evhttp_connection *evcon)
//| {
//| 	switch (evcon->state) {
//| 	case EVCON_DISCONNECTED:
//| 	case EVCON_CONNECTING:
//| 		return (0);
//| 	case EVCON_IDLE:
//| 	case EVCON_READING_FIRSTLINE:
//| 	case EVCON_READING_HEADERS:
//| 	case EVCON_READING_BODY:
//| 	case EVCON_READING_TRAILER:
//| 	case EVCON_WRITING:
//| 	default:
//| 		return (1);
//| 	}
//| }
//|
//| /* Create the headers needed for an outgoing HTTP request, adds them to
//|  * the request's header list, and writes the request line to the
//|  * connection's output buffer.
//|  */
//| static void
//| evhttp_make_header_request(struct evhttp_connection *evcon,
//|     struct evhttp_request *req)
//| {
//| 	const char *method;
//|
//| 	evhttp_remove_header(req->output_headers, "Proxy-Connection");
//|
//| 	/* Generate request line */
//| 	if (!(method = evhttp_method(req->type))) {
//| 		method = "NULL";
//| 	}
//|
//| 	evbuffer_add_printf(bufferevent_get_output(evcon->bufev),
//| 	    "%s %s HTTP/%d.%d\r\n",
//| 	    method, req->uri, req->major, req->minor);
//|
//| 	/* Add the content length on a post or put request if missing */
//| 	if ((req->type == EVHTTP_REQ_POST || req->type == EVHTTP_REQ_PUT) &&
//| 	    evhttp_find_header(req->output_headers, "Content-Length") == NULL){
//| 		char size[22];
//| 		evutil_snprintf(size, sizeof(size), EV_SIZE_FMT,
//| 		    EV_SIZE_ARG(evbuffer_get_length(req->output_buffer)));
//| 		evhttp_add_header(req->output_headers, "Content-Length", size);
//| 	}
//| }
//|
//| /** Return true if the list of headers in 'headers', intepreted with respect
//|  * to flags, means that we should send a "connection: close" when the request
//|  * is done. */
//| static int
//| evhttp_is_connection_close(int flags, struct evkeyvalq* headers)
//| {
pub(crate) fn evhttp_is_connection_close(flags: u32, headers: &Evkeyvalq) -> bool {
    //| 	if (flags & EVHTTP_PROXY_REQUEST) {
    //| 		/* proxy connection */
    //| 		const char *connection = evhttp_find_header(headers, "Proxy-Connection");
    //| 		return (connection == NULL || evutil_ascii_strcasecmp(connection, "keep-alive") != 0);
    if flags & EVHTTP_PROXY_REQUEST != 0 {
        let connection = evhttp_find_header(headers, b"Proxy-Connection");
        connection.is_none_or(|c| evutil_ascii_strcasecmp(c, b"keep-alive") != 0)
        //| 	} else {
        //| 		const char *connection = evhttp_find_header(headers, "Connection");
        //| 		return (connection != NULL && evutil_ascii_strcasecmp(connection, "close") == 0);
        //| 	}
        //| }
    } else {
        let connection = evhttp_find_header(headers, b"Connection");
        connection.is_some_and(|c| evutil_ascii_strcasecmp(c, b"close") == 0)
    }
}
//| static int
//| evhttp_is_request_connection_close(struct evhttp_request *req)
//| {
pub(crate) fn evhttp_is_request_connection_close(req: &EvhttpRequest) -> bool {
    //| 	if (req->type == EVHTTP_REQ_CONNECT)
    //| 		return 0;
    //|
    if req.type_ == Some(Method::Connect) {
        return false;
    }
    //| 	return
    //| 		evhttp_is_connection_close(req->flags, req->input_headers) ||
    //| 		evhttp_is_connection_close(req->flags, req->output_headers);
    //| }
    evhttp_is_connection_close(req.flags, &req.input_headers)
        || evhttp_is_connection_close(req.flags, &req.output_headers)
}

// [no-equivalent: third-party/libevent/http.c 489-489: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /* Return true iff 'headers' contains 'Connection: keep-alive' */
//| static int
//| evhttp_is_connection_keepalive(struct evkeyvalq* headers)
//| {
pub(crate) fn evhttp_is_connection_keepalive(headers: &Evkeyvalq) -> bool {
    //| 	const char *connection = evhttp_find_header(headers, "Connection");
    //| 	return (connection != NULL
    //| 	    && evutil_ascii_strncasecmp(connection, "keep-alive", 10) == 0);
    //| }
    let connection = evhttp_find_header(headers, b"Connection");
    connection.is_some_and(|c| evutil_ascii_strncasecmp(c, b"keep-alive", 10) == 0)
}

// [no-equivalent: third-party/libevent/http.c 498-498: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /* Add a correct "Date" header to headers, unless it already has one. */
//| static void
//| evhttp_maybe_add_date_header(struct evkeyvalq *headers)
//| {
fn evhttp_maybe_add_date_header(headers: &mut Evkeyvalq) {
    //| 	if (evhttp_find_header(headers, "Date") == NULL) {
    //| 		char date[50];
    //| 		if (sizeof(date) - evutil_date_rfc1123(date, sizeof(date), NULL) > 0) {
    if evhttp_find_header(headers, b"Date").is_none() {
        const DATE_SIZE: usize = 50;
        let (n, date) = evutil_date_rfc1123(DATE_SIZE, None);
        if DATE_SIZE.wrapping_sub(n as usize) > 0 {
            //| 			evhttp_add_header(headers, "Date", date);
            //| 		}
            //| 	}
            //| }
            evhttp_add_header(headers, b"Date", &date);
        }
    }
}

// [no-equivalent: third-party/libevent/http.c 510-510: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /* Add a "Content-Length" header with value 'content_length' to headers,
//|  * unless it already has a content-length or transfer-encoding header. */
//| static void
//| evhttp_maybe_add_content_length_header(struct evkeyvalq *headers,
//|     size_t content_length)
//| {
fn evhttp_maybe_add_content_length_header(headers: &mut Evkeyvalq, content_length: usize) {
    //| 	if (evhttp_find_header(headers, "Transfer-Encoding") == NULL &&
    //| 	    evhttp_find_header(headers,	"Content-Length") == NULL) {
    //| 		char len[22];
    if evhttp_find_header(headers, b"Transfer-Encoding").is_none()
        && evhttp_find_header(headers, b"Content-Length").is_none()
    {
        //| 		evutil_snprintf(len, sizeof(len), EV_SIZE_FMT,
        //| 		    EV_SIZE_ARG(content_length));
        //| 		evhttp_add_header(headers, "Content-Length", len);
        //| 	}
        //| }
        let len = format!("{content_length}");
        evhttp_add_header(headers, b"Content-Length", len.as_bytes());
    }
}

// [no-equivalent: third-party/libevent/http.c 525-525: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /*
//|  * Create the headers needed for an HTTP reply in req->output_headers,
//|  * and write the first HTTP response for req line to evcon.
//|  */
//| static void
//| evhttp_make_header_response(struct evhttp_connection *evcon,
//|     struct evhttp_request *req)
//| {
// `default_content_type` is evcon->http_server->default_content_type (DEFAULT_CONTENT_TYPE on Transmission's server).
fn evhttp_make_header_response(
    req: &mut EvhttpRequest,
    out: &mut Vec<u8>,
    default_content_type: Option<&[u8]>,
) {
    //| 	int is_keepalive = evhttp_is_connection_keepalive(req->input_headers);
    //| 	evbuffer_add_printf(bufferevent_get_output(evcon->bufev),
    //| 	    "HTTP/%d.%d %d %s\r\n",
    //| 	    req->major, req->minor, req->response_code,
    //| 	    req->response_code_line);
    let is_keepalive = evhttp_is_connection_keepalive(&req.input_headers);
    out.extend_from_slice(
        format!("HTTP/{}.{} {} ", req.major, req.minor, req.response_code).as_bytes(),
    );
    out.extend_from_slice(req.response_code_line.as_deref().unwrap_or(b"(null)"));
    out.extend_from_slice(b"\r\n");

    //|
    //| 	if (req->major == 1) {
    //| 		if (req->minor >= 1)
    //| 			evhttp_maybe_add_date_header(req->output_headers);
    if req.major == 1 {
        if req.minor >= 1 {
            evhttp_maybe_add_date_header(&mut req.output_headers);
        }

        //|
        //| 		/*
        //| 		 * if the protocol is 1.0; and the connection was keep-alive
        //| 		 * we need to add a keep-alive header, too.
        //| 		 */
        //| 		if (req->minor == 0 && is_keepalive)
        //| 			evhttp_add_header(req->output_headers,
        //| 			    "Connection", "keep-alive");
        if req.minor == 0 && is_keepalive {
            evhttp_add_header(&mut req.output_headers, b"Connection", b"keep-alive");
        }

        //|
        //| 		if ((req->minor >= 1 || is_keepalive) &&
        //| 		    evhttp_response_needs_body(req)) {
        //| 			/*
        //| 			 * we need to add the content length if the
        //| 			 * user did not give it, this is required for
        //| 			 * persistent connections to work.
        //| 			 */
        //| 			evhttp_maybe_add_content_length_header(
        //| 				req->output_headers,
        //| 				evbuffer_get_length(req->output_buffer));
        //| 		}
        //| 	}
        if (req.minor >= 1 || is_keepalive) && evhttp_response_needs_body(req) {
            let len = req.output_buffer.len();
            evhttp_maybe_add_content_length_header(&mut req.output_headers, len);
        }
    }

    //|
    //| 	/* Potentially add headers for unidentified content. */
    //| 	if (evhttp_response_needs_body(req)) {
    //| 		if (evhttp_find_header(req->output_headers,
    //| 			"Content-Type") == NULL
    //| 		    && evcon->http_server->default_content_type) {
    //| 			evhttp_add_header(req->output_headers,
    //| 			    "Content-Type",
    //| 			    evcon->http_server->default_content_type);
    //| 		}
    //| 	}
    if evhttp_response_needs_body(req) {
        if let Some(ct) = default_content_type {
            if evhttp_find_header(&req.output_headers, b"Content-Type").is_none() {
                evhttp_add_header(&mut req.output_headers, b"Content-Type", ct);
            }
        }
    }

    //|
    //| 	/* if the request asked for a close, we send a close, too */
    //| 	if (evhttp_is_connection_close(req->flags, req->input_headers)) {
    //| 		evhttp_remove_header(req->output_headers, "Connection");
    //| 		if (!(req->flags & EVHTTP_PROXY_REQUEST))
    //| 		    evhttp_add_header(req->output_headers, "Connection", "close");
    //| 		evhttp_remove_header(req->output_headers, "Proxy-Connection");
    //| 	}
    //| }
    if evhttp_is_connection_close(req.flags, &req.input_headers) {
        evhttp_remove_header(&mut req.output_headers, b"Connection");
        if req.flags & EVHTTP_PROXY_REQUEST == 0 {
            evhttp_add_header(&mut req.output_headers, b"Connection", b"close");
        }
        evhttp_remove_header(&mut req.output_headers, b"Proxy-Connection");
    }
}

//|
//| enum expect { NO, CONTINUE, OTHER };
//| static enum expect evhttp_have_expect(struct evhttp_request *req, int input)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Expect {
    No,
    Continue,
    Other,
}
pub(crate) fn evhttp_have_expect(req: &EvhttpRequest, input: bool) -> Expect {
    //| {
    //| 	const char *expect;
    //| 	struct evkeyvalq *h = input ? req->input_headers : req->output_headers;
    let h = if input {
        &req.input_headers
    } else {
        &req.output_headers
    };
    //|
    //| 	if (!(req->kind == EVHTTP_REQUEST) || !REQ_VERSION_ATLEAST(req, 1, 1))
    //| 		return NO;
    if req.kind != EvhttpRequestKind::Request || !REQ_VERSION_ATLEAST(req, 1, 1) {
        return Expect::No;
    }
    //|
    //| 	expect = evhttp_find_header(h, "Expect");
    //| 	if (!expect)
    //| 		return NO;
    let Some(expect) = evhttp_find_header(h, b"Expect") else {
        return Expect::No;
    };
    //|
    //| 	return !evutil_ascii_strcasecmp(expect, "100-continue") ? CONTINUE : OTHER;
    //| }
    if evutil_ascii_strcasecmp(expect, b"100-continue") == 0 {
        Expect::Continue
    } else {
        Expect::Other
    }
}

//|
//|
//| /** Generate all headers appropriate for sending the http request in req (or
//|  * the response, if we're sending a response), and write them to evcon's
//|  * bufferevent. Also writes all data from req->output_buffer */
//| static void
//| evhttp_make_header(struct evhttp_connection *evcon, struct evhttp_request *req)
//| {
//| 	struct evkeyval *header;
//| 	struct evbuffer *output = bufferevent_get_output(evcon->bufev);
//|
// Writes the head and the body of the reply into the connection's output buffer `out`.
pub(crate) fn evhttp_make_header(
    req: &mut EvhttpRequest,
    out: &mut Vec<u8>,
    default_content_type: Option<&[u8]>,
) {
    //| 	/*
    //| 	 * Depending if this is a HTTP request or response, we might need to
    //| 	 * add some new headers or remove existing headers.
    //| 	 */
    //| 	if (req->kind == EVHTTP_REQUEST) {
    //| 		evhttp_make_header_request(evcon, req);
    //| 	} else {
    //| 		evhttp_make_header_response(evcon, req);
    //| 	}
    // [no-equivalent: the EVHTTP_REQUEST branch (evhttp_make_header_request, http.c 437-461): a server connection
    // only sends replies, and evhttp_response_code_ has made every reply EVHTTP_RESPONSE]
    debug_assert_eq!(req.kind, EvhttpRequestKind::Response);
    evhttp_make_header_response(req, out, default_content_type);

    //|
    //| 	TAILQ_FOREACH(header, req->output_headers, next) {
    //| 		evbuffer_add_printf(output, "%s: %s\r\n",
    //| 		    header->key, header->value);
    //| 	}
    //| 	evbuffer_add(output, "\r\n", 2);
    for (key, value) in &req.output_headers.0 {
        out.extend_from_slice(key);
        out.extend_from_slice(b": ");
        out.extend_from_slice(value);
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(b"\r\n");

    //|
    //| 	if (evhttp_have_expect(req, 0) != CONTINUE &&
    //| 		evbuffer_get_length(req->output_buffer)) {
    //| 		/*
    //| 		 * For a request, we add the POST data, for a reply, this
    //| 		 * is the regular data.
    //| 		 */
    //| 		evbuffer_add_buffer(output, req->output_buffer);
    //| 	}
    //| }
    if evhttp_have_expect(req, false) != Expect::Continue && !req.output_buffer.is_empty() {
        out.append(&mut req.output_buffer);
    }
}

//|
// [no-equivalent: third-party/libevent/http.c 637-655: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| void
//| evhttp_connection_set_max_headers_size(struct evhttp_connection *evcon,
//|     ev_ssize_t new_max_headers_size)
//| {
//| 	if (new_max_headers_size<0)
//| 		evcon->max_headers_size = EV_SIZE_MAX;
//| 	else
//| 		evcon->max_headers_size = new_max_headers_size;
//| }
//| void
//| evhttp_connection_set_max_body_size(struct evhttp_connection* evcon,
//|     ev_ssize_t new_max_body_size)
//| {
//| 	if (new_max_body_size<0)
//| 		evcon->max_body_size = EV_UINT64_MAX;
//| 	else
//| 		evcon->max_body_size = new_max_body_size;
//| }
//|
//| static int
//| evhttp_connection_incoming_fail(struct evhttp_request *req,
//|     enum evhttp_request_error error)
// Returns -1 when the connection is to be freed without a reply; 0 when the request callback (evhttp_handle_request,
// which then sends the error page for req->response_code) is to run.
pub(crate) fn evhttp_connection_incoming_fail(
    req: &mut EvhttpRequest,
    error: EvhttpRequestError,
) -> i32 {
    //| {
    //| 	switch (error) {
    //| 		case EVREQ_HTTP_DATA_TOO_LONG:
    //| 			req->response_code = HTTP_ENTITYTOOLARGE;
    //| 			break;
    //| 		default:
    //| 			req->response_code = HTTP_BADREQUEST;
    //| 	}
    match error {
        EvhttpRequestError::DataTooLong => req.response_code = HTTP_ENTITYTOOLARGE,
        _ => req.response_code = HTTP_BADREQUEST,
    }

    //|
    //| 	switch (error) {
    //| 	case EVREQ_HTTP_TIMEOUT:
    //| 	case EVREQ_HTTP_EOF:
    //| 		/*
    //| 		 * these are cases in which we probably should just
    //| 		 * close the connection and not send a reply.  this
    //| 		 * case may happen when a browser keeps a persistent
    //| 		 * connection open and we timeout on the read.  when
    //| 		 * the request is still being used for sending, we
    //| 		 * need to disassociated it from the connection here.
    //| 		 */
    //| 		if (!req->userdone) {
    //| 			/* remove it so that it will not be freed */
    //| 			TAILQ_REMOVE(&req->evcon->requests, req, next);
    //| 			/* indicate that this request no longer has a
    //| 			 * connection object
    //| 			 */
    //| 			req->evcon = NULL;
    //| 		}
    //| 		return (-1);
    match error {
        EvhttpRequestError::Timeout | EvhttpRequestError::Eof => {
            // [no-equivalent: the TAILQ_REMOVE and req->evcon = NULL of a request the user still holds: S2 keeps it]
            -1
        }
        //| 	case EVREQ_HTTP_INVALID_HEADER:
        //| 	case EVREQ_HTTP_BUFFER_ERROR:
        //| 	case EVREQ_HTTP_REQUEST_CANCEL:
        //| 	case EVREQ_HTTP_DATA_TOO_LONG:
        //| 	default:	/* xxx: probably should just error on default */
        //| 		/* the callback looks at the uri to determine errors */
        //| 		if (req->uri) {
        //| 			mm_free(req->uri);
        //| 			req->uri = NULL;
        //| 		}
        //| 		if (req->uri_elems) {
        //| 			evhttp_uri_free(req->uri_elems);
        //| 			req->uri_elems = NULL;
        //| 		}
        //|
        //| 		/*
        //| 		 * the callback needs to send a reply, once the reply has
        //| 		 * been send, the connection should get freed.
        //| 		 */
        //| 		(*req->cb)(req, req->cb_arg);
        _ => {
            req.uri = None;
            req.uri_elems = None;
            // the caller runs (*req->cb)(req, req->cb_arg), i.e. evhttp_handle_request
            //| 	}
            //|
            //| 	return (0);
            // [no-equivalent: third-party/libevent/http.c 711-888: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
            //| }
            //|
            //| /* Free connection ownership of which can be acquired by user using
            //|  * evhttp_request_own(). */
            //| static inline void
            //| evhttp_request_free_auto(struct evhttp_request *req)
            //| {
            //| 	if (!(req->flags & EVHTTP_USER_OWNED))
            //| 		evhttp_request_free(req);
            //| }
            //|
            //| static void
            //| evhttp_request_free_(struct evhttp_connection *evcon, struct evhttp_request *req)
            //| {
            //| 	TAILQ_REMOVE(&evcon->requests, req, next);
            //| 	evhttp_request_free_auto(req);
            //| }
            //|
            //| /* Called when evcon has experienced a (non-recoverable? -NM) error, as
            //|  * given in error. If it's an outgoing connection, reset the connection,
            //|  * retry any pending requests, and inform the user.  If it's incoming,
            //|  * delegates to evhttp_connection_incoming_fail(). */
            //| void
            //| evhttp_connection_fail_(struct evhttp_connection *evcon,
            //|     enum evhttp_request_error error)
            //| {
            //| 	const int errsave = EVUTIL_SOCKET_ERROR();
            //| 	struct evhttp_request* req = TAILQ_FIRST(&evcon->requests);
            //| 	void (*cb)(struct evhttp_request *, void *);
            //| 	void *cb_arg;
            //| 	void (*error_cb)(enum evhttp_request_error, void *);
            //| 	void *error_cb_arg;
            //| 	EVUTIL_ASSERT(req != NULL);
            //|
            //| 	bufferevent_disable(evcon->bufev, EV_READ|EV_WRITE);
            //|
            //| 	if (evcon->flags & EVHTTP_CON_INCOMING) {
            //| 		/*
            //| 		 * for incoming requests, there are two different
            //| 		 * failure cases.  it's either a network level error
            //| 		 * or an http layer error. for problems on the network
            //| 		 * layer like timeouts we just drop the connections.
            //| 		 * For HTTP problems, we might have to send back a
            //| 		 * reply before the connection can be freed.
            //| 		 */
            //| 		if (evhttp_connection_incoming_fail(req, error) == -1)
            //| 			evhttp_connection_free(evcon);
            //| 		return;
            //| 	}
            //|
            //| 	error_cb = req->error_cb;
            //| 	error_cb_arg = req->cb_arg;
            //| 	/* when the request was canceled, the callback is not executed */
            //| 	if (error != EVREQ_HTTP_REQUEST_CANCEL) {
            //| 		/* save the callback for later; the cb might free our object */
            //| 		cb = req->cb;
            //| 		cb_arg = req->cb_arg;
            //| 	} else {
            //| 		cb = NULL;
            //| 		cb_arg = NULL;
            //| 	}
            //|
            //| 	/* do not fail all requests; the next request is going to get
            //| 	 * send over a new connection.   when a user cancels a request,
            //| 	 * all other pending requests should be processed as normal
            //| 	 */
            //| 	evhttp_request_free_(evcon, req);
            //|
            //| 	/* reset the connection */
            //| 	evhttp_connection_reset_(evcon);
            //|
            //| 	/* We are trying the next request that was queued on us */
            //| 	if (TAILQ_FIRST(&evcon->requests) != NULL)
            //| 		evhttp_connection_connect_(evcon);
            //| 	else
            //| 		if ((evcon->flags & EVHTTP_CON_OUTGOING) &&
            //| 		    (evcon->flags & EVHTTP_CON_AUTOFREE)) {
            //| 			evhttp_connection_free(evcon);
            //| 		}
            //|
            //| 	/* The call to evhttp_connection_reset_ overwrote errno.
            //| 	 * Let's restore the original errno, so that the user's
            //| 	 * callback can have a better idea of what the error was.
            //| 	 */
            //| 	EVUTIL_SET_SOCKET_ERROR(errsave);
            //|
            //| 	/* inform the user */
            //| 	if (error_cb != NULL)
            //| 		error_cb(error, error_cb_arg);
            //| 	if (cb != NULL)
            //| 		(*cb)(NULL, cb_arg);
            //| }
            //|
            //| /* Bufferevent callback: invoked when any data has been written from an
            //|  * http connection's bufferevent */
            //| static void
            //| evhttp_write_cb(struct bufferevent *bufev, void *arg)
            //| {
            //| 	struct evhttp_connection *evcon = arg;
            //|
            //| 	/* Activate our call back */
            //| 	if (evcon->cb != NULL)
            //| 		(*evcon->cb)(evcon, evcon->cb_arg);
            //| }
            //|
            //| /**
            //|  * Advance the connection state.
            //|  * - If this is an outgoing connection, we've just processed the response;
            //|  *   idle or close the connection.
            //|  * - If this is an incoming connection, we've just processed the request;
            //|  *   respond.
            //|  */
            //| static void
            //| evhttp_connection_done(struct evhttp_connection *evcon)
            //| {
            //| 	struct evhttp_request *req = TAILQ_FIRST(&evcon->requests);
            //| 	int con_outgoing = evcon->flags & EVHTTP_CON_OUTGOING;
            //| 	int free_evcon = 0;
            //|
            //| 	if (con_outgoing) {
            //| 		/* idle or close the connection */
            //| 		int need_close = evhttp_is_request_connection_close(req);
            //| 		TAILQ_REMOVE(&evcon->requests, req, next);
            //| 		req->evcon = NULL;
            //|
            //| 		evcon->state = EVCON_IDLE;
            //|
            //| 		/* check if we got asked to close the connection */
            //| 		if (need_close)
            //| 			evhttp_connection_reset_(evcon);
            //|
            //| 		if (TAILQ_FIRST(&evcon->requests) != NULL) {
            //| 			/*
            //| 			 * We have more requests; reset the connection
            //| 			 * and deal with the next request.
            //| 			 */
            //| 			if (!evhttp_connected(evcon))
            //| 				evhttp_connection_connect_(evcon);
            //| 			else
            //| 				evhttp_request_dispatch(evcon);
            //| 		} else if (!need_close) {
            //| 			/*
            //| 			 * The connection is going to be persistent, but we
            //| 			 * need to detect if the other side closes it.
            //| 			 */
            //| 			evhttp_connection_start_detectclose(evcon);
            //| 		} else if ((evcon->flags & EVHTTP_CON_AUTOFREE)) {
            //| 			/*
            //| 			 * If we have no more requests that need completion
            //| 			 * and we're not waiting for the connection to close
            //| 			 */
            //| 			 free_evcon = 1;
            //| 		}
            //| 	} else {
            //| 		/*
            //| 		 * incoming connection - we need to leave the request on the
            //| 		 * connection so that we can reply to it.
            //| 		 */
            //| 		evcon->state = EVCON_WRITING;
            //| 	}
            //|
            //| 	/* notify the user of the request */
            //| 	(*req->cb)(req, req->cb_arg);
            //|
            //| 	/* if this was an outgoing request, we own and it's done. so free it. */
            //| 	if (con_outgoing) {
            //| 		evhttp_request_free_auto(req);
            //| 	}
            //|
            //| 	/* If this was the last request of an outgoing connection and we're
            //| 	 * not waiting to receive a connection close event and we want to
            //| 	 * automatically free the connection. We check to ensure our request
            //| 	 * list is empty one last time just in case our callback added a
            //| 	 * new request.
            //| 	 */
            //| 	if (free_evcon && TAILQ_FIRST(&evcon->requests) == NULL) {
            //| 		evhttp_connection_free(evcon);
            //| 	}
            //| }
            0
        }
    }
}

//|
//| /*
//|  * Handles reading from a chunked request.
//|  *   return ALL_DATA_READ:
//|  *     all data has been read
//|  *   return MORE_DATA_EXPECTED:
//|  *     more data is expected
//|  *   return DATA_CORRUPTED:
//|  *     data is corrupted
//|  *   return REQUEST_CANCELED:
//|  *     request was canceled by the user calling evhttp_cancel_request
//|  *   return DATA_TOO_LONG:
//|  *     ran over the maximum limit
//|  */
//|
//| static enum message_read_status
//| evhttp_handle_chunked_read(struct evhttp_request *req, struct evbuffer *buf)
//| {
pub(crate) fn evhttp_handle_chunked_read(
    req: &mut EvhttpRequest,
    buf: &mut Vec<u8>,
) -> MessageReadStatus {
    //| 	if (req == NULL || buf == NULL) {
    //| 	    return DATA_CORRUPTED;
    //| 	}
    // [no-equivalent: the NULL checks: both are references]

    //|
    //| 	while (1) {
    //| 		size_t buflen;
    loop {
        //|
        //| 		if ((buflen = evbuffer_get_length(buf)) == 0) {
        //| 			break;
        //| 		}
        let buflen = buf.len();
        if buflen == 0 {
            break;
        }

        //|
        //| 		/* evbuffer_get_length returns size_t, but len variable is ssize_t,
        //| 		 * check for overflow conditions */
        //| 		if (buflen > EV_SSIZE_MAX) {
        //| 			return DATA_CORRUPTED;
        //| 		}
        if buflen > isize::MAX as usize {
            return MessageReadStatus::DataCorrupted;
        }

        //|
        //| 		if (req->ntoread < 0) {
        //| 			/* Read chunk size */
        //| 			ev_int64_t ntoread;
        //| 			char *p = evbuffer_readln(buf, NULL, EVBUFFER_EOL_CRLF);
        //| 			char *endp;
        //| 			int error;
        //| 			if (p == NULL)
        //| 				break;
        if req.ntoread < 0 {
            let Some(p) = evbuffer_readln_crlf(buf) else {
                break;
            };
            //| 			/* the last chunk is on a new line? */
            //| 			if (strlen(p) == 0) {
            //| 				mm_free(p);
            //| 				continue;
            //| 			}
            let p = cstr(&p);
            if p.is_empty() {
                continue;
            }
            //| 			ntoread = evutil_strtoll(p, &endp, 16);
            //| 			error = (*p == '\0' ||
            //| 			    (*endp != '\0' && *endp != ' ') ||
            //| 			    ntoread < 0);
            //| 			mm_free(p);
            //| 			if (error) {
            //| 				/* could not get chunk size */
            //| 				return (DATA_CORRUPTED);
            //| 			}
            let (ntoread, endp) = evutil_strtoll(p, 16);
            let error = at(p, 0) == 0
                || (at(p, endp as isize) != 0 && at(p, endp as isize) != b' ')
                || ntoread < 0;
            if error {
                return MessageReadStatus::DataCorrupted;
            }

            //|
            //| 			/* ntoread is signed int64, body_size is unsigned size_t, check for under/overflow conditions */
            //| 			if ((ev_uint64_t)ntoread > EV_SIZE_MAX - req->body_size) {
            //| 			    return DATA_CORRUPTED;
            //| 			}
            if ntoread as u64 > (usize::MAX - req.body_size) as u64 {
                return MessageReadStatus::DataCorrupted;
            }

            //|
            //| 			if (req->body_size + (size_t)ntoread > req->evcon->max_body_size) {
            //| 				/* failed body length test */
            //| 				event_debug(("Request body is too long"));
            //| 				return (DATA_TOO_LONG);
            //| 			}
            if (req.body_size + ntoread as usize) as u64 > MAX_BODY_SIZE {
                return MessageReadStatus::DataTooLong;
            }

            //|
            //| 			req->body_size += (size_t)ntoread;
            //| 			req->ntoread = ntoread;
            //| 			if (req->ntoread == 0) {
            //| 				/* Last chunk */
            //| 				return (ALL_DATA_READ);
            //| 			}
            //| 			continue;
            //| 		}
            req.body_size += ntoread as usize;
            req.ntoread = ntoread;
            if req.ntoread == 0 {
                return MessageReadStatus::AllDataRead;
            }
            continue;
        }

        //|
        //| 		/* req->ntoread is signed int64, len is ssize_t, based on arch,
        //| 		 * ssize_t could only be 32b, check for these conditions */
        //| 		if (req->ntoread > EV_SSIZE_MAX) {
        //| 			return DATA_CORRUPTED;
        //| 		}
        if req.ntoread > isize::MAX as i64 {
            return MessageReadStatus::DataCorrupted;
        }

        //|
        //| 		/* don't have enough to complete a chunk; wait for more */
        //| 		if (req->ntoread > 0 && buflen < (ev_uint64_t)req->ntoread)
        //| 			return (MORE_DATA_EXPECTED);
        if req.ntoread > 0 && (buflen as u64) < req.ntoread as u64 {
            return MessageReadStatus::MoreDataExpected;
        }

        //|
        //| 		/* Completed chunk */
        //| 		evbuffer_remove_buffer(buf, req->input_buffer, (size_t)req->ntoread);
        //| 		req->ntoread = -1;
        let n = req.ntoread as usize;
        req.input_buffer.extend(buf.drain(..n));
        req.ntoread = -1;
        //| 		if (req->chunk_cb != NULL) {
        //| 			req->flags |= EVHTTP_REQ_DEFER_FREE;
        //| 			(*req->chunk_cb)(req, req->cb_arg);
        //| 			evbuffer_drain(req->input_buffer,
        //| 			    evbuffer_get_length(req->input_buffer));
        //| 			req->flags &= ~EVHTTP_REQ_DEFER_FREE;
        //| 			if ((req->flags & EVHTTP_REQ_NEEDS_FREE) != 0) {
        //| 				return (REQUEST_CANCELED);
        //| 			}
        //| 		}
        //| 	}
        // [no-equivalent: the chunk_cb branch: Transmission sets no chunked callback]
    }

    //|
    //| 	return (MORE_DATA_EXPECTED);
    //| }
    MessageReadStatus::MoreDataExpected
}

//|
//| static void
//| evhttp_read_trailer(struct evhttp_connection *evcon, struct evhttp_request *req)
//| {
pub(crate) fn evhttp_read_trailer(req: &mut EvhttpRequest, buf: &mut Vec<u8>) -> ReadAction {
    //| 	struct evbuffer *buf = bufferevent_get_input(evcon->bufev);
    //|
    //| 	switch (evhttp_parse_headers_(req, buf)) {
    //| 	case DATA_CORRUPTED:
    //| 	case DATA_TOO_LONG:
    //| 		evhttp_connection_fail_(evcon, EVREQ_HTTP_DATA_TOO_LONG);
    //| 		break;
    //| 	case ALL_DATA_READ:
    //| 		bufferevent_disable(evcon->bufev, EV_READ);
    //| 		evhttp_connection_done(evcon);
    //| 		break;
    //| 	case MORE_DATA_EXPECTED:
    //| 	case REQUEST_CANCELED: /* ??? */
    //| 	default:
    //| 		break;
    //| 	}
    //| }
    match evhttp_parse_headers_(req, buf) {
        MessageReadStatus::DataCorrupted | MessageReadStatus::DataTooLong => {
            ReadAction::Fail(EvhttpRequestError::DataTooLong)
        }
        MessageReadStatus::AllDataRead => ReadAction::Done,
        MessageReadStatus::MoreDataExpected | MessageReadStatus::RequestCanceled => {
            ReadAction::More
        }
    }
}

//|
//| static void
//| evhttp_lingering_close(struct evhttp_connection *evcon,
//| 	struct evhttp_request *req)
//| {
//| 	struct evbuffer *buf = bufferevent_get_input(evcon->bufev);
//|
//| 	size_t n = evbuffer_get_length(buf);
//| 	if (n > (size_t) req->ntoread)
//| 		n = (size_t) req->ntoread;
//| 	req->ntoread -= n;
//| 	req->body_size += n;
//|
//| 	event_debug(("Request body is too long, left " EV_I64_FMT,
//| 		EV_I64_ARG(req->ntoread)));
//|
//| 	evbuffer_drain(buf, n);
//| 	if (!req->ntoread)
//| 		evhttp_connection_fail_(evcon, EVREQ_HTTP_DATA_TOO_LONG);
//| }
//| static void
//| evhttp_lingering_fail(struct evhttp_connection *evcon,
//| 	struct evhttp_request *req)
//| {
//| 	if (evcon->flags & EVHTTP_CON_LINGERING_CLOSE)
//| 		evhttp_lingering_close(evcon, req);
//| 	else
//| 		evhttp_connection_fail_(evcon, EVREQ_HTTP_DATA_TOO_LONG);
//| }
// [no-equivalent: evhttp_lingering_close (1017-1035): EVHTTP_CON_LINGERING_CLOSE is never set on Transmission's server]
fn evhttp_lingering_fail() -> ReadAction {
    ReadAction::Fail(EvhttpRequestError::DataTooLong)
}

//|
//| static void
//| evhttp_read_body(struct evhttp_connection *evcon, struct evhttp_request *req)
//| {
//| 	struct evbuffer *buf = bufferevent_get_input(evcon->bufev);
//|
// RS-18 (C115): by design, libevent's unlimited defaults (http.c:3678-3679): MAX_BODY_SIZE = u64::MAX makes the limit check always false; upstream rpc-server.cc sets no limit (UB-rpc_server-002).
#[allow(clippy::absurd_extreme_comparisons)]
pub(crate) fn evhttp_read_body(
    state: &mut EvconState,
    req: &mut EvhttpRequest,
    buf: &mut Vec<u8>,
) -> ReadAction {
    //| 	if (req->chunked) {
    //| 		switch (evhttp_handle_chunked_read(req, buf)) {
    //| 		case ALL_DATA_READ:
    //| 			/* finished last chunk */
    //| 			evcon->state = EVCON_READING_TRAILER;
    //| 			evhttp_read_trailer(evcon, req);
    //| 			return;
    if req.chunked {
        match evhttp_handle_chunked_read(req, buf) {
            MessageReadStatus::AllDataRead => {
                *state = EvconState::ReadingTrailer;
                return evhttp_read_trailer(req, buf);
            }
            //| 		case DATA_CORRUPTED:
            //| 		case DATA_TOO_LONG:
            //| 			/* corrupted data */
            //| 			evhttp_connection_fail_(evcon,
            //| 			    EVREQ_HTTP_DATA_TOO_LONG);
            //| 			return;
            MessageReadStatus::DataCorrupted | MessageReadStatus::DataTooLong => {
                return ReadAction::Fail(EvhttpRequestError::DataTooLong);
            }
            //| 		case REQUEST_CANCELED:
            //| 			/* request canceled */
            //| 			evhttp_request_free_auto(req);
            //| 			return;
            MessageReadStatus::RequestCanceled => return ReadAction::Canceled,
            //| 		case MORE_DATA_EXPECTED:
            //| 		default:
            //| 			break;
            //| 		}
            MessageReadStatus::MoreDataExpected => {}
        }
        //| 	} else if (req->ntoread < 0) {
        //| 		/* Read until connection close. */
        //| 		if ((size_t)(req->body_size + evbuffer_get_length(buf)) < req->body_size) {
        //| 			evhttp_connection_fail_(evcon, EVREQ_HTTP_INVALID_HEADER);
        //| 			return;
        //| 		}
    } else if req.ntoread < 0 {
        if req.body_size.wrapping_add(buf.len()) < req.body_size {
            return ReadAction::Fail(EvhttpRequestError::InvalidHeader);
        }

        //|
        //| 		req->body_size += evbuffer_get_length(buf);
        //| 		evbuffer_add_buffer(req->input_buffer, buf);
        req.body_size += buf.len();
        req.input_buffer.append(buf);
        //| 	} else if (req->chunk_cb != NULL || evbuffer_get_length(buf) >= (size_t)req->ntoread) {
        //| 		/* XXX: the above get_length comparison has to be fixed for overflow conditions! */
        //| 		/* We've postponed moving the data until now, but we're
        //| 		 * about to use it. */
        // [no-equivalent: `req->chunk_cb != NULL ||`: Transmission sets no chunked callback]
    } else if buf.len() as u64 >= req.ntoread as u64 {
        //| 		size_t n = evbuffer_get_length(buf);
        //|
        //| 		if (n > (size_t) req->ntoread)
        //| 			n = (size_t) req->ntoread;
        //| 		req->ntoread -= n;
        //| 		req->body_size += n;
        //| 		evbuffer_remove_buffer(buf, req->input_buffer, n);
        //| 	}
        let mut n = buf.len();
        if n as u64 > req.ntoread as u64 {
            n = req.ntoread as usize;
        }
        req.ntoread -= n as i64;
        req.body_size += n;
        req.input_buffer.extend(buf.drain(..n));
    }

    //|
    //| 	if (req->body_size > req->evcon->max_body_size ||
    //| 	    (!req->chunked && req->ntoread >= 0 &&
    //| 		(size_t)req->ntoread > req->evcon->max_body_size)) {
    //| 		/* XXX: The above casted comparison must checked for overflow */
    //| 		/* failed body length test */
    //|
    //| 		evhttp_lingering_fail(evcon, req);
    //| 		return;
    //| 	}
    if req.body_size as u64 > MAX_BODY_SIZE
        || (!req.chunked && req.ntoread >= 0 && req.ntoread as u64 > MAX_BODY_SIZE)
    {
        return evhttp_lingering_fail();
    }

    //|
    //| 	if (evbuffer_get_length(req->input_buffer) > 0 && req->chunk_cb != NULL) {
    //| 		req->flags |= EVHTTP_REQ_DEFER_FREE;
    //| 		(*req->chunk_cb)(req, req->cb_arg);
    //| 		req->flags &= ~EVHTTP_REQ_DEFER_FREE;
    //| 		evbuffer_drain(req->input_buffer,
    //| 		    evbuffer_get_length(req->input_buffer));
    //| 		if ((req->flags & EVHTTP_REQ_NEEDS_FREE) != 0) {
    //| 			evhttp_request_free_auto(req);
    //| 			return;
    //| 		}
    //| 	}
    // [no-equivalent: the chunk_cb branch: Transmission sets no chunked callback]

    //|
    //| 	if (!req->ntoread) {
    //| 		bufferevent_disable(evcon->bufev, EV_READ);
    //| 		/* Completed content length */
    //| 		evhttp_connection_done(evcon);
    //| 		return;
    //| 	}
    //| }
    if req.ntoread == 0 {
        return ReadAction::Done;
    }
    ReadAction::More
}

// [no-equivalent: third-party/libevent/http.c 1123-1662: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| #define get_deferred_queue(evcon)		\
//| 	((evcon)->base)
//|
//| /*
//|  * Gets called when more data becomes available
//|  */
//|
//| static void
//| evhttp_read_cb(struct bufferevent *bufev, void *arg)
//| {
//| 	struct evhttp_connection *evcon = arg;
//| 	struct evhttp_request *req = TAILQ_FIRST(&evcon->requests);
//|
//| 	/* Cancel if it's pending. */
//| 	event_deferred_cb_cancel_(get_deferred_queue(evcon),
//| 	    &evcon->read_more_deferred_cb);
//|
//| 	switch (evcon->state) {
//| 	case EVCON_READING_FIRSTLINE:
//| 		evhttp_read_firstline(evcon, req);
//| 		/* note the request may have been freed in
//| 		 * evhttp_read_body */
//| 		break;
//| 	case EVCON_READING_HEADERS:
//| 		evhttp_read_header(evcon, req);
//| 		/* note the request may have been freed in
//| 		 * evhttp_read_body */
//| 		break;
//| 	case EVCON_READING_BODY:
//| 		evhttp_read_body(evcon, req);
//| 		/* note the request may have been freed in
//| 		 * evhttp_read_body */
//| 		break;
//| 	case EVCON_READING_TRAILER:
//| 		evhttp_read_trailer(evcon, req);
//| 		break;
//| 	case EVCON_IDLE:
//| 		{
//| #ifdef USE_DEBUG
//| 			struct evbuffer *input;
//| 			size_t total_len;
//|
//| 			input = bufferevent_get_input(evcon->bufev);
//| 			total_len = evbuffer_get_length(input);
//| 			event_debug(("%s: read "EV_SIZE_FMT
//| 				" bytes in EVCON_IDLE state,"
//| 				" resetting connection",
//| 				__func__, EV_SIZE_ARG(total_len)));
//| #endif
//|
//| 			evhttp_connection_reset_(evcon);
//| 		}
//| 		break;
//| 	case EVCON_DISCONNECTED:
//| 	case EVCON_CONNECTING:
//| 	case EVCON_WRITING:
//| 	default:
//| 		event_errx(1, "%s: illegal connection state %d",
//| 			   __func__, evcon->state);
//| 	}
//| }
//|
//| static void
//| evhttp_deferred_read_cb(struct event_callback *cb, void *data)
//| {
//| 	struct evhttp_connection *evcon = data;
//| 	struct bufferevent *bev = evcon->bufev;
//| 	if (bev->readcb)
//| 		(bev->readcb)(evcon->bufev, evcon);
//| }
//|
//| static void
//| evhttp_write_connectioncb(struct evhttp_connection *evcon, void *arg)
//| {
//| 	/* This is after writing the request to the server */
//| 	struct evhttp_request *req = TAILQ_FIRST(&evcon->requests);
//| 	struct evbuffer *output = bufferevent_get_output(evcon->bufev);
//| 	EVUTIL_ASSERT(req != NULL);
//|
//| 	EVUTIL_ASSERT(evcon->state == EVCON_WRITING);
//|
//| 	/* We need to wait until we've written all of our output data before we can
//| 	 * continue */
//| 	if (evbuffer_get_length(output) > 0)
//| 		return;
//|
//| 	/* We are done writing our header and are now expecting the response */
//| 	req->kind = EVHTTP_RESPONSE;
//|
//| 	evhttp_start_read_(evcon);
//| }
//|
//| /*
//|  * Clean up a connection object
//|  */
//|
//| void
//| evhttp_connection_free(struct evhttp_connection *evcon)
//| {
//| 	struct evhttp_request *req;
//| 	int need_close = 0;
//|
//| 	/* notify interested parties that this connection is going down */
//| 	if (evcon->fd != -1) {
//| 		if (evhttp_connected(evcon) && evcon->closecb != NULL)
//| 			(*evcon->closecb)(evcon, evcon->closecb_arg);
//| 	}
//|
//| 	/* remove all requests that might be queued on this
//| 	 * connection.  for server connections, this should be empty.
//| 	 * because it gets dequeued either in evhttp_connection_done or
//| 	 * evhttp_connection_fail_.
//| 	 */
//| 	while ((req = TAILQ_FIRST(&evcon->requests)) != NULL) {
//| 		evhttp_request_free_(evcon, req);
//| 	}
//|
//| 	if (evcon->http_server != NULL) {
//| 		struct evhttp *http = evcon->http_server;
//| 		TAILQ_REMOVE(&http->connections, evcon, next);
//| 	}
//|
//| 	if (event_initialized(&evcon->retry_ev)) {
//| 		event_del(&evcon->retry_ev);
//| 		event_debug_unassign(&evcon->retry_ev);
//| 	}
//|
//| 	event_deferred_cb_cancel_(get_deferred_queue(evcon),
//| 	    &evcon->read_more_deferred_cb);
//|
//| 	if (evcon->bufev != NULL) {
//| 		need_close =
//| 			!(bufferevent_get_options_(evcon->bufev) & BEV_OPT_CLOSE_ON_FREE);
//| 		if (evcon->fd == -1)
//| 			evcon->fd = bufferevent_getfd(evcon->bufev);
//|
//| 		bufferevent_free(evcon->bufev);
//| 	}
//|
//| 	if (evcon->fd != -1) {
//| 		shutdown(evcon->fd, EVUTIL_SHUT_WR);
//| 		if (need_close)
//| 			evutil_closesocket(evcon->fd);
//| 	}
//|
//| 	if (evcon->bind_address != NULL)
//| 		mm_free(evcon->bind_address);
//|
//| 	if (evcon->address != NULL)
//| 		mm_free(evcon->address);
//|
//| 	mm_free(evcon);
//| }
//|
//| void
//| evhttp_connection_free_on_completion(struct evhttp_connection *evcon) {
//| 	evcon->flags |= EVHTTP_CON_AUTOFREE;
//| }
//|
//| void
//| evhttp_connection_set_local_address(struct evhttp_connection *evcon,
//|     const char *address)
//| {
//| 	EVUTIL_ASSERT(evcon->state == EVCON_DISCONNECTED);
//| 	if (evcon->bind_address)
//| 		mm_free(evcon->bind_address);
//| 	if ((evcon->bind_address = mm_strdup(address)) == NULL)
//| 		event_warn("%s: strdup", __func__);
//| }
//|
//| void
//| evhttp_connection_set_local_port(struct evhttp_connection *evcon,
//|     ev_uint16_t port)
//| {
//| 	EVUTIL_ASSERT(evcon->state == EVCON_DISCONNECTED);
//| 	evcon->bind_port = port;
//| }
//|
//| static void
//| evhttp_request_dispatch(struct evhttp_connection* evcon)
//| {
//| 	struct evhttp_request *req = TAILQ_FIRST(&evcon->requests);
//|
//| 	/* this should not usually happy but it's possible */
//| 	if (req == NULL)
//| 		return;
//|
//| 	EVUTIL_ASSERT(req->kind == EVHTTP_REQUEST);
//|
//| 	/* delete possible close detection events */
//| 	evhttp_connection_stop_detectclose(evcon);
//|
//| 	/* we assume that the connection is connected already */
//| 	EVUTIL_ASSERT(evcon->state == EVCON_IDLE);
//|
//| 	evcon->state = EVCON_WRITING;
//|
//| 	/* Create the header from the store arguments */
//| 	evhttp_make_header(evcon, req);
//|
//| 	evhttp_write_buffer(evcon, evhttp_write_connectioncb, NULL);
//| }
//|
//| /* Reset our connection state: disables reading/writing, closes our fd (if
//| * any), clears out buffers, and puts us in state DISCONNECTED. */
//| void
//| evhttp_connection_reset_(struct evhttp_connection *evcon)
//| {
//| 	struct evbuffer *tmp;
//| 	int err;
//|
//| 	bufferevent_setcb(evcon->bufev, NULL, NULL, NULL, NULL);
//|
//| 	/* XXXX This is not actually an optimal fix.  Instead we ought to have
//| 	   an API for "stop connecting", or use bufferevent_setfd to turn off
//| 	   connecting.  But for Libevent 2.0, this seems like a minimal change
//| 	   least likely to disrupt the rest of the bufferevent and http code.
//|
//| 	   Why is this here?  If the fd is set in the bufferevent, and the
//| 	   bufferevent is connecting, then you can't actually stop the
//| 	   bufferevent from trying to connect with bufferevent_disable().  The
//| 	   connect will never trigger, since we close the fd, but the timeout
//| 	   might.  That caused an assertion failure in evhttp_connection_fail_.
//| 	*/
//| 	bufferevent_disable_hard_(evcon->bufev, EV_READ|EV_WRITE);
//|
//| 	if (evcon->fd == -1)
//| 		evcon->fd = bufferevent_getfd(evcon->bufev);
//|
//| 	if (evcon->fd != -1) {
//| 		/* inform interested parties about connection close */
//| 		if (evhttp_connected(evcon) && evcon->closecb != NULL)
//| 			(*evcon->closecb)(evcon, evcon->closecb_arg);
//|
//| 		shutdown(evcon->fd, EVUTIL_SHUT_WR);
//| 		evutil_closesocket(evcon->fd);
//| 		evcon->fd = -1;
//| 	}
//| 	err = bufferevent_setfd(evcon->bufev, -1);
//| 	EVUTIL_ASSERT(!err && "setfd");
//|
//| 	/* we need to clean up any buffered data */
//| 	tmp = bufferevent_get_output(evcon->bufev);
//| 	err = evbuffer_drain(tmp, -1);
//| 	EVUTIL_ASSERT(!err && "drain output");
//| 	tmp = bufferevent_get_input(evcon->bufev);
//| 	err = evbuffer_drain(tmp, -1);
//| 	EVUTIL_ASSERT(!err && "drain input");
//|
//| 	evcon->flags &= ~EVHTTP_CON_READING_ERROR;
//|
//| 	evcon->state = EVCON_DISCONNECTED;
//| }
//|
//| static void
//| evhttp_connection_start_detectclose(struct evhttp_connection *evcon)
//| {
//| 	evcon->flags |= EVHTTP_CON_CLOSEDETECT;
//| 	bufferevent_enable(evcon->bufev, EV_READ);
//| }
//|
//| static void
//| evhttp_connection_stop_detectclose(struct evhttp_connection *evcon)
//| {
//| 	evcon->flags &= ~EVHTTP_CON_CLOSEDETECT;
//| 	bufferevent_disable(evcon->bufev, EV_READ);
//| }
//|
//| static void
//| evhttp_connection_retry(evutil_socket_t fd, short what, void *arg)
//| {
//| 	struct evhttp_connection *evcon = arg;
//|
//| 	evcon->state = EVCON_DISCONNECTED;
//| 	evhttp_connection_connect_(evcon);
//| }
//|
//| static void
//| evhttp_connection_cb_cleanup(struct evhttp_connection *evcon)
//| {
//| 	struct evcon_requestq requests;
//|
//| 	evhttp_connection_reset_(evcon);
//| 	if (evcon->retry_max < 0 || evcon->retry_cnt < evcon->retry_max) {
//| 		struct timeval tv_retry = evcon->initial_retry_timeout;
//| 		int i;
//| 		evtimer_assign(&evcon->retry_ev, evcon->base, evhttp_connection_retry, evcon);
//| 		/* XXXX handle failure from evhttp_add_event */
//| 		for (i=0; i < evcon->retry_cnt; ++i) {
//| 			tv_retry.tv_usec *= 2;
//| 			if (tv_retry.tv_usec > 1000000) {
//| 				tv_retry.tv_usec -= 1000000;
//| 				tv_retry.tv_sec += 1;
//| 			}
//| 			tv_retry.tv_sec *= 2;
//| 			if (tv_retry.tv_sec > 3600) {
//| 				tv_retry.tv_sec = 3600;
//| 				tv_retry.tv_usec = 0;
//| 			}
//| 		}
//| 		event_add(&evcon->retry_ev, &tv_retry);
//| 		evcon->retry_cnt++;
//| 		return;
//| 	}
//|
//| 	/*
//| 	 * User callback can do evhttp_make_request() on the same
//| 	 * evcon so new request will be added to evcon->requests.  To
//| 	 * avoid freeing it prematurely we iterate over the copy of
//| 	 * the queue.
//| 	 */
//| 	TAILQ_INIT(&requests);
//| 	while (TAILQ_FIRST(&evcon->requests) != NULL) {
//| 		struct evhttp_request *request = TAILQ_FIRST(&evcon->requests);
//| 		TAILQ_REMOVE(&evcon->requests, request, next);
//| 		TAILQ_INSERT_TAIL(&requests, request, next);
//| 	}
//|
//| 	/* for now, we just signal all requests by executing their callbacks */
//| 	while (TAILQ_FIRST(&requests) != NULL) {
//| 		struct evhttp_request *request = TAILQ_FIRST(&requests);
//| 		TAILQ_REMOVE(&requests, request, next);
//| 		request->evcon = NULL;
//|
//| 		/* we might want to set an error here */
//| 		request->cb(request, request->cb_arg);
//| 		evhttp_request_free_auto(request);
//| 	}
//| }
//|
//| static void
//| evhttp_connection_read_on_write_error(struct evhttp_connection *evcon,
//|     struct evhttp_request *req)
//| {
//| 	struct evbuffer *buf;
//|
//| 	/** Second time, we can't read anything */
//| 	if (evcon->flags & EVHTTP_CON_READING_ERROR) {
//| 		evcon->flags &= ~EVHTTP_CON_READING_ERROR;
//| 		evhttp_connection_fail_(evcon, EVREQ_HTTP_EOF);
//| 		return;
//| 	}
//|
//| 	req->kind = EVHTTP_RESPONSE;
//|
//| 	buf = bufferevent_get_output(evcon->bufev);
//| 	evbuffer_unfreeze(buf, 1);
//| 	evbuffer_drain(buf, evbuffer_get_length(buf));
//| 	evbuffer_freeze(buf, 1);
//|
//| 	evhttp_start_read_(evcon);
//| 	evcon->flags |= EVHTTP_CON_READING_ERROR;
//| }
//|
//| static void
//| evhttp_error_cb(struct bufferevent *bufev, short what, void *arg)
//| {
//| 	struct evhttp_connection *evcon = arg;
//| 	struct evhttp_request *req = TAILQ_FIRST(&evcon->requests);
//|
//| 	if (evcon->fd == -1)
//| 		evcon->fd = bufferevent_getfd(bufev);
//|
//| 	switch (evcon->state) {
//| 	case EVCON_CONNECTING:
//| 		if (what & BEV_EVENT_TIMEOUT) {
//| 			event_debug(("%s: connection timeout for \"%s:%d\" on "
//| 				EV_SOCK_FMT,
//| 				__func__, evcon->address, evcon->port,
//| 				EV_SOCK_ARG(evcon->fd)));
//| 			evhttp_connection_cb_cleanup(evcon);
//| 			return;
//| 		}
//| 		break;
//|
//| 	case EVCON_READING_BODY:
//| 		if (!req->chunked && req->ntoread < 0
//| 		    && what == (BEV_EVENT_READING|BEV_EVENT_EOF)) {
//| 			/* EOF on read can be benign */
//| 			evhttp_connection_done(evcon);
//| 			return;
//| 		}
//| 		break;
//|
//| 	case EVCON_DISCONNECTED:
//| 	case EVCON_IDLE:
//| 	case EVCON_READING_FIRSTLINE:
//| 	case EVCON_READING_HEADERS:
//| 	case EVCON_READING_TRAILER:
//| 	case EVCON_WRITING:
//| 	default:
//| 		break;
//| 	}
//|
//| 	/* when we are in close detect mode, a read error means that
//| 	 * the other side closed their connection.
//| 	 */
//| 	if (evcon->flags & EVHTTP_CON_CLOSEDETECT) {
//| 		evcon->flags &= ~EVHTTP_CON_CLOSEDETECT;
//| 		EVUTIL_ASSERT(evcon->http_server == NULL);
//| 		/* For connections from the client, we just
//| 		 * reset the connection so that it becomes
//| 		 * disconnected.
//| 		 */
//| 		EVUTIL_ASSERT(evcon->state == EVCON_IDLE);
//| 		evhttp_connection_reset_(evcon);
//|
//| 		/*
//| 		 * If we have no more requests that need completion
//| 		 * and we want to auto-free the connection when all
//| 		 * requests have been completed.
//| 		 */
//| 		if (TAILQ_FIRST(&evcon->requests) == NULL
//| 		  && (evcon->flags & EVHTTP_CON_OUTGOING)
//| 		  && (evcon->flags & EVHTTP_CON_AUTOFREE)) {
//| 			evhttp_connection_free(evcon);
//| 		}
//| 		return;
//| 	}
//|
//| 	if (what & BEV_EVENT_TIMEOUT) {
//| 		evhttp_connection_fail_(evcon, EVREQ_HTTP_TIMEOUT);
//| 	} else if (what & (BEV_EVENT_EOF|BEV_EVENT_ERROR)) {
//| 		if (what & BEV_EVENT_WRITING &&
//| 			evcon->flags & EVHTTP_CON_READ_ON_WRITE_ERROR) {
//| 			evhttp_connection_read_on_write_error(evcon, req);
//| 			return;
//| 		}
//|
//| 		if (what & BEV_EVENT_READING &&
//| 			evcon->flags & EVHTTP_CON_READ_ON_WRITE_ERROR &&
//| 			evbuffer_get_length(bufferevent_get_input(bufev))) {
//| 			event_deferred_cb_schedule_(get_deferred_queue(evcon),
//| 			    &evcon->read_more_deferred_cb);
//| 			return;
//| 		}
//|
//| 		evhttp_connection_fail_(evcon, EVREQ_HTTP_EOF);
//| 	} else if (what == BEV_EVENT_CONNECTED) {
//| 	} else {
//| 		evhttp_connection_fail_(evcon, EVREQ_HTTP_BUFFER_ERROR);
//| 	}
//| }
//|
//| /*
//|  * Event callback for asynchronous connection attempt.
//|  */
//| static void
//| evhttp_connection_cb(struct bufferevent *bufev, short what, void *arg)
//| {
//| 	struct evhttp_connection *evcon = arg;
//| 	int error;
//| 	ev_socklen_t errsz = sizeof(error);
//|
//| 	if (evcon->fd == -1)
//| 		evcon->fd = bufferevent_getfd(bufev);
//|
//| 	if (!(what & BEV_EVENT_CONNECTED)) {
//| 		/* some operating systems return ECONNREFUSED immediately
//| 		 * when connecting to a local address.  the cleanup is going
//| 		 * to reschedule this function call.
//| 		 */
//| #ifndef _WIN32
//| 		if (errno == ECONNREFUSED)
//| 			goto cleanup;
//| #endif
//| 		evhttp_error_cb(bufev, what, arg);
//| 		return;
//| 	}
//|
//| 	if (evcon->fd == -1) {
//| 		event_debug(("%s: bufferevent_getfd returned -1",
//| 			__func__));
//| 		goto cleanup;
//| 	}
//|
//| 	/* Check if the connection completed */
//| 	if (getsockopt(evcon->fd, SOL_SOCKET, SO_ERROR, (void*)&error,
//| 		       &errsz) == -1) {
//| 		event_debug(("%s: getsockopt for \"%s:%d\" on "EV_SOCK_FMT,
//| 			__func__, evcon->address, evcon->port,
//| 			EV_SOCK_ARG(evcon->fd)));
//| 		goto cleanup;
//| 	}
//|
//| 	if (error) {
//| 		event_debug(("%s: connect failed for \"%s:%d\" on "
//| 			EV_SOCK_FMT": %s",
//| 			__func__, evcon->address, evcon->port,
//| 			EV_SOCK_ARG(evcon->fd),
//| 			evutil_socket_error_to_string(error)));
//| 		goto cleanup;
//| 	}
//|
//| 	/* We are connected to the server now */
//| 	event_debug(("%s: connected to \"%s:%d\" on "EV_SOCK_FMT"\n",
//| 			__func__, evcon->address, evcon->port,
//| 			EV_SOCK_ARG(evcon->fd)));
//|
//| 	/* Reset the retry count as we were successful in connecting */
//| 	evcon->retry_cnt = 0;
//| 	evcon->state = EVCON_IDLE;
//|
//| 	/* reset the bufferevent cbs */
//| 	bufferevent_setcb(evcon->bufev,
//| 	    evhttp_read_cb,
//| 	    evhttp_write_cb,
//| 	    evhttp_error_cb,
//| 	    evcon);
//|
//| 	if (!evutil_timerisset(&evcon->timeout)) {
//| 		const struct timeval read_tv = { HTTP_READ_TIMEOUT, 0 };
//| 		const struct timeval write_tv = { HTTP_WRITE_TIMEOUT, 0 };
//| 		bufferevent_set_timeouts(evcon->bufev, &read_tv, &write_tv);
//| 	} else {
//| 		bufferevent_set_timeouts(evcon->bufev, &evcon->timeout, &evcon->timeout);
//| 	}
//|
//| 	/* try to start requests that have queued up on this connection */
//| 	evhttp_request_dispatch(evcon);
//| 	return;
//|
//|  cleanup:
//| 	evhttp_connection_cb_cleanup(evcon);
//| }
//|
//| /*
//|  * Check if we got a valid response code.
//|  */
//|
//| static int
//| evhttp_valid_response_code(int code)
//| {
//| 	if (code == 0)
//| 		return (0);
//|
//| 	return (1);
//| }
//|
//| static int
//| evhttp_parse_http_version(const char *version, struct evhttp_request *req)
//| {
// `version` is a C string. Sets req->major and req->minor on success.
pub(crate) fn evhttp_parse_http_version(version: &[u8], req: &mut EvhttpRequest) -> i32 {
    //| 	int major, minor;
    //| 	char ch;
    //| 	int n = sscanf(version, "HTTP/%d.%d%c", &major, &minor, &ch);
    // sscanf(version, "HTTP/%d.%d%c", ...): the literal, %d, '.', %d, then %c takes any one more byte
    let version = cstr(version);
    let mut n = 0;
    let (mut major, mut minor) = (0, 0);
    if version.starts_with(b"HTTP/") {
        if let Some((v, i)) = c_scan_d(version, 5) {
            major = v;
            n = 1;
            if at(version, i as isize) == b'.' {
                if let Some((v, j)) = c_scan_d(version, i + 1) {
                    minor = v;
                    n = 2;
                    if j < version.len() {
                        n = 3;
                    }
                }
            }
        }
    }
    //| 	if (n != 2 || major > 1) {
    //| 		event_debug(("%s: bad version %s on message %p from %s",
    //| 			__func__, version, req, req->remote_host));
    //| 		return (-1);
    //| 	}
    //| 	req->major = major;
    //| 	req->minor = minor;
    //| 	return (0);
    //| }
    //|
    if n != 2 || major > 1 {
        return -1;
    }
    req.major = major;
    req.minor = minor;
    0
}

// [no-equivalent: evhttp_parse_response_line (http.c 1680-1714): a server connection reads requests only]

// [no-equivalent: third-party/libevent/http.c 1679-1715: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| /* Parses the status line of a web server */
//|
//| static int
//| evhttp_parse_response_line(struct evhttp_request *req, char *line)
//| {
//| 	char *protocol;
//| 	char *number;
//| 	const char *readable = "";
//|
//| 	protocol = strsep(&line, " ");
//| 	if (line == NULL)
//| 		return (-1);
//| 	number = strsep(&line, " ");
//| 	if (line != NULL)
//| 		readable = line;
//|
//| 	if (evhttp_parse_http_version(protocol, req) < 0)
//| 		return (-1);
//|
//| 	req->response_code = atoi(number);
//| 	if (!evhttp_valid_response_code(req->response_code)) {
//| 		event_debug(("%s: bad response code \"%s\"",
//| 			__func__, number));
//| 		return (-1);
//| 	}
//|
//| 	if (req->response_code_line != NULL)
//| 		mm_free(req->response_code_line);
//| 	if ((req->response_code_line = mm_strdup(readable)) == NULL) {
//| 		event_warn("%s: strdup", __func__);
//| 		return (-1);
//| 	}
//|
//| 	return (0);
//| }
//|
//| /* Parse the first line of a HTTP request */
//|
//| static int
//| evhttp_parse_request_line(struct evhttp_request *req, char *line, size_t len)
//| {
//| 	char *eos = line + len;
//| 	char *method;
//| 	char *uri;
//| 	char *version;
//| 	const char *hostname;
//| 	const char *scheme;
//| 	size_t method_len;
//| 	enum evhttp_cmd_type type;
//|
// `line` is the line evbuffer_readln returned (`len` bytes, it may hold NUL bytes).
pub(crate) fn evhttp_parse_request_line(req: &mut EvhttpRequest, line: &[u8], len: usize) -> i32 {
    let mut b: Vec<u8> = line[..len].to_vec();
    b.push(0);
    let mut len = len;
    let mut eos = len;

    //| 	while (eos > line && *(eos-1) == ' ') {
    //| 		*(eos-1) = '\0';
    //| 		--eos;
    //| 		--len;
    //| 	}
    //| 	if (len < strlen("GET / HTTP/1.0"))
    //| 		return -1;
    while eos > 0 && b[eos - 1] == b' ' {
        b[eos - 1] = 0;
        eos -= 1;
        len -= 1;
    }
    if len < b"GET / HTTP/1.0".len() {
        return -1;
    }

    //|
    //| 	/* Parse the request line */
    //| 	method = strsep(&line, " ");
    //| 	if (!line)
    //| 		return -1;
    let Some(sp) = cstr(&b).iter().position(|&c| c == b' ') else {
        return -1;
    };
    b[sp] = 0;
    let method = 0usize;
    //| 	uri = line;
    //| 	version = strrchr(uri, ' ');
    //| 	if (!version || uri == version)
    //| 		return -1;
    //| 	*version = '\0';
    //| 	version++;
    let uri = sp + 1;
    let Some(v) = cstr(&b[uri..]).iter().rposition(|&c| c == b' ') else {
        return -1;
    };
    let version = uri + v;
    if uri == version {
        return -1;
    }
    b[version] = 0;
    let version = version + 1;

    //|
    //| 	method_len = (uri - method) - 1;
    //| 	type       = EVHTTP_REQ_UNKNOWN_;
    let method_len = (uri - method) - 1;
    let m = |i: usize| b[method + i];
    let mut type_ = Method::Unknown;

    //|
    //| 	/* First line */
    //| 	switch (method_len) {
    match method_len {
        //| 	    case 3:
        //| 		/* The length of the method string is 3, meaning it can only be one of two methods: GET or PUT */
        //|
        //| 		/* Since both GET and PUT share the same character 'T' at the end,
        //| 		 * if the string doesn't have 'T', we can immediately determine this
        //| 		 * is an invalid HTTP method */
        //|
        //| 		if (method[2] != 'T') {
        //| 		    break;
        //| 		}
        //|
        3 => 'case: {
            if m(2) != b'T' {
                break 'case;
            }
            //| 		switch (*method) {
            //| 		    case 'G':
            //| 			/* This first byte is 'G', so make sure the next byte is
            //| 			 * 'E', if it isn't then this isn't a valid method */
            //|
            //| 			if (method[1] == 'E') {
            //| 			    type = EVHTTP_REQ_GET;
            //| 			}
            //|
            //| 			break;
            match m(0) {
                b'G' => {
                    if m(1) == b'E' {
                        type_ = Method::Get;
                    }
                }
                //| 		    case 'P':
                //| 			/* First byte is P, check second byte for 'U', if not,
                //| 			 * we know it's an invalid method */
                //| 			if (method[1] == 'U') {
                //| 			    type = EVHTTP_REQ_PUT;
                //| 			}
                //| 			break;
                b'P' => {
                    if m(1) == b'U' {
                        type_ = Method::Put;
                    }
                }
                //| 		    default:
                //| 			break;
                //| 		}
                //| 		break;
                _ => {}
            }
        }
        //| 	    case 4:
        //| 		/* The method length is 4 bytes, leaving only the methods "POST" and "HEAD" */
        //| 		switch (*method) {
        //| 		    case 'P':
        //| 			if (method[3] == 'T' && method[2] == 'S' && method[1] == 'O') {
        //| 			    type = EVHTTP_REQ_POST;
        //| 			}
        //| 			break;
        4 => match m(0) {
            b'P' => {
                if m(3) == b'T' && m(2) == b'S' && m(1) == b'O' {
                    type_ = Method::Post;
                }
            }
            //| 		    case 'H':
            //| 			if (method[3] == 'D' && method[2] == 'A' && method[1] == 'E') {
            //| 			    type = EVHTTP_REQ_HEAD;
            //| 			}
            //| 			break;
            b'H' => {
                if m(3) == b'D' && m(2) == b'A' && m(1) == b'E' {
                    type_ = Method::Head;
                }
            }
            //| 		    default:
            //| 			break;
            //| 		}
            //| 		break;
            _ => {}
        },
        //| 	    case 5:
        //| 		/* Method length is 5 bytes, which can only encompass PATCH and TRACE */
        //| 		switch (*method) {
        //| 		    case 'P':
        //| 			if (method[4] == 'H' && method[3] == 'C' && method[2] == 'T' && method[1] == 'A') {
        //| 			    type = EVHTTP_REQ_PATCH;
        //| 			}
        //| 			break;
        5 => match m(0) {
            b'P' => {
                if m(4) == b'H' && m(3) == b'C' && m(2) == b'T' && m(1) == b'A' {
                    type_ = Method::Patch;
                }
            }
            //| 		    case 'T':
            //| 			if (method[4] == 'E' && method[3] == 'C' && method[2] == 'A' && method[1] == 'R') {
            //| 			    type = EVHTTP_REQ_TRACE;
            //| 			}
            //|
            //| 			break;
            b'T' => {
                if m(4) == b'E' && m(3) == b'C' && m(2) == b'A' && m(1) == b'R' {
                    type_ = Method::Trace;
                }
            }
            //| 		    default:
            //| 			break;
            //| 		}
            //| 		break;
            _ => {}
        },
        //| 	    case 6:
        //| 		/* Method length is 6, only valid method 6 bytes in length is DELEte */
        //|
        //| 		/* If the first byte isn't 'D' then it's invalid */
        //| 		if (*method != 'D') {
        //| 		    break;
        //| 		}
        6 => 'case: {
            if m(0) != b'D' {
                break 'case;
            }
            //|
            //| 		if (method[5] == 'E' && method[4] == 'T' && method[3] == 'E' && method[2] == 'L' && method[1] == 'E') {
            //| 		    type = EVHTTP_REQ_DELETE;
            //| 		}
            //|
            //| 		break;
            if m(5) == b'E' && m(4) == b'T' && m(3) == b'E' && m(2) == b'L' && m(1) == b'E' {
                type_ = Method::Delete;
            }
        }
        //| 	    case 7:
        //| 		/* Method length is 7, only valid methods are "OPTIONS" and "CONNECT" */
        //| 		switch (*method) {
        //| 		    case 'O':
        //| 			if (method[6] == 'S' && method[5] == 'N' && method[4] == 'O' &&
        //| 				method[3] == 'I' && method[2] == 'T' && method[1] == 'P') {
        //| 			    type = EVHTTP_REQ_OPTIONS;
        //| 			}
        //|
        //| 		       	break;
        7 => match m(0) {
            b'O' => {
                if m(6) == b'S'
                    && m(5) == b'N'
                    && m(4) == b'O'
                    && m(3) == b'I'
                    && m(2) == b'T'
                    && m(1) == b'P'
                {
                    type_ = Method::Options;
                }
            }
            //| 		    case 'C':
            //| 			if (method[6] == 'T' && method[5] == 'C' && method[4] == 'E' &&
            //| 				method[3] == 'N' && method[2] == 'N' && method[1] == 'O') {
            //| 			    type = EVHTTP_REQ_CONNECT;
            //| 			}
            //|
            //| 			break;
            b'C' => {
                if m(6) == b'T'
                    && m(5) == b'C'
                    && m(4) == b'E'
                    && m(3) == b'N'
                    && m(2) == b'N'
                    && m(1) == b'O'
                {
                    type_ = Method::Connect;
                }
            }
            //| 		    default:
            //| 			break;
            //| 		}
            //| 		break;
            _ => {}
        },
        //| 	} /* switch */
        _ => {}
    }

    //|
    //| 	if ((int)type == EVHTTP_REQ_UNKNOWN_) {
    //| 	        event_debug(("%s: bad method %s on request %p from %s",
    //| 			__func__, method, req, req->remote_host));
    //|                 /* No error yet; we'll give a better error later when
    //|                  * we see that req->type is unsupported. */
    //| 	}
    // [no-equivalent: event_debug]
    //|
    //| 	req->type = type;
    req.type_ = Some(type_);

    //|
    //| 	if (evhttp_parse_http_version(version, req) < 0)
    //| 		return -1;
    if evhttp_parse_http_version(&b[version..], req) < 0 {
        return -1;
    }

    //|
    //| 	if ((req->uri = mm_strdup(uri)) == NULL) {
    //| 		event_debug(("%s: mm_strdup", __func__));
    //| 		return -1;
    //| 	}
    req.uri = Some(strdup_at(&b, uri as isize));

    //|
    //| 	if (type == EVHTTP_REQ_CONNECT) {
    //| 		if ((req->uri_elems = evhttp_uri_parse_authority(req->uri)) == NULL) {
    //| 			return -1;
    //| 		}
    if type_ == Method::Connect {
        // evhttp_uri_parse_authority works on req->uri itself (parse_authority may write a NUL over its '@')
        let mut ub = c_buf(req.uri.as_deref().unwrap_or_default());
        let parsed = evhttp_uri_parse_authority(&mut ub);
        req.uri = Some(cstr(&ub).to_vec());
        req.uri_elems = parsed;
        if req.uri_elems.is_none() {
            return -1;
        }
        //| 	} else {
        //| 		if ((req->uri_elems = evhttp_uri_parse_with_flags(req->uri,
        //| 			    EVHTTP_URI_NONCONFORMANT)) == NULL) {
        //| 			return -1;
        //| 		}
        //| 	}
    } else {
        req.uri_elems = evhttp_uri_parse_with_flags(
            req.uri.as_deref().unwrap_or_default(),
            EVHTTP_URI_NONCONFORMANT,
        );
        if req.uri_elems.is_none() {
            return -1;
        }
    }

    //|
    //| 	/* If we have an absolute-URI, check to see if it is an http request
    //| 	   for a known vhost or server alias. If we don't know about this
    //| 	   host, we consider it a proxy request. */
    //| 	scheme = evhttp_uri_get_scheme(req->uri_elems);
    //| 	hostname = evhttp_uri_get_host(req->uri_elems);
    //| 	if (scheme && (!evutil_ascii_strcasecmp(scheme, "http") ||
    //| 		       !evutil_ascii_strcasecmp(scheme, "https")) &&
    //| 	    hostname &&
    //| 	    !evhttp_find_vhost(req->evcon->http_server, NULL, hostname))
    //| 		req->flags |= EVHTTP_PROXY_REQUEST;
    let elems = req.uri_elems.as_ref().expect("set above");
    let scheme = elems.scheme.as_deref();
    let hostname = elems.host.as_deref();
    if let (Some(scheme), Some(hostname)) = (scheme, hostname) {
        if (evutil_ascii_strcasecmp(scheme, b"http") == 0
            || evutil_ascii_strcasecmp(scheme, b"https") == 0)
            && !evhttp_find_vhost(hostname)
        {
            req.flags |= EVHTTP_PROXY_REQUEST;
        }
    }

    //|
    //| 	return 0;
    //| }
    0
}

// [no-equivalent: third-party/libevent/http.c 1897-1897: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| const char *
//| evhttp_find_header(const struct evkeyvalq *headers, const char *key)
//| {
pub(crate) fn evhttp_find_header<'a>(headers: &'a Evkeyvalq, key: &[u8]) -> Option<&'a [u8]> {
    //| 	struct evkeyval *header;
    //|
    //| 	TAILQ_FOREACH(header, headers, next) {
    //| 		if (evutil_ascii_strcasecmp(header->key, key) == 0)
    //| 			return (header->value);
    //| 	}
    //|
    //| 	return (NULL);
    //| }
    headers
        .0
        .iter()
        .find(|(k, _)| evutil_ascii_strcasecmp(k, key) == 0)
        .map(|(_, v)| v.as_slice())
}

// [no-equivalent: third-party/libevent/http.c 1910-1910: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| void
//| evhttp_clear_headers(struct evkeyvalq *headers)
//| {
pub(crate) fn evhttp_clear_headers(headers: &mut Evkeyvalq) {
    //| 	struct evkeyval *header;
    //|
    //| 	for (header = TAILQ_FIRST(headers);
    //| 	    header != NULL;
    //| 	    header = TAILQ_FIRST(headers)) {
    //| 		TAILQ_REMOVE(headers, header, next);
    //| 		mm_free(header->key);
    //| 		mm_free(header->value);
    //| 		mm_free(header);
    //| 	}
    //| }
    headers.0.clear();
}

// [no-equivalent: third-party/libevent/http.c 1925-1925: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /*
//|  * Returns 0,  if the header was successfully removed.
//|  * Returns -1, if the header could not be found.
//|  */
//|
//| int
//| evhttp_remove_header(struct evkeyvalq *headers, const char *key)
//| {
pub(crate) fn evhttp_remove_header(headers: &mut Evkeyvalq, key: &[u8]) -> i32 {
    //| 	struct evkeyval *header;
    //|
    //| 	TAILQ_FOREACH(header, headers, next) {
    //| 		if (evutil_ascii_strcasecmp(header->key, key) == 0)
    //| 			break;
    //| 	}
    //|
    //| 	if (header == NULL)
    //| 		return (-1);
    let Some(i) = headers
        .0
        .iter()
        .position(|(k, _)| evutil_ascii_strcasecmp(k, key) == 0)
    else {
        return -1;
    };
    //|
    //| 	/* Free and remove the header that we found */
    //| 	TAILQ_REMOVE(headers, header, next);
    //| 	mm_free(header->key);
    //| 	mm_free(header->value);
    //| 	mm_free(header);
    //|
    //| 	return (0);
    //| }
    headers.0.remove(i);
    0
}

// [no-equivalent: third-party/libevent/http.c 1952-1952: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static int
//| evhttp_header_is_valid_value(const char *value)
//| {
fn evhttp_header_is_valid_value(value: &[u8]) -> bool {
    //| 	const char *p = value;
    //|
    let value = cstr(value);
    let mut p = 0usize;
    //| 	while ((p = strpbrk(p, "\r\n")) != NULL) {
    while let Some(off) = value[p..].iter().position(|&c| c == b'\r' || c == b'\n') {
        p += off;
        //| 		/* we really expect only one new line */
        //| 		p += strspn(p, "\r\n");
        while p < value.len() && (value[p] == b'\r' || value[p] == b'\n') {
            p += 1;
        }
        //| 		/* we expect a space or tab for continuation */
        //| 		if (*p != ' ' && *p != '\t')
        //| 			return (0);
        if at(value, p as isize) != b' ' && at(value, p as isize) != b'\t' {
            return false;
        }
        //| 	}
    }
    //| 	return (1);
    //| }
    true
}

// [no-equivalent: third-party/libevent/http.c 1967-1967: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| int
//| evhttp_add_header(struct evkeyvalq *headers,
//|     const char *key, const char *value)
//| {
// Both arguments are C strings (cut at their first NUL, as strchr and mm_strdup read them).
pub(crate) fn evhttp_add_header(headers: &mut Evkeyvalq, key: &[u8], value: &[u8]) -> i32 {
    //| 	event_debug(("%s: key: %s val: %s\n", __func__, key, value));
    //|
    let (key, value) = (cstr(key), cstr(value));
    //| 	if (strchr(key, '\r') != NULL || strchr(key, '\n') != NULL) {
    //| 		/* drop illegal headers */
    //| 		event_debug(("%s: dropping illegal header key\n", __func__));
    //| 		return (-1);
    //| 	}
    if key.contains(&b'\r') || key.contains(&b'\n') {
        return -1;
    }

    //|
    //| 	if (!evhttp_header_is_valid_value(value)) {
    //| 		event_debug(("%s: dropping illegal header value\n", __func__));
    //| 		return (-1);
    //| 	}
    if !evhttp_header_is_valid_value(value) {
        return -1;
    }

    //|
    //| 	return (evhttp_add_header_internal(headers, key, value));
    //| }
    evhttp_add_header_internal(headers, key, value)
}

// [no-equivalent: third-party/libevent/http.c 1987-1987: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static int
//| evhttp_add_header_internal(struct evkeyvalq *headers,
//|     const char *key, const char *value)
fn evhttp_add_header_internal(headers: &mut Evkeyvalq, key: &[u8], value: &[u8]) -> i32 {
    //| {
    //| 	struct evkeyval *header = mm_calloc(1, sizeof(struct evkeyval));
    //| 	if (header == NULL) {
    //| 		event_warn("%s: calloc", __func__);
    //| 		return (-1);
    //| 	}
    //| 	if ((header->key = mm_strdup(key)) == NULL) {
    //| 		mm_free(header);
    //| 		event_warn("%s: strdup", __func__);
    //| 		return (-1);
    //| 	}
    //| 	if ((header->value = mm_strdup(value)) == NULL) {
    //| 		mm_free(header->key);
    //| 		mm_free(header);
    //| 		event_warn("%s: strdup", __func__);
    //| 		return (-1);
    //| 	}
    //|
    // [no-equivalent: the calloc and strdup failure branches]
    //| 	TAILQ_INSERT_TAIL(headers, header, next);
    //|
    //| 	return (0);
    //| }
    headers.0.push((cstr(key).to_vec(), cstr(value).to_vec()));
    0
}

// [no-equivalent: third-party/libevent/http.c 2013-2013: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /*
//|  * Parses header lines from a request or a response into the specified
//|  * request object given an event buffer.
//|  *
//|  * Returns
//|  *   DATA_CORRUPTED      on error
//|  *   MORE_DATA_EXPECTED  when we need to read more headers
//|  *   ALL_DATA_READ       when all headers have been read.
//|  */
//|
//| enum message_read_status
//| evhttp_parse_firstline_(struct evhttp_request *req, struct evbuffer *buffer)
//| {
// RS-18 (C115): by design, MAX_HEADERS_SIZE = usize::MAX is libevent's unlimited default (http.c:3678); the check is always false (UB-rpc_server-002).
#[allow(clippy::absurd_extreme_comparisons)]
pub(crate) fn evhttp_parse_firstline_(
    req: &mut EvhttpRequest,
    buffer: &mut Vec<u8>,
) -> MessageReadStatus {
    //| 	char *line;
    //| 	enum message_read_status status = ALL_DATA_READ;
    //|
    //| 	size_t len;
    //| 	/* XXX try */
    let mut status = MessageReadStatus::AllDataRead;

    //| 	line = evbuffer_readln(buffer, &len, EVBUFFER_EOL_CRLF);
    //| 	if (line == NULL) {
    //| 		if (req->evcon != NULL &&
    //| 		    evbuffer_get_length(buffer) > req->evcon->max_headers_size)
    //| 			return (DATA_TOO_LONG);
    //| 		else
    //| 			return (MORE_DATA_EXPECTED);
    //| 	}
    let Some(line) = evbuffer_readln_crlf(buffer) else {
        if buffer.len() > MAX_HEADERS_SIZE {
            return MessageReadStatus::DataTooLong;
        } else {
            return MessageReadStatus::MoreDataExpected;
        }
    };
    let len = line.len();

    //|
    //| 	if (req->evcon != NULL && len > req->evcon->max_headers_size) {
    //| 		mm_free(line);
    //| 		return (DATA_TOO_LONG);
    //| 	}
    //|
    if len > MAX_HEADERS_SIZE {
        return MessageReadStatus::DataTooLong;
    }

    //| 	req->headers_size = len;
    //|
    req.headers_size = len;

    //| 	switch (req->kind) {
    //| 	case EVHTTP_REQUEST:
    //| 		if (evhttp_parse_request_line(req, line, len) == -1)
    //| 			status = DATA_CORRUPTED;
    //| 		break;
    match req.kind {
        EvhttpRequestKind::Request => {
            if evhttp_parse_request_line(req, &line, len) == -1 {
                status = MessageReadStatus::DataCorrupted;
            }
        }
        //| 	case EVHTTP_RESPONSE:
        //| 		if (evhttp_parse_response_line(req, line) == -1)
        //| 			status = DATA_CORRUPTED;
        //| 		break;
        //| 	default:
        //| 		status = DATA_CORRUPTED;
        //| 	}
        // [no-equivalent: the EVHTTP_RESPONSE case (evhttp_parse_response_line): a server connection reads requests]
        EvhttpRequestKind::Response => status = MessageReadStatus::DataCorrupted,
    }

    //|
    //| 	mm_free(line);
    //| 	return (status);
    //| }
    status
}

// [no-equivalent: third-party/libevent/http.c 2064-2064: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static int
//| evhttp_append_to_last_header(struct evkeyvalq *headers, char *line)
//| {
// `line` is a C string (the continuation line, from its leading SP or HT).
fn evhttp_append_to_last_header(headers: &mut Evkeyvalq, line: &[u8]) -> i32 {
    //| 	struct evkeyval *header = TAILQ_LAST(headers, evkeyvalq);
    //| 	char *newval;
    //| 	size_t old_len, line_len;
    //|
    //| 	if (header == NULL)
    //| 		return (-1);
    let Some(header) = headers.0.last_mut() else {
        return -1;
    };

    //|
    //| 	old_len = strlen(header->value);
    //|
    let old_len = header.1.len();

    //| 	/* Strip space from start and end of line. */
    //| 	while (*line == ' ' || *line == '\t')
    //| 		++line;
    //| 	evutil_rtrim_lws_(line);
    let mut b = c_buf(line);
    let mut l = 0usize;
    while b[l] == b' ' || b[l] == b'\t' {
        l += 1;
    }
    evutil_rtrim_lws_(&mut b, l);

    //|
    //| 	line_len = strlen(line);
    //|
    let line = cstr(&b[l..]);

    //| 	newval = mm_realloc(header->value, old_len + line_len + 2);
    //| 	if (newval == NULL)
    //| 		return (-1);
    //|
    //| 	newval[old_len] = ' ';
    //| 	memcpy(newval + old_len + 1, line, line_len + 1);
    //| 	header->value = newval;
    //|
    //| 	return (0);
    //| }
    // [no-equivalent: the mm_realloc failure branch]
    let mut newval = Vec::with_capacity(old_len + line.len() + 1);
    newval.extend_from_slice(&header.1);
    newval.push(b' ');
    newval.extend_from_slice(line);
    header.1 = newval;
    0
}

// [no-equivalent: third-party/libevent/http.c 2094-2094: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| enum message_read_status
//| evhttp_parse_headers_(struct evhttp_request *req, struct evbuffer* buffer)
//| {
//| 	enum message_read_status errcode = DATA_CORRUPTED;
//| 	char *line;
//| 	enum message_read_status status = MORE_DATA_EXPECTED;
//|
//| 	struct evkeyvalq* headers = req->input_headers;
//| 	size_t len;
// Reads header lines into req->input_headers (the request headers, or the trailer after a chunked body).
// RS-18 (C115): by design, MAX_HEADERS_SIZE = usize::MAX is libevent's unlimited default (http.c:3678); the check is always false (UB-rpc_server-002).
#[allow(clippy::absurd_extreme_comparisons)]
pub(crate) fn evhttp_parse_headers_(
    req: &mut EvhttpRequest,
    buffer: &mut Vec<u8>,
) -> MessageReadStatus {
    let mut errcode = MessageReadStatus::DataCorrupted;
    let mut status = MessageReadStatus::MoreDataExpected;
    //| 	while ((line = evbuffer_readln(buffer, &len, EVBUFFER_EOL_CRLF))
    //| 	       != NULL) {
    //| 		char *skey, *svalue;
    //|
    while let Some(line) = evbuffer_readln_crlf(buffer) {
        let len = line.len();
        //| 		req->headers_size += len;
        //|
        req.headers_size = req.headers_size.wrapping_add(len);

        //| 		if (req->evcon != NULL &&
        //| 		    req->headers_size > req->evcon->max_headers_size) {
        //| 			errcode = DATA_TOO_LONG;
        //| 			goto error;
        //| 		}
        if req.headers_size > MAX_HEADERS_SIZE {
            errcode = MessageReadStatus::DataTooLong;
            return errcode;
        }

        //|
        //| 		if (*line == '\0') { /* Last header - Done */
        //| 			status = ALL_DATA_READ;
        //| 			mm_free(line);
        //| 			break;
        //| 		}
        if at(&line, 0) == 0 {
            status = MessageReadStatus::AllDataRead;
            break;
        }

        //|
        //| 		/* Check if this is a continuation line */
        //| 		if (*line == ' ' || *line == '\t') {
        //| 			if (evhttp_append_to_last_header(headers, line) == -1)
        //| 				goto error;
        //| 			mm_free(line);
        //| 			continue;
        //| 		}
        if line[0] == b' ' || line[0] == b'\t' {
            if evhttp_append_to_last_header(&mut req.input_headers, &line) == -1 {
                return errcode;
            }
            continue;
        }

        //|
        //| 		/* Processing of header lines */
        //| 		svalue = line;
        //| 		skey = strsep(&svalue, ":");
        //| 		if (svalue == NULL)
        //| 			goto error;
        let mut b = c_buf(&line);
        let Some(colon) = cstr(&b).iter().position(|&c| c == b':') else {
            return errcode;
        };
        b[colon] = 0;
        let skey = 0usize;
        let mut svalue = colon + 1;

        //|
        //| 		svalue += strspn(svalue, " ");
        //| 		evutil_rtrim_lws_(svalue);
        while b[svalue] == b' ' {
            svalue += 1;
        }
        evutil_rtrim_lws_(&mut b, svalue);

        //|
        //| 		if (evhttp_add_header(headers, skey, svalue) == -1)
        //| 			goto error;
        //|
        let (key, value) = (strdup_at(&b, skey as isize), strdup_at(&b, svalue as isize));
        if evhttp_add_header(&mut req.input_headers, &key, &value) == -1 {
            return errcode;
        }

        //| 		mm_free(line);
        //| 	}
    }

    //|
    //| 	if (status == MORE_DATA_EXPECTED) {
    //| 		if (req->evcon != NULL &&
    //| 		req->headers_size + evbuffer_get_length(buffer) > req->evcon->max_headers_size)
    //| 			return (DATA_TOO_LONG);
    //| 	}
    if status == MessageReadStatus::MoreDataExpected
        && req.headers_size.wrapping_add(buffer.len()) > MAX_HEADERS_SIZE
    {
        return MessageReadStatus::DataTooLong;
    }

    //|
    //| 	return (status);
    //|
    //|  error:
    //| 	mm_free(line);
    //| 	return (errcode);
    //| }
    status
}

// [no-equivalent: third-party/libevent/http.c 2157-2157: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static int
//| evhttp_get_body_length(struct evhttp_request *req)
//| {
//| 	struct evkeyvalq *headers = req->input_headers;
//| 	const char *content_length;
//| 	const char *connection;
//|
pub(crate) fn evhttp_get_body_length(req: &mut EvhttpRequest) -> i32 {
    //| 	content_length = evhttp_find_header(headers, "Content-Length");
    //| 	connection = evhttp_find_header(headers, "Connection");
    //|
    let content_length = evhttp_find_header(&req.input_headers, b"Content-Length");
    let connection = evhttp_find_header(&req.input_headers, b"Connection");

    //| 	if (content_length == NULL && connection == NULL)
    //| 		req->ntoread = -1;
    //| 	else if (content_length == NULL &&
    //| 	    evutil_ascii_strcasecmp(connection, "Close") != 0) {
    //| 		req->ntoread = 0;
    //| 	} else if (content_length == NULL) {
    //| 		req->ntoread = -1;
    match (content_length, connection) {
        (None, None) => req.ntoread = -1,
        (None, Some(connection)) if evutil_ascii_strcasecmp(connection, b"Close") != 0 => {
            req.ntoread = 0
        }
        (None, Some(_)) => req.ntoread = -1,
        //| 	} else {
        //| 		char *endp;
        //| 		ev_int64_t ntoread = evutil_strtoll(content_length, &endp, 10);
        //| 		if (*content_length == '\0' || *endp != '\0' || ntoread < 0) {
        //| 			event_debug(("%s: illegal content length: %s",
        //| 				__func__, content_length));
        //| 			return (-1);
        //| 		}
        //| 		req->ntoread = ntoread;
        //| 	}
        (Some(content_length), _) => {
            let (ntoread, endp) = evutil_strtoll(content_length, 10);
            if at(content_length, 0) == 0 || at(content_length, endp as isize) != 0 || ntoread < 0 {
                return -1;
            }
            req.ntoread = ntoread;
        }
    }

    //|
    //| 	event_debug(("%s: bytes to read: "EV_I64_FMT" (in buffer "EV_SIZE_FMT")\n",
    //| 		__func__, EV_I64_ARG(req->ntoread),
    //| 		EV_SIZE_ARG(evbuffer_get_length(bufferevent_get_input(req->evcon->bufev)))));
    //|
    //| 	return (0);
    //| }
    // [no-equivalent: event_debug]
    0
}

// [no-equivalent: third-party/libevent/http.c 2192-2192: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static int
//| evhttp_method_may_have_body(enum evhttp_cmd_type type)
//| {
pub(crate) fn evhttp_method_may_have_body(type_: Option<Method>) -> bool {
    //| 	switch (type) {
    //| 	case EVHTTP_REQ_POST:
    //| 	case EVHTTP_REQ_PUT:
    //| 	case EVHTTP_REQ_PATCH:
    //|
    //| 	case EVHTTP_REQ_GET:
    //| 	case EVHTTP_REQ_DELETE:
    //| 	case EVHTTP_REQ_OPTIONS:
    //| 	case EVHTTP_REQ_CONNECT:
    //| 		return 1;
    //|
    //| 	case EVHTTP_REQ_TRACE:
    //| 	case EVHTTP_REQ_HEAD:
    //| 	default:
    //| 		return 0;
    //| 	}
    //| }
    match type_ {
        Some(
            Method::Post
            | Method::Put
            | Method::Patch
            | Method::Get
            | Method::Delete
            | Method::Options
            | Method::Connect,
        ) => true,
        Some(Method::Trace | Method::Head | Method::Unknown) | None => false,
    }
}

// [no-equivalent: third-party/libevent/http.c 2213-2213: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static void
//| evhttp_get_body(struct evhttp_connection *evcon, struct evhttp_request *req)
//| {
//| 	const char *xfer_enc;
//|
// `out` is the connection's output buffer (for the 100 Continue line).
// RS-18 (C115): by design, MAX_BODY_SIZE = u64::MAX is libevent's unlimited default (http.c:3679); the limit check is always false (UB-rpc_server-002).
#[allow(clippy::absurd_extreme_comparisons)]
pub(crate) fn evhttp_get_body(
    state: &mut EvconState,
    req: &mut EvhttpRequest,
    buf: &mut Vec<u8>,
    out: &mut Vec<u8>,
) -> ReadAction {
    //| 	/* If this is a request without a body, then we are done */
    //| 	if (req->kind == EVHTTP_REQUEST &&
    //| 	    !evhttp_method_may_have_body(req->type)) {
    //| 		evhttp_connection_done(evcon);
    //| 		return;
    //| 	}
    if req.kind == EvhttpRequestKind::Request && !evhttp_method_may_have_body(req.type_) {
        return ReadAction::Done;
    }
    //| 	evcon->state = EVCON_READING_BODY;
    //| 	xfer_enc = evhttp_find_header(req->input_headers, "Transfer-Encoding");
    //| 	if (xfer_enc != NULL && evutil_ascii_strcasecmp(xfer_enc, "chunked") == 0) {
    //| 		req->chunked = 1;
    //| 		req->ntoread = -1;
    *state = EvconState::ReadingBody;
    let xfer_enc = evhttp_find_header(&req.input_headers, b"Transfer-Encoding");
    if xfer_enc.is_some_and(|x| evutil_ascii_strcasecmp(x, b"chunked") == 0) {
        req.chunked = true;
        req.ntoread = -1;
        //| 	} else {
        //| 		if (evhttp_get_body_length(req) == -1) {
        //| 			evhttp_connection_fail_(evcon, EVREQ_HTTP_INVALID_HEADER);
        //| 			return;
        //| 		}
    } else {
        if evhttp_get_body_length(req) == -1 {
            return ReadAction::Fail(EvhttpRequestError::InvalidHeader);
        }
        //| 		if (req->kind == EVHTTP_REQUEST && req->ntoread < 1) {
        //| 			/* An incoming request with no content-length and no
        //| 			 * transfer-encoding has no body. */
        //| 			evhttp_connection_done(evcon);
        //| 			return;
        //| 		}
        //| 	}
        if req.kind == EvhttpRequestKind::Request && req.ntoread < 1 {
            return ReadAction::Done;
        }
    }

    //|
    //| 	/* Should we send a 100 Continue status line? */
    //| 	switch (evhttp_have_expect(req, 1)) {
    //| 		case CONTINUE:
    match evhttp_have_expect(req, true) {
        Expect::Continue => {
            //| 				/* XXX It would be nice to do some sanity
            //| 				   checking here. Does the resource exist?
            //| 				   Should the resource accept post requests? If
            //| 				   no, we should respond with an error. For
            //| 				   now, just optimistically tell the client to
            //| 				   send their message body. */
            //| 				if (req->ntoread > 0) {
            //| 					/* ntoread is ev_int64_t, max_body_size is ev_uint64_t */
            //| 					if ((req->evcon->max_body_size <= EV_INT64_MAX) &&
            //| 						(ev_uint64_t)req->ntoread > req->evcon->max_body_size) {
            //| 						evhttp_lingering_fail(evcon, req);
            //| 						return;
            //| 					}
            //| 				}
            if req.ntoread > 0
                && MAX_BODY_SIZE <= i64::MAX as u64
                && req.ntoread as u64 > MAX_BODY_SIZE
            {
                return evhttp_lingering_fail();
            }
            //| 				if (!evbuffer_get_length(bufferevent_get_input(evcon->bufev)))
            //| 					evhttp_send_continue(evcon, req);
            //| 			break;
            if buf.is_empty() {
                evhttp_send_continue(req, out);
            }
        }
        //| 		case OTHER:
        //| 			evhttp_send_error(req, HTTP_EXPECTATIONFAILED, NULL);
        //| 			return;
        Expect::Other => return ReadAction::SendError(HTTP_EXPECTATIONFAILED),
        //| 		case NO: break;
        //| 	}
        Expect::No => {}
    }

    //|
    //| 	evhttp_read_body(evcon, req);
    //| 	/* note the request may have been freed in evhttp_read_body */
    //| }
    evhttp_read_body(state, req, buf)
}

// [no-equivalent: third-party/libevent/http.c 2272-2272: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static void
//| evhttp_read_firstline(struct evhttp_connection *evcon,
//| 		      struct evhttp_request *req)
//| {
//| 	enum message_read_status res;
//|
pub(crate) fn evhttp_read_firstline(
    state: &mut EvconState,
    req: &mut EvhttpRequest,
    buf: &mut Vec<u8>,
    out: &mut Vec<u8>,
) -> ReadAction {
    //| 	res = evhttp_parse_firstline_(req, bufferevent_get_input(evcon->bufev));
    //| 	if (res == DATA_CORRUPTED || res == DATA_TOO_LONG) {
    //| 		/* Error while reading, terminate */
    //| 		event_debug(("%s: bad header lines on "EV_SOCK_FMT"\n",
    //| 			__func__, EV_SOCK_ARG(evcon->fd)));
    //| 		evhttp_connection_fail_(evcon, EVREQ_HTTP_INVALID_HEADER);
    //| 		return;
    let res = evhttp_parse_firstline_(req, buf);
    if res == MessageReadStatus::DataCorrupted || res == MessageReadStatus::DataTooLong {
        return ReadAction::Fail(EvhttpRequestError::InvalidHeader);
        //| 	} else if (res == MORE_DATA_EXPECTED) {
        //| 		/* Need more header lines */
        //| 		return;
        //| 	}
    } else if res == MessageReadStatus::MoreDataExpected {
        return ReadAction::More;
    }

    //|
    //| 	evcon->state = EVCON_READING_HEADERS;
    //| 	evhttp_read_header(evcon, req);
    //| }
    *state = EvconState::ReadingHeaders;
    evhttp_read_header(state, req, buf, out)
}

// [no-equivalent: third-party/libevent/http.c 2294-2294: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static void
//| evhttp_read_header(struct evhttp_connection *evcon,
//| 		   struct evhttp_request *req)
//| {
//| 	enum message_read_status res;
//| 	evutil_socket_t fd = evcon->fd;
//|
pub(crate) fn evhttp_read_header(
    state: &mut EvconState,
    req: &mut EvhttpRequest,
    buf: &mut Vec<u8>,
    out: &mut Vec<u8>,
) -> ReadAction {
    //| 	res = evhttp_parse_headers_(req, bufferevent_get_input(evcon->bufev));
    //| 	if (res == DATA_CORRUPTED || res == DATA_TOO_LONG) {
    //| 		/* Error while reading, terminate */
    //| 		event_debug(("%s: bad header lines on "EV_SOCK_FMT"\n",
    //| 			__func__, EV_SOCK_ARG(fd)));
    //| 		evhttp_connection_fail_(evcon, EVREQ_HTTP_INVALID_HEADER);
    //| 		return;
    let res = evhttp_parse_headers_(req, buf);
    if res == MessageReadStatus::DataCorrupted || res == MessageReadStatus::DataTooLong {
        return ReadAction::Fail(EvhttpRequestError::InvalidHeader);
        //| 	} else if (res == MORE_DATA_EXPECTED) {
        //| 		/* Need more header lines */
        //| 		return;
        //| 	}
    } else if res == MessageReadStatus::MoreDataExpected {
        return ReadAction::More;
    }

    //|
    //| 	/* Callback can shut down connection with negative return value */
    //| 	if (req->header_cb != NULL) {
    //| 		if ((*req->header_cb)(req, req->cb_arg) < 0) {
    //| 			evhttp_connection_fail_(evcon, EVREQ_HTTP_EOF);
    //| 			return;
    //| 		}
    //| 	}
    // [no-equivalent: header_cb: Transmission sets none]

    //|
    //| 	/* Done reading headers, do the real work */
    //| 	switch (req->kind) {
    //| 	case EVHTTP_REQUEST:
    //| 		event_debug(("%s: checking for post data on "EV_SOCK_FMT"\n",
    //| 			__func__, EV_SOCK_ARG(fd)));
    //| 		evhttp_get_body(evcon, req);
    //| 		/* note the request may have been freed in evhttp_get_body */
    //| 		break;
    //|
    match req.kind {
        EvhttpRequestKind::Request => evhttp_get_body(state, req, buf, out),
        //| 	case EVHTTP_RESPONSE:
        //| 		/* Start over if we got a 100 Continue response. */
        //| 		if (req->response_code == 100) {
        //| 			struct evbuffer *output = bufferevent_get_output(evcon->bufev);
        //| 			evbuffer_add_buffer(output, req->output_buffer);
        //| 			evhttp_start_write_(evcon);
        //| 			return;
        //| 		}
        //| 		if (!evhttp_response_needs_body(req)) {
        //| 			event_debug(("%s: skipping body for code %d\n",
        //| 					__func__, req->response_code));
        //| 			evhttp_connection_done(evcon);
        //| 		} else {
        //| 			event_debug(("%s: start of read body for %s on "
        //| 				EV_SOCK_FMT"\n",
        //| 				__func__, req->remote_host, EV_SOCK_ARG(fd)));
        //| 			evhttp_get_body(evcon, req);
        //| 			/* note the request may have been freed in
        //| 			 * evhttp_get_body */
        //| 		}
        //| 		break;
        //|
        //| 	default:
        //| 		event_warnx("%s: bad header on "EV_SOCK_FMT, __func__,
        //| 		    EV_SOCK_ARG(fd));
        //| 		evhttp_connection_fail_(evcon, EVREQ_HTTP_INVALID_HEADER);
        //| 		break;
        //| 	}
        // [no-equivalent: the EVHTTP_RESPONSE case: a server connection reads requests only]
        EvhttpRequestKind::Response => ReadAction::Fail(EvhttpRequestError::InvalidHeader),
    }
    //| 	/* request may have been freed above */
    //| }
}

// [no-equivalent: third-party/libevent/http.c 2361-2765: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /*
//|  * Creates a TCP connection to the specified port and executes a callback
//|  * when finished.  Failure or success is indicate by the passed connection
//|  * object.
//|  *
//|  * Although this interface accepts a hostname, it is intended to take
//|  * only numeric hostnames so that non-blocking DNS resolution can
//|  * happen elsewhere.
//|  */
//|
//| struct evhttp_connection *
//| evhttp_connection_new(const char *address, ev_uint16_t port)
//| {
//| 	return (evhttp_connection_base_new(NULL, NULL, address, port));
//| }
//|
//| struct evhttp_connection *
//| evhttp_connection_base_bufferevent_new(struct event_base *base, struct evdns_base *dnsbase, struct bufferevent* bev,
//|     const char *address, ev_uint16_t port)
//| {
//| 	struct evhttp_connection *evcon = NULL;
//|
//| 	event_debug(("Attempting connection to %s:%d\n", address, port));
//|
//| 	if ((evcon = mm_calloc(1, sizeof(struct evhttp_connection))) == NULL) {
//| 		event_warn("%s: calloc failed", __func__);
//| 		goto error;
//| 	}
//|
//| 	evcon->fd = -1;
//| 	evcon->port = port;
//|
//| 	evcon->max_headers_size = EV_SIZE_MAX;
//| 	evcon->max_body_size = EV_SIZE_MAX;
//|
//| 	evutil_timerclear(&evcon->timeout);
//| 	evcon->retry_cnt = evcon->retry_max = 0;
//|
//| 	if ((evcon->address = mm_strdup(address)) == NULL) {
//| 		event_warn("%s: strdup failed", __func__);
//| 		goto error;
//| 	}
//|
//| 	if (bev == NULL) {
//| 		if (!(bev = bufferevent_socket_new(base, -1, 0))) {
//| 			event_warn("%s: bufferevent_socket_new failed", __func__);
//| 			goto error;
//| 		}
//| 	}
//|
//| 	bufferevent_setcb(bev, evhttp_read_cb, evhttp_write_cb, evhttp_error_cb, evcon);
//| 	evcon->bufev = bev;
//|
//| 	evcon->state = EVCON_DISCONNECTED;
//| 	TAILQ_INIT(&evcon->requests);
//|
//| 	evcon->initial_retry_timeout.tv_sec = 2;
//| 	evcon->initial_retry_timeout.tv_usec = 0;
//|
//| 	if (base != NULL) {
//| 		evcon->base = base;
//| 		if (bufferevent_get_base(bev) != base)
//| 			bufferevent_base_set(base, evcon->bufev);
//| 	}
//|
//| 	event_deferred_cb_init_(
//| 	    &evcon->read_more_deferred_cb,
//| 	    bufferevent_get_priority(bev),
//| 	    evhttp_deferred_read_cb, evcon);
//|
//| 	evcon->dns_base = dnsbase;
//| 	evcon->ai_family = AF_UNSPEC;
//|
//| 	return (evcon);
//|
//|  error:
//| 	if (evcon != NULL)
//| 		evhttp_connection_free(evcon);
//| 	return (NULL);
//| }
//|
//| struct bufferevent* evhttp_connection_get_bufferevent(struct evhttp_connection *evcon)
//| {
//| 	return evcon->bufev;
//| }
//|
//| struct evhttp *
//| evhttp_connection_get_server(struct evhttp_connection *evcon)
//| {
//| 	return evcon->http_server;
//| }
//|
//| struct evhttp_connection *
//| evhttp_connection_base_new(struct event_base *base, struct evdns_base *dnsbase,
//|     const char *address, ev_uint16_t port)
//| {
//| 	return evhttp_connection_base_bufferevent_new(base, dnsbase, NULL, address, port);
//| }
//|
//| void evhttp_connection_set_family(struct evhttp_connection *evcon,
//| 	int family)
//| {
//| 	evcon->ai_family = family;
//| }
//|
//| int evhttp_connection_set_flags(struct evhttp_connection *evcon,
//| 	int flags)
//| {
//| 	int avail_flags = 0;
//| 	avail_flags |= EVHTTP_CON_REUSE_CONNECTED_ADDR;
//| 	avail_flags |= EVHTTP_CON_READ_ON_WRITE_ERROR;
//|
//| 	if (flags & ~avail_flags || flags > EVHTTP_CON_PUBLIC_FLAGS_END)
//| 		return 1;
//| 	evcon->flags &= ~avail_flags;
//|
//| 	evcon->flags |= flags;
//|
//| 	return 0;
//| }
//|
//| void
//| evhttp_connection_set_base(struct evhttp_connection *evcon,
//|     struct event_base *base)
//| {
//| 	EVUTIL_ASSERT(evcon->base == NULL);
//| 	EVUTIL_ASSERT(evcon->state == EVCON_DISCONNECTED);
//| 	evcon->base = base;
//| 	bufferevent_base_set(base, evcon->bufev);
//| }
//|
//| void
//| evhttp_connection_set_timeout(struct evhttp_connection *evcon,
//|     int timeout_in_secs)
//| {
//| 	if (timeout_in_secs == -1)
//| 		evhttp_connection_set_timeout_tv(evcon, NULL);
//| 	else {
//| 		struct timeval tv;
//| 		tv.tv_sec = timeout_in_secs;
//| 		tv.tv_usec = 0;
//| 		evhttp_connection_set_timeout_tv(evcon, &tv);
//| 	}
//| }
//|
//| void
//| evhttp_connection_set_timeout_tv(struct evhttp_connection *evcon,
//|     const struct timeval* tv)
//| {
//| 	if (tv) {
//| 		evcon->timeout = *tv;
//| 		bufferevent_set_timeouts(evcon->bufev, &evcon->timeout, &evcon->timeout);
//| 	} else {
//| 		const struct timeval read_tv = { HTTP_READ_TIMEOUT, 0 };
//| 		const struct timeval write_tv = { HTTP_WRITE_TIMEOUT, 0 };
//| 		evutil_timerclear(&evcon->timeout);
//| 		bufferevent_set_timeouts(evcon->bufev, &read_tv, &write_tv);
//| 	}
//| }
//|
//| void
//| evhttp_connection_set_initial_retry_tv(struct evhttp_connection *evcon,
//|     const struct timeval *tv)
//| {
//| 	if (tv) {
//| 		evcon->initial_retry_timeout = *tv;
//| 	} else {
//| 		evutil_timerclear(&evcon->initial_retry_timeout);
//| 		evcon->initial_retry_timeout.tv_sec = 2;
//| 	}
//| }
//|
//| void
//| evhttp_connection_set_retries(struct evhttp_connection *evcon,
//|     int retry_max)
//| {
//| 	evcon->retry_max = retry_max;
//| }
//|
//| void
//| evhttp_connection_set_closecb(struct evhttp_connection *evcon,
//|     void (*cb)(struct evhttp_connection *, void *), void *cbarg)
//| {
//| 	evcon->closecb = cb;
//| 	evcon->closecb_arg = cbarg;
//| }
//|
//| void
//| evhttp_connection_get_peer(struct evhttp_connection *evcon,
//|     char **address, ev_uint16_t *port)
//| {
//| 	*address = evcon->address;
//| 	*port = evcon->port;
//| }
//|
//| const struct sockaddr*
//| evhttp_connection_get_addr(struct evhttp_connection *evcon)
//| {
//| 	return bufferevent_socket_get_conn_address_(evcon->bufev);
//| }
//|
//| int
//| evhttp_connection_connect_(struct evhttp_connection *evcon)
//| {
//| 	int old_state = evcon->state;
//| 	const char *address = evcon->address;
//| 	const struct sockaddr *sa = evhttp_connection_get_addr(evcon);
//| 	int ret;
//|
//| 	if (evcon->state == EVCON_CONNECTING)
//| 		return (0);
//|
//| 	evhttp_connection_reset_(evcon);
//|
//| 	EVUTIL_ASSERT(!(evcon->flags & EVHTTP_CON_INCOMING));
//| 	evcon->flags |= EVHTTP_CON_OUTGOING;
//|
//| 	if (evcon->bind_address || evcon->bind_port) {
//| 		evcon->fd = bind_socket(
//| 			evcon->bind_address, evcon->bind_port, 0 /*reuse*/);
//| 		if (evcon->fd == -1) {
//| 			event_debug(("%s: failed to bind to \"%s\"",
//| 				__func__, evcon->bind_address));
//| 			return (-1);
//| 		}
//|
//| 		if (bufferevent_setfd(evcon->bufev, evcon->fd))
//| 			return (-1);
//| 	} else {
//| 		if (bufferevent_setfd(evcon->bufev, -1))
//| 			return (-1);
//| 	}
//|
//| 	/* Set up a callback for successful connection setup */
//| 	bufferevent_setcb(evcon->bufev,
//| 	    NULL /* evhttp_read_cb */,
//| 	    NULL /* evhttp_write_cb */,
//| 	    evhttp_connection_cb,
//| 	    evcon);
//| 	if (!evutil_timerisset(&evcon->timeout)) {
//| 		const struct timeval conn_tv = { HTTP_CONNECT_TIMEOUT, 0 };
//| 		bufferevent_set_timeouts(evcon->bufev, &conn_tv, &conn_tv);
//| 	} else {
//| 		bufferevent_set_timeouts(evcon->bufev, &evcon->timeout, &evcon->timeout);
//| 	}
//| 	/* make sure that we get a write callback */
//| 	if (bufferevent_enable(evcon->bufev, EV_WRITE))
//| 		return (-1);
//|
//| 	evcon->state = EVCON_CONNECTING;
//|
//| 	if (evcon->flags & EVHTTP_CON_REUSE_CONNECTED_ADDR &&
//| 		sa &&
//| 		(sa->sa_family == AF_INET || sa->sa_family == AF_INET6)) {
//| 		int socklen = sizeof(struct sockaddr_in);
//| 		if (sa->sa_family == AF_INET6) {
//| 			socklen = sizeof(struct sockaddr_in6);
//| 		}
//| 		ret = bufferevent_socket_connect(evcon->bufev, sa, socklen);
//| 	} else {
//| 		ret = bufferevent_socket_connect_hostname(evcon->bufev,
//| 				evcon->dns_base, evcon->ai_family, address, evcon->port);
//| 	}
//|
//| 	if (ret < 0) {
//| 		evcon->state = old_state;
//| 		event_sock_warn(evcon->fd, "%s: connection to \"%s\" failed",
//| 		    __func__, evcon->address);
//| 		/* some operating systems return ECONNREFUSED immediately
//| 		 * when connecting to a local address.  the cleanup is going
//| 		 * to reschedule this function call.
//| 		 */
//| 		evhttp_connection_cb_cleanup(evcon);
//| 		return (0);
//| 	}
//|
//| 	return (0);
//| }
//|
//| /*
//|  * Starts an HTTP request on the provided evhttp_connection object.
//|  * If the connection object is not connected to the web server already,
//|  * this will start the connection.
//|  */
//|
//| int
//| evhttp_make_request(struct evhttp_connection *evcon,
//|     struct evhttp_request *req,
//|     enum evhttp_cmd_type type, const char *uri)
//| {
//| 	/* We are making a request */
//| 	req->kind = EVHTTP_REQUEST;
//| 	req->type = type;
//| 	if (req->uri != NULL)
//| 		mm_free(req->uri);
//| 	if ((req->uri = mm_strdup(uri)) == NULL) {
//| 		event_warn("%s: strdup", __func__);
//| 		evhttp_request_free_auto(req);
//| 		return (-1);
//| 	}
//|
//| 	/* Set the protocol version if it is not supplied */
//| 	if (!req->major && !req->minor) {
//| 		req->major = 1;
//| 		req->minor = 1;
//| 	}
//|
//| 	EVUTIL_ASSERT(req->evcon == NULL);
//| 	req->evcon = evcon;
//| 	EVUTIL_ASSERT(!(req->flags & EVHTTP_REQ_OWN_CONNECTION));
//|
//| 	TAILQ_INSERT_TAIL(&evcon->requests, req, next);
//|
//| 	/* We do not want to conflict with retry_ev */
//| 	if (evcon->retry_cnt)
//| 		return (0);
//|
//| 	/* If the connection object is not connected; make it so */
//| 	if (!evhttp_connected(evcon)) {
//| 		int res = evhttp_connection_connect_(evcon);
//| 		/* evhttp_connection_fail_(), which is called through
//| 		 * evhttp_connection_connect_(), assumes that req lies in
//| 		 * evcon->requests.  Thus, enqueue the request in advance and
//| 		 * remove it in the error case. */
//| 		if (res != 0)
//| 			TAILQ_REMOVE(&evcon->requests, req, next);
//|
//| 		return (res);
//| 	}
//|
//| 	/*
//| 	 * If it's connected already and we are the first in the queue,
//| 	 * then we can dispatch this request immediately.  Otherwise, it
//| 	 * will be dispatched once the pending requests are completed.
//| 	 */
//| 	if (TAILQ_FIRST(&evcon->requests) == req)
//| 		evhttp_request_dispatch(evcon);
//|
//| 	return (0);
//| }
//|
//| void
//| evhttp_cancel_request(struct evhttp_request *req)
//| {
//| 	struct evhttp_connection *evcon = req->evcon;
//| 	if (evcon != NULL) {
//| 		/* We need to remove it from the connection */
//| 		if (TAILQ_FIRST(&evcon->requests) == req) {
//| 			/* it's currently being worked on, so reset
//| 			 * the connection.
//| 			 */
//| 			evhttp_connection_fail_(evcon,
//| 			    EVREQ_HTTP_REQUEST_CANCEL);
//|
//| 			/* connection fail freed the request */
//| 			return;
//| 		} else {
//| 			/* otherwise, we can just remove it from the
//| 			 * queue
//| 			 */
//| 			TAILQ_REMOVE(&evcon->requests, req, next);
//| 		}
//| 	}
//|
//| 	evhttp_request_free_auto(req);
//| }
//|
//| /*
//|  * Reads data from file descriptor into request structure
//|  * Request structure needs to be set up correctly.
//|  */
//|
//| void
//| evhttp_start_read_(struct evhttp_connection *evcon)
//| {
//| 	bufferevent_disable(evcon->bufev, EV_WRITE);
//| 	bufferevent_enable(evcon->bufev, EV_READ);
//|
//| 	evcon->state = EVCON_READING_FIRSTLINE;
//| 	/* Reset the bufferevent callbacks */
//| 	bufferevent_setcb(evcon->bufev,
//| 	    evhttp_read_cb,
//| 	    evhttp_write_cb,
//| 	    evhttp_error_cb,
//| 	    evcon);
//|
//| 	/* If there's still data pending, process it next time through the
//| 	 * loop.  Don't do it now; that could get recusive. */
//| 	if (evbuffer_get_length(bufferevent_get_input(evcon->bufev))) {
//| 		event_deferred_cb_schedule_(get_deferred_queue(evcon),
//| 		    &evcon->read_more_deferred_cb);
//| 	}
//| }
//|
//| void
//| evhttp_start_write_(struct evhttp_connection *evcon)
//| {
//| 	bufferevent_disable(evcon->bufev, EV_WRITE);
//| 	bufferevent_enable(evcon->bufev, EV_READ);
//|
//| 	evcon->state = EVCON_WRITING;
//| 	evhttp_write_buffer(evcon, evhttp_write_connectioncb, NULL);
//| }
//|
//| static void
//| evhttp_send_done(struct evhttp_connection *evcon, void *arg)
//| {
// The need_close decision of evhttp_send_done, after the reply was written: true when the connection is to be freed,
// false when it reads the next request.
pub(crate) fn evhttp_send_done_need_close(req: &EvhttpRequest) -> bool {
    //| 	int need_close;
    //| 	struct evhttp_request *req = TAILQ_FIRST(&evcon->requests);
    //| 	TAILQ_REMOVE(&evcon->requests, req, next);
    //|
    //| 	if (req->on_complete_cb != NULL) {
    //| 		req->on_complete_cb(req, req->on_complete_cb_arg);
    //| 	}
    //|
    // [no-equivalent: the request list and on_complete_cb: S2 owns the request]
    //| 	need_close =
    //| 	    (REQ_VERSION_BEFORE(req, 1, 1) &&
    //| 	    !evhttp_is_connection_keepalive(req->input_headers)) ||
    //| 	    evhttp_is_request_connection_close(req);
    (REQ_VERSION_BEFORE(req, 1, 1) && !evhttp_is_connection_keepalive(&req.input_headers))
        || evhttp_is_request_connection_close(req)
    //|
    //| 	EVUTIL_ASSERT(req->flags & EVHTTP_REQ_OWN_CONNECTION);
    //| 	evhttp_request_free(req);
    //|
    //| 	if (need_close) {
    //| 		evhttp_connection_free(evcon);
    //| 		return;
    //| 	}
    //|
    //| 	/* we have a persistent connection; try to accept another request. */
    //| 	if (evhttp_associate_new_request_with_connection(evcon) == -1) {
    //| 		evhttp_connection_free(evcon);
    //| 	}
    //| }
    // [no-equivalent: freeing the request and the connection, and the next request: S2]
}

// [no-equivalent: third-party/libevent/http.c 2795-2795: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /*
//|  * Returns an error page.
//|  */
//|
//| void
//| evhttp_send_error(struct evhttp_request *req, int error, const char *reason)
//| {
//|
//| #define ERR_FORMAT "<HTML><HEAD>\n" \
//| 	    "<TITLE>%d %s</TITLE>\n" \
//| 	    "</HEAD><BODY>\n" \
//| 	    "<H1>%s</H1>\n" \
//| 	    "</BODY></HTML>\n"
//|
// Writes the reply into `out`. `reason` None is evhttp_response_phrase_internal(error).
pub(crate) fn evhttp_send_error(
    req: &mut EvhttpRequest,
    error: i32,
    reason: Option<&[u8]>,
    out: &mut Vec<u8>,
) {
    //| 	struct evbuffer *buf = evbuffer_new();
    //| 	if (buf == NULL) {
    //| 		/* if we cannot allocate memory; we just drop the connection */
    //| 		evhttp_connection_free(req->evcon);
    //| 		return;
    //| 	}
    // [no-equivalent: the evbuffer_new failure branch]
    //| 	if (reason == NULL) {
    //| 		reason = evhttp_response_phrase_internal(error);
    //| 	}
    let reason: Vec<u8> = match reason {
        Some(r) => cstr(r).to_vec(),
        None => evhttp_response_phrase_internal(error).as_bytes().to_vec(),
    };

    //|
    //| 	evhttp_response_code_(req, error, reason);
    //|
    evhttp_response_code_(req, error, Some(&reason));

    //| 	evbuffer_add_printf(buf, ERR_FORMAT, error, reason, reason);
    //|
    let mut buf = Vec::new();
    buf.extend_from_slice(format!("<HTML><HEAD>\n<TITLE>{error} ").as_bytes());
    buf.extend_from_slice(&reason);
    buf.extend_from_slice(b"</TITLE>\n</HEAD><BODY>\n<H1>");
    buf.extend_from_slice(&reason);
    buf.extend_from_slice(b"</H1>\n</BODY></HTML>\n");

    //| 	evhttp_send_page_(req, buf);
    //|
    //| 	evbuffer_free(buf);
    //| #undef ERR_FORMAT
    //| }
    evhttp_send_page_(req, buf, out);
}

// [no-equivalent: third-party/libevent/http.c 2829-2829: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /* Requires that headers and response code are already set up */
//|
//| static inline void
//| evhttp_send(struct evhttp_request *req, struct evbuffer *databuf)
//| {
// Writes head and body into the connection's output buffer `out` (evhttp_write_buffer then sends it).
pub(crate) fn evhttp_send(req: &mut EvhttpRequest, databuf: Vec<u8>, out: &mut Vec<u8>) {
    //| 	struct evhttp_connection *evcon = req->evcon;
    //|
    //| 	if (evcon == NULL) {
    //| 		evhttp_request_free(req);
    //| 		return;
    //| 	}
    //|
    //| 	EVUTIL_ASSERT(TAILQ_FIRST(&evcon->requests) == req);
    //|
    // [no-equivalent: the evcon == NULL branch and the assertion: S2 calls this only for its own in-flight request]
    //| 	/* we expect no more calls form the user on this request */
    //| 	req->userdone = 1;
    //|
    req.userdone = true;

    //| 	/* xxx: not sure if we really should expose the data buffer this way */
    //| 	if (databuf != NULL)
    //| 		evbuffer_add_buffer(req->output_buffer, databuf);
    //|
    let mut databuf = databuf;
    req.output_buffer.append(&mut databuf);

    //| 	/* Adds headers to the response */
    //| 	evhttp_make_header(evcon, req);
    //|
    evhttp_make_header(req, out, Some(DEFAULT_CONTENT_TYPE));

    //| 	evhttp_write_buffer(evcon, evhttp_send_done, NULL);
    //| }
    // [no-equivalent: evhttp_write_buffer(evcon, evhttp_send_done, NULL): S2 writes `out`, then evhttp_send_done_need_close]
}

// [no-equivalent: third-party/libevent/http.c 2856-2856: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| void
//| evhttp_send_reply(struct evhttp_request *req, int code, const char *reason,
//|     struct evbuffer *databuf)
//| {
pub(crate) fn evhttp_send_reply(
    req: &mut EvhttpRequest,
    code: i32,
    reason: Option<&[u8]>,
    databuf: Vec<u8>,
    out: &mut Vec<u8>,
) {
    //| 	evhttp_response_code_(req, code, reason);
    //|
    //| 	evhttp_send(req, databuf);
    //| }
    //|
    evhttp_response_code_(req, code, reason);

    evhttp_send(req, databuf, out);
}

// [no-equivalent: third-party/libevent/http.c 2866-2954: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| void
//| evhttp_send_reply_start(struct evhttp_request *req, int code,
//|     const char *reason)
//| {
//| 	evhttp_response_code_(req, code, reason);
//|
//| 	if (req->evcon == NULL)
//| 		return;
//|
//| 	if (evhttp_find_header(req->output_headers, "Content-Length") == NULL &&
//| 	    REQ_VERSION_ATLEAST(req, 1, 1) &&
//| 	    evhttp_response_needs_body(req)) {
//| 		/*
//| 		 * prefer HTTP/1.1 chunked encoding to closing the connection;
//| 		 * note RFC 2616 section 4.4 forbids it with Content-Length:
//| 		 * and it's not necessary then anyway.
//| 		 */
//| 		evhttp_add_header(req->output_headers, "Transfer-Encoding",
//| 		    "chunked");
//| 		req->chunked = 1;
//| 	} else {
//| 		req->chunked = 0;
//| 	}
//| 	evhttp_make_header(req->evcon, req);
//| 	evhttp_write_buffer(req->evcon, NULL, NULL);
//| }
//|
//| void
//| evhttp_send_reply_chunk_with_cb(struct evhttp_request *req, struct evbuffer *databuf,
//|     void (*cb)(struct evhttp_connection *, void *), void *arg)
//| {
//| 	struct evhttp_connection *evcon = req->evcon;
//| 	struct evbuffer *output;
//|
//| 	if (evcon == NULL)
//| 		return;
//|
//| 	output = bufferevent_get_output(evcon->bufev);
//|
//| 	if (evbuffer_get_length(databuf) == 0)
//| 		return;
//| 	if (!evhttp_response_needs_body(req))
//| 		return;
//| 	if (req->chunked) {
//| 		evbuffer_add_printf(output, "%x\r\n",
//| 				    (unsigned)evbuffer_get_length(databuf));
//| 	}
//| 	evbuffer_add_buffer(output, databuf);
//| 	if (req->chunked) {
//| 		evbuffer_add(output, "\r\n", 2);
//| 	}
//| 	evhttp_write_buffer(evcon, cb, arg);
//| }
//|
//| void
//| evhttp_send_reply_chunk(struct evhttp_request *req, struct evbuffer *databuf)
//| {
//| 	evhttp_send_reply_chunk_with_cb(req, databuf, NULL, NULL);
//| }
//| void
//| evhttp_send_reply_end(struct evhttp_request *req)
//| {
//| 	struct evhttp_connection *evcon = req->evcon;
//| 	struct evbuffer *output;
//|
//| 	if (evcon == NULL) {
//| 		evhttp_request_free(req);
//| 		return;
//| 	}
//|
//| 	output = bufferevent_get_output(evcon->bufev);
//|
//| 	/* we expect no more calls form the user on this request */
//| 	req->userdone = 1;
//|
//| 	if (req->chunked) {
//| 		evbuffer_add(output, "0\r\n\r\n", 5);
//| 		evhttp_write_buffer(req->evcon, evhttp_send_done, NULL);
//| 		req->chunked = 0;
//| 	} else if (evbuffer_get_length(output) == 0) {
//| 		/* let the connection know that we are done with the request */
//| 		evhttp_send_done(evcon, NULL);
//| 	} else {
//| 		/* make the callback execute after all data has been written */
//| 		evcon->cb = evhttp_send_done;
//| 		evcon->cb_arg = NULL;
//| 	}
//| }
//|
//| static const char *informational_phrases[] = {
//| 	/* 100 */ "Continue",
//| 	/* 101 */ "Switching Protocols"
//| };
const INFORMATIONAL_PHRASES: [&str; 2] = ["Continue", "Switching Protocols"];

// [no-equivalent: third-party/libevent/http.c 2959-2959: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static const char *success_phrases[] = {
//| 	/* 200 */ "OK",
//| 	/* 201 */ "Created",
//| 	/* 202 */ "Accepted",
//| 	/* 203 */ "Non-Authoritative Information",
//| 	/* 204 */ "No Content",
//| 	/* 205 */ "Reset Content",
//| 	/* 206 */ "Partial Content"
//| };
const SUCCESS_PHRASES: [&str; 7] = [
    "OK",
    "Created",
    "Accepted",
    "Non-Authoritative Information",
    "No Content",
    "Reset Content",
    "Partial Content",
];

// [no-equivalent: third-party/libevent/http.c 2969-2969: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static const char *redirection_phrases[] = {
//| 	/* 300 */ "Multiple Choices",
//| 	/* 301 */ "Moved Permanently",
//| 	/* 302 */ "Found",
//| 	/* 303 */ "See Other",
//| 	/* 304 */ "Not Modified",
//| 	/* 305 */ "Use Proxy",
//| 	/* 307 */ "Temporary Redirect"
//| };
const REDIRECTION_PHRASES: [&str; 7] = [
    "Multiple Choices",
    "Moved Permanently",
    "Found",
    "See Other",
    "Not Modified",
    "Use Proxy",
    "Temporary Redirect",
];

// [no-equivalent: third-party/libevent/http.c 2979-2979: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static const char *client_error_phrases[] = {
//| 	/* 400 */ "Bad Request",
//| 	/* 401 */ "Unauthorized",
//| 	/* 402 */ "Payment Required",
//| 	/* 403 */ "Forbidden",
//| 	/* 404 */ "Not Found",
//| 	/* 405 */ "Method Not Allowed",
//| 	/* 406 */ "Not Acceptable",
//| 	/* 407 */ "Proxy Authentication Required",
//| 	/* 408 */ "Request Time-out",
//| 	/* 409 */ "Conflict",
//| 	/* 410 */ "Gone",
//| 	/* 411 */ "Length Required",
//| 	/* 412 */ "Precondition Failed",
//| 	/* 413 */ "Request Entity Too Large",
//| 	/* 414 */ "Request-URI Too Large",
//| 	/* 415 */ "Unsupported Media Type",
//| 	/* 416 */ "Requested range not satisfiable",
//| 	/* 417 */ "Expectation Failed"
//| };
const CLIENT_ERROR_PHRASES: [&str; 18] = [
    "Bad Request",
    "Unauthorized",
    "Payment Required",
    "Forbidden",
    "Not Found",
    "Method Not Allowed",
    "Not Acceptable",
    "Proxy Authentication Required",
    "Request Time-out",
    "Conflict",
    "Gone",
    "Length Required",
    "Precondition Failed",
    "Request Entity Too Large",
    "Request-URI Too Large",
    "Unsupported Media Type",
    "Requested range not satisfiable",
    "Expectation Failed",
];

// [no-equivalent: third-party/libevent/http.c 3000-3000: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static const char *server_error_phrases[] = {
//| 	/* 500 */ "Internal Server Error",
//| 	/* 501 */ "Not Implemented",
//| 	/* 502 */ "Bad Gateway",
//| 	/* 503 */ "Service Unavailable",
//| 	/* 504 */ "Gateway Time-out",
//| 	/* 505 */ "HTTP Version not supported"
//| };
const SERVER_ERROR_PHRASES: [&str; 6] = [
    "Internal Server Error",
    "Not Implemented",
    "Bad Gateway",
    "Service Unavailable",
    "Gateway Time-out",
    "HTTP Version not supported",
];

// [no-equivalent: third-party/libevent/http.c 3009-3009: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| struct response_class {
//| 	const char *name;
//| 	size_t num_responses;
//| 	const char **responses;
//| };
//|
//| #ifndef MEMBERSOF
//| #define MEMBERSOF(x) (sizeof(x)/sizeof(x[0]))
//| #endif
struct ResponseClass {
    name: &'static str,
    responses: &'static [&'static str],
}

// [no-equivalent: third-party/libevent/http.c 3019-3019: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static const struct response_class response_classes[] = {
//| 	/* 1xx */ { "Informational", MEMBERSOF(informational_phrases), informational_phrases },
//| 	/* 2xx */ { "Success", MEMBERSOF(success_phrases), success_phrases },
//| 	/* 3xx */ { "Redirection", MEMBERSOF(redirection_phrases), redirection_phrases },
//| 	/* 4xx */ { "Client Error", MEMBERSOF(client_error_phrases), client_error_phrases },
//| 	/* 5xx */ { "Server Error", MEMBERSOF(server_error_phrases), server_error_phrases }
//| };
const RESPONSE_CLASSES: [ResponseClass; 5] = [
    ResponseClass {
        name: "Informational",
        responses: &INFORMATIONAL_PHRASES,
    },
    ResponseClass {
        name: "Success",
        responses: &SUCCESS_PHRASES,
    },
    ResponseClass {
        name: "Redirection",
        responses: &REDIRECTION_PHRASES,
    },
    ResponseClass {
        name: "Client Error",
        responses: &CLIENT_ERROR_PHRASES,
    },
    ResponseClass {
        name: "Server Error",
        responses: &SERVER_ERROR_PHRASES,
    },
];

// [no-equivalent: third-party/libevent/http.c 3027-3027: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static const char *
//| evhttp_response_phrase_internal(int code)
//| {
pub(crate) fn evhttp_response_phrase_internal(code: i32) -> &'static str {
    //| 	int klass = code / 100 - 1;
    //| 	int subcode = code % 100;
    //|
    let klass = code / 100 - 1;
    let subcode = code % 100;

    //| 	/* Unknown class - can't do any better here */
    //| 	if (klass < 0 || klass >= (int) MEMBERSOF(response_classes))
    //| 		return "Unknown Status Class";
    //|
    if klass < 0 || klass >= RESPONSE_CLASSES.len() as i32 {
        return "Unknown Status Class";
    }

    //| 	/* Unknown sub-code, return class name at least */
    //| 	if (subcode >= (int) response_classes[klass].num_responses)
    //| 		return response_classes[klass].name;
    //|
    let class = &RESPONSE_CLASSES[klass as usize];
    if subcode >= class.responses.len() as i32 {
        return class.name;
    }

    //| 	return response_classes[klass].responses[subcode];
    //| }
    class.responses[subcode as usize]
}

// [no-equivalent: third-party/libevent/http.c 3044-3044: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| void
//| evhttp_response_code_(struct evhttp_request *req, int code, const char *reason)
//| {
pub(crate) fn evhttp_response_code_(req: &mut EvhttpRequest, code: i32, reason: Option<&[u8]>) {
    //| 	req->kind = EVHTTP_RESPONSE;
    //| 	req->response_code = code;
    //| 	if (req->response_code_line != NULL)
    //| 		mm_free(req->response_code_line);
    //| 	if (reason == NULL)
    //| 		reason = evhttp_response_phrase_internal(code);
    req.kind = EvhttpRequestKind::Response;
    req.response_code = code;
    let reason: &[u8] = match reason {
        Some(r) => r,
        None => evhttp_response_phrase_internal(code).as_bytes(),
    };
    //| 	req->response_code_line = mm_strdup(reason);
    //| 	if (req->response_code_line == NULL) {
    //| 		event_warn("%s: strdup", __func__);
    //| 		/* XXX what else can we do? */
    //| 	}
    //| }
    req.response_code_line = Some(cstr(reason).to_vec());
}

// [no-equivalent: third-party/libevent/http.c 3060-3060: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| void
//| evhttp_send_page_(struct evhttp_request *req, struct evbuffer *databuf)
//| {
pub(crate) fn evhttp_send_page_(req: &mut EvhttpRequest, databuf: Vec<u8>, out: &mut Vec<u8>) {
    //| 	if (!req->major || !req->minor) {
    //| 		req->major = 1;
    //| 		req->minor = 1;
    //| 	}
    if req.major == 0 || req.minor == 0 {
        req.major = 1;
        req.minor = 1;
    }

    //|
    //| 	if (req->kind != EVHTTP_RESPONSE)
    //| 		evhttp_response_code_(req, 200, "OK");
    if req.kind != EvhttpRequestKind::Response {
        evhttp_response_code_(req, 200, Some(b"OK"));
    }

    //|
    //| 	evhttp_clear_headers(req->output_headers);
    //| 	evhttp_add_header(req->output_headers, "Content-Type", "text/html");
    //| 	evhttp_add_header(req->output_headers, "Connection", "close");
    evhttp_clear_headers(&mut req.output_headers);
    evhttp_add_header(&mut req.output_headers, b"Content-Type", b"text/html");
    evhttp_add_header(&mut req.output_headers, b"Connection", b"close");

    //|
    //| 	evhttp_send(req, databuf);
    //| }
    evhttp_send(req, databuf, out);
}

// [no-equivalent: third-party/libevent/http.c 3078-3078: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static const char uri_chars[256] = {
//| 	/* 0 */
//| 	0, 0, 0, 0, 0, 0, 0, 0,   0, 0, 0, 0, 0, 0, 0, 0,
//| 	0, 0, 0, 0, 0, 0, 0, 0,   0, 0, 0, 0, 0, 0, 0, 0,
//| 	0, 0, 0, 0, 0, 0, 0, 0,   0, 0, 0, 0, 0, 1, 1, 0,
//| 	1, 1, 1, 1, 1, 1, 1, 1,   1, 1, 0, 0, 0, 0, 0, 0,
//| 	/* 64 */
//| 	0, 1, 1, 1, 1, 1, 1, 1,   1, 1, 1, 1, 1, 1, 1, 1,
//| 	1, 1, 1, 1, 1, 1, 1, 1,   1, 1, 1, 0, 0, 0, 0, 1,
//| 	0, 1, 1, 1, 1, 1, 1, 1,   1, 1, 1, 1, 1, 1, 1, 1,
//| 	1, 1, 1, 1, 1, 1, 1, 1,   1, 1, 1, 0, 0, 0, 1, 0,
//| 	/* 128 */
//| 	0, 0, 0, 0, 0, 0, 0, 0,   0, 0, 0, 0, 0, 0, 0, 0,
//| 	0, 0, 0, 0, 0, 0, 0, 0,   0, 0, 0, 0, 0, 0, 0, 0,
//| 	0, 0, 0, 0, 0, 0, 0, 0,   0, 0, 0, 0, 0, 0, 0, 0,
//| 	0, 0, 0, 0, 0, 0, 0, 0,   0, 0, 0, 0, 0, 0, 0, 0,
//| 	/* 192 */
//| 	0, 0, 0, 0, 0, 0, 0, 0,   0, 0, 0, 0, 0, 0, 0, 0,
//| 	0, 0, 0, 0, 0, 0, 0, 0,   0, 0, 0, 0, 0, 0, 0, 0,
//| 	0, 0, 0, 0, 0, 0, 0, 0,   0, 0, 0, 0, 0, 0, 0, 0,
//| 	0, 0, 0, 0, 0, 0, 0, 0,   0, 0, 0, 0, 0, 0, 0, 0,
//| };
const URI_CHARS: [u8; 256] = [
    // 0
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, //
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, //
    // 64
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, //
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, //
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, //
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 0, //
    // 128
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    // 192
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
];

// [no-equivalent: third-party/libevent/http.c 3101-3101: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| #define CHAR_IS_UNRESERVED(c)			\
//| 	(uri_chars[(unsigned char)(c)])
fn CHAR_IS_UNRESERVED(c: u8) -> bool {
    URI_CHARS[c as usize] != 0
}

// [no-equivalent: third-party/libevent/http.c 3104-3397: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /*
//|  * Helper functions to encode/decode a string for inclusion in a URI.
//|  * The returned string must be freed by the caller.
//|  */
//| char *
//| evhttp_uriencode(const char *uri, ev_ssize_t len, int space_as_plus)
//| {
//| 	struct evbuffer *buf = evbuffer_new();
//| 	const char *p, *end;
//| 	char *result = NULL;
//|
//| 	if (!buf) {
//| 		goto out;
//| 	}
//|
//| 	if (len >= 0) {
//| 		if (uri + len < uri) {
//| 			goto out;
//| 		}
//|
//| 		end = uri + len;
//| 	} else {
//| 		size_t slen = strlen(uri);
//|
//| 		if (slen >= EV_SSIZE_MAX) {
//| 			/* we don't want to mix signed and unsigned */
//| 			goto out;
//| 		}
//|
//| 		if (uri + slen < uri) {
//| 			goto out;
//| 		}
//|
//| 		end = uri + slen;
//| 	}
//|
//| 	for (p = uri; p < end; p++) {
//| 		if (CHAR_IS_UNRESERVED(*p)) {
//| 			evbuffer_add(buf, p, 1);
//| 		} else if (*p == ' ' && space_as_plus) {
//| 			evbuffer_add(buf, "+", 1);
//| 		} else {
//| 			evbuffer_add_printf(buf, "%%%02X", (unsigned char)(*p));
//| 		}
//| 	}
//|
//| 	evbuffer_add(buf, "", 1); /* NUL-terminator. */
//| 	result = mm_malloc(evbuffer_get_length(buf));
//|
//| 	if (result)
//| 		evbuffer_remove(buf, result, evbuffer_get_length(buf));
//|
//| out:
//| 	if (buf)
//| 		evbuffer_free(buf);
//| 	return result;
//| }
//|
//| char *
//| evhttp_encode_uri(const char *str)
//| {
//| 	return evhttp_uriencode(str, -1, 0);
//| }
//|
//| /*
//|  * @param decode_plus_ctl: if 1, we decode plus into space.  If 0, we don't.
//|  *     If -1, when true we transform plus to space only after we've seen
//|  *     a ?.  -1 is deprecated.
//|  * @return the number of bytes written to 'ret'.
//|  */
//| int
//| evhttp_decode_uri_internal(
//| 	const char *uri, size_t length, char *ret, int decode_plus_ctl)
//| {
//| 	char c;
//| 	int j;
//| 	int decode_plus = (decode_plus_ctl == 1) ? 1: 0;
//| 	unsigned i;
//|
//| 	for (i = j = 0; i < length; i++) {
//| 		c = uri[i];
//| 		if (c == '?') {
//| 			if (decode_plus_ctl < 0)
//| 				decode_plus = 1;
//| 		} else if (c == '+' && decode_plus) {
//| 			c = ' ';
//| 		} else if ((i + 2) < length && c == '%' &&
//| 			EVUTIL_ISXDIGIT_(uri[i+1]) && EVUTIL_ISXDIGIT_(uri[i+2])) {
//| 			char tmp[3];
//| 			tmp[0] = uri[i+1];
//| 			tmp[1] = uri[i+2];
//| 			tmp[2] = '\0';
//| 			c = (char)strtol(tmp, NULL, 16);
//| 			i += 2;
//| 		}
//| 		ret[j++] = c;
//| 	}
//| 	ret[j] = '\0';
//|
//| 	return (j);
//| }
//|
//| /* deprecated */
//| char *
//| evhttp_decode_uri(const char *uri)
//| {
//| 	char *ret;
//|
//| 	if ((ret = mm_malloc(strlen(uri) + 1)) == NULL) {
//| 		event_warn("%s: malloc(%lu)", __func__,
//| 			  (unsigned long)(strlen(uri) + 1));
//| 		return (NULL);
//| 	}
//|
//| 	evhttp_decode_uri_internal(uri, strlen(uri),
//| 	    ret, -1 /*always_decode_plus*/);
//|
//| 	return (ret);
//| }
//|
//| char *
//| evhttp_uridecode(const char *uri, int decode_plus, size_t *size_out)
//| {
//| 	char *ret;
//| 	int n;
//|
//| 	if ((ret = mm_malloc(strlen(uri) + 1)) == NULL) {
//| 		event_warn("%s: malloc(%lu)", __func__,
//| 			  (unsigned long)(strlen(uri) + 1));
//| 		return (NULL);
//| 	}
//|
//| 	n = evhttp_decode_uri_internal(uri, strlen(uri),
//| 	    ret, !!decode_plus/*always_decode_plus*/);
//|
//| 	if (size_out) {
//| 		EVUTIL_ASSERT(n >= 0);
//| 		*size_out = (size_t)n;
//| 	}
//|
//| 	return (ret);
//| }
//|
//| /*
//|  * Helper function to parse out arguments in a query.
//|  * The arguments are separated by key and value.
//|  */
//|
//| static int
//| evhttp_parse_query_impl(const char *str, struct evkeyvalq *headers,
//|     int is_whole_uri)
//| {
//| 	char *line=NULL;
//| 	char *argument;
//| 	char *p;
//| 	const char *query_part;
//| 	int result = -1;
//| 	struct evhttp_uri *uri=NULL;
//|
//| 	TAILQ_INIT(headers);
//|
//| 	if (is_whole_uri) {
//| 		uri = evhttp_uri_parse(str);
//| 		if (!uri)
//| 			goto error;
//| 		query_part = evhttp_uri_get_query(uri);
//| 	} else {
//| 		query_part = str;
//| 	}
//|
//| 	/* No arguments - we are done */
//| 	if (!query_part || !strlen(query_part)) {
//| 		result = 0;
//| 		goto done;
//| 	}
//|
//| 	if ((line = mm_strdup(query_part)) == NULL) {
//| 		event_warn("%s: strdup", __func__);
//| 		goto error;
//| 	}
//|
//| 	p = argument = line;
//| 	while (p != NULL && *p != '\0') {
//| 		char *key, *value, *decoded_value;
//| 		int err;
//| 		argument = strsep(&p, "&");
//|
//| 		value = argument;
//| 		key = strsep(&value, "=");
//| 		if (value == NULL || *key == '\0') {
//| 			goto error;
//| 		}
//|
//| 		if ((decoded_value = mm_malloc(strlen(value) + 1)) == NULL) {
//| 			event_warn("%s: mm_malloc", __func__);
//| 			goto error;
//| 		}
//| 		evhttp_decode_uri_internal(value, strlen(value),
//| 		    decoded_value, 1 /*always_decode_plus*/);
//| 		event_debug(("Query Param: %s -> %s\n", key, decoded_value));
//| 		err = evhttp_add_header_internal(headers, key, decoded_value);
//| 		mm_free(decoded_value);
//| 		if (err)
//| 			goto error;
//| 	}
//|
//| 	result = 0;
//| 	goto done;
//| error:
//| 	evhttp_clear_headers(headers);
//| done:
//| 	if (line)
//| 		mm_free(line);
//| 	if (uri)
//| 		evhttp_uri_free(uri);
//| 	return result;
//| }
//|
//| int
//| evhttp_parse_query(const char *uri, struct evkeyvalq *headers)
//| {
//| 	return evhttp_parse_query_impl(uri, headers, 1);
//| }
//| int
//| evhttp_parse_query_str(const char *uri, struct evkeyvalq *headers)
//| {
//| 	return evhttp_parse_query_impl(uri, headers, 0);
//| }
//|
//| static struct evhttp_cb *
//| evhttp_dispatch_callback(struct httpcbq *callbacks, struct evhttp_request *req)
//| {
//| 	struct evhttp_cb *cb;
//| 	size_t offset = 0;
//| 	char *translated;
//| 	const char *path;
//|
//| 	/* Test for different URLs */
//| 	path = evhttp_uri_get_path(req->uri_elems);
//| 	offset = strlen(path);
//| 	if ((translated = mm_malloc(offset + 1)) == NULL)
//| 		return (NULL);
//| 	evhttp_decode_uri_internal(path, offset, translated,
//| 	    0 /* decode_plus */);
//|
//| 	TAILQ_FOREACH(cb, callbacks, next) {
//| 		if (!strcmp(cb->what, translated)) {
//| 			mm_free(translated);
//| 			return (cb);
//| 		}
//| 	}
//|
//| 	mm_free(translated);
//| 	return (NULL);
//| }
//|
//|
//| static int
//| prefix_suffix_match(const char *pattern, const char *name, int ignorecase)
//| {
//| 	char c;
//|
//| 	while (1) {
//| 		switch (c = *pattern++) {
//| 		case '\0':
//| 			return *name == '\0';
//|
//| 		case '*':
//| 			while (*name != '\0') {
//| 				if (prefix_suffix_match(pattern, name,
//| 					ignorecase))
//| 					return (1);
//| 				++name;
//| 			}
//| 			return (0);
//| 		default:
//| 			if (c != *name) {
//| 				if (!ignorecase ||
//| 				    EVUTIL_TOLOWER_(c) != EVUTIL_TOLOWER_(*name))
//| 					return (0);
//| 			}
//| 			++name;
//| 		}
//| 	}
//| 	/* NOTREACHED */
//| }
//|
//| /*
//|    Search the vhost hierarchy beginning with http for a server alias
//|    matching hostname.  If a match is found, and outhttp is non-null,
//|    outhttp is set to the matching http object and 1 is returned.
//| */
//|
//| static int
//| evhttp_find_alias(struct evhttp *http, struct evhttp **outhttp,
//| 		  const char *hostname)
//| {
// [no-equivalent: evhttp_find_alias (http.c 3398-3422) and the vhost walk of evhttp_find_vhost (3435-3462): Transmission
// registers no server alias and no virtual host, so both lists are empty, nothing matches, and the function returns 0]
// [no-equivalent: third-party/libevent/http.c 3402-3434: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| 	struct evhttp_server_alias *alias;
//| 	struct evhttp *vhost;
//|
//| 	TAILQ_FOREACH(alias, &http->aliases, next) {
//| 		/* XXX Do we need to handle IP addresses? */
//| 		if (!evutil_ascii_strcasecmp(alias->alias, hostname)) {
//| 			if (outhttp)
//| 				*outhttp = http;
//| 			return 1;
//| 		}
//| 	}
//|
//| 	/* XXX It might be good to avoid recursion here, but I don't
//| 	   see a way to do that w/o a list. */
//| 	TAILQ_FOREACH(vhost, &http->virtualhosts, next_vhost) {
//| 		if (evhttp_find_alias(vhost, outhttp, hostname))
//| 			return 1;
//| 	}
//|
//| 	return 0;
//| }
//|
//| /*
//|    Attempts to find the best http object to handle a request for a hostname.
//|    All aliases for the root http object and vhosts are searched for an exact
//|    match. Then, the vhost hierarchy is traversed again for a matching
//|    pattern.
//|
//|    If an alias or vhost is matched, 1 is returned, and outhttp, if non-null,
//|    is set with the best matching http object. If there are no matches, the
//|    root http object is stored in outhttp and 0 is returned.
//| */
//|
//| static int
//| evhttp_find_vhost(struct evhttp *http, struct evhttp **outhttp,
//| 		  const char *hostname)
fn evhttp_find_vhost(_hostname: &[u8]) -> bool {
    false
}

// What evhttp_handle_request does with a complete request on Transmission's server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HandleRequest {
    // evhttp_send_error(req, code, NULL)
    SendError(i32),
    // (*http->gencb)(req, http->gencbarg): Transmission's handler
    Gencb,
}

// [no-equivalent: third-party/libevent/http.c 3438-3463: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| {
//| 	struct evhttp *vhost;
//| 	struct evhttp *oldhttp;
//| 	int match_found = 0;
//|
//| 	if (evhttp_find_alias(http, outhttp, hostname))
//| 		return 1;
//|
//| 	do {
//| 		oldhttp = http;
//| 		TAILQ_FOREACH(vhost, &http->virtualhosts, next_vhost) {
//| 			if (prefix_suffix_match(vhost->vhost_pattern,
//| 				hostname, 1 /* ignorecase */)) {
//| 				http = vhost;
//| 				match_found = 1;
//| 				break;
//| 			}
//| 		}
//| 	} while (oldhttp != http);
//|
//| 	if (outhttp)
//| 		*outhttp = http;
//|
//| 	return match_found;
//| }
//|
//| static void
//| evhttp_handle_request(struct evhttp_request *req, void *arg)
//| {
//| 	struct evhttp *http = arg;
//| 	struct evhttp_cb *cb = NULL;
//| 	const char *hostname;
//|
// `allowed_methods` is http->allowed_methods (RPC_ALLOWED_METHODS on Transmission's server).
pub(crate) fn evhttp_handle_request(
    req: &mut EvhttpRequest,
    allowed_methods: u32,
) -> HandleRequest {
    //| 	/* we have a new request on which the user needs to take action */
    //| 	req->userdone = 0;
    //|
    req.userdone = false;

    //| 	bufferevent_disable(req->evcon->bufev, EV_READ);
    //|
    //| 	if (req->type == 0 || req->uri == NULL) {
    //| 		evhttp_send_error(req, req->response_code, NULL);
    //| 		return;
    //| 	}
    // [no-equivalent: bufferevent_disable(EV_READ): the S2 connection stops reading while a request is in flight]
    let type_bits = req.type_.map_or(0, Method::bits);
    if type_bits == 0 || req.uri.is_none() {
        return HandleRequest::SendError(req.response_code);
    }

    //|
    //| 	if ((http->allowed_methods & req->type) == 0) {
    //| 		event_debug(("Rejecting disallowed method %x (allowed: %x)\n",
    //| 			(unsigned)req->type, (unsigned)http->allowed_methods));
    //| 		evhttp_send_error(req, HTTP_NOTIMPLEMENTED, NULL);
    //| 		return;
    //| 	}
    if allowed_methods & type_bits == 0 {
        return HandleRequest::SendError(HTTP_NOTIMPLEMENTED);
    }

    //|
    //| 	/* handle potential virtual hosts */
    //| 	hostname = evhttp_request_get_host(req);
    //| 	if (hostname != NULL) {
    //| 		evhttp_find_vhost(http, &http, hostname);
    //| 	}
    if let Some(hostname) = evhttp_request_get_host(req) {
        evhttp_find_vhost(&hostname);
    }

    //|
    //| 	if ((cb = evhttp_dispatch_callback(&http->callbacks, req)) != NULL) {
    //| 		(*cb->cb)(req, cb->cbarg);
    //| 		return;
    //| 	}
    //|
    //| 	/* Generic call back */
    //| 	if (http->gencb) {
    //| 		(*http->gencb)(req, http->gencbarg);
    //| 		return;
    // [no-equivalent: evhttp_dispatch_callback: Transmission registers no path callback, only the generic one]
    HandleRequest::Gencb
    // [no-equivalent: http.c 3503-3530, the 404 page of a server without a generic callback]
}

// [no-equivalent: third-party/libevent/http.c 3503-4137: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//| 	} else {
//| 		/* We need to send a 404 here */
//| #define ERR_FORMAT "<html><head>" \
//| 		    "<title>404 Not Found</title>" \
//| 		    "</head><body>" \
//| 		    "<h1>Not Found</h1>" \
//| 		    "<p>The requested URL %s was not found on this server.</p>"\
//| 		    "</body></html>\n"
//|
//| 		char *escaped_html;
//| 		struct evbuffer *buf;
//|
//| 		if ((escaped_html = evhttp_htmlescape(req->uri)) == NULL) {
//| 			evhttp_connection_free(req->evcon);
//| 			return;
//| 		}
//|
//| 		if ((buf = evbuffer_new()) == NULL) {
//| 			mm_free(escaped_html);
//| 			evhttp_connection_free(req->evcon);
//| 			return;
//| 		}
//|
//| 		evhttp_response_code_(req, HTTP_NOTFOUND, "Not Found");
//|
//| 		evbuffer_add_printf(buf, ERR_FORMAT, escaped_html);
//|
//| 		mm_free(escaped_html);
//|
//| 		evhttp_send_page_(req, buf);
//|
//| 		evbuffer_free(buf);
//| #undef ERR_FORMAT
//| 	}
//| }
//|
//| /* Listener callback when a connection arrives at a server. */
//| static void
//| accept_socket_cb(struct evconnlistener *listener, evutil_socket_t nfd, struct sockaddr *peer_sa, int peer_socklen, void *arg)
//| {
//| 	struct evhttp *http = arg;
//|
//| 	evhttp_get_request(http, nfd, peer_sa, peer_socklen);
//| }
//|
//| int
//| evhttp_bind_socket(struct evhttp *http, const char *address, ev_uint16_t port)
//| {
//| 	struct evhttp_bound_socket *bound =
//| 		evhttp_bind_socket_with_handle(http, address, port);
//| 	if (bound == NULL)
//| 		return (-1);
//| 	return (0);
//| }
//|
//| struct evhttp_bound_socket *
//| evhttp_bind_socket_with_handle(struct evhttp *http, const char *address, ev_uint16_t port)
//| {
//| 	evutil_socket_t fd;
//| 	struct evhttp_bound_socket *bound;
//| 	int serrno;
//|
//| 	if ((fd = bind_socket(address, port, 1 /*reuse*/)) == -1)
//| 		return (NULL);
//|
//| 	if (listen(fd, 128) == -1) {
//| 		serrno = EVUTIL_SOCKET_ERROR();
//| 		event_sock_warn(fd, "%s: listen", __func__);
//| 		evutil_closesocket(fd);
//| 		EVUTIL_SET_SOCKET_ERROR(serrno);
//| 		return (NULL);
//| 	}
//|
//| 	bound = evhttp_accept_socket_with_handle(http, fd);
//|
//| 	if (bound != NULL) {
//| 		event_debug(("Bound to port %d - Awaiting connections ... ",
//| 			port));
//| 		return (bound);
//| 	}
//|
//| 	return (NULL);
//| }
//|
//| int
//| evhttp_accept_socket(struct evhttp *http, evutil_socket_t fd)
//| {
//| 	struct evhttp_bound_socket *bound =
//| 		evhttp_accept_socket_with_handle(http, fd);
//| 	if (bound == NULL)
//| 		return (-1);
//| 	return (0);
//| }
//|
//| void
//| evhttp_foreach_bound_socket(struct evhttp *http,
//|                             evhttp_bound_socket_foreach_fn *function,
//|                             void *argument)
//| {
//| 	struct evhttp_bound_socket *bound;
//|
//| 	TAILQ_FOREACH(bound, &http->sockets, next)
//| 		function(bound, argument);
//| }
//|
//| struct evhttp_bound_socket *
//| evhttp_accept_socket_with_handle(struct evhttp *http, evutil_socket_t fd)
//| {
//| 	struct evhttp_bound_socket *bound;
//| 	struct evconnlistener *listener;
//| 	const int flags =
//| 	    LEV_OPT_REUSEABLE|LEV_OPT_CLOSE_ON_EXEC|LEV_OPT_CLOSE_ON_FREE;
//|
//| 	listener = evconnlistener_new(http->base, NULL, NULL,
//| 	    flags,
//| 	    0, /* Backlog is '0' because we already said 'listen' */
//| 	    fd);
//| 	if (!listener)
//| 		return (NULL);
//|
//| 	bound = evhttp_bind_listener(http, listener);
//| 	if (!bound) {
//| 		evconnlistener_free(listener);
//| 		return (NULL);
//| 	}
//| 	return (bound);
//| }
//|
//| struct evhttp_bound_socket *
//| evhttp_bind_listener(struct evhttp *http, struct evconnlistener *listener)
//| {
//| 	struct evhttp_bound_socket *bound;
//|
//| 	bound = mm_malloc(sizeof(struct evhttp_bound_socket));
//| 	if (bound == NULL)
//| 		return (NULL);
//|
//| 	bound->listener = listener;
//| 	TAILQ_INSERT_TAIL(&http->sockets, bound, next);
//|
//| 	evconnlistener_set_cb(listener, accept_socket_cb, http);
//| 	return bound;
//| }
//|
//| evutil_socket_t
//| evhttp_bound_socket_get_fd(struct evhttp_bound_socket *bound)
//| {
//| 	return evconnlistener_get_fd(bound->listener);
//| }
//|
//| struct evconnlistener *
//| evhttp_bound_socket_get_listener(struct evhttp_bound_socket *bound)
//| {
//| 	return bound->listener;
//| }
//|
//| void
//| evhttp_del_accept_socket(struct evhttp *http, struct evhttp_bound_socket *bound)
//| {
//| 	TAILQ_REMOVE(&http->sockets, bound, next);
//| 	evconnlistener_free(bound->listener);
//| 	mm_free(bound);
//| }
//|
//| static struct evhttp*
//| evhttp_new_object(void)
//| {
//| 	struct evhttp *http = NULL;
//|
//| 	if ((http = mm_calloc(1, sizeof(struct evhttp))) == NULL) {
//| 		event_warn("%s: calloc", __func__);
//| 		return (NULL);
//| 	}
//|
//| 	evutil_timerclear(&http->timeout);
//| 	evhttp_set_max_headers_size(http, EV_SIZE_MAX);
//| 	evhttp_set_max_body_size(http, EV_SIZE_MAX);
//| 	evhttp_set_default_content_type(http, "text/html; charset=ISO-8859-1");
//| 	evhttp_set_allowed_methods(http,
//| 	    EVHTTP_REQ_GET |
//| 	    EVHTTP_REQ_POST |
//| 	    EVHTTP_REQ_HEAD |
//| 	    EVHTTP_REQ_PUT |
//| 	    EVHTTP_REQ_DELETE);
//|
//| 	TAILQ_INIT(&http->sockets);
//| 	TAILQ_INIT(&http->callbacks);
//| 	TAILQ_INIT(&http->connections);
//| 	TAILQ_INIT(&http->virtualhosts);
//| 	TAILQ_INIT(&http->aliases);
//|
//| 	return (http);
//| }
//|
//| struct evhttp *
//| evhttp_new(struct event_base *base)
//| {
//| 	struct evhttp *http = NULL;
//|
//| 	http = evhttp_new_object();
//| 	if (http == NULL)
//| 		return (NULL);
//| 	http->base = base;
//|
//| 	return (http);
//| }
//|
//| /*
//|  * Start a web server on the specified address and port.
//|  */
//|
//| struct evhttp *
//| evhttp_start(const char *address, ev_uint16_t port)
//| {
//| 	struct evhttp *http = NULL;
//|
//| 	http = evhttp_new_object();
//| 	if (http == NULL)
//| 		return (NULL);
//| 	if (evhttp_bind_socket(http, address, port) == -1) {
//| 		mm_free(http);
//| 		return (NULL);
//| 	}
//|
//| 	return (http);
//| }
//|
//| void
//| evhttp_free(struct evhttp* http)
//| {
//| 	struct evhttp_cb *http_cb;
//| 	struct evhttp_connection *evcon;
//| 	struct evhttp_bound_socket *bound;
//| 	struct evhttp* vhost;
//| 	struct evhttp_server_alias *alias;
//|
//| 	/* Remove the accepting part */
//| 	while ((bound = TAILQ_FIRST(&http->sockets)) != NULL) {
//| 		TAILQ_REMOVE(&http->sockets, bound, next);
//|
//| 		evconnlistener_free(bound->listener);
//|
//| 		mm_free(bound);
//| 	}
//|
//| 	while ((evcon = TAILQ_FIRST(&http->connections)) != NULL) {
//| 		/* evhttp_connection_free removes the connection */
//| 		evhttp_connection_free(evcon);
//| 	}
//|
//| 	while ((http_cb = TAILQ_FIRST(&http->callbacks)) != NULL) {
//| 		TAILQ_REMOVE(&http->callbacks, http_cb, next);
//| 		mm_free(http_cb->what);
//| 		mm_free(http_cb);
//| 	}
//|
//| 	while ((vhost = TAILQ_FIRST(&http->virtualhosts)) != NULL) {
//| 		TAILQ_REMOVE(&http->virtualhosts, vhost, next_vhost);
//|
//| 		evhttp_free(vhost);
//| 	}
//|
//| 	if (http->vhost_pattern != NULL)
//| 		mm_free(http->vhost_pattern);
//|
//| 	while ((alias = TAILQ_FIRST(&http->aliases)) != NULL) {
//| 		TAILQ_REMOVE(&http->aliases, alias, next);
//| 		mm_free(alias->alias);
//| 		mm_free(alias);
//| 	}
//|
//| 	mm_free(http);
//| }
//|
//| int
//| evhttp_add_virtual_host(struct evhttp* http, const char *pattern,
//|     struct evhttp* vhost)
//| {
//| 	/* a vhost can only be a vhost once and should not have bound sockets */
//| 	if (vhost->vhost_pattern != NULL ||
//| 	    TAILQ_FIRST(&vhost->sockets) != NULL)
//| 		return (-1);
//|
//| 	vhost->vhost_pattern = mm_strdup(pattern);
//| 	if (vhost->vhost_pattern == NULL)
//| 		return (-1);
//|
//| 	TAILQ_INSERT_TAIL(&http->virtualhosts, vhost, next_vhost);
//|
//| 	return (0);
//| }
//|
//| int
//| evhttp_remove_virtual_host(struct evhttp* http, struct evhttp* vhost)
//| {
//| 	if (vhost->vhost_pattern == NULL)
//| 		return (-1);
//|
//| 	TAILQ_REMOVE(&http->virtualhosts, vhost, next_vhost);
//|
//| 	mm_free(vhost->vhost_pattern);
//| 	vhost->vhost_pattern = NULL;
//|
//| 	return (0);
//| }
//|
//| int
//| evhttp_add_server_alias(struct evhttp *http, const char *alias)
//| {
//| 	struct evhttp_server_alias *evalias;
//|
//| 	evalias = mm_calloc(1, sizeof(*evalias));
//| 	if (!evalias)
//| 		return -1;
//|
//| 	evalias->alias = mm_strdup(alias);
//| 	if (!evalias->alias) {
//| 		mm_free(evalias);
//| 		return -1;
//| 	}
//|
//| 	TAILQ_INSERT_TAIL(&http->aliases, evalias, next);
//|
//| 	return 0;
//| }
//|
//| int
//| evhttp_remove_server_alias(struct evhttp *http, const char *alias)
//| {
//| 	struct evhttp_server_alias *evalias;
//|
//| 	TAILQ_FOREACH(evalias, &http->aliases, next) {
//| 		if (evutil_ascii_strcasecmp(evalias->alias, alias) == 0) {
//| 			TAILQ_REMOVE(&http->aliases, evalias, next);
//| 			mm_free(evalias->alias);
//| 			mm_free(evalias);
//| 			return 0;
//| 		}
//| 	}
//|
//| 	return -1;
//| }
//|
//| void
//| evhttp_set_timeout(struct evhttp* http, int timeout_in_secs)
//| {
//| 	if (timeout_in_secs == -1) {
//| 		evhttp_set_timeout_tv(http, NULL);
//| 	} else {
//| 		struct timeval tv;
//| 		tv.tv_sec = timeout_in_secs;
//| 		tv.tv_usec = 0;
//| 		evhttp_set_timeout_tv(http, &tv);
//| 	}
//| }
//|
//| void
//| evhttp_set_timeout_tv(struct evhttp* http, const struct timeval* tv)
//| {
//| 	if (tv) {
//| 		http->timeout = *tv;
//| 	} else {
//| 		evutil_timerclear(&http->timeout);
//| 	}
//| }
//|
//| int evhttp_set_flags(struct evhttp *http, int flags)
//| {
//| 	int avail_flags = 0;
//| 	avail_flags |= EVHTTP_SERVER_LINGERING_CLOSE;
//|
//| 	if (flags & ~avail_flags)
//| 		return 1;
//| 	http->flags &= ~avail_flags;
//|
//| 	http->flags |= flags;
//|
//| 	return 0;
//| }
//|
//| void
//| evhttp_set_max_headers_size(struct evhttp* http, ev_ssize_t max_headers_size)
//| {
//| 	if (max_headers_size < 0)
//| 		http->default_max_headers_size = EV_SIZE_MAX;
//| 	else
//| 		http->default_max_headers_size = max_headers_size;
//| }
//|
//| void
//| evhttp_set_max_body_size(struct evhttp* http, ev_ssize_t max_body_size)
//| {
//| 	if (max_body_size < 0)
//| 		http->default_max_body_size = EV_UINT64_MAX;
//| 	else
//| 		http->default_max_body_size = max_body_size;
//| }
//|
//| void
//| evhttp_set_default_content_type(struct evhttp *http,
//| 	const char *content_type) {
//| 	http->default_content_type = content_type;
//| }
//|
//| void
//| evhttp_set_allowed_methods(struct evhttp* http, ev_uint16_t methods)
//| {
//| 	http->allowed_methods = methods;
//| }
//|
//| int
//| evhttp_set_cb(struct evhttp *http, const char *uri,
//|     void (*cb)(struct evhttp_request *, void *), void *cbarg)
//| {
//| 	struct evhttp_cb *http_cb;
//|
//| 	TAILQ_FOREACH(http_cb, &http->callbacks, next) {
//| 		if (strcmp(http_cb->what, uri) == 0)
//| 			return (-1);
//| 	}
//|
//| 	if ((http_cb = mm_calloc(1, sizeof(struct evhttp_cb))) == NULL) {
//| 		event_warn("%s: calloc", __func__);
//| 		return (-2);
//| 	}
//|
//| 	http_cb->what = mm_strdup(uri);
//| 	if (http_cb->what == NULL) {
//| 		event_warn("%s: strdup", __func__);
//| 		mm_free(http_cb);
//| 		return (-3);
//| 	}
//| 	http_cb->cb = cb;
//| 	http_cb->cbarg = cbarg;
//|
//| 	TAILQ_INSERT_TAIL(&http->callbacks, http_cb, next);
//|
//| 	return (0);
//| }
//|
//| int
//| evhttp_del_cb(struct evhttp *http, const char *uri)
//| {
//| 	struct evhttp_cb *http_cb;
//|
//| 	TAILQ_FOREACH(http_cb, &http->callbacks, next) {
//| 		if (strcmp(http_cb->what, uri) == 0)
//| 			break;
//| 	}
//| 	if (http_cb == NULL)
//| 		return (-1);
//|
//| 	TAILQ_REMOVE(&http->callbacks, http_cb, next);
//| 	mm_free(http_cb->what);
//| 	mm_free(http_cb);
//|
//| 	return (0);
//| }
//|
//| void
//| evhttp_set_gencb(struct evhttp *http,
//|     void (*cb)(struct evhttp_request *, void *), void *cbarg)
//| {
//| 	http->gencb = cb;
//| 	http->gencbarg = cbarg;
//| }
//|
//| void
//| evhttp_set_bevcb(struct evhttp *http,
//|     struct bufferevent* (*cb)(struct event_base *, void *), void *cbarg)
//| {
//| 	http->bevcb = cb;
//| 	http->bevcbarg = cbarg;
//| }
//|
//| /*
//|  * Request related functions
//|  */
//|
//| struct evhttp_request *
//| evhttp_request_new(void (*cb)(struct evhttp_request *, void *), void *arg)
//| {
//| 	struct evhttp_request *req = NULL;
//|
//| 	/* Allocate request structure */
//| 	if ((req = mm_calloc(1, sizeof(struct evhttp_request))) == NULL) {
//| 		event_warn("%s: calloc", __func__);
//| 		goto error;
//| 	}
//|
//| 	req->headers_size = 0;
//| 	req->body_size = 0;
//|
//| 	req->kind = EVHTTP_RESPONSE;
//| 	req->input_headers = mm_calloc(1, sizeof(struct evkeyvalq));
//| 	if (req->input_headers == NULL) {
//| 		event_warn("%s: calloc", __func__);
//| 		goto error;
//| 	}
//| 	TAILQ_INIT(req->input_headers);
//|
//| 	req->output_headers = mm_calloc(1, sizeof(struct evkeyvalq));
//| 	if (req->output_headers == NULL) {
//| 		event_warn("%s: calloc", __func__);
//| 		goto error;
//| 	}
//| 	TAILQ_INIT(req->output_headers);
//|
//| 	if ((req->input_buffer = evbuffer_new()) == NULL) {
//| 		event_warn("%s: evbuffer_new", __func__);
//| 		goto error;
//| 	}
//|
//| 	if ((req->output_buffer = evbuffer_new()) == NULL) {
//| 		event_warn("%s: evbuffer_new", __func__);
//| 		goto error;
//| 	}
//|
//| 	req->cb = cb;
//| 	req->cb_arg = arg;
//|
//| 	return (req);
//|
//|  error:
//| 	if (req != NULL)
//| 		evhttp_request_free(req);
//| 	return (NULL);
//| }
//|
//| void
//| evhttp_request_free(struct evhttp_request *req)
//| {
//| 	if ((req->flags & EVHTTP_REQ_DEFER_FREE) != 0) {
//| 		req->flags |= EVHTTP_REQ_NEEDS_FREE;
//| 		return;
//| 	}
//|
//| 	if (req->remote_host != NULL)
//| 		mm_free(req->remote_host);
//| 	if (req->uri != NULL)
//| 		mm_free(req->uri);
//| 	if (req->uri_elems != NULL)
//| 		evhttp_uri_free(req->uri_elems);
//| 	if (req->response_code_line != NULL)
//| 		mm_free(req->response_code_line);
//| 	if (req->host_cache != NULL)
//| 		mm_free(req->host_cache);
//|
//| 	evhttp_clear_headers(req->input_headers);
//| 	mm_free(req->input_headers);
//|
//| 	evhttp_clear_headers(req->output_headers);
//| 	mm_free(req->output_headers);
//|
//| 	if (req->input_buffer != NULL)
//| 		evbuffer_free(req->input_buffer);
//|
//| 	if (req->output_buffer != NULL)
//| 		evbuffer_free(req->output_buffer);
//|
//| 	mm_free(req);
//| }
//|
//| void
//| evhttp_request_own(struct evhttp_request *req)
//| {
//| 	req->flags |= EVHTTP_USER_OWNED;
//| }
//|
//| int
//| evhttp_request_is_owned(struct evhttp_request *req)
//| {
//| 	return (req->flags & EVHTTP_USER_OWNED) != 0;
//| }
//|
//| struct evhttp_connection *
//| evhttp_request_get_connection(struct evhttp_request *req)
//| {
//| 	return req->evcon;
//| }
//|
//| struct event_base *
//| evhttp_connection_get_base(struct evhttp_connection *conn)
//| {
//| 	return conn->base;
//| }
//|
//| void
//| evhttp_request_set_chunked_cb(struct evhttp_request *req,
//|     void (*cb)(struct evhttp_request *, void *))
//| {
//| 	req->chunk_cb = cb;
//| }
//|
//| void
//| evhttp_request_set_header_cb(struct evhttp_request *req,
//|     int (*cb)(struct evhttp_request *, void *))
//| {
//| 	req->header_cb = cb;
//| }
//|
//| void
//| evhttp_request_set_error_cb(struct evhttp_request *req,
//|     void (*cb)(enum evhttp_request_error, void *))
//| {
//| 	req->error_cb = cb;
//| }
//|
//| void
//| evhttp_request_set_on_complete_cb(struct evhttp_request *req,
//|     void (*cb)(struct evhttp_request *, void *), void *cb_arg)
//| {
//| 	req->on_complete_cb = cb;
//| 	req->on_complete_cb_arg = cb_arg;
//| }
//|
//| /*
//|  * Allows for inspection of the request URI
//|  */
//|
//| const char *
//| evhttp_request_get_uri(const struct evhttp_request *req) {
//| 	if (req->uri == NULL)
//| 		event_debug(("%s: request %p has no uri\n", __func__, req));
//| 	return (req->uri);
//| }
//|
//| const struct evhttp_uri *
//| evhttp_request_get_evhttp_uri(const struct evhttp_request *req) {
//| 	if (req->uri_elems == NULL)
//| 		event_debug(("%s: request %p has no uri elems\n",
//| 			    __func__, req));
//| 	return (req->uri_elems);
//| }
//|
//| const char *
//| evhttp_request_get_host(struct evhttp_request *req)
//| {
pub(crate) fn evhttp_request_get_host(req: &mut EvhttpRequest) -> Option<Vec<u8>> {
    //| 	const char *host = NULL;
    //|
    //| 	if (req->host_cache)
    //| 		return req->host_cache;
    //|
    if let Some(cache) = &req.host_cache {
        return Some(cache.clone());
    }

    //| 	if (req->uri_elems)
    //| 		host = evhttp_uri_get_host(req->uri_elems);
    //| 	if (!host && req->input_headers) {
    let mut host: Option<Vec<u8>> = req.uri_elems.as_ref().and_then(|u| u.host.clone());
    //| 		const char *p;
    //| 		size_t len;
    //|
    if host.is_none() {
        //| 		host = evhttp_find_header(req->input_headers, "Host");
        //| 		/* The Host: header may include a port. Remove it here
        //| 		   to be consistent with uri_elems case above. */
        //| 		if (host) {
        if let Some(h) = evhttp_find_header(&req.input_headers, b"Host") {
            let h = h.to_vec();
            //| 			p = host + strlen(host) - 1;
            //| 			while (p > host && EVUTIL_ISDIGIT_(*p))
            //| 				--p;
            //| 			if (p > host && *p == ':') {
            let mut p = h.len() as isize - 1;
            while p > 0 && EVUTIL_ISDIGIT_(at(&h, p)) {
                p -= 1;
            }
            //| 				len = p - host;
            //| 				req->host_cache = mm_malloc(len + 1);
            //| 				if (!req->host_cache) {
            //| 					event_warn("%s: malloc", __func__);
            //| 					return NULL;
            //| 				}
            //| 				memcpy(req->host_cache, host, len);
            //| 				req->host_cache[len] = '\0';
            //| 				host = req->host_cache;
            if p > 0 && at(&h, p) == b':' {
                let len = p as usize;
                req.host_cache = Some(h[..len].to_vec());
                host = req.host_cache.clone();
            } else {
                host = Some(h);
            }
        }
    }

    //| 			}
    //| 		}
    //| 	}
    host
}

// [no-equivalent: http.c 4172-4389 (the connection accessors, evhttp_get_request_connection, evhttp_get_request,
// name_from_addr): the server connection and the listener are own design in rpc_conn.rs (design r4 7.1, D-10301 (B)),
// each behaviour naming its http.c function there]

// The listener socket as evhttp_bind_socket makes it (bind_socket(address, port, 1)); the caller (rpc_conn.rs
// Listener::listen, evhttp_accept_socket_with_handle) puts it in the listening state with backlog 128.
// [no-equivalent: third-party/libevent/http.c 4172-4389: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| 	return host;
//| }
//|
//| enum evhttp_cmd_type
//| evhttp_request_get_command(const struct evhttp_request *req) {
//| 	return (req->type);
//| }
//|
//| int
//| evhttp_request_get_response_code(const struct evhttp_request *req)
//| {
//| 	return req->response_code;
//| }
//|
//| const char *
//| evhttp_request_get_response_code_line(const struct evhttp_request *req)
//| {
//| 	return req->response_code_line;
//| }
//|
//| /** Returns the input headers */
//| struct evkeyvalq *evhttp_request_get_input_headers(struct evhttp_request *req)
//| {
//| 	return (req->input_headers);
//| }
//|
//| /** Returns the output headers */
//| struct evkeyvalq *evhttp_request_get_output_headers(struct evhttp_request *req)
//| {
//| 	return (req->output_headers);
//| }
//|
//| /** Returns the input buffer */
//| struct evbuffer *evhttp_request_get_input_buffer(struct evhttp_request *req)
//| {
//| 	return (req->input_buffer);
//| }
//|
//| /** Returns the output buffer */
//| struct evbuffer *evhttp_request_get_output_buffer(struct evhttp_request *req)
//| {
//| 	return (req->output_buffer);
//| }
//|
//|
//| /*
//|  * Takes a file descriptor to read a request from.
//|  * The callback is executed once the whole request has been read.
//|  */
//|
//| static struct evhttp_connection*
//| evhttp_get_request_connection(
//| 	struct evhttp* http,
//| 	evutil_socket_t fd, struct sockaddr *sa, ev_socklen_t salen)
//| {
//| 	struct evhttp_connection *evcon;
//| 	char *hostname = NULL, *portname = NULL;
//| 	struct bufferevent* bev = NULL;
//|
//| #ifdef EVENT__HAVE_STRUCT_SOCKADDR_UN
//| 	if (sa->sa_family == AF_UNIX) {
//| 		struct sockaddr_un *sa_un = (struct sockaddr_un *)sa;
//| 		sa_un->sun_path[0] = '\0';
//| 	}
//| #endif
//|
//| 	name_from_addr(sa, salen, &hostname, &portname);
//| 	if (hostname == NULL || portname == NULL) {
//| 		if (hostname) mm_free(hostname);
//| 		if (portname) mm_free(portname);
//| 		return (NULL);
//| 	}
//|
//| 	event_debug(("%s: new request from %s:%s on "EV_SOCK_FMT"\n",
//| 		__func__, hostname, portname, EV_SOCK_ARG(fd)));
//|
//| 	/* we need a connection object to put the http request on */
//| 	if (http->bevcb != NULL) {
//| 		bev = (*http->bevcb)(http->base, http->bevcbarg);
//| 	}
//| 	evcon = evhttp_connection_base_bufferevent_new(
//| 		http->base, NULL, bev, hostname, atoi(portname));
//| 	mm_free(hostname);
//| 	mm_free(portname);
//| 	if (evcon == NULL)
//| 		return (NULL);
//|
//| 	evcon->max_headers_size = http->default_max_headers_size;
//| 	evcon->max_body_size = http->default_max_body_size;
//| 	if (http->flags & EVHTTP_SERVER_LINGERING_CLOSE)
//| 		evcon->flags |= EVHTTP_CON_LINGERING_CLOSE;
//|
//| 	evcon->flags |= EVHTTP_CON_INCOMING;
//| 	evcon->state = EVCON_READING_FIRSTLINE;
//|
//| 	evcon->fd = fd;
//|
//| 	if (bufferevent_setfd(evcon->bufev, fd))
//| 		goto err;
//| 	if (bufferevent_enable(evcon->bufev, EV_READ))
//| 		goto err;
//| 	if (bufferevent_disable(evcon->bufev, EV_WRITE))
//| 		goto err;
//| 	bufferevent_socket_set_conn_address_(evcon->bufev, sa, salen);
//|
//| 	return (evcon);
//|
//| err:
//| 	evhttp_connection_free(evcon);
//| 	return (NULL);
//| }
//|
//| static int
//| evhttp_associate_new_request_with_connection(struct evhttp_connection *evcon)
//| {
//| 	struct evhttp *http = evcon->http_server;
//| 	struct evhttp_request *req;
//| 	if ((req = evhttp_request_new(evhttp_handle_request, http)) == NULL)
//| 		return (-1);
//|
//| 	if ((req->remote_host = mm_strdup(evcon->address)) == NULL) {
//| 		event_warn("%s: strdup", __func__);
//| 		evhttp_request_free(req);
//| 		return (-1);
//| 	}
//| 	req->remote_port = evcon->port;
//|
//| 	req->evcon = evcon;	/* the request ends up owning the connection */
//| 	req->flags |= EVHTTP_REQ_OWN_CONNECTION;
//|
//| 	/* We did not present the request to the user user yet, so treat it as
//| 	 * if the user was done with the request.  This allows us to free the
//| 	 * request on a persistent connection if the client drops it without
//| 	 * sending a request.
//| 	 */
//| 	req->userdone = 1;
//|
//| 	TAILQ_INSERT_TAIL(&evcon->requests, req, next);
//|
//| 	req->kind = EVHTTP_REQUEST;
//|
//|
//| 	evhttp_start_read_(evcon);
//|
//| 	return (0);
//| }
//|
//| static void
//| evhttp_get_request(struct evhttp *http, evutil_socket_t fd,
//|     struct sockaddr *sa, ev_socklen_t salen)
//| {
//| 	struct evhttp_connection *evcon;
//|
//| 	evcon = evhttp_get_request_connection(http, fd, sa, salen);
//| 	if (evcon == NULL) {
//| 		event_sock_warn(fd, "%s: cannot get connection on "EV_SOCK_FMT,
//| 		    __func__, EV_SOCK_ARG(fd));
//| 		evutil_closesocket(fd);
//| 		return;
//| 	}
//|
//| 	/* the timeout can be used by the server to close idle connections */
//| 	if (evutil_timerisset(&http->timeout))
//| 		evhttp_connection_set_timeout_tv(evcon, &http->timeout);
//|
//| 	/*
//| 	 * if we want to accept more than one request on a connection,
//| 	 * we need to know which http server it belongs to.
//| 	 */
//| 	evcon->http_server = http;
//| 	TAILQ_INSERT_TAIL(&http->connections, evcon, next);
//|
//| 	if (evhttp_associate_new_request_with_connection(evcon) == -1)
//| 		evhttp_connection_free(evcon);
//| }
//|
//|
//| /*
//|  * Network helper functions that we do not want to export to the rest of
//|  * the world.
//|  */
//|
//| static void
//| name_from_addr(struct sockaddr *sa, ev_socklen_t salen,
//|     char **phost, char **pport)
//| {
//| 	char ntop[NI_MAXHOST];
//| 	char strport[NI_MAXSERV];
//| 	int ni_result;
//|
//| #ifdef EVENT__HAVE_GETNAMEINFO
//| 	ni_result = getnameinfo(sa, salen,
//| 		ntop, sizeof(ntop), strport, sizeof(strport),
//| 		NI_NUMERICHOST|NI_NUMERICSERV);
//|
//| 	if (ni_result != 0) {
//| #ifdef EAI_SYSTEM
//| 		/* Windows doesn't have an EAI_SYSTEM. */
//| 		if (ni_result == EAI_SYSTEM)
//| 			event_err(1, "getnameinfo failed");
//| 		else
//| #endif
//| 			event_errx(1, "getnameinfo failed: %s", gai_strerror(ni_result));
//| 		return;
//| 	}
//| #else
//| 	ni_result = fake_getnameinfo(sa, salen,
//| 		ntop, sizeof(ntop), strport, sizeof(strport),
//| 		NI_NUMERICHOST|NI_NUMERICSERV);
//| 	if (ni_result != 0)
//| 			return;
//| #endif
//|
//| 	*phost = mm_strdup(ntop);
//| 	*pport = mm_strdup(strport);
//| }
//|
//| /* Create a non-blocking socket and bind it */
//| static evutil_socket_t
//| create_bind_socket_nonblock(struct evutil_addrinfo *ai, int reuse)
//| {
// `ai` is the first result of make_addrinfo (None: an unbound socket). The socket is returned owned: dropping it is
// evutil_closesocket.
pub(crate) fn create_bind_socket_nonblock(
    ai: Option<std::net::SocketAddr>,
    reuse: bool,
) -> Option<socket2::Socket> {
    //| 	evutil_socket_t fd;
    //|
    //| 	int on = 1, r;
    //| 	int serrno;
    //|
    //| 	/* Create listen socket */
    //| 	fd = evutil_socket_(ai ? ai->ai_family : AF_INET,
    //| 	    SOCK_STREAM|EVUTIL_SOCK_NONBLOCK|EVUTIL_SOCK_CLOEXEC, 0);
    // [gap: Rust-only] socket2 sets close-on-exec at creation (SOCK_CLOEXEC on Linux, FD_CLOEXEC elsewhere), as
    // EVUTIL_SOCK_CLOEXEC; EVUTIL_SOCK_NONBLOCK is set right after it
    let domain = match ai {
        Some(a) => socket2::Domain::for_address(a),
        None => socket2::Domain::IPV4,
    };
    let fd = match socket2::Socket::new(domain, socket2::Type::STREAM, None) {
        Ok(fd) if fd.set_nonblocking(true).is_ok() => fd,
        //| 	if (fd == -1) {
        //| 			event_sock_warn(-1, "socket");
        //| 			return (-1);
        //| 	}
        Ok(_) | Err(_) => {
            // libevent's default log (no event_set_log_callback in Transmission): stderr, "[warn] msg: strerror"
            eprintln!("[warn] socket: {}", std::io::Error::last_os_error());
            return None;
        }
    };
    //|
    //| 	if (setsockopt(fd, SOL_SOCKET, SO_KEEPALIVE, (void *)&on, sizeof(on))<0)
    //| 		goto out;
    //| 	if (reuse) {
    //| 		if (evutil_make_listen_socket_reuseable(fd) < 0)
    //| 			goto out;
    //| 	}
    //|
    if fd.set_keepalive(true).is_err() {
        return None;
    }
    if reuse {
        if crate::sys_net::sys_make_listen_socket_reuseable(std::os::fd::AsRawFd::as_raw_fd(&fd))
            < 0
        {
            return None;
        }
    }
    //| 	if (ai != NULL) {
    //| 		r = bind(fd, ai->ai_addr, (ev_socklen_t)ai->ai_addrlen);
    //| 		if (r == -1)
    //| 			goto out;
    //| 	}
    //|
    //| 	return (fd);
    //|
    if let Some(ai) = ai {
        if fd.bind(&socket2::SockAddr::from(ai)).is_err() {
            return None;
        }
    }
    Some(fd)
    //|  out:
    //| 	serrno = EVUTIL_SOCKET_ERROR();
    //| 	evutil_closesocket(fd);
    //| 	EVUTIL_SET_SOCKET_ERROR(serrno);
    //| 	return (-1);
    //| }
    // the `out:` path is the early `return None` above: `fd` drops there (evutil_closesocket) and the socket error
    // stays with the caller through std::io::Error::last_os_error until another call changes it
}

//|
//| static struct evutil_addrinfo *
//| make_addrinfo(const char *address, ev_uint16_t port)
//| {
// [deviation: rpc_http.001] resolver failure printed with the numeric code, see DV-11
// The resolved list, in getaddrinfo order; None when resolution failed (the warning is written as in the C).
pub(crate) fn make_addrinfo(
    address: Option<&[u8]>,
    port: u16,
) -> Option<Vec<std::net::SocketAddr>> {
    //| 	struct evutil_addrinfo *ai = NULL;
    //|
    //| 	struct evutil_addrinfo hints;
    //| 	char strport[NI_MAXSERV];
    //| 	int ai_result;
    //|
    //| 	memset(&hints, 0, sizeof(hints));
    //| 	hints.ai_family = AF_UNSPEC;
    //| 	hints.ai_socktype = SOCK_STREAM;
    //| 	/* turn NULL hostname into INADDR_ANY, and skip looking up any address
    //| 	 * types we don't have an interface to connect to. */
    //| 	hints.ai_flags = EVUTIL_AI_PASSIVE|EVUTIL_AI_ADDRCONFIG;
    //| 	evutil_snprintf(strport, sizeof(strport), "%d", port);
    // [no-equivalent: the hints struct: sys_getaddrinfo takes family, socktype and flags; memset is its zeroed hints]
    let strport = format!("{port}");
    // a host name that is not UTF-8 cannot be passed as &str; getaddrinfo would not resolve it either
    let ai = match address.map(std::str::from_utf8) {
        Some(Err(_)) => Err(libc::EAI_NONAME),
        Some(Ok(a)) => crate::sys_net::sys_getaddrinfo(
            Some(a),
            Some(&strport),
            libc::AF_UNSPEC,
            libc::SOCK_STREAM,
            libc::AI_PASSIVE | libc::AI_ADDRCONFIG,
        ),
        None => crate::sys_net::sys_getaddrinfo(
            None,
            Some(&strport),
            libc::AF_UNSPEC,
            libc::SOCK_STREAM,
            libc::AI_PASSIVE | libc::AI_ADDRCONFIG,
        ),
    };
    //| 	if ((ai_result = evutil_getaddrinfo(address, strport, &hints, &ai))
    //| 	    != 0) {
    //| 		if (ai_result == EVUTIL_EAI_SYSTEM)
    //| 			event_warn("getaddrinfo");
    //| 		else
    //| 			event_warnx("getaddrinfo: %s",
    //| 			    evutil_gai_strerror(ai_result));
    //| 		return (NULL);
    //| 	}
    match ai {
        Ok(ai) => Some(ai),
        Err(ai_result) => {
            if ai_result == libc::EAI_SYSTEM {
                eprintln!("[warn] getaddrinfo: {}", std::io::Error::last_os_error());
            } else {
                // [gap: Rust-only] evutil_gai_strerror (gai_strerror) needs an unsafe C-string read: the code is written
                eprintln!("[warn] getaddrinfo: error {ai_result}");
            }
            None
        }
    }
    //|
    //| 	return (ai);
    //| }
}

//|
//| static evutil_socket_t
//| bind_socket(const char *address, ev_uint16_t port, int reuse)
//| {
pub(crate) fn bind_socket(
    address: Option<&[u8]>,
    port: u16,
    reuse: bool,
) -> Option<socket2::Socket> {
    //| 	evutil_socket_t fd;
    //| 	struct evutil_addrinfo *aitop = NULL;
    //|
    //| 	/* just create an unbound socket */
    //| 	if (address == NULL && port == 0)
    //| 		return create_bind_socket_nonblock(NULL, 0);
    //|
    if address.is_none() && port == 0 {
        return create_bind_socket_nonblock(None, false);
    }
    //| 	aitop = make_addrinfo(address, port);
    //|
    //| 	if (aitop == NULL)
    //| 		return (-1);
    //|
    let aitop = make_addrinfo(address, port)?;
    // only the first result is used (ai, not its ai_next); an empty list (no IPv4 or IPv6 entry) is a failure
    let first = *aitop.first()?;
    //| 	fd = create_bind_socket_nonblock(aitop, reuse);
    //|
    //| 	evutil_freeaddrinfo(aitop);
    //|
    //| 	return (fd);
    //| }
    // evutil_freeaddrinfo: the Vec of copied addresses drops here
    create_bind_socket_nonblock(Some(first), reuse)
}

// [no-equivalent: third-party/libevent/http.c 4479-4479: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| struct evhttp_uri {
//| 	unsigned flags;
//| 	char *scheme; /* scheme; e.g http, ftp etc */
//| 	char *userinfo; /* userinfo (typically username:pass), or NULL */
//| 	char *host; /* hostname, IP address, or NULL */
//| 	int port; /* port, or zero */
//| 	char *path; /* path, or "". */
//| 	char *query; /* query, or NULL */
//| 	char *fragment; /* fragment or NULL */
//| };
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct EvhttpUri {
    pub(crate) flags: u32,
    pub(crate) scheme: Option<Vec<u8>>,
    pub(crate) userinfo: Option<Vec<u8>>,
    pub(crate) host: Option<Vec<u8>>,
    pub(crate) port: i32,
    pub(crate) path: Option<Vec<u8>>,
    pub(crate) query: Option<Vec<u8>>,
    pub(crate) fragment: Option<Vec<u8>>,
}
// include/event2/http.h 1156
pub(crate) const EVHTTP_URI_NONCONFORMANT: u32 = 0x01;

// [no-equivalent: third-party/libevent/http.c 4490-4505: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| struct evhttp_uri *
//| evhttp_uri_new(void)
//| {
//| 	struct evhttp_uri *uri = mm_calloc(sizeof(struct evhttp_uri), 1);
//| 	if (uri)
//| 		uri->port = -1;
//| 	return uri;
//| }
//|
//| void
//| evhttp_uri_set_flags(struct evhttp_uri *uri, unsigned flags)
//| {
//| 	uri->flags = flags;
//| }
//|
//| /* Return true if the string starting at s and ending immediately before eos
//|  * is a valid URI scheme according to RFC3986
//|  */
//| static int
//| scheme_ok(const char *s, const char *eos)
//| {
// The C pointers s and eos are indices into the NUL-terminated buffer b, here and in the URI helpers below.
fn scheme_ok(b: &[u8], s: isize, eos: isize) -> bool {
    let mut s = s;
    //| 	/* scheme = ALPHA *( ALPHA / DIGIT / "+" / "-" / "." ) */
    //| 	EVUTIL_ASSERT(eos >= s);
    //| 	if (s == eos)
    //| 		return 0;
    //| 	if (!EVUTIL_ISALPHA_(*s))
    //| 		return 0;
    debug_assert!(eos >= s);
    if s == eos {
        return false;
    }
    if !EVUTIL_ISALPHA_(at(b, s)) {
        return false;
    }
    //| 	while (++s < eos) {
    //| 		if (! EVUTIL_ISALNUM_(*s) &&
    //| 		    *s != '+' && *s != '-' && *s != '.')
    //| 			return 0;
    //| 	}
    //| 	return 1;
    //| }
    loop {
        s += 1;
        if s >= eos {
            break;
        }
        if !EVUTIL_ISALNUM_(at(b, s)) && at(b, s) != b'+' && at(b, s) != b'-' && at(b, s) != b'.' {
            return false;
        }
    }
    true
}

// [no-equivalent: third-party/libevent/http.c 4525-4525: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| #define SUBDELIMS "!$&'()*+,;="
const SUBDELIMS: &[u8] = b"!$&'()*+,;=";

// [no-equivalent: third-party/libevent/http.c 4527-4527: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /* Return true iff [s..eos) is a valid userinfo */
//| static int
//| userinfo_ok(const char *s, const char *eos)
//| {
fn userinfo_ok(b: &[u8], s: isize, eos: isize) -> bool {
    let mut s = s;
    //| 	while (s < eos) {
    //| 		if (CHAR_IS_UNRESERVED(*s) ||
    //| 		    strchr(SUBDELIMS, *s) ||
    //| 		    *s == ':')
    //| 			++s;
    while s < eos {
        if CHAR_IS_UNRESERVED(at(b, s)) || strchr_set(SUBDELIMS, at(b, s)) || at(b, s) == b':' {
            s += 1;
            //| 		else if (*s == '%' && s+2 < eos &&
            //| 		    EVUTIL_ISXDIGIT_(s[1]) &&
            //| 		    EVUTIL_ISXDIGIT_(s[2]))
            //| 			s += 3;
        } else if at(b, s) == b'%'
            && s + 2 < eos
            && EVUTIL_ISXDIGIT_(at(b, s + 1))
            && EVUTIL_ISXDIGIT_(at(b, s + 2))
        {
            s += 3;
            //| 		else
            //| 			return 0;
        } else {
            return false;
        }
        //| 	}
        //| 	return 1;
        //| }
    }
    true
}

// [no-equivalent: third-party/libevent/http.c 4546-4546: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static int
//| regname_ok(const char *s, const char *eos)
//| {
fn regname_ok(b: &[u8], s: isize, eos: isize) -> bool {
    let mut s = s;
    //| 	while (s && s<eos) {
    //| 		if (CHAR_IS_UNRESERVED(*s) ||
    //| 		    strchr(SUBDELIMS, *s))
    //| 			++s;
    while s < eos {
        if CHAR_IS_UNRESERVED(at(b, s)) || strchr_set(SUBDELIMS, at(b, s)) {
            s += 1;
            //| 		else if (*s == '%' &&
            //| 		    EVUTIL_ISXDIGIT_(s[1]) &&
            //| 		    EVUTIL_ISXDIGIT_(s[2]))
            //| 			s += 3;
        } else if at(b, s) == b'%'
            && EVUTIL_ISXDIGIT_(at(b, s + 1))
            && EVUTIL_ISXDIGIT_(at(b, s + 2))
        {
            s += 3;
            //| 		else
            //| 			return 0;
        } else {
            return false;
        }
        //| 	}
        //| 	return 1;
        //| }
    }
    true
}

// [no-equivalent: third-party/libevent/http.c 4563-4563: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static int
//| parse_port(const char *s, const char *eos)
//| {
fn parse_port(b: &[u8], s: isize, eos: isize) -> i32 {
    let mut s = s;
    //| 	int portnum = 0;
    //| 	while (s < eos) {
    let mut portnum: i32 = 0;
    while s < eos {
        //| 		if (! EVUTIL_ISDIGIT_(*s))
        //| 			return -1;
        if !EVUTIL_ISDIGIT_(at(b, s)) {
            return -1;
        }
        //| 		portnum = (portnum * 10) + (*s - '0');
        //| 		if (portnum < 0)
        //| 			return -1;
        //| 		if (portnum > 65535)
        //| 			return -1;
        //| 		++s;
        portnum = portnum * 10 + i32::from(at(b, s) - b'0');
        if portnum < 0 {
            return -1;
        }
        if portnum > 65535 {
            return -1;
        }
        s += 1;
        //| 	}
    }
    //| 	return portnum;
    //| }
    portnum
}

// [no-equivalent: third-party/libevent/http.c 4580-4580: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /* returns 0 for bad, 1 for ipv6, 2 for IPvFuture */
//| static int
//| bracket_addr_ok(const char *s, const char *eos)
//| {
fn bracket_addr_ok(b: &[u8], s: isize, eos: isize) -> i32 {
    let (mut s, mut eos) = (s, eos);
    //| 	if (s + 3 > eos || *s != '[' || *(eos-1) != ']')
    //| 		return 0;
    if s + 3 > eos || at(b, s) != b'[' || at(b, eos - 1) != b']' {
        return 0;
    }
    //| 	if (s[1] == 'v') {
    //| 		/* IPvFuture, or junk.
    //| 		   "v" 1*HEXDIG "." 1*( unreserved / sub-delims / ":" )
    //| 		 */
    //| 		s += 2; /* skip [v */
    //| 		--eos;
    //| 		if (!EVUTIL_ISXDIGIT_(*s)) /*require at least one*/
    //| 			return 0;
    if at(b, s + 1) == b'v' {
        s += 2;
        eos -= 1;
        if !EVUTIL_ISXDIGIT_(at(b, s)) {
            return 0;
        }
        //| 		while (s < eos && *s != '.') {
        //| 			if (EVUTIL_ISXDIGIT_(*s))
        //| 				++s;
        //| 			else
        //| 				return 0;
        //| 		}
        while s < eos && at(b, s) != b'.' {
            if EVUTIL_ISXDIGIT_(at(b, s)) {
                s += 1;
            } else {
                return 0;
            }
        }
        //| 		if (*s != '.')
        //| 			return 0;
        //| 		++s;
        if at(b, s) != b'.' {
            return 0;
        }
        s += 1;
        //| 		while (s < eos) {
        //| 			if (CHAR_IS_UNRESERVED(*s) ||
        //| 			    strchr(SUBDELIMS, *s) ||
        //| 			    *s == ':')
        //| 				++s;
        //| 			else
        //| 				return 0;
        //| 		}
        while s < eos {
            if CHAR_IS_UNRESERVED(at(b, s)) || strchr_set(SUBDELIMS, at(b, s)) || at(b, s) == b':' {
                s += 1;
            } else {
                return 0;
            }
        }
        //| 		return 2;
        //| 	} else {
        2
    } else {
        //| 		/* IPv6, or junk */
        //| 		char buf[64];
        //| 		ev_ssize_t n_chars = eos-s-2;
        //| 		struct in6_addr in6;
        //| 		if (n_chars >= 64) /* way too long */
        //| 			return 0;
        let n_chars = eos - s - 2;
        if n_chars >= 64 {
            return 0;
        }
        //| 		memcpy(buf, s+1, n_chars);
        //| 		buf[n_chars]='\0';
        //| 		return (evutil_inet_pton(AF_INET6,buf,&in6)==1) ? 1 : 0;
        //| 	}
        //| }
        let buf = cstr(&b[(s + 1) as usize..(s + 1 + n_chars) as usize]);
        if crate::net::inet_pton6(buf).is_some() {
            1
        } else {
            0
        }
    }
}

// [no-equivalent: third-party/libevent/http.c 4625-4625: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static int
//| parse_authority(struct evhttp_uri *uri, char *s, char *eos)
//| {
fn parse_authority(uri: &mut EvhttpUri, b: &mut [u8], s: isize, eos: isize) -> i32 {
    let mut eos = eos;
    //| 	char *cp, *port;
    //| 	EVUTIL_ASSERT(eos);
    //| 	if (eos == s) {
    //| 		uri->host = mm_strdup("");
    //| 		if (uri->host == NULL) {
    //| 			event_warn("%s: strdup", __func__);
    //| 			return -1;
    //| 		}
    //| 		return 0;
    //| 	}
    if eos == s {
        uri.host = Some(Vec::new());
        return 0;
    }

    //|
    //| 	/* Optionally, we start with "userinfo@" */
    //|
    //| 	cp = strchr(s, '@');
    //| 	if (cp && cp < eos) {
    //| 		if (! userinfo_ok(s,cp))
    //| 			return -1;
    //| 		*cp++ = '\0';
    let at_sign = cstr(&b[s as usize..])
        .iter()
        .position(|&c| c == b'@')
        .map(|i| s + i as isize);
    let cp: isize;
    if let Some(found) = at_sign.filter(|&p| p < eos) {
        if !userinfo_ok(b, s, found) {
            return -1;
        }
        b[found as usize] = 0;
        cp = found + 1;
        //| 		uri->userinfo = mm_strdup(s);
        //| 		if (uri->userinfo == NULL) {
        //| 			event_warn("%s: strdup", __func__);
        //| 			return -1;
        //| 		}
        uri.userinfo = Some(strdup_at(b, s));
        //| 	} else {
        //| 		cp = s;
        //| 	}
    } else {
        cp = s;
    }
    //| 	/* Optionally, we end with ":port" */
    //| 	for (port=eos-1; port >= cp && EVUTIL_ISDIGIT_(*port); --port)
    //| 		;
    let mut port = eos - 1;
    while port >= cp && EVUTIL_ISDIGIT_(at(b, port)) {
        port -= 1;
    }
    //| 	if (port >= cp && *port == ':') {
    //| 		if (port+1 == eos) /* Leave port unspecified; the RFC allows a
    //| 				    * nil port */
    //| 			uri->port = -1;
    //| 		else if ((uri->port = parse_port(port+1, eos))<0)
    //| 			return -1;
    //| 		eos = port;
    //| 	}
    if port >= cp && at(b, port) == b':' {
        if port + 1 == eos {
            uri.port = -1;
        } else {
            uri.port = parse_port(b, port + 1, eos);
            if uri.port < 0 {
                return -1;
            }
        }
        eos = port;
    }
    //| 	/* Now, cp..eos holds the "host" port, which can be an IPv4Address,
    //| 	 * an IP-Literal, or a reg-name */
    //| 	EVUTIL_ASSERT(eos >= cp);
    //| 	if (*cp == '[' && eos >= cp+2 && *(eos-1) == ']') {
    //| 		/* IPv6address, IP-Literal, or junk. */
    //| 		if (! bracket_addr_ok(cp, eos))
    //| 			return -1;
    debug_assert!(eos >= cp);
    if at(b, cp) == b'[' && eos >= cp + 2 && at(b, eos - 1) == b']' {
        if bracket_addr_ok(b, cp, eos) == 0 {
            return -1;
        }
        //| 	} else {
        //| 		/* Make sure the host part is ok. */
        //| 		if (! regname_ok(cp,eos)) /* Match IPv4Address or reg-name */
        //| 			return -1;
        //| 	}
    } else if !regname_ok(b, cp, eos) {
        return -1;
    }
    //| 	uri->host = mm_malloc(eos-cp+1);
    //| 	if (uri->host == NULL) {
    //| 		event_warn("%s: malloc", __func__);
    //| 		return -1;
    //| 	}
    //| 	memcpy(uri->host, cp, eos-cp);
    //| 	uri->host[eos-cp] = '\0';
    //| 	return 0;
    //|
    //| }
    uri.host = Some(b[cp as usize..eos as usize].to_vec());
    0
}

// [no-equivalent: third-party/libevent/http.c 4688-4688: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static char *
//| end_of_authority(char *cp)
//| {
fn end_of_authority(b: &[u8], cp: isize) -> isize {
    let mut cp = cp;
    //| 	while (*cp) {
    //| 		if (*cp == '?' || *cp == '#' || *cp == '/')
    //| 			return cp;
    //| 		++cp;
    //| 	}
    //| 	return cp;
    //| }
    while at(b, cp) != 0 {
        if at(b, cp) == b'?' || at(b, cp) == b'#' || at(b, cp) == b'/' {
            return cp;
        }
        cp += 1;
    }
    cp
}

// [no-equivalent: third-party/libevent/http.c 4699-4699: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| enum uri_part {
//| 	PART_PATH,
//| 	PART_QUERY,
//| 	PART_FRAGMENT
//| };
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UriPart {
    Path,
    Query,
    Fragment,
}

// [no-equivalent: third-party/libevent/http.c 4705-4705: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| /* Return the character after the longest prefix of 'cp' that matches...
//|  *   *pchar / "/" if allow_qchars is false, or
//|  *   *(pchar / "/" / "?") if allow_qchars is true.
//|  */
//| static char *
//| end_of_path(char *cp, enum uri_part part, unsigned flags)
//| {
fn end_of_path(b: &[u8], cp: isize, part: UriPart, flags: u32) -> isize {
    let mut cp = cp;
    //| 	if (flags & EVHTTP_URI_NONCONFORMANT) {
    //| 		/* If NONCONFORMANT:
    //| 		 *   Path is everything up to a # or ? or nul.
    //| 		 *   Query is everything up a # or nul
    //| 		 *   Fragment is everything up to a nul.
    //| 		 */
    if flags & EVHTTP_URI_NONCONFORMANT != 0 {
        //| 		switch (part) {
        //| 		case PART_PATH:
        //| 			while (*cp && *cp != '#' && *cp != '?')
        //| 				++cp;
        //| 			break;
        //| 		case PART_QUERY:
        //| 			while (*cp && *cp != '#')
        //| 				++cp;
        //| 			break;
        //| 		case PART_FRAGMENT:
        //| 			cp += strlen(cp);
        //| 			break;
        //| 		};
        match part {
            UriPart::Path => {
                while at(b, cp) != 0 && at(b, cp) != b'#' && at(b, cp) != b'?' {
                    cp += 1;
                }
            }
            UriPart::Query => {
                while at(b, cp) != 0 && at(b, cp) != b'#' {
                    cp += 1;
                }
            }
            UriPart::Fragment => cp += cstr(&b[cp as usize..]).len() as isize,
        }
        //| 		return cp;
        //| 	}
        return cp;
    }

    //|
    //| 	while (*cp) {
    //| 		if (CHAR_IS_UNRESERVED(*cp) ||
    //| 		    strchr(SUBDELIMS, *cp) ||
    //| 		    *cp == ':' || *cp == '@' || *cp == '/')
    //| 			++cp;
    while at(b, cp) != 0 {
        let c = at(b, cp);
        if CHAR_IS_UNRESERVED(c) || strchr_set(SUBDELIMS, c) || c == b':' || c == b'@' || c == b'/'
        {
            cp += 1;
            //| 		else if (*cp == '%' && EVUTIL_ISXDIGIT_(cp[1]) &&
            //| 		    EVUTIL_ISXDIGIT_(cp[2]))
            //| 			cp += 3;
        } else if c == b'%' && EVUTIL_ISXDIGIT_(at(b, cp + 1)) && EVUTIL_ISXDIGIT_(at(b, cp + 2)) {
            cp += 3;
            //| 		else if (*cp == '?' && part != PART_PATH)
            //| 			++cp;
        } else if c == b'?' && part != UriPart::Path {
            cp += 1;
            //| 		else
            //| 			return cp;
            //| 	}
        } else {
            return cp;
        }
    }
    //| 	return cp;
    //| }
    cp
}

// [no-equivalent: third-party/libevent/http.c 4750-4750: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static int
//| path_matches_noscheme(const char *cp)
//| {
fn path_matches_noscheme(b: &[u8], cp: isize) -> bool {
    let mut cp = cp;
    //| 	while (*cp) {
    //| 		if (*cp == ':')
    //| 			return 0;
    //| 		else if (*cp == '/')
    //| 			return 1;
    //| 		++cp;
    //| 	}
    //| 	return 1;
    //| }
    while at(b, cp) != 0 {
        if at(b, cp) == b':' {
            return false;
        } else if at(b, cp) == b'/' {
            return true;
        }
        cp += 1;
    }
    true
}

// [no-equivalent: third-party/libevent/http.c 4763-4763: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]

//|
//| struct evhttp_uri *
//| evhttp_uri_parse(const char *source_uri)
//| {
//| 	return evhttp_uri_parse_with_flags(source_uri, 0);
//| }
pub(crate) fn evhttp_uri_parse(source_uri: &[u8]) -> Option<EvhttpUri> {
    evhttp_uri_parse_with_flags(source_uri, 0)
}

// [no-equivalent: third-party/libevent/http.c 4769-4769: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| struct evhttp_uri *
//| evhttp_uri_parse_with_flags(const char *source_uri, unsigned flags)
//| {
//| 	char *readbuf = NULL, *readp = NULL, *token = NULL, *query = NULL;
//| 	char *path = NULL, *fragment = NULL;
//| 	int got_authority = 0;
// `source_uri` is a C string.
pub(crate) fn evhttp_uri_parse_with_flags(source_uri: &[u8], flags: u32) -> Option<EvhttpUri> {
    let mut query: Option<isize> = None;
    let mut fragment: Option<isize> = None;
    let mut got_authority = false;

    //|
    //| 	struct evhttp_uri *uri = mm_calloc(1, sizeof(struct evhttp_uri));
    //| 	if (uri == NULL) {
    //| 		event_warn("%s: calloc", __func__);
    //| 		goto err;
    //| 	}
    //| 	uri->port = -1;
    //| 	uri->flags = flags;
    let mut uri = EvhttpUri {
        port: -1,
        flags,
        ..EvhttpUri::default()
    };

    //|
    //| 	readbuf = mm_strdup(source_uri);
    //| 	if (readbuf == NULL) {
    //| 		event_warn("%s: strdup", __func__);
    //| 		goto err;
    //| 	}
    let mut b = c_buf(source_uri);

    //|
    //| 	readp = readbuf;
    //| 	token = NULL;
    //|
    //| 	/* We try to follow RFC3986 here as much as we can, and match
    //| 	   the productions
    //|
    //| 	      URI = scheme ":" hier-part [ "?" query ] [ "#" fragment ]
    //|
    //| 	      relative-ref  = relative-part [ "?" query ] [ "#" fragment ]
    //| 	 */
    //|
    let mut readp: isize = 0;

    //| 	/* 1. scheme: */
    //| 	token = strchr(readp, ':');
    //| 	if (token && scheme_ok(readp,token)) {
    let token = cstr(&b).iter().position(|&c| c == b':').map(|i| i as isize);
    if let Some(token) = token.filter(|&t| scheme_ok(&b, readp, t)) {
        //| 		*token = '\0';
        //| 		uri->scheme = mm_strdup(readp);
        //| 		if (uri->scheme == NULL) {
        //| 			event_warn("%s: strdup", __func__);
        //| 			goto err;
        //| 		}
        //| 		readp = token+1; /* eat : */
        //| 	}
        b[token as usize] = 0;
        uri.scheme = Some(strdup_at(&b, readp));
        readp = token + 1;
    }

    //|
    //| 	/* 2. Optionally, "//" then an 'authority' part. */
    //| 	if (readp[0]=='/' && readp[1] == '/') {
    //| 		char *authority;
    //| 		readp += 2;
    //| 		authority = readp;
    if at(&b, readp) == b'/' && at(&b, readp + 1) == b'/' {
        readp += 2;
        let authority = readp;
        //| 		path = end_of_authority(readp);
        //| 		if (parse_authority(uri, authority, path) < 0)
        //| 			goto err;
        //| 		readp = path;
        //| 		got_authority = 1;
        //| 	}
        let path = end_of_authority(&b, readp);
        if parse_authority(&mut uri, &mut b, authority, path) < 0 {
            return None;
        }
        readp = path;
        got_authority = true;
    }

    //|
    //| 	/* 3. Query: path-abempty, path-absolute, path-rootless, or path-empty
    //| 	 */
    //| 	path = readp;
    //| 	readp = end_of_path(path, PART_PATH, flags);
    let path = readp;
    readp = end_of_path(&b, path, UriPart::Path, flags);

    //|
    //| 	/* Query */
    //| 	if (*readp == '?') {
    //| 		*readp = '\0';
    //| 		++readp;
    //| 		query = readp;
    //| 		readp = end_of_path(readp, PART_QUERY, flags);
    //| 	}
    if at(&b, readp) == b'?' {
        b[readp as usize] = 0;
        readp += 1;
        query = Some(readp);
        readp = end_of_path(&b, readp, UriPart::Query, flags);
    }
    //| 	/* fragment */
    //| 	if (*readp == '#') {
    //| 		*readp = '\0';
    //| 		++readp;
    //| 		fragment = readp;
    //| 		readp = end_of_path(readp, PART_FRAGMENT, flags);
    //| 	}
    if at(&b, readp) == b'#' {
        b[readp as usize] = 0;
        readp += 1;
        fragment = Some(readp);
        readp = end_of_path(&b, readp, UriPart::Fragment, flags);
    }
    //| 	if (*readp != '\0') {
    //| 		goto err;
    //| 	}
    if at(&b, readp) != 0 {
        return None;
    }

    //|
    //| 	/* These next two cases may be unreachable; I'm leaving them
    //| 	 * in to be defensive. */
    //| 	/* If you didn't get an authority, the path can't begin with "//" */
    //| 	if (!got_authority && path[0]=='/' && path[1]=='/')
    //| 		goto err;
    if !got_authority && at(&b, path) == b'/' && at(&b, path + 1) == b'/' {
        return None;
    }
    //| 	/* If you did get an authority, the path must begin with "/" or be
    //| 	 * empty. */
    //| 	if (got_authority && path[0] != '/' && path[0] != '\0')
    //| 		goto err;
    //| 	/* (End of maybe-unreachable cases) */
    if got_authority && at(&b, path) != b'/' && at(&b, path) != 0 {
        return None;
    }

    //|
    //| 	/* If there was no scheme, the first part of the path (if any) must
    //| 	 * have no colon in it. */
    //| 	if (! uri->scheme && !path_matches_noscheme(path))
    //| 		goto err;
    if uri.scheme.is_none() && !path_matches_noscheme(&b, path) {
        return None;
    }

    //|
    //| 	EVUTIL_ASSERT(path);
    //| 	uri->path = mm_strdup(path);
    //| 	if (uri->path == NULL) {
    //| 		event_warn("%s: strdup", __func__);
    //| 		goto err;
    //| 	}
    uri.path = Some(strdup_at(&b, path));

    //|
    //| 	if (query) {
    //| 		uri->query = mm_strdup(query);
    //| 		if (uri->query == NULL) {
    //| 			event_warn("%s: strdup", __func__);
    //| 			goto err;
    //| 		}
    //| 	}
    if let Some(q) = query {
        uri.query = Some(strdup_at(&b, q));
    }
    //| 	if (fragment) {
    //| 		uri->fragment = mm_strdup(fragment);
    //| 		if (uri->fragment == NULL) {
    //| 			event_warn("%s: strdup", __func__);
    //| 			goto err;
    //| 		}
    //| 	}
    if let Some(f) = fragment {
        uri.fragment = Some(strdup_at(&b, f));
    }

    //|
    //| 	mm_free(readbuf);
    //|
    //| 	return uri;
    //| err:
    //| 	if (uri)
    //| 		evhttp_uri_free(uri);
    //| 	if (readbuf)
    //| 		mm_free(readbuf);
    //| 	return NULL;
    //| }
    // [no-equivalent: the frees and the err label: Rust drops on return]
    Some(uri)
}

// [no-equivalent: third-party/libevent/http.c 4897-4897: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
//|
//| static struct evhttp_uri *
//| evhttp_uri_parse_authority(char *source_uri)
//| {
// `source_uri` is a NUL-terminated buffer that the parse may write into (as the C writes into req->uri).
fn evhttp_uri_parse_authority(source_uri: &mut [u8]) -> Option<EvhttpUri> {
    //| 	struct evhttp_uri *uri = mm_calloc(1, sizeof(struct evhttp_uri));
    //| 	char *end;
    //|
    //| 	if (uri == NULL) {
    //| 		event_warn("%s: calloc", __func__);
    //| 		goto err;
    //| 	}
    //| 	uri->port = -1;
    //| 	uri->flags = 0;
    //|
    let mut uri = EvhttpUri {
        port: -1,
        flags: 0,
        ..EvhttpUri::default()
    };

    //| 	end = end_of_authority(source_uri);
    //| 	if (parse_authority(uri, source_uri, end) < 0)
    //| 		goto err;
    //|
    let end = end_of_authority(source_uri, 0);
    if parse_authority(&mut uri, source_uri, 0, end) < 0 {
        return None;
    }

    //| 	uri->path = mm_strdup("");
    //| 	if (uri->path == NULL) {
    //| 		event_warn("%s: strdup", __func__);
    //| 		goto err;
    //| 	}
    uri.path = Some(Vec::new());

    //|
    //| 	return uri;
    //| err:
    //| 	if (uri)
    //| 		evhttp_uri_free(uri);
    //| 	return NULL;
    //| }
    // [no-equivalent: third-party/libevent/http.c 4927-5128: C lines with no Rust at this place (not used by Transmission, or ported where its Rust is, quoted there again with //>)]
    //|
    //| void
    //| evhttp_uri_free(struct evhttp_uri *uri)
    //| {
    //| #define URI_FREE_STR_(f)		\
    //| 	if (uri->f) {			\
    //| 		mm_free(uri->f);		\
    //| 	}
    //|
    //| 	URI_FREE_STR_(scheme);
    //| 	URI_FREE_STR_(userinfo);
    //| 	URI_FREE_STR_(host);
    //| 	URI_FREE_STR_(path);
    //| 	URI_FREE_STR_(query);
    //| 	URI_FREE_STR_(fragment);
    //|
    //| 	mm_free(uri);
    //| #undef URI_FREE_STR_
    //| }
    //|
    //| char *
    //| evhttp_uri_join(struct evhttp_uri *uri, char *buf, size_t limit)
    //| {
    //| 	struct evbuffer *tmp = 0;
    //| 	size_t joined_size = 0;
    //| 	char *output = NULL;
    //|
    //| #define URI_ADD_(f)	evbuffer_add(tmp, uri->f, strlen(uri->f))
    //|
    //| 	if (!uri || !buf || !limit)
    //| 		return NULL;
    //|
    //| 	tmp = evbuffer_new();
    //| 	if (!tmp)
    //| 		return NULL;
    //|
    //| 	if (uri->scheme) {
    //| 		URI_ADD_(scheme);
    //| 		evbuffer_add(tmp, ":", 1);
    //| 	}
    //| 	if (uri->host) {
    //| 		evbuffer_add(tmp, "//", 2);
    //| 		if (uri->userinfo)
    //| 			evbuffer_add_printf(tmp,"%s@", uri->userinfo);
    //| 		URI_ADD_(host);
    //| 		if (uri->port >= 0)
    //| 			evbuffer_add_printf(tmp,":%d", uri->port);
    //|
    //| 		if (uri->path && uri->path[0] != '/' && uri->path[0] != '\0')
    //| 			goto err;
    //| 	}
    //|
    //| 	if (uri->path)
    //| 		URI_ADD_(path);
    //|
    //| 	if (uri->query) {
    //| 		evbuffer_add(tmp, "?", 1);
    //| 		URI_ADD_(query);
    //| 	}
    //|
    //| 	if (uri->fragment) {
    //| 		evbuffer_add(tmp, "#", 1);
    //| 		URI_ADD_(fragment);
    //| 	}
    //|
    //| 	evbuffer_add(tmp, "\0", 1); /* NUL */
    //|
    //| 	joined_size = evbuffer_get_length(tmp);
    //|
    //| 	if (joined_size > limit) {
    //| 		/* It doesn't fit. */
    //| 		evbuffer_free(tmp);
    //| 		return NULL;
    //| 	}
    //|        	evbuffer_remove(tmp, buf, joined_size);
    //|
    //| 	output = buf;
    //| err:
    //| 	evbuffer_free(tmp);
    //|
    //| 	return output;
    //| #undef URI_ADD_
    //| }
    //|
    //| const char *
    //| evhttp_uri_get_scheme(const struct evhttp_uri *uri)
    //| {
    //| 	return uri->scheme;
    //| }
    //| const char *
    //| evhttp_uri_get_userinfo(const struct evhttp_uri *uri)
    //| {
    //| 	return uri->userinfo;
    //| }
    //| const char *
    //| evhttp_uri_get_host(const struct evhttp_uri *uri)
    //| {
    //| 	return uri->host;
    //| }
    //| int
    //| evhttp_uri_get_port(const struct evhttp_uri *uri)
    //| {
    //| 	return uri->port;
    //| }
    //| const char *
    //| evhttp_uri_get_path(const struct evhttp_uri *uri)
    //| {
    //| 	return uri->path;
    //| }
    //| const char *
    //| evhttp_uri_get_query(const struct evhttp_uri *uri)
    //| {
    //| 	return uri->query;
    //| }
    //| const char *
    //| evhttp_uri_get_fragment(const struct evhttp_uri *uri)
    //| {
    //| 	return uri->fragment;
    //| }
    //|
    //| #define URI_SET_STR_(f) do {					\
    //| 	if (uri->f)						\
    //| 		mm_free(uri->f);				\
    //| 	if (f) {						\
    //| 		if ((uri->f = mm_strdup(f)) == NULL) {		\
    //| 			event_warn("%s: strdup()", __func__);	\
    //| 			return -1;				\
    //| 		}						\
    //| 	} else {						\
    //| 		uri->f = NULL;					\
    //| 	}							\
    //| 	} while(0)
    //|
    //| int
    //| evhttp_uri_set_scheme(struct evhttp_uri *uri, const char *scheme)
    //| {
    //| 	if (scheme && !scheme_ok(scheme, scheme+strlen(scheme)))
    //| 		return -1;
    //|
    //| 	URI_SET_STR_(scheme);
    //| 	return 0;
    //| }
    //| int
    //| evhttp_uri_set_userinfo(struct evhttp_uri *uri, const char *userinfo)
    //| {
    //| 	if (userinfo && !userinfo_ok(userinfo, userinfo+strlen(userinfo)))
    //| 		return -1;
    //| 	URI_SET_STR_(userinfo);
    //| 	return 0;
    //| }
    //| int
    //| evhttp_uri_set_host(struct evhttp_uri *uri, const char *host)
    //| {
    //| 	if (host) {
    //| 		if (host[0] == '[') {
    //| 			if (! bracket_addr_ok(host, host+strlen(host)))
    //| 				return -1;
    //| 		} else {
    //| 			if (! regname_ok(host, host+strlen(host)))
    //| 				return -1;
    //| 		}
    //| 	}
    //|
    //| 	URI_SET_STR_(host);
    //| 	return 0;
    //| }
    //| int
    //| evhttp_uri_set_port(struct evhttp_uri *uri, int port)
    //| {
    //| 	if (port < -1)
    //| 		return -1;
    //| 	uri->port = port;
    //| 	return 0;
    //| }
    //| #define end_of_cpath(cp,p,f) \
    //| 	((const char*)(end_of_path(((char*)(cp)), (p), (f))))
    //|
    //| int
    //| evhttp_uri_set_path(struct evhttp_uri *uri, const char *path)
    //| {
    //| 	if (path && end_of_cpath(path, PART_PATH, uri->flags) != path+strlen(path))
    //| 		return -1;
    //|
    //| 	URI_SET_STR_(path);
    //| 	return 0;
    //| }
    //| int
    //| evhttp_uri_set_query(struct evhttp_uri *uri, const char *query)
    //| {
    //| 	if (query && end_of_cpath(query, PART_QUERY, uri->flags) != query+strlen(query))
    //| 		return -1;
    //| 	URI_SET_STR_(query);
    //| 	return 0;
    //| }
    //| int
    //| evhttp_uri_set_fragment(struct evhttp_uri *uri, const char *fragment)
    //| {
    //| 	if (fragment && end_of_cpath(fragment, PART_FRAGMENT, uri->flags) != fragment+strlen(fragment))
    //| 		return -1;
    //| 	URI_SET_STR_(fragment);
    //| 	return 0;
    //| }
    Some(uri)
}
