use crate::*;
//@ rewritten-from: libtransmission/benc.h
// RW-03 rewrite (B45): the 1:1 text of this module is retrievable at last-1to1 commit bd7484fe.
//
// `parse` returns `Result<usize, BencError>` (the offset where it stopped); a handler callback returns
// `Result<(), Cancel>`. `parse_with_error` additionally fills a caller's `tr_error`, which the handlers
// themselves may also write to through `Handler__Context::error` (the metainfo handler does).
use crate::error::*;
use crate::shim::*;
use std::fmt;
pub mod benc {
    use super::*;
pub mod r#impl {
    use super::*;
pub use crate::variant_benc::r#impl::{ParseInt, ParseString};
}
impl<'a, 'e> Handler__Context<'a, 'e> {
    pub fn new(stream_begin_in: &'a [u8], error_in: &'e mut tr_error) -> Self {
        let this = Self { error: error_in, token_begin_: 0, token_end_: 0, stream_begin_: stream_begin_in };
        this
    }
}
impl<'a, 'e> Handler__Context<'a, 'e> {
    pub fn tokenSpan(&self) -> (i64, i64) {
        // [deviation: benc.003] a fresh Context reports an empty span (offsets 0, 0)
        return (self.token_begin_ as i64, self.token_end_ as i64);
    }
}
impl<'a, 'e> Handler__Context<'a, 'e> {
    pub fn raw(&self) -> &'a [u8] {
        // BENC-B6: the view borrows the input stream ('a), so it cannot outlive the buffer.
        return self.stream_begin_.get(self.token_begin_..self.token_end_).unwrap_or(&[]);
    }
    /// BENC-B6: the input from `begin` (a stream offset) up to the end of the current token.
    pub fn stream_to_token_end(&self, begin: usize) -> &'a [u8] {
        self.stream_begin_.get(begin..self.token_end_).unwrap_or(&[])
    }
}
impl<'a, 'e> Handler__Context<'a, 'e> {
    pub fn setTokenSpan(&mut self, a: usize, len: usize) {
        self.token_begin_ = a;
        self.token_end_ = self.token_begin_.saturating_add(len);
    }
}
#[derive(Debug)]
pub struct Handler__Context<'a, 'e> {
    pub error: &'e mut tr_error,
    // [deviation: benc.002] offsets into stream_begin_ instead of raw pointers (BENC-B6)
    token_begin_: usize,
    // [deviation: benc.002]
    token_end_: usize,
    stream_begin_: &'a [u8],
}
/// A handler callback asks the parser to stop: `parse` then fails with `BencError::Cancelled`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cancel;
impl Cancel {
    /// `true` keeps parsing, `false` cancels (the shape of the callbacks that still return a bool).
    pub fn check(keep_going: bool) -> Result<(), Cancel> {
        if keep_going {
            Ok(())
        } else {
            Err(Cancel)
        }
    }
}
pub trait Handler<'a> {
    fn Int64(&mut self, _: i64, context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel>;
    fn String(&mut self, _: &[u8], context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel>;
    fn StartDict(&mut self, context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel>;
    fn Key(&mut self, _: &'a [u8], context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel>;
    fn EndDict(&mut self, context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel>;
    fn StartArray(&mut self, context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel>;
    fn EndArray(&mut self, context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel>;
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn Int64(&mut self, _: i64, _: &mut Handler__Context<'a, '_>) -> bool {
        return true;
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn String(&mut self, _: &[u8], _: &mut Handler__Context<'a, '_>) -> bool {
        return true;
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn StartDict(&mut self, _: &mut Handler__Context<'a, '_>) -> bool {
        self.push();
        return true;
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn Key(&mut self, key: &'a [u8], _: &mut Handler__Context<'a, '_>) -> bool {
        self.keys_[self.depth_] = Some(key);
        return true;
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn EndDict(&mut self, _: &mut Handler__Context<'a, '_>) -> bool {
        self.pop();
        return true;
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn StartArray(&mut self, _: &mut Handler__Context<'a, '_>) -> bool {
        self.push();
        return true;
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn EndArray(&mut self, _: &mut Handler__Context<'a, '_>) -> bool {
        self.pop();
        return true;
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    /// BUG-32 (BENC-B6): a stored key view borrows the input buffer, so it cannot outlive it:
    ///
    /// ```compile_fail,E0597
    /// use libtransmission::benc::benc::{parse, BasicHandler, ParserStack};
    /// let mut handler = BasicHandler::<4>::new();
    /// {
    ///     let buf = b"d1:ai1ee".to_vec();
    ///     let mut stack = ParserStack::<4>::new();
    ///     let _ = parse(&buf, &mut stack, &mut handler);
    /// }
    /// let _key = handler.key(1);
    /// ```
    pub fn key(&self, i: usize) -> Option<&'a [u8]> {
        return self.keys_[i];
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn depth(&self) -> usize {
        return self.depth_;
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn currentKey(&self) -> Option<&'a [u8]> {
        return self.key(self.depth());
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub const ArrayKey: Option<&'static [u8]> = None;
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub(crate) fn path(&self) -> Vec<u8> {
        let mut ret: Vec<u8> = Vec::new();
        {
            let mut i: usize = 0;
            while i <= self.depth() {
                ret.push(b'[');
                ret.extend_from_slice(self.key(i).unwrap_or(&[]));
                ret.push(b']');
                i = i.wrapping_add(1);
            }
        }
        return ret;
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub(crate) fn pathStartsWith<Args: BasicHandler__Args>(&self, args: Args) -> bool {
        let mut i: u32 = 1;
        return (self.depth() >= Args::SIZE)
            && args.matches_all(&mut || {
                let k = self.key(i as usize);
                i = i.wrapping_add(1);
                k
            });
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub(crate) fn pathIs<Args: BasicHandler__Args>(&self, args: Args) -> bool {
        let mut i: u32 = 1;
        return (self.depth() == Args::SIZE)
            && args.matches_all(&mut || {
                let k = self.key(i as usize);
                i = i.wrapping_add(1);
                k
            });
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    fn push(&mut self) {
        self.depth_ = self.depth_.wrapping_add(1);
        self.keys_[self.depth_] = None;
    }
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    fn pop(&mut self) {
        self.depth_ = self.depth_.wrapping_sub(1);
    }
}
#[derive(Clone, Copy, Debug)]
pub struct BasicHandler<'a, const MaxDepth: usize> {
    depth_: usize,
    keys_: [Option<&'a [u8]>; MaxDepth],
}
impl<'a, const MaxDepth: usize> BasicHandler<'a, MaxDepth> {
    pub fn new() -> Self {
        Self { depth_: 0, keys_: [None; MaxDepth] }
    }
}
impl<'a, const MaxDepth: usize> Default for BasicHandler<'a, MaxDepth> {
    fn default() -> Self {
        Self::new()
    }
}
impl<'a, const MaxDepth: usize> Handler<'a> for BasicHandler<'a, MaxDepth> {
    fn Int64(&mut self, a: i64, context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel> {
        Cancel::check(BasicHandler::<'a, MaxDepth>::Int64(self, a, context))
    }
    fn String(&mut self, a: &[u8], context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel> {
        Cancel::check(BasicHandler::<'a, MaxDepth>::String(self, a, context))
    }
    fn StartDict(&mut self, context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel> {
        Cancel::check(BasicHandler::<'a, MaxDepth>::StartDict(self, context))
    }
    fn Key(&mut self, a: &'a [u8], context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel> {
        Cancel::check(BasicHandler::<'a, MaxDepth>::Key(self, a, context))
    }
    fn EndDict(&mut self, context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel> {
        Cancel::check(BasicHandler::<'a, MaxDepth>::EndDict(self, context))
    }
    fn StartArray(&mut self, context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel> {
        Cancel::check(BasicHandler::<'a, MaxDepth>::StartArray(self, context))
    }
    fn EndArray(&mut self, context: &mut Handler__Context<'a, '_>) -> Result<(), Cancel> {
        Cancel::check(BasicHandler::<'a, MaxDepth>::EndArray(self, context))
    }
}
pub trait BasicHandler__Arg {
    fn matches(&self, key: Option<&[u8]>) -> bool;
}
impl BasicHandler__Arg for &[u8] {
    fn matches(&self, key: Option<&[u8]>) -> bool {
        key == Some(*self)
    }
}
impl<const K: usize> BasicHandler__Arg for &[u8; K] {
    fn matches(&self, key: Option<&[u8]>) -> bool {
        key == Some(&self[..])
    }
}
impl BasicHandler__Arg for Option<&[u8]> {
    fn matches(&self, key: Option<&[u8]>) -> bool {
        key == *self
    }
}
pub trait BasicHandler__Args {
    const SIZE: usize;
    fn matches_all<'a>(&self, next_key: &mut dyn FnMut() -> Option<&'a [u8]>) -> bool;
}
macro_rules! BasicHandler__tuple_args {
    ($($T:ident $i:tt),*) => {
        impl<$($T: BasicHandler__Arg),*> BasicHandler__Args for ($($T,)*) {
            const SIZE: usize = 0usize $(+ { let _ = $i; 1usize })*;
            fn matches_all<'a>(&self, next_key: &mut dyn FnMut() -> Option<&'a [u8]>) -> bool {
                true $( && self.$i.matches(next_key()) )*
            }
        }
    };
}
BasicHandler__tuple_args!();
BasicHandler__tuple_args!(A0 0);
BasicHandler__tuple_args!(A0 0, A1 1);
BasicHandler__tuple_args!(A0 0, A1 1, A2 2);
BasicHandler__tuple_args!(A0 0, A1 1, A2 2, A3 3);
BasicHandler__tuple_args!(A0 0, A1 1, A2 2, A3 3, A4 4);
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct ParserStack__ParentType(pub u8);
impl ParserStack__ParentType {
    pub const Array: ParserStack__ParentType = ParserStack__ParentType(0);
    pub const Dict: ParserStack__ParentType = ParserStack__ParentType(ParserStack__ParentType::Array.0 + 1);
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ParserStack__Node {
    pub parent_type: ParserStack__ParentType,
    pub n_children_walked: usize,
}
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn clear(&mut self) {
        self.depth = 0;
    }
}
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn empty(&self) -> bool {
        return self.depth == 0;
    }
}
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn tokenWalked(&mut self) {
        self.stack[self.depth].n_children_walked = self.stack[self.depth].n_children_walked.wrapping_add(1);
    }
}
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn current(&mut self) -> &mut ParserStack__Node {
        return &mut self.stack[self.depth];
    }
}
// [upstream-bug: UB-benc-001]
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn current__2(&self) -> &ParserStack__Node {
        return &self.stack[self.depth];
    }
}
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn expectingDictKey(&self) -> bool {
        return self.depth > 0
            && self.stack[self.depth].parent_type == ParserStack__ParentType::Dict
            && (self.stack[self.depth].n_children_walked % 2) == 0;
    }
}
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn pop(&mut self) -> Result<ParserStack__ParentType, BencErrorKind> {
        if self.depth == 0 {
            return Err(BencErrorKind::PopEmpty);
        }
        if self.stack[self.depth].parent_type == ParserStack__ParentType::Dict && ((self.stack[self.depth].n_children_walked % 2) != 0) {
            return Err(BencErrorKind::PrematureEndOfDict);
        }
        let ret = self.stack[self.depth].parent_type;
        self.depth -= 1;
        Ok(ret)
    }
    pub fn push(&mut self, parent_type: ParserStack__ParentType) -> Result<(), BencErrorKind> {
        if self.depth + 1 >= self.stack.len() {
            return Err(BencErrorKind::TooDeep);
        }
        self.depth += 1;
        *self.current() = ParserStack__Node { parent_type, n_children_walked: 0 };
        Ok(())
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ParserStack<const MaxDepth: usize> {
    pub stack: [ParserStack__Node; MaxDepth],
    pub depth: usize,
}
impl<const MaxDepth: usize> ParserStack<MaxDepth> {
    pub fn new() -> Self {
        Self::default()
    }
}
impl<const MaxDepth: usize> Default for ParserStack<MaxDepth> {
    fn default() -> Self {
        Self {
            stack: [ParserStack__Node { parent_type: ParserStack__ParentType::Array, n_children_walked: 0 }; MaxDepth],
            depth: 0,
        }
    }
}
/// What went wrong; `Display` is the message the old parser put in the caller's `tr_error`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BencErrorKind {
    /// Nothing to parse (or no complete top-level value).
    Empty,
    /// The input ended inside a container.
    Truncated,
    BadInt,
    BadString,
    BadText,
    PopEmpty,
    PrematureEndOfDict,
    TooDeep,
    /// A handler callback returned `Err(Cancel)`; the handler may have set its own `tr_error`.
    Cancelled,
}
impl BencErrorKind {
    /// The `tr_error` code of the old parser (note `TooDeep`: E2BIG in the `tr_error`, EILSEQ in errno).
    pub fn code(self) -> i32 {
        match self {
            BencErrorKind::TooDeep => libc::E2BIG,
            BencErrorKind::Cancelled => libc::ECANCELED,
            _ => libc::EILSEQ,
        }
    }
    /// The errno the old parser left behind on failure.
    pub fn errno(self) -> i32 {
        match self {
            BencErrorKind::Cancelled => libc::ECANCELED,
            _ => libc::EILSEQ,
        }
    }
}
impl fmt::Display for BencErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            BencErrorKind::Empty => "no bencoded data to parse",
            BencErrorKind::Truncated => "premature end-of-data reached",
            BencErrorKind::BadInt => "Malformed benc? Unable to parse integer",
            BencErrorKind::BadString => "Malformed benc? Unable to parse string",
            BencErrorKind::BadText => "Malformed benc? invalid bencoded text",
            BencErrorKind::PopEmpty => "Cannot pop empty stack",
            BencErrorKind::PrematureEndOfDict => "Premature end-of-dict found. Malformed benc?",
            BencErrorKind::TooDeep => "Max stack depth reached; unable to continue parsing",
            BencErrorKind::Cancelled => "parsing cancelled by the handler",
        })
    }
}
/// A parse failure and the input offset where the parser stopped (what the old `setme_end` held).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BencError {
    pub kind: BencErrorKind,
    pub offset: usize,
}
impl BencError {
    pub fn errno(&self) -> i32 {
        self.kind.errno()
    }
}
impl fmt::Display for BencError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.kind.fmt(f)
    }
}
impl std::error::Error for BencError {}

/// Parses `input` into `handler`'s callbacks; `Ok` is the offset just past the top-level value.
pub fn parse<'a, const MaxDepth: usize, H: Handler<'a> + ?Sized>(
    input: &'a [u8],
    stack: &mut ParserStack<MaxDepth>,
    handler: &mut H,
) -> Result<usize, BencError> {
    parse_with_error(input, stack, handler, &mut tr_error::new())
}

/// `parse`, plus: on failure other than `Cancelled`, `error` gets the old code and message, and errno is set.
/// The handler callbacks see `error` through their context (a cancelling handler sets its own).
pub fn parse_with_error<'a, const MaxDepth: usize, H: Handler<'a> + ?Sized>(
    input: &'a [u8],
    stack: &mut ParserStack<MaxDepth>,
    handler: &mut H,
    error: &mut tr_error,
) -> Result<usize, BencError> {
    let result = parse_tokens(input, stack, handler, error);
    if let Err(e) = &result {
        if e.kind != BencErrorKind::Cancelled {
            error.set(e.kind.code(), e.kind.to_string().into_bytes());
        }
        set_errno(e.errno());
    }
    result
}

fn parse_tokens<'a, const MaxDepth: usize, H: Handler<'a> + ?Sized>(
    input: &'a [u8],
    stack: &mut ParserStack<MaxDepth>,
    handler: &mut H,
    error: &mut tr_error,
) -> Result<usize, BencError> {
    stack.clear();
    let mut rest: &'a [u8] = input;
    let mut context = Handler__Context::new(input, error);
    loop {
        let front = input.len() - rest.len();
        if rest.is_empty() {
            let kind = if stack.depth > 0 { BencErrorKind::Truncated } else { BencErrorKind::Empty };
            return Err(BencError { kind, offset: front });
        }
        if let Err(kind) = parse_token(input, &mut rest, stack, handler, &mut context) {
            // a failure with input exhausted inside a container reports the truncation instead (as the old loop did)
            if stack.depth > 0 && rest.is_empty() {
                return Err(BencError { kind: BencErrorKind::Truncated, offset: input.len() });
            }
            return Err(BencError { kind, offset: input.len() - rest.len() });
        }
        if stack.depth == 0 {
            break;
        }
    }
    let offset = input.len() - rest.len();
    if stack.depth != 0 {
        return Err(BencError { kind: BencErrorKind::Truncated, offset });
    }
    if stack.stack[0].n_children_walked == 0 {
        return Err(BencError { kind: BencErrorKind::Empty, offset });
    }
    Ok(offset)
}

/// One token of the input (`rest` is not empty); advances `rest` past what it consumed.
fn parse_token<'a, const MaxDepth: usize, H: Handler<'a> + ?Sized>(
    input: &'a [u8],
    rest: &mut &'a [u8],
    stack: &mut ParserStack<MaxDepth>,
    handler: &mut H,
    context: &mut Handler__Context<'a, '_>,
) -> Result<(), BencErrorKind> {
    let front = input.len() - rest.len();
    let cancelled = |r: Result<(), Cancel>| r.map_err(|Cancel| BencErrorKind::Cancelled);
    match rest[0] {
        b'i' => {
            let value = r#impl::ParseInt(rest).ok_or(BencErrorKind::BadInt)?;
            context.setTokenSpan(front, (input.len() - rest.len()) - front);
            cancelled(handler.Int64(value, context))?;
            stack.tokenWalked();
        }
        b'l' | b'd' => {
            let is_list = rest[0] == b'l';
            stack.push(if is_list { ParserStack__ParentType::Array } else { ParserStack__ParentType::Dict })?;
            context.setTokenSpan(front, 1);
            cancelled(if is_list { handler.StartArray(context) } else { handler.StartDict(context) })?;
            *rest = &rest[1..];
        }
        b'e' => {
            *rest = &rest[1..];
            let parent_type = stack.pop()?;
            stack.tokenWalked();
            context.setTokenSpan(front, 1);
            cancelled(if parent_type == ParserStack__ParentType::Array { handler.EndArray(context) } else { handler.EndDict(context) })?;
        }
        b'0'..=b'9' => {
            let sv = r#impl::ParseString(rest).ok_or(BencErrorKind::BadString)?;
            context.setTokenSpan(front, (input.len() - rest.len()) - front);
            cancelled(if stack.expectingDictKey() { handler.Key(sv, context) } else { handler.String(sv, context) })?;
            stack.tokenWalked();
        }
        _ => return Err(BencErrorKind::BadText),
    }
    Ok(())
}
}
