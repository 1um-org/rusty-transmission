//! Hand-written replacement for the parts of RapidJSON that `variant-json.cc` uses
//! (RULEBOOK 5.3). Behaviour is a line-by-line port of the vendored library
//! (`upstream/third-party/rapidjson`), so error codes, error offsets, number
//! classification (`Int`/`Uint`/`Int64`/`Uint64`/`Double`) and writer output are
//! identical to the C++.
//!
//! Change of approach (reported): serde_json is NOT used. Its error offsets, number
//! classification and double formatting cannot reproduce RapidJSON (Grisu2 `dtoa`,
//! `StrtodNormalPrecision`, `AutoUTFInputStream` offset quirks), so the Reader, the
//! Writer and the PrettyWriter are direct ports and there is no dependency.
//!
//! API choices:
//! * Names keep rapidjson's spelling (`Null`, `Bool`, `StartObject`, `GetParseErrorCode`,
//!   `kParseErrorDocumentEmpty`, `GetParseError_En`, ...); `Reader::parse` is lower case as
//!   in RULEBOOK 5.3 (`Parse` is an alias).
//! * `(const Ch* str, SizeType len)` pairs are collapsed into one `&[u8]` (its length is
//!   `len`). A handler's `String`/`Key` therefore have the shape `(str: &[u8], copy: bool)`
//!   and `EndObject`/`EndArray` take the member count.
//! * The stream is explicit, as in `parse_json`: `MemoryStream::new(bytes)`,
//!   `AutoUTFInputStream::new(ms)`, then `Reader::parse(&mut eis, &mut handler, flags)`.
//!   `eis.Peek()` / `eis.Tell()` have rapidjson's exact (prefetching) semantics, so the
//!   `pos` computation of `parse_json` translates unchanged. `Peek()` returns `u32`.
//! * Output streams implement the `OutputStream` trait (`Put`, `Flush`); `Writer::new(&mut os)`.
//!   `Writer::String`/`Key` take the byte slice; `EndObject`/`EndArray` take no argument.
//!   Every method returns `bool` like rapidjson (false only for NaN/Inf doubles, which
//!   write nothing but still emit the separator, as rapidjson does).
//! * Only `ParseFlags::Default` and `ParseFlags::StopWhenDone` are implemented (the only
//!   flags upstream uses). The writer has the default flags (no NaN/Inf output, no
//!   encoding validation: bytes >= 0x80 are copied verbatim).
//! * Parser nesting is recursive like rapidjson's non-iterative parser; a handler that
//!   returns false from StartObject/StartArray (upstream does at depth 64) bounds it.

#![allow(nonstandard_style)]

pub type SizeType = u32;

// ---------------------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ParseErrorCode {
    kParseErrorNone = 0,
    kParseErrorDocumentEmpty,
    kParseErrorDocumentRootNotSingular,
    kParseErrorValueInvalid,
    kParseErrorObjectMissName,
    kParseErrorObjectMissColon,
    kParseErrorObjectMissCommaOrCurlyBracket,
    kParseErrorArrayMissCommaOrSquareBracket,
    kParseErrorStringUnicodeEscapeInvalidHex,
    kParseErrorStringUnicodeSurrogateInvalid,
    kParseErrorStringEscapeInvalid,
    kParseErrorStringMissQuotationMark,
    kParseErrorStringInvalidEncoding,
    kParseErrorNumberTooBig,
    kParseErrorNumberMissFraction,
    kParseErrorNumberMissExponent,
    kParseErrorTermination,
    kParseErrorUnspecificSyntaxError,
}
use ParseErrorCode::*;

/// `rapidjson::GetParseError_En`.
pub fn GetParseError_En(code: ParseErrorCode) -> &'static str {
    match code {
        kParseErrorNone => "No error.",
        kParseErrorDocumentEmpty => "The document is empty.",
        kParseErrorDocumentRootNotSingular => {
            "The document root must not be followed by other values."
        }
        kParseErrorValueInvalid => "Invalid value.",
        kParseErrorObjectMissName => "Missing a name for object member.",
        kParseErrorObjectMissColon => "Missing a colon after a name of object member.",
        kParseErrorObjectMissCommaOrCurlyBracket => {
            "Missing a comma or '}' after an object member."
        }
        kParseErrorArrayMissCommaOrSquareBracket => {
            "Missing a comma or ']' after an array element."
        }
        kParseErrorStringUnicodeEscapeInvalidHex => {
            "Incorrect hex digit after \\u escape in string."
        }
        kParseErrorStringUnicodeSurrogateInvalid => "The surrogate pair in string is invalid.",
        kParseErrorStringEscapeInvalid => "Invalid escape character in string.",
        kParseErrorStringMissQuotationMark => "Missing a closing quotation mark in string.",
        kParseErrorStringInvalidEncoding => "Invalid encoding in string.",
        kParseErrorNumberTooBig => "Number too big to be stored in double.",
        kParseErrorNumberMissFraction => "Miss fraction part in number.",
        kParseErrorNumberMissExponent => "Miss exponent in number.",
        kParseErrorTermination => "Terminate parsing due to Handler error.",
        kParseErrorUnspecificSyntaxError => "Unspecific syntax error.",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseFlags(pub u32);

impl ParseFlags {
    pub const Default: ParseFlags = ParseFlags(0);
    pub const StopWhenDone: ParseFlags = ParseFlags(2);
}

// ---------------------------------------------------------------------------------------
// Input streams
// ---------------------------------------------------------------------------------------

/// `rapidjson::MemoryStream`.
#[derive(Clone, Copy, Debug)]
pub struct MemoryStream<'a> {
    data: &'a [u8],
    src: usize,
}

impl<'a> MemoryStream<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, src: 0 }
    }
    pub fn Peek(&self) -> u8 {
        self.data.get(self.src).copied().unwrap_or(0)
    }
    pub fn Take(&mut self) -> u8 {
        match self.data.get(self.src) {
            Some(&b) => {
                self.src += 1;
                b
            }
            None => 0,
        }
    }
    pub fn Tell(&self) -> usize {
        self.src
    }
    fn Peek4(&self) -> Option<[u8; 4]> {
        self.data
            .get(self.src..self.src + 4)
            .and_then(|b| b.try_into().ok())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UTFType {
    kUTF8 = 0,
    kUTF16LE,
    kUTF16BE,
    kUTF32LE,
    kUTF32BE,
}

/// `rapidjson::AutoUTFInputStream<unsigned, MemoryStream>`. Yields code units (as `u32`).
#[derive(Clone, Debug)]
pub struct AutoUTFInputStream<'a> {
    is: MemoryStream<'a>,
    type_: UTFType,
    current: u32,
    has_bom: bool,
}

impl<'a> AutoUTFInputStream<'a> {
    pub fn new(is: MemoryStream<'a>) -> Self {
        let mut s = Self {
            is,
            type_: UTFType::kUTF8,
            current: 0,
            has_bom: false,
        };
        s.detect_type();
        s.current = s.take_unit();
        s
    }

    pub fn GetType(&self) -> UTFType {
        self.type_
    }
    pub fn HasBOM(&self) -> bool {
        self.has_bom
    }
    pub fn Peek(&self) -> u32 {
        self.current
    }
    pub fn Take(&mut self) -> u32 {
        let c = self.current;
        self.current = self.take_unit();
        c
    }
    pub fn Tell(&self) -> usize {
        self.is.Tell()
    }

    fn detect_type(&mut self) {
        let Some(c) = self.is.Peek4() else { return };
        let bom = u32::from_le_bytes(c);
        self.has_bom = false;
        let mut skip = 0;
        if bom == 0xFFFE0000 {
            self.type_ = UTFType::kUTF32BE;
            skip = 4;
        } else if bom == 0x0000FEFF {
            self.type_ = UTFType::kUTF32LE;
            skip = 4;
        } else if (bom & 0xFFFF) == 0xFFFE {
            self.type_ = UTFType::kUTF16BE;
            skip = 2;
        } else if (bom & 0xFFFF) == 0xFEFF {
            self.type_ = UTFType::kUTF16LE;
            skip = 2;
        } else if (bom & 0xFFFFFF) == 0xBFBBEF {
            self.type_ = UTFType::kUTF8;
            skip = 3;
        }
        if skip > 0 {
            self.has_bom = true;
            for _ in 0..skip {
                self.is.Take();
            }
        }
        if !self.has_bom {
            let pattern = (c[0] != 0) as u32
                | ((c[1] != 0) as u32) << 1
                | ((c[2] != 0) as u32) << 2
                | ((c[3] != 0) as u32) << 3;
            match pattern {
                0x08 => self.type_ = UTFType::kUTF32BE,
                0x0A => self.type_ = UTFType::kUTF16BE,
                0x01 => self.type_ = UTFType::kUTF32LE,
                0x05 => self.type_ = UTFType::kUTF16LE,
                0x0F => self.type_ = UTFType::kUTF8,
                _ => {}
            }
        }
    }

    fn take_unit(&mut self) -> u32 {
        let is = &mut self.is;
        match self.type_ {
            UTFType::kUTF8 => is.Take() as u32,
            UTFType::kUTF16LE => u16::from_le_bytes([is.Take(), is.Take()]) as u32,
            UTFType::kUTF16BE => u16::from_be_bytes([is.Take(), is.Take()]) as u32,
            UTFType::kUTF32LE => u32::from_le_bytes([is.Take(), is.Take(), is.Take(), is.Take()]),
            UTFType::kUTF32BE => u32::from_be_bytes([is.Take(), is.Take(), is.Take(), is.Take()]),
        }
    }

    /// `AutoUTF<unsigned>::Decode`: one code point from code units. false = invalid.
    fn decode(&mut self) -> (bool, u32) {
        match self.type_ {
            UTFType::kUTF8 => self.decode_utf8(),
            UTFType::kUTF16LE | UTFType::kUTF16BE => {
                let c = self.Take();
                if !(0xD800..=0xDFFF).contains(&c) {
                    (true, c)
                } else if c <= 0xDBFF {
                    let c2 = self.Take();
                    let ok = (0xDC00..=0xDFFF).contains(&c2);
                    (
                        ok,
                        (((c - 0xD800) << 10) | (c2.wrapping_sub(0xDC00) & 0x3FF))
                            .wrapping_add(0x10000),
                    )
                } else {
                    (false, 0)
                }
            }
            UTFType::kUTF32LE | UTFType::kUTF32BE => {
                let c = self.Take();
                (c <= 0x10FFFF, c)
            }
        }
    }

    fn decode_utf8(&mut self) -> (bool, u32) {
        let mut c = self.Take();
        if c & 0x80 == 0 {
            return (true, c & 0xFF);
        }
        let ty = utf8_get_range((c & 0xFF) as u8);
        let mut cp: u32 = if ty >= 32 {
            0
        } else {
            (0xFFu32 >> ty) & (c & 0xFF)
        };
        let mut result = true;
        macro_rules! copy {
            () => {
                c = self.Take();
                cp = (cp << 6) | (c & 0x3F);
            };
        }
        macro_rules! trans {
            ($mask:expr) => {
                result &= (utf8_get_range((c & 0xFF) as u8) & $mask) != 0;
            };
        }
        macro_rules! tail {
            () => {
                copy!();
                trans!(0x70);
            };
        }
        match ty {
            2 => {
                tail!();
            }
            3 => {
                tail!();
                tail!();
            }
            4 => {
                copy!();
                trans!(0x50);
                tail!();
            }
            5 => {
                copy!();
                trans!(0x10);
                tail!();
                tail!();
            }
            6 => {
                tail!();
                tail!();
                tail!();
            }
            10 => {
                copy!();
                trans!(0x20);
                tail!();
            }
            11 => {
                copy!();
                trans!(0x60);
                tail!();
                tail!();
            }
            _ => return (false, cp),
        }
        (result, cp)
    }
}

fn utf8_get_range(c: u8) -> u8 {
    const TYPE: [u8; 256] = {
        let mut t = [0u8; 256];
        let mut i = 0x80;
        while i < 0x90 {
            t[i] = 0x10;
            i += 1;
        }
        while i < 0xA0 {
            t[i] = 0x40;
            i += 1;
        }
        while i < 0xC0 {
            t[i] = 0x20;
            i += 1;
        }
        // 0xC0, 0xC1
        t[0xC0] = 8;
        t[0xC1] = 8;
        i = 0xC2;
        while i < 0xE0 {
            t[i] = 2;
            i += 1;
        }
        t[0xE0] = 10;
        i = 0xE1;
        while i < 0xED {
            t[i] = 3;
            i += 1;
        }
        t[0xED] = 4;
        t[0xEE] = 3;
        t[0xEF] = 3;
        t[0xF0] = 11;
        t[0xF1] = 6;
        t[0xF2] = 6;
        t[0xF3] = 6;
        t[0xF4] = 5;
        i = 0xF5;
        while i < 0x100 {
            t[i] = 8;
            i += 1;
        }
        t
    };
    TYPE[c as usize]
}

fn utf8_encode(out: &mut Vec<u8>, cp: u32) {
    if cp <= 0x7F {
        out.push((cp & 0xFF) as u8);
    } else if cp <= 0x7FF {
        out.push((0xC0 | ((cp >> 6) & 0xFF)) as u8);
        out.push((0x80 | (cp & 0x3F)) as u8);
    } else if cp <= 0xFFFF {
        out.push((0xE0 | ((cp >> 12) & 0xFF)) as u8);
        out.push((0x80 | ((cp >> 6) & 0x3F)) as u8);
        out.push((0x80 | (cp & 0x3F)) as u8);
    } else {
        out.push((0xF0 | ((cp >> 18) & 0xFF)) as u8);
        out.push((0x80 | ((cp >> 12) & 0x3F)) as u8);
        out.push((0x80 | ((cp >> 6) & 0x3F)) as u8);
        out.push((0x80 | (cp & 0x3F)) as u8);
    }
}

// ---------------------------------------------------------------------------------------
// Reader
// ---------------------------------------------------------------------------------------

/// `rapidjson::BaseReaderHandler`: every callback defaults to "continue" (true).
pub trait Handler {
    fn Null(&mut self) -> bool {
        true
    }
    fn Bool(&mut self, _b: bool) -> bool {
        true
    }
    fn Int(&mut self, _i: i32) -> bool {
        true
    }
    fn Uint(&mut self, _u: u32) -> bool {
        true
    }
    fn Int64(&mut self, _i: i64) -> bool {
        true
    }
    fn Uint64(&mut self, _u: u64) -> bool {
        true
    }
    fn Double(&mut self, _d: f64) -> bool {
        true
    }
    fn String(&mut self, _str: &[u8], _copy: bool) -> bool {
        true
    }
    fn StartObject(&mut self) -> bool {
        true
    }
    fn Key(&mut self, _str: &[u8], _copy: bool) -> bool {
        true
    }
    fn EndObject(&mut self, _member_count: SizeType) -> bool {
        true
    }
    fn StartArray(&mut self) -> bool {
        true
    }
    fn EndArray(&mut self, _element_count: SizeType) -> bool {
        true
    }
}

/// `10^0 ..= 10^308` as the exact doubles `"1eN".parse::<f64>()` gives (a unit test compares every entry).
const POW10: [f64; 309] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
    1e17, 1e18, 1e19, 1e20, 1e21, 1e22, 1e23, 1e24, 1e25, 1e26, 1e27, 1e28, 1e29, 1e30, 1e31, 1e32,
    1e33, 1e34, 1e35, 1e36, 1e37, 1e38, 1e39, 1e40, 1e41, 1e42, 1e43, 1e44, 1e45, 1e46, 1e47, 1e48,
    1e49, 1e50, 1e51, 1e52, 1e53, 1e54, 1e55, 1e56, 1e57, 1e58, 1e59, 1e60, 1e61, 1e62, 1e63, 1e64,
    1e65, 1e66, 1e67, 1e68, 1e69, 1e70, 1e71, 1e72, 1e73, 1e74, 1e75, 1e76, 1e77, 1e78, 1e79, 1e80,
    1e81, 1e82, 1e83, 1e84, 1e85, 1e86, 1e87, 1e88, 1e89, 1e90, 1e91, 1e92, 1e93, 1e94, 1e95, 1e96,
    1e97, 1e98, 1e99, 1e100, 1e101, 1e102, 1e103, 1e104, 1e105, 1e106, 1e107, 1e108, 1e109, 1e110,
    1e111, 1e112, 1e113, 1e114, 1e115, 1e116, 1e117, 1e118, 1e119, 1e120, 1e121, 1e122, 1e123,
    1e124, 1e125, 1e126, 1e127, 1e128, 1e129, 1e130, 1e131, 1e132, 1e133, 1e134, 1e135, 1e136,
    1e137, 1e138, 1e139, 1e140, 1e141, 1e142, 1e143, 1e144, 1e145, 1e146, 1e147, 1e148, 1e149,
    1e150, 1e151, 1e152, 1e153, 1e154, 1e155, 1e156, 1e157, 1e158, 1e159, 1e160, 1e161, 1e162,
    1e163, 1e164, 1e165, 1e166, 1e167, 1e168, 1e169, 1e170, 1e171, 1e172, 1e173, 1e174, 1e175,
    1e176, 1e177, 1e178, 1e179, 1e180, 1e181, 1e182, 1e183, 1e184, 1e185, 1e186, 1e187, 1e188,
    1e189, 1e190, 1e191, 1e192, 1e193, 1e194, 1e195, 1e196, 1e197, 1e198, 1e199, 1e200, 1e201,
    1e202, 1e203, 1e204, 1e205, 1e206, 1e207, 1e208, 1e209, 1e210, 1e211, 1e212, 1e213, 1e214,
    1e215, 1e216, 1e217, 1e218, 1e219, 1e220, 1e221, 1e222, 1e223, 1e224, 1e225, 1e226, 1e227,
    1e228, 1e229, 1e230, 1e231, 1e232, 1e233, 1e234, 1e235, 1e236, 1e237, 1e238, 1e239, 1e240,
    1e241, 1e242, 1e243, 1e244, 1e245, 1e246, 1e247, 1e248, 1e249, 1e250, 1e251, 1e252, 1e253,
    1e254, 1e255, 1e256, 1e257, 1e258, 1e259, 1e260, 1e261, 1e262, 1e263, 1e264, 1e265, 1e266,
    1e267, 1e268, 1e269, 1e270, 1e271, 1e272, 1e273, 1e274, 1e275, 1e276, 1e277, 1e278, 1e279,
    1e280, 1e281, 1e282, 1e283, 1e284, 1e285, 1e286, 1e287, 1e288, 1e289, 1e290, 1e291, 1e292,
    1e293, 1e294, 1e295, 1e296, 1e297, 1e298, 1e299, 1e300, 1e301, 1e302, 1e303, 1e304, 1e305,
    1e306, 1e307, 1e308,
];

fn pow10(n: i32) -> f64 {
    POW10[n as usize]
}

fn fast_path(significand: f64, exp: i32) -> f64 {
    if exp < -308 {
        0.0
    } else if exp >= 0 {
        significand * pow10(exp)
    } else {
        significand / pow10(-exp)
    }
}

fn strtod_normal_precision(mut d: f64, p: i32) -> f64 {
    if p < -308 {
        d = fast_path(d, -308);
        d = fast_path(d, p + 308);
    } else {
        d = fast_path(d, p);
    }
    d
}

/// `rapidjson::GenericReader<AutoUTF<unsigned>, UTF8<char>>`.
#[derive(Debug)]
pub struct Reader {
    code: ParseErrorCode,
    offset: usize,
    /// Open containers right now.
    depth: usize,
    /// A container that would make `depth + 1 >= max_depth` ends the parse with
    /// `kParseErrorTermination` (as if the handler had refused it). Unbounded by default.
    max_depth: usize,
}

impl Default for Reader {
    fn default() -> Self {
        Self::new()
    }
}

/// A parse failure: the error code and the offset it is reported at.
#[derive(Clone, Copy, Debug)]
struct ParseError {
    code: ParseErrorCode,
    offset: usize,
}

type Res<T = ()> = Result<T, ParseError>;

impl Reader {
    pub fn new() -> Self {
        Self {
            code: kParseErrorNone,
            offset: 0,
            depth: 0,
            max_depth: usize::MAX,
        }
    }

    /// A reader that stops with `kParseErrorTermination` at `max_depth` nested containers.
    pub fn with_max_depth(max_depth: usize) -> Self {
        Self {
            max_depth,
            ..Self::new()
        }
    }

    pub fn HasParseError(&self) -> bool {
        self.code != kParseErrorNone
    }
    pub fn GetParseErrorCode(&self) -> ParseErrorCode {
        self.code
    }
    pub fn GetErrorOffset(&self) -> usize {
        self.offset
    }

    /// `Parse<flags>(is, handler)`. Returns true on success.
    pub fn parse<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        handler: &mut H,
        flags: ParseFlags,
    ) -> bool {
        debug_assert!(
            flags.0 & !ParseFlags::StopWhenDone.0 == 0,
            "unsupported rapidjson parse flag"
        );
        self.code = kParseErrorNone;
        self.offset = 0;
        self.depth = 0;
        if let Err(e) = self.parse_inner(is, handler, flags) {
            self.code = e.code;
            self.offset = e.offset;
        }
        !self.HasParseError()
    }

    pub fn Parse<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        handler: &mut H,
        flags: ParseFlags,
    ) -> bool {
        self.parse(is, handler, flags)
    }

    fn parse_inner<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        handler: &mut H,
        flags: ParseFlags,
    ) -> Res {
        Self::skip_ws(is);
        if is.Peek() == 0 {
            return Self::error(kParseErrorDocumentEmpty, is.Tell());
        }
        self.parse_value(is, handler)?;
        if flags.0 & ParseFlags::StopWhenDone.0 == 0 {
            Self::skip_ws(is);
            if is.Peek() != 0 {
                return Self::error(kParseErrorDocumentRootNotSingular, is.Tell());
            }
        }
        Ok(())
    }

    fn error<T>(code: ParseErrorCode, offset: usize) -> Res<T> {
        Err(ParseError { code, offset })
    }

    fn skip_ws(is: &mut AutoUTFInputStream<'_>) {
        while matches!(is.Peek(), 0x20 | 0x0A | 0x0D | 0x09) {
            is.Take();
        }
    }

    fn consume(is: &mut AutoUTFInputStream<'_>, expect: u8) -> bool {
        if is.Peek() == expect as u32 {
            is.Take();
            true
        } else {
            false
        }
    }

    fn parse_value<H: Handler>(&mut self, is: &mut AutoUTFInputStream<'_>, handler: &mut H) -> Res {
        match is.Peek() {
            0x6E => self.parse_literal(is, b"ull", kParseErrorValueInvalid, |h| h.Null(), handler),
            0x74 => self.parse_literal(
                is,
                b"rue",
                kParseErrorValueInvalid,
                |h| h.Bool(true),
                handler,
            ),
            0x66 => self.parse_literal(
                is,
                b"alse",
                kParseErrorValueInvalid,
                |h| h.Bool(false),
                handler,
            ),
            0x22 => self.parse_string(is, handler, false),
            0x7B => self.parse_container(is, handler, true),
            0x5B => self.parse_container(is, handler, false),
            _ => Self::parse_number(is, handler),
        }
    }

    fn parse_literal<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        rest: &[u8],
        err: ParseErrorCode,
        call: impl FnOnce(&mut H) -> bool,
        handler: &mut H,
    ) -> Res {
        is.Take(); // the first letter
        for &ch in rest {
            if !Self::consume(is, ch) {
                return Self::error(err, is.Tell());
            }
        }
        if !call(handler) {
            return Self::error(kParseErrorTermination, is.Tell());
        }
        Ok(())
    }

    /// Consumes the opening bracket, applies the depth cap, parses the container.
    fn parse_container<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        handler: &mut H,
        is_object: bool,
    ) -> Res {
        is.Take(); // '{' or '['
        if self.depth + 1 >= self.max_depth {
            return Self::error(kParseErrorTermination, is.Tell());
        }
        self.depth += 1;
        let r = if is_object {
            self.parse_object(is, handler)
        } else {
            self.parse_array(is, handler)
        };
        self.depth -= 1;
        r
    }

    fn parse_object<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        handler: &mut H,
    ) -> Res {
        if !handler.StartObject() {
            return Self::error(kParseErrorTermination, is.Tell());
        }
        Self::skip_ws(is);
        if Self::consume(is, b'}') {
            if !handler.EndObject(0) {
                return Self::error(kParseErrorTermination, is.Tell());
            }
            return Ok(());
        }
        let mut member_count: SizeType = 0;
        loop {
            if is.Peek() != b'"' as u32 {
                return Self::error(kParseErrorObjectMissName, is.Tell());
            }
            self.parse_string(is, handler, true)?;
            Self::skip_ws(is);
            if !Self::consume(is, b':') {
                return Self::error(kParseErrorObjectMissColon, is.Tell());
            }
            Self::skip_ws(is);
            self.parse_value(is, handler)?;
            Self::skip_ws(is);
            member_count = member_count.wrapping_add(1);
            match is.Peek() {
                0x2C => {
                    is.Take();
                    Self::skip_ws(is);
                }
                0x7D => {
                    is.Take();
                    if !handler.EndObject(member_count) {
                        return Self::error(kParseErrorTermination, is.Tell());
                    }
                    return Ok(());
                }
                _ => return Self::error(kParseErrorObjectMissCommaOrCurlyBracket, is.Tell()),
            }
        }
    }

    fn parse_array<H: Handler>(&mut self, is: &mut AutoUTFInputStream<'_>, handler: &mut H) -> Res {
        if !handler.StartArray() {
            return Self::error(kParseErrorTermination, is.Tell());
        }
        Self::skip_ws(is);
        if Self::consume(is, b']') {
            if !handler.EndArray(0) {
                return Self::error(kParseErrorTermination, is.Tell());
            }
            return Ok(());
        }
        let mut element_count: SizeType = 0;
        loop {
            self.parse_value(is, handler)?;
            element_count = element_count.wrapping_add(1);
            Self::skip_ws(is);
            if Self::consume(is, b',') {
                Self::skip_ws(is);
            } else if Self::consume(is, b']') {
                if !handler.EndArray(element_count) {
                    return Self::error(kParseErrorTermination, is.Tell());
                }
                return Ok(());
            } else {
                return Self::error(kParseErrorArrayMissCommaOrSquareBracket, is.Tell());
            }
        }
    }

    fn parse_hex4(is: &mut AutoUTFInputStream<'_>, escape_offset: usize) -> Res<u32> {
        let mut cp = 0u32;
        for _ in 0..4 {
            let c = is.Peek();
            cp <<= 4;
            cp = cp.wrapping_add(c);
            if (0x30..=0x39).contains(&c) {
                cp = cp.wrapping_sub(0x30);
            } else if (0x41..=0x46).contains(&c) {
                cp = cp.wrapping_sub(0x41 - 10);
            } else if (0x61..=0x66).contains(&c) {
                cp = cp.wrapping_sub(0x61 - 10);
            } else {
                return Self::error(kParseErrorStringUnicodeEscapeInvalidHex, escape_offset);
            }
            is.Take();
        }
        Ok(cp)
    }

    fn parse_string<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        handler: &mut H,
        is_key: bool,
    ) -> Res {
        is.Take(); // '"'
        let mut os: Vec<u8> = Vec::new();
        loop {
            let c = is.Peek();
            if c == 0x5C {
                let escape_offset = is.Tell();
                is.Take();
                let e = is.Peek();
                let simple = match e {
                    0x22 => Some(b'"'),
                    0x2F => Some(b'/'),
                    0x5C => Some(b'\\'),
                    0x62 => Some(0x08),
                    0x66 => Some(0x0C),
                    0x6E => Some(b'\n'),
                    0x72 => Some(b'\r'),
                    0x74 => Some(b'\t'),
                    _ => None,
                };
                if let Some(ch) = simple {
                    is.Take();
                    os.push(ch);
                } else if e == 0x75 {
                    is.Take();
                    let mut cp = Self::parse_hex4(is, escape_offset)?;
                    if (0xD800..=0xDFFF).contains(&cp) {
                        if cp <= 0xDBFF {
                            if !Self::consume(is, b'\\') || !Self::consume(is, b'u') {
                                return Self::error(
                                    kParseErrorStringUnicodeSurrogateInvalid,
                                    escape_offset,
                                );
                            }
                            let cp2 = Self::parse_hex4(is, escape_offset)?;
                            if !(0xDC00..=0xDFFF).contains(&cp2) {
                                return Self::error(
                                    kParseErrorStringUnicodeSurrogateInvalid,
                                    escape_offset,
                                );
                            }
                            cp = (((cp - 0xD800) << 10) | (cp2 - 0xDC00)) + 0x10000;
                        } else {
                            return Self::error(
                                kParseErrorStringUnicodeSurrogateInvalid,
                                escape_offset,
                            );
                        }
                    }
                    utf8_encode(&mut os, cp);
                } else {
                    return Self::error(kParseErrorStringEscapeInvalid, escape_offset);
                }
            } else if c == 0x22 {
                is.Take();
                break;
            } else if c < 0x20 {
                if c == 0 {
                    return Self::error(kParseErrorStringMissQuotationMark, is.Tell());
                }
                return Self::error(kParseErrorStringInvalidEncoding, is.Tell());
            } else {
                let offset = is.Tell();
                let (ok, cp) = is.decode();
                if !ok {
                    return Self::error(kParseErrorStringInvalidEncoding, offset);
                }
                utf8_encode(&mut os, cp);
            }
        }
        let ok = if is_key {
            handler.Key(&os, true)
        } else {
            handler.String(&os, true)
        };
        if !ok {
            return Self::error(kParseErrorTermination, is.Tell());
        }
        Ok(())
    }

    fn parse_number<H: Handler>(is: &mut AutoUTFInputStream<'_>, handler: &mut H) -> Res {
        let start_offset = is.Tell();
        let minus = Self::consume(is, b'-');
        let mut n = Self::parse_int_part(is, minus)?;
        let exp_frac = Self::parse_fraction(is, &mut n)?;
        let exp = Self::parse_exponent(is, &mut n, exp_frac, start_offset)?;
        n.emit(handler, exp + exp_frac, start_offset)
    }

    /// The integer part: accumulated as `u32`, then `u64`, then `f64`, as soon as the next digit would not fit
    /// (the limits differ for a negative number).
    fn parse_int_part(is: &mut AutoUTFInputStream<'_>, minus: bool) -> Res<Number> {
        let mut n = Number {
            minus,
            i: 0,
            i64v: 0,
            use64bit: false,
            use_double: false,
            d: 0.0,
            significand_digit: 0,
        };
        // (u32 limit, its last digit, u64 limit, its last digit)
        let (lim32, last32, lim64, last64): (u32, u32, u64, u32) = if minus {
            (214748364, 0x38, 0x0CCC_CCCC_CCCC_CCCC, 0x38)
        } else {
            (429496729, 0x35, 0x1999_9999_9999_9999, 0x35)
        };
        if is.Peek() == 0x30 {
            is.Take();
        } else if (0x31..=0x39).contains(&is.Peek()) {
            n.i = is.Take() - 0x30;
            while is_digit(is.Peek()) {
                if n.i >= lim32 && (n.i != lim32 || is.Peek() > last32) {
                    n.i64v = n.i as u64;
                    n.use64bit = true;
                    break;
                }
                n.i = n.i * 10 + (is.Take() - 0x30);
                n.significand_digit += 1;
            }
        } else {
            return Self::error(kParseErrorValueInvalid, is.Tell());
        }
        if n.use64bit {
            while is_digit(is.Peek()) {
                if n.i64v >= lim64 && (n.i64v != lim64 || is.Peek() > last64) {
                    n.d = n.i64v as f64;
                    n.use_double = true;
                    break;
                }
                n.i64v = n
                    .i64v
                    .wrapping_mul(10)
                    .wrapping_add((is.Take() - 0x30) as u64);
                n.significand_digit += 1;
            }
        }
        if n.use_double {
            while is_digit(is.Peek()) {
                n.d = n.d * 10.0 + (is.Take() - 0x30) as f64;
            }
        }
        Ok(n)
    }

    /// The fraction, if any: switches `n` to a double; returns the decimal exponent it adds.
    fn parse_fraction(is: &mut AutoUTFInputStream<'_>, n: &mut Number) -> Res<i32> {
        let mut exp_frac: i32 = 0;
        if Self::consume(is, b'.') {
            if !is_digit(is.Peek()) {
                return Self::error(kParseErrorNumberMissFraction, is.Tell());
            }
            if !n.use_double {
                if !n.use64bit {
                    n.i64v = n.i as u64;
                }
                while is_digit(is.Peek()) {
                    if n.i64v > 0x1FFFFFFFFFFFFF {
                        break;
                    }
                    n.i64v = n.i64v * 10 + (is.Take() - 0x30) as u64;
                    exp_frac -= 1;
                    if n.i64v != 0 {
                        n.significand_digit += 1;
                    }
                }
                n.d = n.i64v as f64;
                n.use_double = true;
            }
            while is_digit(is.Peek()) {
                if n.significand_digit < 17 {
                    n.d = n.d * 10.0 + (is.Take() - 0x30) as f64;
                    exp_frac -= 1;
                    if n.d > 0.0 {
                        n.significand_digit += 1;
                    }
                } else {
                    is.Take();
                }
            }
        }
        Ok(exp_frac)
    }

    /// The exponent, if any: switches `n` to a double; returns its value (negated for `e-`).
    fn parse_exponent(
        is: &mut AutoUTFInputStream<'_>,
        n: &mut Number,
        exp_frac: i32,
        start_offset: usize,
    ) -> Res<i32> {
        if !(Self::consume(is, b'e') || Self::consume(is, b'E')) {
            return Ok(0);
        }
        if !n.use_double {
            n.d = if n.use64bit {
                n.i64v as f64
            } else {
                n.i as f64
            };
            n.use_double = true;
        }
        let mut exp_minus = false;
        if Self::consume(is, b'+') {
        } else if Self::consume(is, b'-') {
            exp_minus = true;
        }
        if !is_digit(is.Peek()) {
            return Self::error(kParseErrorNumberMissExponent, is.Tell());
        }
        let mut exp = (is.Take() - 0x30) as i32;
        if exp_minus {
            let max_exp = (exp_frac + 2147483639) / 10;
            while is_digit(is.Peek()) {
                exp = exp.wrapping_mul(10).wrapping_add((is.Take() - 0x30) as i32);
                if exp > max_exp {
                    while is_digit(is.Peek()) {
                        is.Take();
                    }
                }
            }
        } else {
            let max_exp = 308 - exp_frac;
            while is_digit(is.Peek()) {
                exp = exp.wrapping_mul(10).wrapping_add((is.Take() - 0x30) as i32);
                if exp > max_exp {
                    return Self::error(kParseErrorNumberTooBig, start_offset);
                }
            }
        }
        Ok(if exp_minus { -exp } else { exp })
    }
}

fn is_digit(c: u32) -> bool {
    (0x30..=0x39).contains(&c)
}

/// What `parse_number` has read: the sign and the value in the narrowest form that holds it (`i`, `i64v`, `d`).
struct Number {
    minus: bool,
    i: u32,
    i64v: u64,
    use64bit: bool,
    use_double: bool,
    d: f64,
    significand_digit: i32,
}

impl Number {
    /// Hands the number to `handler` as `Double` (scaled by `10^p`), `Int64`/`Uint64` or `Int`/`Uint`.
    fn emit<H: Handler>(mut self, handler: &mut H, p: i32, start_offset: usize) -> Res {
        let cont;
        if self.use_double {
            self.d = strtod_normal_precision(self.d, p);
            if self.d > f64::MAX {
                return Reader::error(kParseErrorNumberTooBig, start_offset);
            }
            cont = handler.Double(if self.minus { -self.d } else { self.d });
        } else if self.use64bit {
            cont = if self.minus {
                handler.Int64((!self.i64v).wrapping_add(1) as i64)
            } else {
                handler.Uint64(self.i64v)
            };
        } else {
            cont = if self.minus {
                handler.Int((!self.i).wrapping_add(1) as i32)
            } else {
                handler.Uint(self.i)
            };
        }
        if !cont {
            return Reader::error(kParseErrorTermination, start_offset);
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------
// dtoa (Grisu2), port of rapidjson/internal/{diyfp,dtoa}.h
// ---------------------------------------------------------------------------------------

const CACHED_POWERS_F: [u64; 87] = [
    0xfa8fd5a0081c0288,
    0xbaaee17fa23ebf76,
    0x8b16fb203055ac76,
    0xcf42894a5dce35ea,
    0x9a6bb0aa55653b2d,
    0xe61acf033d1a45df,
    0xab70fe17c79ac6ca,
    0xff77b1fcbebcdc4f,
    0xbe5691ef416bd60c,
    0x8dd01fad907ffc3c,
    0xd3515c2831559a83,
    0x9d71ac8fada6c9b5,
    0xea9c227723ee8bcb,
    0xaecc49914078536d,
    0x823c12795db6ce57,
    0xc21094364dfb5637,
    0x9096ea6f3848984f,
    0xd77485cb25823ac7,
    0xa086cfcd97bf97f4,
    0xef340a98172aace5,
    0xb23867fb2a35b28e,
    0x84c8d4dfd2c63f3b,
    0xc5dd44271ad3cdba,
    0x936b9fcebb25c996,
    0xdbac6c247d62a584,
    0xa3ab66580d5fdaf6,
    0xf3e2f893dec3f126,
    0xb5b5ada8aaff80b8,
    0x87625f056c7c4a8b,
    0xc9bcff6034c13053,
    0x964e858c91ba2655,
    0xdff9772470297ebd,
    0xa6dfbd9fb8e5b88f,
    0xf8a95fcf88747d94,
    0xb94470938fa89bcf,
    0x8a08f0f8bf0f156b,
    0xcdb02555653131b6,
    0x993fe2c6d07b7fac,
    0xe45c10c42a2b3b06,
    0xaa242499697392d3,
    0xfd87b5f28300ca0e,
    0xbce5086492111aeb,
    0x8cbccc096f5088cc,
    0xd1b71758e219652c,
    0x9c40000000000000,
    0xe8d4a51000000000,
    0xad78ebc5ac620000,
    0x813f3978f8940984,
    0xc097ce7bc90715b3,
    0x8f7e32ce7bea5c70,
    0xd5d238a4abe98068,
    0x9f4f2726179a2245,
    0xed63a231d4c4fb27,
    0xb0de65388cc8ada8,
    0x83c7088e1aab65db,
    0xc45d1df942711d9a,
    0x924d692ca61be758,
    0xda01ee641a708dea,
    0xa26da3999aef774a,
    0xf209787bb47d6b85,
    0xb454e4a179dd1877,
    0x865b86925b9bc5c2,
    0xc83553c5c8965d3d,
    0x952ab45cfa97a0b3,
    0xde469fbd99a05fe3,
    0xa59bc234db398c25,
    0xf6c69a72a3989f5c,
    0xb7dcbf5354e9bece,
    0x88fcf317f22241e2,
    0xcc20ce9bd35c78a5,
    0x98165af37b2153df,
    0xe2a0b5dc971f303a,
    0xa8d9d1535ce3b396,
    0xfb9b7cd9a4a7443c,
    0xbb764c4ca7a44410,
    0x8bab8eefb6409c1a,
    0xd01fef10a657842c,
    0x9b10a4e5e9913129,
    0xe7109bfba19c0c9d,
    0xac2820d9623bf429,
    0x80444b5e7aa7cf85,
    0xbf21e44003acdd2d,
    0x8e679c2f5e44ff8f,
    0xd433179d9c8cb841,
    0x9e19db92b4e31ba9,
    0xeb96bf6ebadf77d9,
    0xaf87023b9bf0ee6b,
];
const CACHED_POWERS_E: [i16; 87] = [
    -1220, -1193, -1166, -1140, -1113, -1087, -1060, -1034, -1007, -980, -954, -927, -901, -874,
    -847, -821, -794, -768, -741, -715, -688, -661, -635, -608, -582, -555, -529, -502, -475, -449,
    -422, -396, -369, -343, -316, -289, -263, -236, -210, -183, -157, -130, -103, -77, -50, -24, 3,
    30, 56, 83, 109, 136, 162, 189, 216, 242, 269, 295, 322, 348, 375, 402, 428, 455, 481, 508,
    534, 561, 588, 614, 641, 667, 694, 720, 747, 774, 800, 827, 853, 880, 907, 933, 960, 986, 1013,
    1039, 1066,
];

#[derive(Clone, Copy)]
struct DiyFp {
    f: u64,
    e: i32,
}

const DP_SIGNIFICAND_SIZE: i32 = 52;
const DP_EXPONENT_BIAS: i32 = 0x3FF + DP_SIGNIFICAND_SIZE;
const DP_MIN_EXPONENT: i32 = -DP_EXPONENT_BIAS;
const DP_EXPONENT_MASK: u64 = 0x7FF0_0000_0000_0000;
const DP_SIGNIFICAND_MASK: u64 = 0x000F_FFFF_FFFF_FFFF;
const DP_HIDDEN_BIT: u64 = 0x0010_0000_0000_0000;
const DIY_SIGNIFICAND_SIZE: i32 = 64;

impl DiyFp {
    fn from_double(d: f64) -> Self {
        let u = d.to_bits();
        let biased_e = ((u & DP_EXPONENT_MASK) >> DP_SIGNIFICAND_SIZE) as i32;
        let significand = u & DP_SIGNIFICAND_MASK;
        if biased_e != 0 {
            Self {
                f: significand + DP_HIDDEN_BIT,
                e: biased_e - DP_EXPONENT_BIAS,
            }
        } else {
            Self {
                f: significand,
                e: DP_MIN_EXPONENT + 1,
            }
        }
    }
    fn sub(self, rhs: Self) -> Self {
        Self {
            f: self.f.wrapping_sub(rhs.f),
            e: self.e,
        }
    }
    fn mul(self, rhs: Self) -> Self {
        let p = (self.f as u128) * (rhs.f as u128);
        let mut h = (p >> 64) as u64;
        let l = p as u64;
        if l & (1u64 << 63) != 0 {
            h += 1;
        }
        Self {
            f: h,
            e: self.e + rhs.e + 64,
        }
    }
    fn normalize(self) -> Self {
        let s = self.f.leading_zeros() as i32;
        Self {
            f: self.f << s,
            e: self.e - s,
        }
    }
    fn normalize_boundary(self) -> Self {
        let mut res = self;
        while res.f & (DP_HIDDEN_BIT << 1) == 0 {
            res.f <<= 1;
            res.e -= 1;
        }
        res.f <<= DIY_SIGNIFICAND_SIZE - DP_SIGNIFICAND_SIZE - 2;
        res.e -= DIY_SIGNIFICAND_SIZE - DP_SIGNIFICAND_SIZE - 2;
        res
    }
    fn normalized_boundaries(self) -> (Self, Self) {
        let pl = DiyFp {
            f: (self.f << 1) + 1,
            e: self.e - 1,
        }
        .normalize_boundary();
        let mut mi = if self.f == DP_HIDDEN_BIT {
            DiyFp {
                f: (self.f << 2) - 1,
                e: self.e - 2,
            }
        } else {
            DiyFp {
                f: (self.f << 1) - 1,
                e: self.e - 1,
            }
        };
        mi.f <<= mi.e - pl.e;
        mi.e = pl.e;
        (mi, pl)
    }
}

fn get_cached_power(e: i32) -> (DiyFp, i32) {
    let dk = (-61 - e) as f64 * 0.30102999566398114 + 347.0;
    let mut k = dk as i32;
    if dk - k as f64 > 0.0 {
        k += 1;
    }
    let index = ((k >> 3) + 1) as usize;
    let kk = -(-348 + ((index as i32) << 3));
    (
        DiyFp {
            f: CACHED_POWERS_F[index],
            e: CACHED_POWERS_E[index] as i32,
        },
        kk,
    )
}

fn grisu_round(
    buffer: &mut [u8],
    len: usize,
    delta: u64,
    mut rest: u64,
    ten_kappa: u64,
    wp_w: u64,
) {
    while rest < wp_w
        && delta - rest >= ten_kappa
        && (rest + ten_kappa < wp_w || wp_w - rest > rest + ten_kappa - wp_w)
    {
        buffer[len - 1] -= 1;
        rest += ten_kappa;
    }
}

fn count_decimal_digit32(n: u32) -> i32 {
    if n < 10 {
        1
    } else if n < 100 {
        2
    } else if n < 1000 {
        3
    } else if n < 10000 {
        4
    } else if n < 100000 {
        5
    } else if n < 1000000 {
        6
    } else if n < 10000000 {
        7
    } else if n < 100000000 {
        8
    } else {
        9
    }
}

const POW10_U64: [u64; 20] = [
    1,
    10,
    100,
    1000,
    10000,
    100000,
    1000000,
    10000000,
    100000000,
    1000000000,
    10000000000,
    100000000000,
    1000000000000,
    10000000000000,
    100000000000000,
    1000000000000000,
    10000000000000000,
    100000000000000000,
    1000000000000000000,
    10000000000000000000,
];

/// The digits written by `digit_gen` so far (`buffer[..*len]`), the decimal exponent it adjusts (`k`) and what the
/// rounding step needs (`one`, `wp_w`).
struct DigitGen<'a> {
    buffer: &'a mut [u8],
    len: &'a mut usize,
    k: &'a mut i32,
    one: DiyFp,
    wp_w: u64,
}

impl DigitGen<'_> {
    /// Appends `d` unless it is a leading zero.
    fn push(&mut self, d: u8) {
        if d != 0 || *self.len != 0 {
            self.buffer[*self.len] = b'0' + d;
            *self.len += 1;
        }
    }

    /// The digits of the integral part `p1`; true when the digits are final (the remainder is within `delta`).
    fn integral(&mut self, mut p1: u32, p2: u64, delta: u64) -> bool {
        let mut kappa = count_decimal_digit32(p1);
        while kappa > 0 {
            let div = POW10_U64[kappa as usize - 1] as u32;
            let d = p1 / div;
            p1 %= div;
            self.push(d as u8);
            kappa -= 1;
            let tmp = ((p1 as u64) << (-self.one.e)) + p2;
            if tmp <= delta {
                *self.k += kappa;
                grisu_round(
                    self.buffer,
                    *self.len,
                    delta,
                    tmp,
                    POW10_U64[kappa as usize] << (-self.one.e),
                    self.wp_w,
                );
                return true;
            }
        }
        false
    }

    /// The digits of the fractional part `p2`, until the remainder is below `delta`.
    fn fractional(&mut self, mut p2: u64, mut delta: u64) {
        let mut kappa = 0i32;
        loop {
            p2 = p2.wrapping_mul(10);
            delta = delta.wrapping_mul(10);
            self.push((p2 >> (-self.one.e)) as u8);
            p2 &= self.one.f - 1;
            kappa -= 1;
            if p2 < delta {
                *self.k += kappa;
                let index = -kappa;
                let scale = if index < 20 {
                    POW10_U64[index as usize]
                } else {
                    0
                };
                grisu_round(
                    self.buffer,
                    *self.len,
                    delta,
                    p2,
                    self.one.f,
                    self.wp_w.wrapping_mul(scale),
                );
                return;
            }
        }
    }
}

fn digit_gen(w: DiyFp, mp: DiyFp, delta: u64, buffer: &mut [u8], len: &mut usize, k: &mut i32) {
    let one = DiyFp {
        f: 1u64 << (-mp.e),
        e: mp.e,
    };
    let p1 = (mp.f >> (-one.e)) as u32;
    let p2 = mp.f & (one.f - 1);
    *len = 0;
    let mut gen = DigitGen {
        buffer,
        len,
        k,
        one,
        wp_w: mp.sub(w).f,
    };
    if !gen.integral(p1, p2, delta) {
        gen.fractional(p2, delta);
    }
}

fn grisu2(value: f64, buffer: &mut [u8], length: &mut usize, k: &mut i32) {
    let v = DiyFp::from_double(value);
    let (w_m, w_p) = v.normalized_boundaries();
    let (c_mk, kk) = get_cached_power(w_p.e);
    *k = kk;
    let w = v.normalize().mul(c_mk);
    let mut wp = w_p.mul(c_mk);
    let mut wm = w_m.mul(c_mk);
    wm.f += 1;
    wp.f -= 1;
    digit_gen(w, wp, wp.f - wm.f, buffer, length, k);
}

fn write_exponent(mut k: i32, out: &mut Vec<u8>) {
    if k < 0 {
        out.push(b'-');
        k = -k;
    }
    if k >= 100 {
        out.push(b'0' + (k / 100) as u8);
        k %= 100;
        out.push(b'0' + (k / 10) as u8);
        out.push(b'0' + (k % 10) as u8);
    } else if k >= 10 {
        out.push(b'0' + (k / 10) as u8);
        out.push(b'0' + (k % 10) as u8);
    } else {
        out.push(b'0' + k as u8);
    }
}

/// The end of `buffer` once the zeros after position `floor` that `max_decimal_places` leaves are dropped: scans
/// down from `from` and keeps the first non-zero digit; `floor + 1` when there is none.
fn trim_zeros(buffer: &[u8], from: i32, floor: i32) -> usize {
    let mut i = from;
    while i > floor {
        if buffer[i as usize] != b'0' {
            return i as usize + 1;
        }
        i -= 1;
    }
    floor as usize + 1
}

/// `0 <= k && kk <= 21`: `1234e2` -> `123400.0`; the end of the text in `buffer`.
fn prettify_integer(buffer: &mut [u8], length: i32, kk: i32) -> usize {
    for i in length..kk {
        buffer[i as usize] = b'0';
    }
    buffer[kk as usize] = b'.';
    buffer[kk as usize + 1] = b'0';
    kk as usize + 2
}

/// `0 < kk && kk <= 21`: `1234e-2` -> `12.34`.
fn prettify_point_inside(
    buffer: &mut [u8],
    length: i32,
    k: i32,
    kk: i32,
    max_decimal_places: i32,
) -> usize {
    buffer.copy_within(kk as usize..length as usize, kk as usize + 1);
    buffer[kk as usize] = b'.';
    if 0 > k + max_decimal_places {
        trim_zeros(buffer, kk + max_decimal_places, kk + 1)
    } else {
        length as usize + 1
    }
}

/// `-6 < kk && kk <= 0`: `1234e-6` -> `0.001234`.
fn prettify_leading_zeros(
    buffer: &mut [u8],
    length: i32,
    kk: i32,
    max_decimal_places: i32,
) -> usize {
    let offset = 2 - kk;
    buffer.copy_within(0..length as usize, offset as usize);
    buffer[0] = b'0';
    buffer[1] = b'.';
    for i in 2..offset {
        buffer[i as usize] = b'0';
    }
    if length - kk > max_decimal_places {
        trim_zeros(buffer, max_decimal_places + 1, 2)
    } else {
        (length + offset) as usize
    }
}

/// `internal::Prettify`; `digits` are the significant digits, result appended to `out`.
fn prettify(digits: &[u8], k: i32, max_decimal_places: i32, out: &mut Vec<u8>) {
    let length = digits.len() as i32;
    let kk = length + k; // 10^(kk-1) <= v < 10^kk
                         // Work on a scratch buffer like rapidjson (25 bytes in C++; here grown as needed).
    let mut buffer = [0u8; 64];
    buffer[..digits.len()].copy_from_slice(digits);
    let end = if 0 <= k && kk <= 21 {
        prettify_integer(&mut buffer, length, kk)
    } else if 0 < kk && kk <= 21 {
        prettify_point_inside(&mut buffer, length, k, kk, max_decimal_places)
    } else if -6 < kk && kk <= 0 {
        prettify_leading_zeros(&mut buffer, length, kk, max_decimal_places)
    } else if kk < -max_decimal_places {
        out.extend_from_slice(b"0.0");
        return;
    } else {
        out.push(buffer[0]);
        if length > 1 {
            out.push(b'.');
            out.extend_from_slice(&buffer[1..length as usize]);
        }
        out.push(b'e');
        write_exponent(kk - 1, out);
        return;
    };
    out.extend_from_slice(&buffer[..end]);
}

/// `internal::dtoa(value, buffer, maxDecimalPlaces)` appended to `out`.
fn dtoa(mut value: f64, max_decimal_places: i32, out: &mut Vec<u8>) {
    debug_assert!(max_decimal_places >= 1);
    if value == 0.0 {
        if value.is_sign_negative() {
            out.push(b'-');
        }
        out.extend_from_slice(b"0.0");
    } else {
        if value < 0.0 {
            out.push(b'-');
            value = -value;
        }
        let mut buf = [0u8; 32];
        let mut length = 0usize;
        let mut k = 0i32;
        grisu2(value, &mut buf, &mut length, &mut k);
        prettify(&buf[..length], k, max_decimal_places, out);
    }
}

// ---------------------------------------------------------------------------------------
// Writer / PrettyWriter
// ---------------------------------------------------------------------------------------

/// rapidjson's write-only stream concept (`Put`, `Flush`).
pub trait OutputStream {
    fn Put(&mut self, ch: u8);
    fn Flush(&mut self);
}

impl OutputStream for Vec<u8> {
    fn Put(&mut self, ch: u8) {
        self.push(ch);
    }
    fn Flush(&mut self) {}
}

#[derive(Clone, Copy)]
struct Level {
    value_count: usize,
    in_array: bool,
}

const K_DEFAULT_MAX_DECIMAL_PLACES: i32 = 324;

/// Everything `Writer` and `PrettyWriter` share; `indent` is `None` for the compact form
/// and `(char, count)` per level for the pretty form.
struct WriterBase<'a, OS: OutputStream> {
    os: &'a mut OS,
    level_stack: Vec<Level>,
    max_decimal_places: i32,
    has_root: bool,
    indent: Option<(u8, u32)>,
}

impl<'a, OS: OutputStream> WriterBase<'a, OS> {
    fn new(os: &'a mut OS, indent: Option<(u8, u32)>) -> Self {
        Self {
            os,
            level_stack: Vec::new(),
            max_decimal_places: K_DEFAULT_MAX_DECIMAL_PLACES,
            has_root: false,
            indent,
        }
    }

    fn put_all(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.os.Put(b);
        }
    }

    fn write_indent(&mut self) {
        if let Some((ch, n)) = self.indent {
            for _ in 0..self.level_stack.len() * n as usize {
                self.os.Put(ch);
            }
        }
    }

    /// Separator (and, when pretty, line break and indent) before a value or key.
    fn prefix(&mut self, is_string: bool) {
        let pretty = self.indent.is_some();
        let Some(&level) = self.level_stack.last() else {
            debug_assert!(!self.has_root, "only one root allowed");
            self.has_root = true;
            return;
        };
        let is_name = !level.in_array && level.value_count % 2 == 0;
        if level.value_count > 0 {
            if level.in_array || is_name {
                self.os.Put(b',');
            } else {
                self.os.Put(b':');
                if pretty {
                    self.os.Put(b' ');
                }
            }
        }
        if pretty && (level.in_array || is_name) {
            self.os.Put(b'\n');
            self.write_indent();
        }
        if is_name {
            debug_assert!(is_string, "object member name must be a string");
        }
        if let Some(l) = self.level_stack.last_mut() {
            l.value_count += 1;
        }
    }

    fn end_value(&mut self, ret: bool) -> bool {
        if self.level_stack.is_empty() {
            self.os.Flush();
        }
        ret
    }

    fn start(&mut self, in_array: bool) -> bool {
        self.prefix(false);
        self.level_stack.push(Level {
            value_count: 0,
            in_array,
        });
        self.os.Put(if in_array { b'[' } else { b'{' });
        true
    }

    fn end(&mut self, in_array: bool) -> bool {
        debug_assert!(matches!(
            self.level_stack.last(),
            Some(l) if l.in_array == in_array && (in_array || l.value_count % 2 == 0)
        ));
        let empty = self
            .level_stack
            .pop()
            .map(|l| l.value_count == 0)
            .unwrap_or(true);
        if self.indent.is_some() && !empty {
            self.os.Put(b'\n');
            self.write_indent();
        }
        self.os.Put(if in_array { b']' } else { b'}' });
        self.end_value(true)
    }

    fn scalar(&mut self, bytes: &[u8]) -> bool {
        self.prefix(false);
        self.put_all(bytes);
        self.end_value(true)
    }

    fn write_int(&mut self, v: i128) -> bool {
        self.scalar(v.to_string().as_bytes())
    }

    /// false (nothing written, separator already emitted) for NaN and infinities.
    fn write_double(&mut self, d: f64) -> bool {
        self.prefix(false);
        if !d.is_finite() {
            return self.end_value(false);
        }
        let mut out = Vec::with_capacity(25);
        dtoa(d, self.max_decimal_places, &mut out);
        self.put_all(&out);
        self.end_value(true)
    }

    fn write_string(&mut self, s: &[u8]) -> bool {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        self.prefix(true);
        self.os.Put(b'"');
        for &c in s {
            let esc = match c {
                0x08 => b'b',
                0x09 => b't',
                0x0A => b'n',
                0x0C => b'f',
                0x0D => b'r',
                0x22 => b'"',
                0x5C => b'\\',
                0x00..=0x1F => b'u',
                _ => 0,
            };
            if esc != 0 {
                self.os.Put(b'\\');
                self.os.Put(esc);
                if esc == b'u' {
                    self.os.Put(b'0');
                    self.os.Put(b'0');
                    self.os.Put(HEX[(c >> 4) as usize]);
                    self.os.Put(HEX[(c & 0xF) as usize]);
                }
            } else {
                self.os.Put(c);
            }
        }
        self.os.Put(b'"');
        self.end_value(true)
    }
}

/// The writer calls of rapidjson's `Writer` and `PrettyWriter`, as one trait: both writers
/// get it from `writer_impl!`, and `write_value` in variant_json.rs is generic over it.
pub trait JsonOut {
    fn Null(&mut self) -> bool;
    fn Bool(&mut self, b: bool) -> bool;
    fn Int(&mut self, i: i32) -> bool;
    fn Uint(&mut self, u: u32) -> bool;
    fn Int64(&mut self, i: i64) -> bool;
    fn Uint64(&mut self, u: u64) -> bool;
    /// false (nothing written, separator already emitted) for NaN and infinities.
    fn Double(&mut self, d: f64) -> bool;
    fn String(&mut self, str: &[u8]) -> bool;
    fn Key(&mut self, str: &[u8]) -> bool;
    fn StartObject(&mut self) -> bool;
    fn EndObject(&mut self) -> bool;
    fn StartArray(&mut self) -> bool;
    fn EndArray(&mut self) -> bool;
    fn SetMaxDecimalPlaces(&mut self, n: i32);
    fn GetMaxDecimalPlaces(&self) -> i32;
    fn IsComplete(&self) -> bool;
    fn Flush(&mut self);
}

macro_rules! writer_impl {
    ($ty:ident) => {
        impl<OS: OutputStream> JsonOut for $ty<'_, OS> {
            fn Null(&mut self) -> bool {
                self.base.scalar(b"null")
            }
            fn Bool(&mut self, b: bool) -> bool {
                self.base.scalar(if b { b"true" } else { b"false" })
            }
            fn Int(&mut self, i: i32) -> bool {
                self.base.write_int(i as i128)
            }
            fn Uint(&mut self, u: u32) -> bool {
                self.base.write_int(u as i128)
            }
            fn Int64(&mut self, i: i64) -> bool {
                self.base.write_int(i as i128)
            }
            fn Uint64(&mut self, u: u64) -> bool {
                self.base.write_int(u as i128)
            }
            fn Double(&mut self, d: f64) -> bool {
                self.base.write_double(d)
            }
            fn String(&mut self, str: &[u8]) -> bool {
                self.base.write_string(str)
            }
            fn Key(&mut self, str: &[u8]) -> bool {
                self.base.write_string(str)
            }
            fn StartObject(&mut self) -> bool {
                self.base.start(false)
            }
            fn EndObject(&mut self) -> bool {
                self.base.end(false)
            }
            fn StartArray(&mut self) -> bool {
                self.base.start(true)
            }
            fn EndArray(&mut self) -> bool {
                self.base.end(true)
            }
            fn SetMaxDecimalPlaces(&mut self, n: i32) {
                self.base.max_decimal_places = n;
            }
            fn GetMaxDecimalPlaces(&self) -> i32 {
                self.base.max_decimal_places
            }
            fn IsComplete(&self) -> bool {
                self.base.has_root && self.base.level_stack.is_empty()
            }
            fn Flush(&mut self) {
                self.base.os.Flush();
            }
        }
    };
}

/// `rapidjson::Writer<OS>` (UTF-8 to UTF-8, default flags).
pub struct Writer<'a, OS: OutputStream> {
    base: WriterBase<'a, OS>,
}

impl<'a, OS: OutputStream> Writer<'a, OS> {
    pub fn new(os: &'a mut OS) -> Self {
        Self {
            base: WriterBase::new(os, None),
        }
    }
}
writer_impl!(Writer);

/// `rapidjson::PrettyWriter<OS>`: 4-space indent, default format (arrays multi-line).
pub struct PrettyWriter<'a, OS: OutputStream> {
    base: WriterBase<'a, OS>,
}

impl<'a, OS: OutputStream> PrettyWriter<'a, OS> {
    pub fn new(os: &'a mut OS) -> Self {
        Self {
            base: WriterBase::new(os, Some((b' ', 4))),
        }
    }

    pub fn SetIndent(&mut self, indent_char: u8, indent_char_count: u32) -> &mut Self {
        debug_assert!(matches!(indent_char, b' ' | b'\t' | b'\n' | b'\r'));
        self.base.indent = Some((indent_char, indent_char_count));
        self
    }
}
writer_impl!(PrettyWriter);

// ---------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pow10_table_equals_parsed_strings() {
        for i in 0..=308 {
            let want = format!("1e{i}").parse::<f64>().unwrap();
            assert_eq!(pow10(i).to_bits(), want.to_bits(), "1e{i}");
        }
        assert_eq!(POW10.len(), 309);
    }

    #[derive(Default)]
    struct Rec {
        ev: Vec<String>,
        stop_at: Option<usize>,
    }
    impl Rec {
        fn push(&mut self, s: String) -> bool {
            self.ev.push(s);
            Some(self.ev.len()) != self.stop_at
        }
    }
    impl Handler for Rec {
        fn Null(&mut self) -> bool {
            self.push("null".into())
        }
        fn Bool(&mut self, b: bool) -> bool {
            self.push(format!("bool {b}"))
        }
        fn Int(&mut self, i: i32) -> bool {
            self.push(format!("int {i}"))
        }
        fn Uint(&mut self, i: u32) -> bool {
            self.push(format!("uint {i}"))
        }
        fn Int64(&mut self, i: i64) -> bool {
            self.push(format!("int64 {i}"))
        }
        fn Uint64(&mut self, i: u64) -> bool {
            self.push(format!("uint64 {i}"))
        }
        fn Double(&mut self, d: f64) -> bool {
            self.push(format!("double {d:?}"))
        }
        fn String(&mut self, s: &[u8], copy: bool) -> bool {
            self.push(format!("str {:?} {copy}", String::from_utf8_lossy(s)))
        }
        fn Key(&mut self, s: &[u8], _copy: bool) -> bool {
            self.push(format!("key {:?}", String::from_utf8_lossy(s)))
        }
        fn StartObject(&mut self) -> bool {
            self.push("{".into())
        }
        fn EndObject(&mut self, n: SizeType) -> bool {
            self.push(format!("}} {n}"))
        }
        fn StartArray(&mut self) -> bool {
            self.push("[".into())
        }
        fn EndArray(&mut self, n: SizeType) -> bool {
            self.push(format!("] {n}"))
        }
    }

    /// Mirrors `parse_json`: returns (events, code, error offset, pos).
    fn run(input: &[u8], stop_at: Option<usize>) -> (Vec<String>, ParseErrorCode, usize, usize) {
        let ms = MemoryStream::new(input);
        let mut eis = AutoUTFInputStream::new(ms);
        let mut h = Rec {
            ev: vec![],
            stop_at,
        };
        let mut r = Reader::new();
        r.parse(&mut eis, &mut h, ParseFlags::StopWhenDone);
        let pos = if eis.Peek() == 0 {
            eis.Tell()
        } else {
            eis.Tell() - 1
        };
        (h.ev, r.GetParseErrorCode(), r.GetErrorOffset(), pos)
    }

    #[test]
    fn parses_events_in_order() {
        let inp = br#"{"a":[1,-2,3.5,true,null],"b":"x\n\u00e9"}"#;
        let (ev, code, _, pos) = run(inp, None);
        assert_eq!(code, kParseErrorNone);
        assert_eq!(
            ev,
            vec![
                "{",
                "key \"a\"",
                "[",
                "uint 1",
                "int -2",
                "double 3.5",
                "bool true",
                "null",
                "] 5",
                "key \"b\"",
                "str \"x\\n\u{e9}\" true",
                "} 2"
            ]
        );
        assert_eq!(pos, inp.len());
    }

    #[test]
    fn number_classification() {
        let (ev, ..) = run(b"[0,-0,4294967295,4294967296,-2147483648,-2147483649,9223372036854775807,18446744073709551615,18446744073709551616,-9223372036854775808,-9223372036854775809,1e2,1E-2,0.1,-0.0]", None);
        assert_eq!(
            ev,
            vec![
                "[",
                "uint 0",
                "int 0",
                "uint 4294967295",
                "uint64 4294967296",
                "int -2147483648",
                "int64 -2147483649",
                "uint64 9223372036854775807",
                "uint64 18446744073709551615",
                "double 1.8446744073709552e19",
                "int64 -9223372036854775808",
                "double -9.223372036854776e18",
                "double 100.0",
                "double 0.01",
                "double 0.1",
                "double -0.0",
                "] 15"
            ]
        );
    }

    #[test]
    fn stop_when_done_leaves_trailing_data() {
        let (_, code, _, pos) = run(b"[1] trailing", None);
        assert_eq!(code, kParseErrorNone);
        assert_eq!(pos, 3);
        let (ev, code, _, pos) = run(b"1", None);
        assert_eq!(
            (ev, code, pos),
            (vec!["uint 1".to_string()], kParseErrorNone, 1)
        );
    }

    #[test]
    fn errors_and_offsets() {
        // (input, code, error offset (Tell semantics: one ahead of the char), pos used by parse_json)
        let cases: &[(&[u8], ParseErrorCode, usize, usize)] = &[
            (b"", kParseErrorDocumentEmpty, 0, 0),
            (b"   ", kParseErrorDocumentEmpty, 3, 3),
            (b"x", kParseErrorValueInvalid, 1, 0),
            (b"[1,]", kParseErrorValueInvalid, 4, 3),
            (b"[1 2]", kParseErrorArrayMissCommaOrSquareBracket, 4, 3),
            (b"{1:2}", kParseErrorObjectMissName, 2, 1),
            (b"{\"a\" 2}", kParseErrorObjectMissColon, 6, 5),
            (
                b"{\"a\":1 \"b\"}",
                kParseErrorObjectMissCommaOrCurlyBracket,
                8,
                7,
            ),
            (b"\"abc", kParseErrorStringMissQuotationMark, 4, 4),
            (b"\"a\\qb\"", kParseErrorStringEscapeInvalid, 3, 3),
            (
                b"\"\\u12G4\"",
                kParseErrorStringUnicodeEscapeInvalidHex,
                2,
                5,
            ),
            (
                b"\"\\ud800x\"",
                kParseErrorStringUnicodeSurrogateInvalid,
                2,
                7,
            ),
            (
                b"\"\\udc00\"",
                kParseErrorStringUnicodeSurrogateInvalid,
                2,
                7,
            ),
            (b"\"a\x01\"", kParseErrorStringInvalidEncoding, 3, 2),
            (b"\"\xff\"", kParseErrorStringInvalidEncoding, 2, 2),
            (b"1.", kParseErrorNumberMissFraction, 2, 2),
            (b"1e", kParseErrorNumberMissExponent, 2, 2),
            (b"1e999", kParseErrorNumberTooBig, 1, 5),
            (b"tru", kParseErrorValueInvalid, 3, 3),
            (b"-", kParseErrorValueInvalid, 1, 1),
        ];
        for (inp, code, off, pos) in cases {
            let (_, c, o, p) = run(inp, None);
            assert_eq!(
                (c, o, p),
                (*code, *off, *pos),
                "input {:?}",
                String::from_utf8_lossy(inp)
            );
        }
    }

    #[test]
    fn termination() {
        let (ev, code, off, _) = run(b"[1,2,3]", Some(3));
        assert_eq!(code, kParseErrorTermination);
        assert_eq!(ev.len(), 3);
        assert_eq!(off, 4);
        let (_, code, _, _) = run(b"[[", Some(2));
        assert_eq!(code, kParseErrorTermination);
    }

    /// `variant-test.cc` serdeEnd: `pos` after parsing the first of two documents.
    #[test]
    fn serde_end_positions() {
        for (inp, c, pos) in [
            (&br#"{ "json1": 1 }{ "json2": 2 }"#[..], b'{', 14usize),
            (&br#"{ "json1": 1 }"#[..], 0u8, 14),
        ] {
            let (_, code, _, p) = run(inp, None);
            assert_eq!(code, kParseErrorNone);
            assert_eq!(p, pos);
            assert_eq!(inp.get(p).copied().unwrap_or(0), c);
        }
    }

    /// `json-test.cc` testElements: compact output with sorted keys and escapes.
    #[test]
    fn json_test_elements_output() {
        let mut out = Vec::new();
        {
            let mut w = Writer::new(&mut out);
            w.StartObject();
            w.Key(b"escaped");
            w.String(b"bell \x08 formfeed \x0c linefeed \n carriage return \r tab \t");
            w.Key(b"false");
            w.Bool(false);
            w.Key(b"float");
            w.Double(6.5);
            w.Key(b"int");
            w.Int64(5);
            w.Key(b"null");
            w.Null();
            w.Key(b"string");
            w.String(b"hello world");
            w.Key(b"true");
            w.Bool(true);
            w.EndObject();
        }
        assert_eq!(
            to_s(out),
            "{\"escaped\":\"bell \\b formfeed \\f linefeed \\n carriage return \\r tab \\t\",\"false\":false,\"float\":6.5,\"int\":5,\"null\":null,\"string\":\"hello world\",\"true\":true}"
        );
        // non-ASCII is written verbatim (json-test.cc: {"key":"Letöltések"})
        let mut out = Vec::new();
        {
            let mut w = Writer::new(&mut out);
            w.StartObject();
            w.Key(b"key");
            w.String("Let\u{f6}lt\u{e9}sek".as_bytes());
            w.EndObject();
        }
        assert_eq!(to_s(out), "{\"key\":\"Let\u{f6}lt\u{e9}sek\"}");
    }

    #[test]
    fn error_messages() {
        assert_eq!(GetParseError_En(kParseErrorNone), "No error.");
        assert_eq!(
            GetParseError_En(kParseErrorDocumentEmpty),
            "The document is empty."
        );
        assert_eq!(GetParseError_En(kParseErrorValueInvalid), "Invalid value.");
        assert_eq!(
            GetParseError_En(kParseErrorStringUnicodeEscapeInvalidHex),
            "Incorrect hex digit after \\u escape in string."
        );
        assert_eq!(
            GetParseError_En(kParseErrorTermination),
            "Terminate parsing due to Handler error."
        );
        assert_eq!(kParseErrorStringInvalidEncoding as i32, 12);
        assert_eq!(kParseErrorValueInvalid as i32, 3);
    }

    #[test]
    fn bom_and_utf16() {
        let (ev, code, _, _) = run(b"\xEF\xBB\xBF[1]", None);
        assert_eq!(code, kParseErrorNone);
        assert_eq!(ev, vec!["[", "uint 1", "] 1"]);
        // UTF-16LE with BOM
        let mut v = vec![0xFF, 0xFE];
        for u in "[\"h\u{e9}\u{1F600}\"]".encode_utf16() {
            v.extend_from_slice(&u.to_le_bytes());
        }
        let (ev, code, _, _) = run(&v, None);
        assert_eq!(code, kParseErrorNone);
        assert_eq!(ev[1], "str \"h\u{e9}\u{1F600}\" true");
        // UTF-16BE without BOM (detected by the zero-byte pattern)
        let mut v = vec![];
        for u in "[1]".encode_utf16() {
            v.extend_from_slice(&u.to_be_bytes());
        }
        let (ev, code, _, _) = run(&v, None);
        assert_eq!((code, ev.len()), (kParseErrorNone, 3));
    }

    #[test]
    fn strings_utf8_validation() {
        // overlong, surrogate and truncated sequences are rejected, valid 4-byte accepted
        for bad in [
            &b"\"\xC0\x80\""[..],
            b"\"\xED\xA0\x80\"",
            b"\"\xE2\x82\"",
            b"\"\xF4\x90\x80\x80\"",
        ] {
            assert_eq!(
                run(bad, None).1,
                kParseErrorStringInvalidEncoding,
                "{bad:?}"
            );
        }
        let (ev, code, ..) = run("\"\u{1F600}\"".as_bytes(), None);
        assert_eq!(
            (code, ev[0].as_str()),
            (kParseErrorNone, "str \"\u{1F600}\" true")
        );
    }

    fn to_s(v: Vec<u8>) -> String {
        String::from_utf8(v).unwrap()
    }

    #[test]
    fn writer_compact() {
        let mut out = Vec::new();
        {
            let mut w = Writer::new(&mut out);
            w.StartObject();
            w.Key(b"a");
            w.Int64(1);
            w.Key(b"b");
            w.StartArray();
            w.Null();
            w.Bool(true);
            w.Bool(false);
            w.Double(1.5);
            w.String(b"x/\"\\\n\t\x01\x7f");
            w.EndArray();
            w.Key(b"c");
            w.StartObject();
            w.EndObject();
            w.EndObject();
        }
        assert_eq!(
            to_s(out),
            "{\"a\":1,\"b\":[null,true,false,1.5,\"x/\\\"\\\\\\n\\t\\u0001\x7f\"],\"c\":{}}"
        );
    }

    #[test]
    fn writer_pretty() {
        let mut out = Vec::new();
        {
            let mut w = PrettyWriter::new(&mut out);
            w.StartObject();
            w.Key(b"a");
            w.StartArray();
            w.Int64(1);
            w.Int64(-2);
            w.EndArray();
            w.Key(b"e");
            w.StartArray();
            w.EndArray();
            w.Key(b"o");
            w.StartObject();
            w.EndObject();
            w.Key(b"s");
            w.String(b"v");
            w.EndObject();
        }
        assert_eq!(
            to_s(out),
            "{\n    \"a\": [\n        1,\n        -2\n    ],\n    \"e\": [],\n    \"o\": {},\n    \"s\": \"v\"\n}"
        );
    }

    fn dbl(d: f64) -> String {
        let mut out = Vec::new();
        Writer::new(&mut out).Double(d);
        to_s(out)
    }

    #[test]
    fn double_formatting() {
        assert_eq!(dbl(0.0), "0.0");
        assert_eq!(dbl(-0.0), "-0.0");
        assert_eq!(dbl(1.0), "1.0");
        assert_eq!(dbl(-1.0), "-1.0");
        assert_eq!(dbl(1.5), "1.5");
        assert_eq!(dbl(0.1), "0.1");
        assert_eq!(dbl(123456789.0), "123456789.0");
        assert_eq!(dbl(1.0e21), "1e21");
        assert_eq!(dbl(1.0e20), "100000000000000000000.0");
        assert_eq!(dbl(1.234e25), "1.234e25");
        assert_eq!(dbl(0.000001), "0.000001");
        assert_eq!(dbl(1e-7), "1e-7");
        assert_eq!(dbl(1.5e-10), "1.5e-10");
        assert_eq!(dbl(3.141592653589793), "3.141592653589793");
        assert_eq!(dbl(1.7976931348623157e308), "1.7976931348623157e308");
        assert_eq!(dbl(5e-324), "5e-324");
        assert_eq!(dbl(2.2250738585072014e-308), "2.2250738585072014e-308");
        assert_eq!(dbl(0.5), "0.5");
        assert_eq!(dbl(100.0), "100.0");
        assert_eq!(dbl(0.30000000000000004), "0.30000000000000004");
        assert_eq!(dbl(f64::NAN), "");
        assert_eq!(dbl(f64::INFINITY), "");
    }

    #[test]
    fn nonfinite_emits_separator_only() {
        let mut out = Vec::new();
        {
            let mut w = Writer::new(&mut out);
            w.StartArray();
            w.Int(1);
            assert!(!w.Double(f64::NAN));
            w.Int(2);
            w.EndArray();
        }
        assert_eq!(to_s(out), "[1,,2]");
    }

    #[test]
    fn integer_writes() {
        let mut out = Vec::new();
        {
            let mut w = Writer::new(&mut out);
            w.StartArray();
            w.Int(i32::MIN);
            w.Uint(u32::MAX);
            w.Int64(i64::MIN);
            w.Uint64(u64::MAX);
            w.EndArray();
        }
        assert_eq!(
            to_s(out),
            "[-2147483648,4294967295,-9223372036854775808,18446744073709551615]"
        );
    }

    /// Round trip of many doubles: Grisu2 output must parse back (it is not always the
    /// shortest, but it is always exact).
    #[test]
    fn double_roundtrip() {
        let mut x: u64 = 0x9E3779B97F4A7C15;
        for _ in 0..20000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let d = f64::from_bits(x);
            if !d.is_finite() {
                continue;
            }
            let s = dbl(d);
            let back: f64 = s.parse().unwrap();
            assert_eq!(back.to_bits(), d.to_bits(), "{s}");
        }
    }

    #[test]
    fn reader_max_depth_terminates() {
        let run_depth = |input: &[u8]| {
            let ms = MemoryStream::new(input);
            let mut eis = AutoUTFInputStream::new(ms);
            let mut r = Reader::with_max_depth(3);
            r.parse(
                &mut eis,
                &mut Rec {
                    ev: vec![],
                    stop_at: None,
                },
                ParseFlags::StopWhenDone,
            );
            r.GetParseErrorCode()
        };
        assert_eq!(run_depth(b"[[1]]"), kParseErrorNone);
        assert_eq!(run_depth(br#"[{"a":1},[]]"#), kParseErrorNone);
        assert_eq!(run_depth(b"[[[1]]]"), kParseErrorTermination);
        assert_eq!(run_depth(br#"{"a":{"b":[0]}}"#), kParseErrorTermination);
        // the default reader has no cap
        assert_eq!(
            run(&[vec![b'['; 500], vec![b']'; 500]].concat(), None).1,
            kParseErrorNone
        );
    }
}
