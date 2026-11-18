use crate::*;
//@ rewritten-from: libtransmission/serializer.h
//@ rewritten-from: libtransmission/serializer.cc
// RW-06: serializer rewrite. The 1:1 translation (every `//|` line) is retrievable at commit 7e1271f2.
//
// `Convert` is the one conversion trait (`load`/`save`); the built-in scalars, enums and containers implement it, and
// `Converters::add` keeps the public run-time registry of custom converters, which is consulted first. `Field`/`load`/
// `save` describe a struct as a tuple of fields (`FieldsTuple`, one recursive macro).
use crate::log::*;
use crate::net::*;
use crate::open_files::*;
use crate::peer_io::*;
use crate::quark::*;
use crate::shim::small::*;
use crate::shim::*;
use crate::transmission::*;
use crate::utils::*;
use crate::variant::*;
use std::any::{Any, TypeId};
use std::collections::{BTreeSet, LinkedList, VecDeque};

// ---
// the conversion trait

/// `tr_variant` <-> `Self`. The defaults are the "no serializer registered" error branch: a type opts in with an empty
/// `impl Convert for T {}` when it is converted only through a converter added with `Converters::add`.
pub trait Convert: Sized + 'static {
    fn load(_src: &tr_variant) -> Option<Self> {
        // [deviation: serializer.003]
        beprint!("ERROR: No deserializer registered for type '{}'\n", std::any::type_name::<Self>());
        None
    }
    fn save(&self) -> tr_variant {
        // [deviation: serializer.002]
        beprint!("ERROR: No serializer registered for type '{}'\n", std::any::type_name::<Self>());
        tr_variant::new()
    }
}

// ---
// the run-time registry of converters

pub type Converters__Deserialize<T> = Option<fn(&tr_variant, &mut T) -> bool>;
pub type Converters__Serialize<T> = Option<fn(&T) -> tr_variant>;

struct Converters__ConverterStorage<T> {
    deserialize: Converters__Deserialize<T>,
    serialize: Converters__Serialize<T>,
}
// a derived Clone/Copy would require T: Clone/Copy; the fields are function pointers
impl<T> Clone for Converters__ConverterStorage<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Converters__ConverterStorage<T> {}

// [deviation: serializer.014] the storage is read and written under the map's lock (SER-B9): a read copies the two
// function pointers out, so a converter runs with the lock released; `Converters::add` writes through the lock.
static Converters__converter_storage_map: TypeMap<Box<dyn Any + Send>> = TypeMap::new();
fn Converters__converter_storage_with<T: 'static, R>(f: impl FnOnce(&mut Converters__ConverterStorage<T>) -> R) -> R {
    Converters__converter_storage_map.with::<T, R>(
        || Box::new(Converters__ConverterStorage::<T> { deserialize: None, serialize: None }),
        |slot| f(slot.downcast_mut::<Converters__ConverterStorage<T>>().unwrap()),
    )
}
fn Converters__converter_storage<T: 'static>() -> Converters__ConverterStorage<T> {
    Converters__converter_storage_with::<T, _>(|s| *s)
}

pub struct Converters;
impl Converters {
    pub fn serialize<T: Convert>(src: &T) -> tr_variant {
        match Converters__converter_storage::<T>().serialize {
            Some(custom) => custom(src),
            None => src.save(),
        }
    }

    pub fn deserialize<T: Convert>(src: &tr_variant, ptgt: &mut T) -> bool {
        if let Some(custom) = Converters__converter_storage::<T>().deserialize {
            return custom(src, ptgt);
        }
        match T::load(src) {
            Some(val) => {
                *ptgt = val;
                true
            }
            None => false,
        }
    }

    /// Registers a new tr_variant<->T converter; it replaces the previous one of T.
    pub fn add<T: 'static>(deserialize: Converters__Deserialize<T>, serialize: Converters__Serialize<T>) {
        Converters__converter_storage_with::<T, _>(|s| *s = Converters__ConverterStorage { deserialize, serialize });
    }

    /// The built-in converters are the `Convert` impls below and need no registration; kept for the callers that
    /// still call it at startup (compat: utils.rs).
    pub fn ensure_default_converters() {} // [deviation: serializer.021]
}

pub fn to_value<T: Default + Convert>(var: &tr_variant) -> Option<T> {
    let mut ret: T = Default::default();
    Converters::deserialize::<T>(var, &mut ret).then_some(ret)
}

pub fn to_variant<T: Convert>(val: &T) -> tr_variant {
    Converters::serialize::<T>(val)
}

// ---
// fields: describe a struct as a tuple of `Field`s

/// A pointer-to-member stand-in: a marker type naming the owner struct and one of its fields.
pub trait Field__MemberPtr {
    type Owner: 'static;
    type T: Convert;
    fn member(owner: &Self::Owner) -> &Self::T;
    fn member_mut(owner: &mut Self::Owner) -> &mut Self::T;
}

/// A field can only be loaded into, or saved from, the owner type its marker names (BUG-33, SER-B8). A different
/// type is rejected at compile time:
///
/// ```compile_fail
/// use libtransmission::quark::tr_quark;
/// use libtransmission::serializer::{Field, Field__MemberPtr};
/// use libtransmission::variant::tr_variant__Map;
/// struct A { x: i64 }
/// struct AX;
/// impl Field__MemberPtr for AX {
///     type Owner = A;
///     type T = i64;
///     fn member(o: &A) -> &i64 { &o.x }
///     fn member_mut(o: &mut A) -> &mut i64 { &mut o.x }
/// }
/// fn f(map: &tr_variant__Map) {
///     let mut wrong: u8 = 0;
///     let field: Field<AX> = Field::new(7 as tr_quark);
///     field.load(&mut wrong, map);
/// }
/// ```
///
/// The same call with the right owner compiles:
///
/// ```
/// use libtransmission::quark::tr_quark;
/// use libtransmission::serializer::{Field, Field__MemberPtr};
/// use libtransmission::variant::tr_variant__Map;
/// struct A { x: i64 }
/// struct AX;
/// impl Field__MemberPtr for AX {
///     type Owner = A;
///     type T = i64;
///     fn member(o: &A) -> &i64 { &o.x }
///     fn member_mut(o: &mut A) -> &mut i64 { &mut o.x }
/// }
/// fn f(map: &tr_variant__Map) {
///     let mut right = A { x: 0 };
///     let field: Field<AX> = Field::new(7 as tr_quark);
///     field.load(&mut right, map);
/// }
/// ```
#[repr(C)]
#[derive(Clone)]
pub struct Field<MemberPtr, Key = tr_quark> {
    pub key: Key,
    pub _phantom: std::marker::PhantomData<MemberPtr>,
}

impl<MemberPtr: Field__MemberPtr, Key> Field<MemberPtr, Key> {
    pub fn new(key_in: Key) -> Self {
        Self { key: key_in, _phantom: std::marker::PhantomData }
    }
}

impl<MemberPtr: Field__MemberPtr, Key: Clone + Into<tr_quark>> Field<MemberPtr, Key> {
    /// A key missing from `map` leaves the field as it is.
    pub fn load(&self, owner: &mut MemberPtr::Owner, map: &tr_variant__Map) {
        // [deviation: serializer.020] the owner is typed (`&mut MemberPtr::Owner`), so the dropped static_assert(is_base_of) is a compile-time type check and the pointer cast is gone (BUG-33, SER-B8)
        if let Some(val) = map.get(self.key.clone().into()) {
            let _ = Converters::deserialize(val, MemberPtr::member_mut(owner));
        }
    }

    pub fn save(&self, owner: &MemberPtr::Owner, map: &mut tr_variant__Map) {
        map.try_emplace(self.key.clone().into(), Converters::serialize(MemberPtr::member(owner)));
    }
}

/// One field of an `Owner`; a tuple of them is a `FieldsTuple`.
pub trait Field__Item<T> {
    fn load(&self, tgt: &mut T, map: &tr_variant__Map);
    fn save(&self, src: &T, map: &mut tr_variant__Map);
}
impl<MemberPtr: Field__MemberPtr, Key: Clone + Into<tr_quark>> Field__Item<MemberPtr::Owner> for Field<MemberPtr, Key> {
    fn load(&self, tgt: &mut MemberPtr::Owner, map: &tr_variant__Map) {
        Field::<MemberPtr, Key>::load(self, tgt, map)
    }
    fn save(&self, src: &MemberPtr::Owner, map: &mut tr_variant__Map) {
        Field::<MemberPtr, Key>::save(self, src, map)
    }
}

pub trait FieldsTuple<T> {
    const SIZE: usize;
    fn apply_load(&self, tgt: &mut T, map: &tr_variant__Map);
    fn apply_save(&self, src: &T, map: &mut tr_variant__Map);
}

// One impl per tuple length, 0..=64 fields (`tr_session::Settings` has 61): the macro emits the impl for the fields
// seen so far, then recurses with one more.
// [deviation: serializer.012]
macro_rules! fields_tuple {
    (@impl [$($F:ident $i:tt)*]) => {
        impl<T, $($F: Field__Item<T>),*> FieldsTuple<T> for ($($F,)*) {
            const SIZE: usize = <[&str]>::len(&[$(stringify!($F)),*]);
            fn apply_load(&self, _tgt: &mut T, _map: &tr_variant__Map) { $( self.$i.load(_tgt, _map); )* }
            fn apply_save(&self, _src: &T, _map: &mut tr_variant__Map) { $( self.$i.save(_src, _map); )* }
        }
    };
    ([$($F:ident $i:tt)*]) => { fields_tuple!(@impl [$($F $i)*]); };
    ([$($F:ident $i:tt)*] $N:ident $ni:tt $($rest:ident $ri:tt)*) => {
        fields_tuple!(@impl [$($F $i)*]);
        fields_tuple!([$($F $i)* $N $ni] $($rest $ri)*);
    };
}
fields_tuple!([]
    F0 0 F1 1 F2 2 F3 3 F4 4 F5 5 F6 6 F7 7 F8 8 F9 9 F10 10 F11 11 F12 12 F13 13 F14 14 F15 15
    F16 16 F17 17 F18 18 F19 19 F20 20 F21 21 F22 22 F23 23 F24 24 F25 25 F26 26 F27 27 F28 28 F29 29 F30 30 F31 31
    F32 32 F33 33 F34 34 F35 35 F36 36 F37 37 F38 38 F39 39 F40 40 F41 41 F42 42 F43 43 F44 44 F45 45 F46 46 F47 47
    F48 48 F49 49 F50 50 F51 51 F52 52 F53 53 F54 54 F55 55 F56 56 F57 57 F58 58 F59 59 F60 60 F61 61 F62 62 F63 63);

/// Loads the fields from a variant map into `tgt`. Keys missing from the map are ignored (the fields keep their
/// values); if `src` is not a map this is a no-op.
pub fn load<T, Fields: FieldsTuple<T>>(tgt: &mut T, fields: &Fields, src: &tr_variant) {
    if let Some(map) = src.get_if__2::<tr_variant__Map>() {
        fields.apply_load(tgt, map);
    }
}

/// Saves an object's fields to a variant map.
pub fn save<T, Fields: FieldsTuple<T>>(src: &T, fields: &Fields) -> tr_variant__Map {
    let mut map = tr_variant__Map::new__2(Fields::SIZE);
    fields.apply_save(src, &mut map);
    map
}

// ---
// containers: every element goes through `Converters`, so a custom converter of the element type applies

fn load_list<T: Convert + Default>(src: &tr_variant) -> Option<Vec<T>> {
    src.get_if__2::<tr_variant__Vector>()?
        .iter()
        .map(|elem| {
            let mut value = T::default();
            Converters::deserialize(elem, &mut value).then_some(value)
        })
        .collect()
}

fn save_list<'a, T: Convert>(items: impl ExactSizeIterator<Item = &'a T>) -> tr_variant {
    let mut ret: tr_variant__Vector = Vec::with_capacity(items.len());
    ret.extend(items.map(Converters::serialize));
    tr_variant::new__2(ret)
}

/// `Some(b)` when `A` and `B` are the same type (the converters of `Vec<u8>` and `Vec<tr_preferred_transport>`
/// are chosen inside the generic `Vec<T>` impl).
fn same_type<A: 'static, B: 'static>(a: A) -> Option<B> {
    (Box::new(a) as Box<dyn Any>).downcast::<B>().ok().map(|b| *b)
}
fn as_type<A: 'static, B: 'static>(a: &A) -> Option<&B> {
    (a as &dyn Any).downcast_ref::<B>()
}

// Stable Rust has no specialization, so the two special `Vec` element types are picked by `TypeId` at run time.
impl<T: Convert + Default> Convert for Vec<T> {
    fn load(src: &tr_variant) -> Option<Self> {
        if TypeId::of::<T>() == TypeId::of::<u8>() {
            return same_type(load_string(src)?);
        }
        if TypeId::of::<T>() == TypeId::of::<tr_preferred_transport>() {
            return same_type(load_preferred_transports(src)?);
        }
        load_list(src)
    }
    fn save(&self) -> tr_variant {
        if let Some(s) = as_type::<Self, Vec<u8>>(self) {
            return tr_variant::new__2(s.clone());
        }
        if let Some(t) = as_type::<Self, Vec<tr_preferred_transport>>(self) {
            return save_preferred_transports(t);
        }
        save_list(self.iter())
    }
}
impl<T: Convert + Default> Convert for VecDeque<T> {
    fn load(src: &tr_variant) -> Option<Self> {
        Some(load_list(src)?.into())
    }
    fn save(&self) -> tr_variant {
        save_list(self.iter())
    }
}
impl<T: Convert + Default> Convert for LinkedList<T> {
    fn load(src: &tr_variant) -> Option<Self> {
        Some(load_list::<T>(src)?.into_iter().collect())
    }
    fn save(&self) -> tr_variant {
        save_list(self.iter())
    }
}
impl<T: Convert + Default + Ord> Convert for BTreeSet<T> {
    fn load(src: &tr_variant) -> Option<Self> {
        Some(load_list::<T>(src)?.into_iter().collect())
    }
    fn save(&self) -> tr_variant {
        save_list(self.iter())
    }
}
impl<T: Convert + Default, const N: usize> Convert for [T; N] {
    fn load(src: &tr_variant) -> Option<Self> {
        // an array size mismatch is a failure, found before any element is converted
        if src.get_if__2::<tr_variant__Vector>()?.len() != N {
            return None;
        }
        load_list(src)?.try_into().ok()
    }
    fn save(&self) -> tr_variant {
        save_list(self.iter())
    }
}
impl<T: Convert + Default> Convert for Option<T> {
    fn load(src: &tr_variant) -> Option<Self> {
        if src.value_if__2::<shim::nullptr_t>().is_some() {
            return Some(None);
        }
        to_value::<T>(src).map(Some)
    }
    fn save(&self) -> tr_variant {
        match self {
            Some(val) => Converters::serialize(val),
            None => tr_variant::new__2(shim::nullptr_t),
        }
    }
}

// ---
// scalars

macro_rules! convert_plain {
    ($($t:ty),*) => { $(impl Convert for $t {
        fn load(src: &tr_variant) -> Option<Self> { src.value_if__2::<$t>() }
        fn save(&self) -> tr_variant { tr_variant::new__2(*self) }
    })* };
}
convert_plain!(bool, f64, i64);

// An integer from settings.json or RPC `session-set` is range checked: out of range (or negative for an unsigned
// type) fails and the old value is kept.
// [deviation: serializer.013] BUG-19 (SER-B10): upstream narrows it with a cast
fn load_int<T: TryFrom<i64>>(src: &tr_variant) -> Option<T> {
    T::try_from(src.value_if__2::<i64>()?).ok()
}

impl Convert for usize {
    fn load(src: &tr_variant) -> Option<Self> {
        load_int(src)
    }
    fn save(&self) -> tr_variant {
        tr_variant::new__2(*self as u64)
    }
}
impl Convert for u64 {
    fn load(src: &tr_variant) -> Option<Self> {
        load_int(src)
    }
    fn save(&self) -> tr_variant {
        tr_variant::new__2(*self)
    }
}

// u8 has no converter: it is converted only through `Converters::add`.
impl Convert for u8 {}

// tr_mode_t (u16): an octal string or an integer
impl Convert for u16 {
    fn load(src: &tr_variant) -> Option<Self> {
        if let Some(mode) = src.value_if__2::<&[u8]>().and_then(|text| tr_num_parse::<u32>(text, None, 8)) {
            return u16::try_from(mode).ok();
        }
        load_int(src)
    }
    fn save(&self) -> tr_variant {
        // [deviation: serializer.004]
        tr_variant::new__2(fmt_alt_octal(*self, 3).into_bytes())
    }
}

impl Convert for milliseconds {
    fn load(src: &tr_variant) -> Option<Self> {
        src.value_if__2::<i64>().map(milliseconds)
    }
    fn save(&self) -> tr_variant {
        tr_variant::new__2(self.count())
    }
}

impl Convert for tr_port {
    fn load(src: &tr_variant) -> Option<Self> {
        load_int::<u16>(src).map(tr_port::from_host)
    }
    fn save(&self) -> tr_variant {
        tr_variant::new__2(self.host() as i64)
    }
}

impl Convert for tr_diffserv_t {
    fn load(src: &tr_variant) -> Option<Self> {
        if let Some(name) = src.value_if__2::<&[u8]>() {
            return tr_diffserv_t::from_string(name);
        }
        load_int::<i32>(src).map(tr_diffserv_t::new__2)
    }
    fn save(&self) -> tr_variant {
        tr_variant::new__2(self.toString())
    }
}

fn load_string(src: &tr_variant) -> Option<Vec<u8>> {
    src.value_if__2::<&[u8]>().map(<[u8]>::to_vec)
}

// ---
// enums stored as a name (case and surrounding whitespace ignored) or as their integer value

/// An enum of the keyed tables below: its integer value is the one a table lookup by number compares.
trait Tabled: Copy + PartialEq {
    fn code(self) -> i64;
}
macro_rules! tabled {
    ($($t:ty),*) => { $(impl Tabled for $t { fn code(self) -> i64 { self.0 as i64 } })* };
}
tabled!(tr_encryption_mode, tr_log_level, tr_open_files__Preallocation, tr_verify_added_mode, tr_preferred_transport);

/// The enum a name or an integer of `src` stands for in `keys`.
fn table_lookup<E: Tabled>(keys: &[(&[u8], E)], src: &tr_variant) -> Option<E> {
    if let Some(text) = src.value_if__2::<&[u8]>() {
        let needle = tr_strlower(tr_strv_strip(text));
        return keys.iter().find(|(name, _)| *name == &needle[..]).map(|&(_, e)| e);
    }
    let code = src.value_if__2::<i64>()?;
    keys.iter().find(|(_, e)| e.code() == code).map(|&(_, e)| e)
}

/// The first name of `val` in `keys`.
fn table_name<E: Tabled>(keys: &[(&'static [u8], E)], val: E) -> Option<&'static [u8]> {
    keys.iter().find(|(_, e)| *e == val).map(|&(name, _)| name)
}

const EncryptionKeys: [(&[u8], tr_encryption_mode); 3] = [
    (sv!("required"), TR_ENCRYPTION_REQUIRED),
    (sv!("preferred"), TR_ENCRYPTION_PREFERRED),
    (sv!("allowed"), TR_CLEAR_PREFERRED),
];
impl Convert for tr_encryption_mode {
    fn load(src: &tr_variant) -> Option<Self> {
        table_lookup(&EncryptionKeys, src)
    }
    fn save(&self) -> tr_variant {
        match table_name(&EncryptionKeys, *self) {
            Some(name) => tr_variant::unmanaged_string(name),
            None => tr_variant::new__2(self.0 as i64),
        }
    }
}

const LogKeys: [(&[u8], tr_log_level); 7] = [
    (sv!("critical"), TR_LOG_CRITICAL),
    (sv!("debug"), TR_LOG_DEBUG),
    (sv!("error"), TR_LOG_ERROR),
    (sv!("info"), TR_LOG_INFO),
    (sv!("off"), TR_LOG_OFF),
    (sv!("trace"), TR_LOG_TRACE),
    (sv!("warn"), TR_LOG_WARN),
];
// [deviation: serializer.012]
impl Convert for tr_log_level {
    fn load(src: &tr_variant) -> Option<Self> {
        table_lookup(&LogKeys, src)
    }
    fn save(&self) -> tr_variant {
        tr_variant::new__2(self.0 as i64)
    }
}

const PreallocationKeys: [(&[u8], tr_open_files__Preallocation); 5] = [
    (sv!("off"), tr_open_files__Preallocation::None),
    (sv!("none"), tr_open_files__Preallocation::None),
    (sv!("fast"), tr_open_files__Preallocation::Sparse),
    (sv!("sparse"), tr_open_files__Preallocation::Sparse),
    (sv!("full"), tr_open_files__Preallocation::Full),
];
// An out-of-range integer matches no key: a preallocation code is at most 255 and no key has it (SER-B10).
impl Convert for tr_open_files__Preallocation {
    fn load(src: &tr_variant) -> Option<Self> {
        table_lookup(&PreallocationKeys, src)
    }
    fn save(&self) -> tr_variant {
        tr_variant::new__2(self.0 as i64)
    }
}

const VerifyModeKeys: [(&[u8], tr_verify_added_mode); 2] = [(sv!("fast"), TR_VERIFY_ADDED_FAST), (sv!("full"), TR_VERIFY_ADDED_FULL)];
impl Convert for tr_verify_added_mode {
    fn load(src: &tr_variant) -> Option<Self> {
        table_lookup(&VerifyModeKeys, src)
    }
    fn save(&self) -> tr_variant {
        match table_name(&VerifyModeKeys, *self) {
            Some(name) => tr_variant::new__2(name),
            None => tr_variant::new__2(self.0 as i64),
        }
    }
}

// One transport; a list of them is `Vec<tr_preferred_transport>`, converted by `Vec<T>` above.
const PreferredTransportKeys: [(&[u8], tr_preferred_transport); 2] = [(sv!("utp"), TR_PREFER_UTP), (sv!("tcp"), TR_PREFER_TCP)];
impl Convert for tr_preferred_transport {}
// a transport assigned to a tr_variant is its integer value (the implicit enum -> int64_t conversion of C++)
impl From<tr_preferred_transport> for Val {
    fn from(v: tr_preferred_transport) -> Val {
        Val::Int(v.0 as i64)
    }
}

// [deviation: serializer.005]
fn load_preferred_transports(src: &tr_variant) -> Option<Vec<tr_preferred_transport>> {
    if let Some(list) = src.get_if__2::<tr_variant__Vector>() {
        // [deviation: serializer.006]
        let mut tmp: UnorderedSet<tr_preferred_transport> = UnorderedSet::new();
        // [deviation: serializer.007]
        tmp.reserve(TR_NUM_PREFERRED_TRANSPORT.0 as usize);
        // C++ reads min(len, max_size()) entries and max_size() is above 2, so the 3rd entry is always read and fails (bad or repeated)
        // [deviation: serializer.008]
        for item in list.iter() {
            let value = table_lookup(&PreferredTransportKeys, item)?;
            if !tmp.insert(value) {
                return None;
            }
        }
        // [deviation: serializer.009]
        return Some(tmp.iter().copied().collect());
    }
    // [deviation: serializer.010]
    Some(vec![table_lookup(&PreferredTransportKeys, src)?; 1])
}

// [deviation: serializer.011]
fn save_preferred_transports(val: &[tr_preferred_transport]) -> tr_variant {
    let mut ret: tr_variant__Vector = Vec::with_capacity(val.len());
    for &ele in val {
        ret.push(match table_name(&PreferredTransportKeys, ele) {
            Some(name) => tr_variant::new__2(name),
            None => tr_variant::new__2(ele),
        });
    }
    tr_variant::new__2(ret)
}

#[cfg(test)]
mod b51_gl_tests {
    use super::*;

    // GL `transports` (B51): C++ small::max_size_unordered_set::max_size() is above 2, so a list of three
    // entries always fails on the third (repeated or bad) and the target keeps its old value.
    #[test]
    fn b51_gl_three_entry_transport_list_fails_and_keeps_old_value() {
        let list = |names: &[&str]| {
            tr_variant::new__2(names.iter().map(|n| tr_variant::new__2(n.as_bytes().to_vec())).collect::<Vec<_>>())
        };
        let old = vec![TR_PREFER_UTP, TR_PREFER_TCP];
        let mut tgt = old.clone();
        assert!(!Converters::deserialize(&list(&["tcp", "utp", "tcp"]), &mut tgt));
        assert_eq!(tgt, old);
        let mut ok = old.clone();
        assert!(Converters::deserialize(&list(&["tcp", "utp"]), &mut ok));
        assert_eq!(ok, vec![TR_PREFER_TCP, TR_PREFER_UTP]);
    }

    // DEV serializer.021: built-in converters work with no tr_lib_init call (the GL driver calls it first).
    #[test]
    fn b51_gl_builtin_converters_work_before_lib_init() {
        let mut tgt: Vec<tr_preferred_transport> = Vec::new();
        assert!(Converters::deserialize(&tr_variant::new__2(b"tcp".to_vec()), &mut tgt));
        assert_eq!(tgt, vec![TR_PREFER_TCP]);
    }
}
