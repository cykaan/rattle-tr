#![allow(unused)]

use crate::de::{
    Deserialize, DeserializeSeed, Deserializer, EnumAccess, Error, Expected, MapAccess, SeqAccess,
    Unexpected, VariantAccess, Visitor, Accept, NoRaw,
};
use crate::lib::*;
#[cfg(any(feature = "std", feature = "alloc"))]
use crate::private::Content;
pub trait AnyAccept<'de>: Sized {
    type Value;
    fn accept_expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result;
    fn accept(self, call: Call<'_, 'de>) -> Result<Self::Value, Halt>;
}
#[allow(missing_docs)]
pub enum Call<'a, 'de> {
    Bool(bool), I8(i8), I16(i16), I32(i32), I64(i64), I128(&'a i128),
    U8(u8), U16(u16), U32(u32), U64(u64), U128(&'a u128),
    F32(f32), F64(f64), Char(char),
    Str(&'a str), BorrowedStr(&'de str),
    #[cfg(any(feature = "std", feature = "alloc"))]
    String(String),
    Bytes(&'a [u8]), BorrowedBytes(&'de [u8]),
    #[cfg(any(feature = "std", feature = "alloc"))]
    ByteBuf(Vec<u8>),
    None, Unit,
    Some(&'a mut (dyn AnyDeserializer<'de> + 'a)),
    Newtype(&'a mut (dyn AnyDeserializer<'de> + 'a)),
    Untagged(&'a mut (dyn AnyDeserializer<'de> + 'a)),
    Seq(&'a mut (dyn AnySeq<'de> + 'a)),
    Map(&'a mut (dyn AnyMap<'de> + 'a)),
    Enum(&'a mut (dyn AnyEnum<'de> + 'a)),
}
#[allow(missing_docs)]
#[derive(Clone, Copy)]
pub enum Ask {
    Any, Bool, I8, I16, I32, I64, I128, U8, U16, U32, U64, U128, F32, F64, Char, Str, String, Bytes,
    ByteBuf, Option, Unit, UnitStruct(&'static str), Newtype(&'static str), Seq, Tuple(usize),
    TupleStruct(&'static str, usize), Map, Struct(&'static str, &'static [&'static str]),
    Enum(&'static str, &'static [&'static str]), Identifier, Ignored,
}
#[allow(missing_docs)]
pub trait AnyVisitor<'de> {
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result;
    fn visit(&mut self, call: Call<'_, 'de>) -> Result<(), Halt>;
}
#[allow(missing_docs)]
pub trait AnySeed<'de> {
    fn seed(&mut self, from: &mut dyn AnyDeserializer<'de>) -> Result<(), Halt>;
}
#[allow(missing_docs)]
pub trait AnyDeserializer<'de> {
    fn ask(&mut self, ask: Ask, visitor: &mut dyn AnyVisitor<'de>) -> Result<(), Halt>;
    #[cfg(any(feature = "std", feature = "alloc"))]
    fn content(&mut self, visitor: &mut dyn AnyVisitor<'de>) -> Result<Content<'de>, Halt>;
    fn is_human_readable(&self) -> bool;
}
#[allow(missing_docs)]
pub trait AnySeq<'de> {
    fn next(&mut self, seed: Item<'_, 'de>) -> Result<Option<Plain<'de>>, Halt>;
    fn size_hint(&self) -> Option<usize>;
}
#[allow(missing_docs)]
pub trait AnyMap<'de> {
    fn key(&mut self, seed: Item<'_, 'de>) -> Result<Option<Plain<'de>>, Halt>;
    fn value(&mut self, seed: Item<'_, 'de>) -> Result<Plain<'de>, Halt>;
    fn entry(&mut self, key: Item<'_, 'de>, value: Item<'_, 'de>) -> Result<Option<(Plain<'de>, Plain<'de>)>, Halt>;
    fn size_hint(&self) -> Option<usize>;
}
#[allow(missing_docs)]
pub trait AnyEnum<'de> {
    fn variant(&mut self, seed: Item<'_, 'de>) -> Result<Plain<'de>, Halt>;
    fn unit(&mut self) -> Result<(), Halt>;
    fn newtype(&mut self, seed: Item<'_, 'de>) -> Result<Plain<'de>, Halt>;
    fn tuple(&mut self, len: usize, visitor: &mut dyn AnyVisitor<'de>) -> Result<(), Halt>;
    fn structure(&mut self, fields: &'static [&'static str], visitor: &mut dyn AnyVisitor<'de>) -> Result<(), Halt>;
}
#[allow(missing_docs)]
#[derive(Clone, Copy)]
pub enum Kind {
    Other,
    Bool,
    I8,
    I16,
    I32,
    I64,
    Isize,
    U8,
    U16,
    U32,
    U64,
    Usize,
    F32,
    F64,
    Char,
    #[cfg(any(feature = "std", feature = "alloc"))]
    String,
    BorrowedStr,
}
#[allow(missing_docs)]
pub enum Plain<'de> {
    Kept,
    Bool(bool),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    Isize(isize),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    Usize(usize),
    F32(f32),
    F64(f64),
    Char(char),
    #[cfg(any(feature = "std", feature = "alloc"))]
    String(String),
    BorrowedStr(&'de str),
}
#[allow(missing_docs)]
pub enum Item<'a, 'de> {
    Plain(Kind),
    Other(&'a mut (dyn AnySeed<'de> + 'a)),
}



impl Kind {
    fn deserialize<'de, D: Deserializer<'de>>(self, from: D) -> Result<Plain<'de>, D::Error> { loop {} }
}
#[cfg(any(feature = "std", feature = "alloc"))]
type Text = String;
#[cfg(any(feature = "std", feature = "alloc"))]
fn text_of<T: Display>(it: &T) -> Text { loop {} }
#[cfg(not(any(feature = "std", feature = "alloc")))]
#[derive(Clone, Copy)]
struct Text;
#[cfg(not(any(feature = "std", feature = "alloc")))]
fn text_of<T: Display>(_: &T) -> Text { loop {} }
#[cfg(not(any(feature = "std", feature = "alloc")))]
impl Text { fn as_str(&self) -> &str { loop {} } }
#[cfg(not(any(feature = "std", feature = "alloc")))]
impl Display for Text {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result { loop {} }
}
#[cfg(any(feature = "std", feature = "alloc"))]
pub struct Halt(Box<Halted>);
#[cfg(not(any(feature = "std", feature = "alloc")))]
pub struct Halt(Halted);
struct Halted {
    text: Text,
    why: Why,
}
enum Why {
    Kept,
    Custom,
    Type(Met, Text),
    Value(Met, Text),
    Length(usize, Text),
    Variant(Text, &'static [&'static str]),
    Field(Text, &'static [&'static str]),
    Missing(&'static str),
    Duplicate(&'static str),
}
enum Met {
    Str(Text),
    #[cfg(any(feature = "std", feature = "alloc"))]
    Bytes(Vec<u8>),
    Other(Text),
    Plain(Unexpected<'static>),
}

impl Met {
    #[inline]
    fn new(it: Unexpected) -> Self { loop {} }
    fn get(&self) -> Unexpected<'_> { loop {} }
}

impl Display for Halt {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result { loop {} }
}
impl Debug for Halt {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result { loop {} }
}
impl crate::de::StdError for Halt {}
struct DefaultText(Text);
impl Display for DefaultText {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result { loop {} }
}
impl Debug for DefaultText {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result { loop {} }
}
impl crate::de::StdError for DefaultText {}
impl Error for DefaultText {
    fn custom<T: Display>(message: T) -> Self { loop {} }
}

fn halt(it: Halted) -> Halt { loop {} }
impl Error for Halt {
    fn custom<T: Display>(message: T) -> Self { loop {} }
    fn invalid_type(met: Unexpected, expected: &dyn Expected) -> Self { loop {} }
    fn invalid_value(met: Unexpected, expected: &dyn Expected) -> Self { loop {} }
    fn invalid_length(len: usize, expected: &dyn Expected) -> Self { loop {} }
    fn unknown_variant(variant: &str, expected: &'static [&'static str]) -> Self { loop {} }
    fn unknown_field(field: &str, expected: &'static [&'static str]) -> Self { loop {} }
    fn missing_field(field: &'static str) -> Self { loop {} }
    fn duplicate_field(field: &'static str) -> Self { loop {} }
}

impl Halt {
    #[cold]
    fn settle<E: Error>(self, kept: Option<E>) -> E { loop {} }
}

#[inline]
fn keep<T, E: Error>(result: Result<T, E>, kept: &mut Option<E>) -> Result<T, Halt> { loop {} }
#[cold]
fn fail<E: Error>(error: E, kept: &mut Option<E>) -> Halt { loop {} }
#[cold]
fn missed() -> Halt { loop {} }

struct Held<T, E> { it: Option<T>, kept: Option<E> }
impl<T, E> Held<T, E> {
    #[inline]
    fn new(it: T) -> Self { loop {} }
    #[inline]
    fn take(&mut self) -> Result<T, Halt> { loop {} }
}
struct Made<T, V> { it: Option<T>, value: Option<V> }
impl<T, V> Made<T, V> {
    #[inline]
    fn new(it: T) -> Self { loop {} }
}

impl<'de, T: DeserializeSeed<'de>> Made<T, T::Value> {
    #[inline]
    fn item(&mut self) -> Item<'_, 'de> { loop {} }
    #[inline]
    fn finish(self, plain: Plain<'de>) -> Result<T::Value, Halt> { loop {} }
}
impl<'de, V: AnyAccept<'de>> AnyVisitor<'de> for Made<V, V::Value> {
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { loop {} }
    fn visit(&mut self, call: Call<'_, 'de>) -> Result<(), Halt> { loop {} }
}
impl<'de, T: DeserializeSeed<'de>> AnySeed<'de> for Made<T, T::Value> {
    fn seed(&mut self, from: &mut dyn AnyDeserializer<'de>) -> Result<(), Halt> { loop {} }
}



struct HeldEnum<'de, A: EnumAccess<'de>> { data: Option<A>, rest: Option<A::Variant>, kept: Option<A::Error> }
impl<'de, A: EnumAccess<'de>> HeldEnum<'de, A> {
    fn rest(&mut self) -> Result<A::Variant, Halt> { loop {} }
}


#[allow(missing_docs)]
pub struct Into<T>(T);
pub(super) struct From<T>(pub(super) T);
pub(super) fn seed_of<'de, T: crate::de::AnyGrab<'de>, D: Deserializer<'de>>(seed: T, from: D) -> Result<T::Value, D::Error> { loop {} }
pub trait IntoAny<'de> {
    type Value;
    fn into_expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result;
    fn into_visit(self, call: Call<'_, 'de>) -> Result<Self::Value, Halt>;
}
impl<'a, 'de> IntoAny<'de> for &'a mut (dyn AnyVisitor<'de> + 'a) {
    type Value = ();
    fn into_expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { loop {} }
    fn into_visit(self, call: Call<'_, 'de>) -> Result<(), Halt> { loop {} }
}
pub struct ForContent<T>(T);
#[cfg(any(feature = "std", feature = "alloc"))]
impl<'a, 'de> IntoAny<'de> for ForContent<&'a mut (dyn AnyVisitor<'de> + 'a)> {
    type Value = Content<'de>;
    fn into_expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { loop {} }
    fn into_visit(self, call: Call<'_, 'de>) -> Result<Content<'de>, Halt> { loop {} }
}
impl<'de, V: IntoAny<'de>> AnyAccept<'de> for Into<V> {
    type Value = V::Value;
    fn accept_expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { loop {} }
    fn accept(self, call: Call<'_, 'de>) -> Result<V::Value, Halt> { loop {} }
}
pub(super) fn keep_of<T, E: Error>(result: Result<T, Halt>) -> Result<T, E> { loop {} }

macro_rules! asked {
    ($($method:ident($($argument:ident: $ty:ty),*) $ask:expr;)*) => {$(
        #[inline]
        fn $method<V: Accept<'de, NoRaw<Halt>>>(self, $($argument: $ty,)* visitor: V) -> Result<V::Value, Halt> { loop {} }
    )*};
}





pub struct Host<V>(pub V);

macro_rules! plain {
    ($($(#[$attribute:meta])* $method:ident $call:ident $ty:ty;)*) => {
        impl<'de, V: Visitor<'de>> AnyAccept<'de> for V {
            type Value = V::Value;
            fn accept_expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { loop {} }
            #[inline]
            fn accept(self, call: Call<'_, 'de>) -> Result<V::Value, Halt> { loop {} }
        }

    };
}
plain! {
    visit_bool Bool bool;
    visit_i8 I8 i8;
    visit_i16 I16 i16;
    visit_i32 I32 i32;
    visit_i64 I64 i64;
    visit_u8 U8 u8;
    visit_u16 U16 u16;
    visit_u32 U32 u32;
    visit_u64 U64 u64;
    visit_f32 F32 f32;
    visit_f64 F64 f64;
    visit_char Char char;
    visit_str Str &str;
    visit_borrowed_str BorrowedStr &'de str;
    #[cfg(any(feature = "std", feature = "alloc"))]
    visit_string String String;
    visit_bytes Bytes &[u8];
    visit_borrowed_bytes BorrowedBytes &'de [u8];
    #[cfg(any(feature = "std", feature = "alloc"))]
    visit_byte_buf ByteBuf Vec<u8>;
}
