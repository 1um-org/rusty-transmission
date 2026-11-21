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
//| char EVUTIL_TOLOWER_(char c)
//| {
//| 	return ((char)EVUTIL_TOLOWER_TABLE[(ev_uint8_t)c]);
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
//| ev_int64_t
//| evutil_strtoll(const char *s, char **endptr, int base)
//| {
//| #ifdef EVENT__HAVE_STRTOLL
//| 	return (ev_int64_t)strtoll(s, endptr, base);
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
    //| 	}
    //|
    //| 	return evutil_snprintf(
    //| 		date, datelen, "%s, %02d %s %4d %02d:%02d:%02d GMT",
    //| 		DAYS[tm->tm_wday], tm->tm_mday, MONTHS[tm->tm_mon],
    //| 		1900 + tm->tm_year, tm->tm_hour, tm->tm_min, tm->tm_sec);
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
//| char *
//| evbuffer_readln(struct evbuffer *buffer, size_t *n_read_out,
//| 		enum evbuffer_eol_style eol_style)
//| {
//| 	struct evbuffer_ptr it;
//| 	char *line;
//| 	size_t n_to_copy=0, extra_drain=0;
//| 	char *result = NULL;
//|
pub(crate) fn evbuffer_readln_crlf(buffer: &mut Vec<u8>) -> Option<Vec<u8>> {
    //| 	EVBUFFER_LOCK(buffer);
    //|
    //| 	if (buffer->freeze_start) {
    //| 		goto done;
    //| 	}
    // [no-equivalent: the lock and freeze_start: a Vec has neither]
    //|
    //| 	it = evbuffer_search_eol(buffer, NULL, &extra_drain, eol_style);
    //| 	if (it.pos < 0)
    //| 		goto done;
    //| 	n_to_copy = it.pos;
    // evbuffer_search_eol(buffer, NULL, &extra_drain, EVBUFFER_EOL_CRLF), buffer.c 1596-1684, its CRLF case:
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
//| void
//| evhttp_set_max_body_size(struct evhttp* http, ev_ssize_t max_body_size)
//| {
//| 	if (max_body_size < 0)
//| 		http->default_max_body_size = EV_UINT64_MAX;
//| 	else
//| 		http->default_max_body_size = max_body_size;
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

//| static void
//| evhttp_get_body(struct evhttp_connection *evcon, struct evhttp_request *req)
//| {
//| 	const char *xfer_enc;
//|
// `out` is the connection's output buffer (for the 100 Continue line).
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

//| static const char *informational_phrases[] = {
//| 	/* 100 */ "Continue",
//| 	/* 101 */ "Switching Protocols"
//| };
const INFORMATIONAL_PHRASES: [&str; 2] = ["Continue", "Switching Protocols"];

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

//| #define CHAR_IS_UNRESERVED(c)			\
//| 	(uri_chars[(unsigned char)(c)])
fn CHAR_IS_UNRESERVED(c: u8) -> bool {
    URI_CHARS[c as usize] != 0
}

//| static int
//| evhttp_find_alias(struct evhttp *http, struct evhttp **outhttp,
//| 		  const char *hostname)
//| {
// [no-equivalent: evhttp_find_alias (http.c 3398-3422) and the vhost walk of evhttp_find_vhost (3435-3462): Transmission
// registers no server alias and no virtual host, so both lists are empty, nothing matches, and the function returns 0]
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

//| #define SUBDELIMS "!$&'()*+,;="
const SUBDELIMS: &[u8] = b"!$&'()*+,;=";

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

//| struct evhttp_uri *
//| evhttp_uri_parse(const char *source_uri)
//| {
//| 	return evhttp_uri_parse_with_flags(source_uri, 0);
//| }
pub(crate) fn evhttp_uri_parse(source_uri: &[u8]) -> Option<EvhttpUri> {
    evhttp_uri_parse_with_flags(source_uri, 0)
}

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
    Some(uri)
}
