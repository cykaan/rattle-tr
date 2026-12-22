//! The one place where serde's deserialize cycles are cut.
//!
//! Each of them goes through a method with a `V: Visitor` of its own, in `Deserializer` or
//! `VariantAccess`. Those take a `V: Accept` instead, and `Accept` has no generic method. Every `Visitor`
//! is `Accept`, so code that implements or derives `Deserialize` is unchanged. A `Deserializer` starts
//! such a method with `let visitor = Host(visitor);`, which is a `Visitor` again.

use crate::de::{
    Deserialize, DeserializeSeed, Deserializer, EnumAccess, Error, Expected, MapAccess, SeqAccess,
    Unexpected, VariantAccess, Visitor, Accept, NoRaw,
};
use crate::lib::*;
#[cfg(any(feature = "std", feature = "alloc"))]
use crate::private::Content;

/// Something that takes a deserialized value. Implement `Visitor` instead, which gives this.
pub trait AnyAccept<'de>: Sized {
    /// What it makes.
    type Value;
    /// Says what it expects.
    fn accept_expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result;
    /// Takes the value.
    fn accept(self, call: Call<'_, 'de>) -> Result<Self::Value, Halt>;
}

/// A `Visitor`'s method, with its arguments.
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

/// A `Deserializer`'s method, with its arguments other than the visitor.
#[allow(missing_docs)]
#[derive(Clone, Copy)]
pub enum Ask {
    Any, Bool, I8, I16, I32, I64, I128, U8, U16, U32, U64, U128, F32, F64, Char, Str, String, Bytes,
    ByteBuf, Option, Unit, UnitStruct(&'static str), Newtype(&'static str), Seq, Tuple(usize),
    TupleStruct(&'static str, usize), Map, Struct(&'static str, &'static [&'static str]),
    Enum(&'static str, &'static [&'static str]), Identifier, Ignored,
}

/// A visitor with its types hidden. It keeps what it makes.
#[allow(missing_docs)]
pub trait AnyVisitor<'de> {
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result;
    fn visit(&mut self, call: Call<'_, 'de>) -> Result<(), Halt>;
}
/// A seed with its types hidden. It keeps what it makes.
#[allow(missing_docs)]
pub trait AnySeed<'de> {
    fn seed(&mut self, from: &mut dyn AnyDeserializer<'de>) -> Result<(), Halt>;
}
/// A deserializer with its types hidden.
#[allow(missing_docs)]
pub trait AnyDeserializer<'de> {
    fn ask(&mut self, ask: Ask, visitor: &mut dyn AnyVisitor<'de>) -> Result<(), Halt>;
    #[cfg(any(feature = "std", feature = "alloc"))]
    fn content(&mut self, visitor: &mut dyn AnyVisitor<'de>) -> Result<Content<'de>, Halt>;
    fn is_human_readable(&self) -> bool;
}
/// A `SeqAccess` with its types hidden.
#[allow(missing_docs)]
pub trait AnySeq<'de> {
    fn next(&mut self, seed: Item<'_, 'de>) -> Result<Option<Plain<'de>>, Halt>;
    fn size_hint(&self) -> Option<usize>;
}
/// A `MapAccess` with its types hidden.
#[allow(missing_docs)]
pub trait AnyMap<'de> {
    fn key(&mut self, seed: Item<'_, 'de>) -> Result<Option<Plain<'de>>, Halt>;
    fn value(&mut self, seed: Item<'_, 'de>) -> Result<Plain<'de>, Halt>;
    fn entry(&mut self, key: Item<'_, 'de>, value: Item<'_, 'de>) -> Result<Option<(Plain<'de>, Plain<'de>)>, Halt>;
    fn size_hint(&self) -> Option<usize>;
}
/// An `EnumAccess`, and then its `VariantAccess`, with their types hidden.
#[allow(missing_docs)]
pub trait AnyEnum<'de> {
    fn variant(&mut self, seed: Item<'_, 'de>) -> Result<Plain<'de>, Halt>;
    fn unit(&mut self) -> Result<(), Halt>;
    fn newtype(&mut self, seed: Item<'_, 'de>) -> Result<Plain<'de>, Halt>;
    fn tuple(&mut self, len: usize, visitor: &mut dyn AnyVisitor<'de>) -> Result<(), Halt>;
    fn structure(&mut self, fields: &'static [&'static str], visitor: &mut dyn AnyVisitor<'de>) -> Result<(), Halt>;
}

// ---- plain values

/// Which plain value a seed makes, if it does nothing but deserialize that type.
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

/// A plain value. It crosses a `dyn` by itself, which saves three calls.
#[allow(missing_docs)]
pub enum Plain<'de> {
    /// The seed keeps what it made.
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

/// A seed, as a hidden deserializer takes it.
#[allow(missing_docs)]
pub enum Item<'a, 'de> {
    Plain(Kind),
    Other(&'a mut (dyn AnySeed<'de> + 'a)),
}

impl<'a, 'de> DeserializeSeed<'de> for Item<'a, 'de> {
    type Value = Plain<'de>;
    #[inline]
    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<Plain<'de>, D::Error> {
        let seed = match self {
            Item::Plain(kind) => return kind.deserialize(from),
            Item::Other(seed) => seed,
        };
        let mut from = Held::<D, D::Error>::new(from);
        match seed.seed(&mut from) {
            Ok(()) => Ok(Plain::Kept),
            Err(halt) => Err(halt.settle(from.kept)),
        }
    }
    #[inline]
    fn __kind(&self) -> Kind {
        match self {
            Item::Plain(kind) => *kind,
            Item::Other(_) => Kind::Other,
        }
    }
    #[inline]
    fn __from_plain(self, plain: Plain<'de>) -> Option<Plain<'de>> {
        Some(plain)
    }
}

impl Kind {
    fn deserialize<'de, D: Deserializer<'de>>(self, from: D) -> Result<Plain<'de>, D::Error> {
        match self {
            Kind::Other => Ok(Plain::Kept),
            Kind::Bool => <bool>::deserialize(from).map(Plain::Bool),
            Kind::I8 => <i8>::deserialize(from).map(Plain::I8),
            Kind::I16 => <i16>::deserialize(from).map(Plain::I16),
            Kind::I32 => <i32>::deserialize(from).map(Plain::I32),
            Kind::I64 => <i64>::deserialize(from).map(Plain::I64),
            Kind::Isize => <isize>::deserialize(from).map(Plain::Isize),
            Kind::U8 => <u8>::deserialize(from).map(Plain::U8),
            Kind::U16 => <u16>::deserialize(from).map(Plain::U16),
            Kind::U32 => <u32>::deserialize(from).map(Plain::U32),
            Kind::U64 => <u64>::deserialize(from).map(Plain::U64),
            Kind::Usize => <usize>::deserialize(from).map(Plain::Usize),
            Kind::F32 => <f32>::deserialize(from).map(Plain::F32),
            Kind::F64 => <f64>::deserialize(from).map(Plain::F64),
            Kind::Char => <char>::deserialize(from).map(Plain::Char),
            #[cfg(any(feature = "std", feature = "alloc"))]
            Kind::String => <String>::deserialize(from).map(Plain::String),
            Kind::BorrowedStr => <&'de str>::deserialize(from).map(Plain::BorrowedStr),
        }
    }
}

// ---- errors

/// The text of an error. With no allocator there is none, only which error it is.
#[cfg(any(feature = "std", feature = "alloc"))]
type Text = String;
#[cfg(any(feature = "std", feature = "alloc"))]
fn text_of<T: Display>(it: &T) -> Text { it.to_string() }
/// The text of an error. With no allocator there is none, only which error it is.
#[cfg(not(any(feature = "std", feature = "alloc")))]
#[derive(Clone, Copy)]
struct Text;
#[cfg(not(any(feature = "std", feature = "alloc")))]
fn text_of<T: Display>(_: &T) -> Text { Text }
#[cfg(not(any(feature = "std", feature = "alloc")))]
impl Text { fn as_str(&self) -> &str { "something else" } }
#[cfg(not(any(feature = "std", feature = "alloc")))]
impl Display for Text {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result { formatter.write_str("deserialization failed") }
}

/// Says that deserializing failed, and why.
#[cfg(any(feature = "std", feature = "alloc"))]
pub struct Halt(Box<Halted>);
/// Says that deserializing failed, and why.
#[cfg(not(any(feature = "std", feature = "alloc")))]
pub struct Halt(Halted);
/// Boxed, since each result that may hold one is moved many times.
struct Halted {
    text: Text,
    why: Why,
}
enum Why {
    /// The one who made the error keeps it.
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
    fn new(it: Unexpected) -> Self {
        Met::Plain(match it {
            Unexpected::Str(it) => return Met::Str(text_of(&it)),
            #[cfg(any(feature = "std", feature = "alloc"))]
            Unexpected::Bytes(it) => return Met::Bytes(it.to_owned()),
            #[cfg(not(any(feature = "std", feature = "alloc")))]
            Unexpected::Bytes(_) => return Met::Plain(Unexpected::Other("bytes")),
            Unexpected::Other(it) => return Met::Other(text_of(&it)),
            Unexpected::Bool(it) => Unexpected::Bool(it),
            Unexpected::Unsigned(it) => Unexpected::Unsigned(it),
            Unexpected::Signed(it) => Unexpected::Signed(it),
            Unexpected::Float(it) => Unexpected::Float(it),
            Unexpected::Char(it) => Unexpected::Char(it),
            Unexpected::Unit => Unexpected::Unit,
            Unexpected::Option => Unexpected::Option,
            Unexpected::NewtypeStruct => Unexpected::NewtypeStruct,
            Unexpected::Seq => Unexpected::Seq,
            Unexpected::Map => Unexpected::Map,
            Unexpected::Enum => Unexpected::Enum,
            Unexpected::UnitVariant => Unexpected::UnitVariant,
            Unexpected::NewtypeVariant => Unexpected::NewtypeVariant,
            Unexpected::TupleVariant => Unexpected::TupleVariant,
            Unexpected::StructVariant => Unexpected::StructVariant,
        })
    }
    fn get(&self) -> Unexpected<'_> {
        match self {
            Met::Str(it) => Unexpected::Str(it.as_str()),
            #[cfg(any(feature = "std", feature = "alloc"))]
            Met::Bytes(it) => Unexpected::Bytes(it),
            Met::Other(it) => Unexpected::Other(it.as_str()),
            Met::Plain(it) => *it,
        }
    }
}

impl Display for Halt {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result { Display::fmt(&self.0.text, formatter) }
}
impl Debug for Halt {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result { Display::fmt(&self.0.text, formatter) }
}
impl crate::de::StdError for Halt {}

/// The text that `Error`'s default methods give.
struct DefaultText(Text);
impl Display for DefaultText {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result { Display::fmt(&self.0, formatter) }
}
impl Debug for DefaultText {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result { Display::fmt(&self.0, formatter) }
}
impl crate::de::StdError for DefaultText {}
impl Error for DefaultText {
    fn custom<T: Display>(message: T) -> Self { DefaultText(text_of(&message)) }
}

fn halt(it: Halted) -> Halt {
    #[cfg(any(feature = "std", feature = "alloc"))]
    return Halt(Box::new(it));
    #[cfg(not(any(feature = "std", feature = "alloc")))]
    Halt(it)
}
impl Error for Halt {
    fn custom<T: Display>(message: T) -> Self { halt(Halted { text: text_of(&message), why: Why::Custom }) }
    fn invalid_type(met: Unexpected, expected: &dyn Expected) -> Self {
        halt(Halted { text: DefaultText::invalid_type(met, expected).0, why: Why::Type(Met::new(met), text_of(&expected)) })
    }
    fn invalid_value(met: Unexpected, expected: &dyn Expected) -> Self {
        halt(Halted { text: DefaultText::invalid_value(met, expected).0, why: Why::Value(Met::new(met), text_of(&expected)) })
    }
    fn invalid_length(len: usize, expected: &dyn Expected) -> Self {
        halt(Halted { text: DefaultText::invalid_length(len, expected).0, why: Why::Length(len, text_of(&expected)) })
    }
    fn unknown_variant(variant: &str, expected: &'static [&'static str]) -> Self {
        halt(Halted { text: DefaultText::unknown_variant(variant, expected).0, why: Why::Variant(text_of(&variant), expected) })
    }
    fn unknown_field(field: &str, expected: &'static [&'static str]) -> Self {
        halt(Halted { text: DefaultText::unknown_field(field, expected).0, why: Why::Field(text_of(&field), expected) })
    }
    fn missing_field(field: &'static str) -> Self {
        halt(Halted { text: DefaultText::missing_field(field).0, why: Why::Missing(field) })
    }
    fn duplicate_field(field: &'static str) -> Self {
        halt(Halted { text: DefaultText::duplicate_field(field).0, why: Why::Duplicate(field) })
    }
}

impl Halt {
    /// It is `kept` if that is what this stands for, and otherwise made anew.
    #[cold]
    fn settle<E: Error>(self, kept: Option<E>) -> E {
        #[cfg(any(feature = "std", feature = "alloc"))]
        let Halted { text, why } = *self.0;
        #[cfg(not(any(feature = "std", feature = "alloc")))]
        let Halted { text, why } = self.0;
        match (why, kept) {
            (Why::Kept, Some(error)) => error,
            (Why::Kept | Why::Custom, _) => E::custom(text),
            (Why::Type(met, expected), _) => E::invalid_type(met.get(), &expected.as_str()),
            (Why::Value(met, expected), _) => E::invalid_value(met.get(), &expected.as_str()),
            (Why::Length(len, expected), _) => E::invalid_length(len, &expected.as_str()),
            (Why::Variant(it, expected), _) => E::unknown_variant(it.as_str(), expected),
            (Why::Field(it, expected), _) => E::unknown_field(it.as_str(), expected),
            (Why::Missing(it), _) => E::missing_field(it),
            (Why::Duplicate(it), _) => E::duplicate_field(it),
        }
    }
}

#[inline]
fn keep<T, E: Error>(result: Result<T, E>, kept: &mut Option<E>) -> Result<T, Halt> {
    match result {
        Ok(it) => Ok(it),
        Err(error) => Err(fail(error, kept)),
    }
}
#[cold]
fn fail<E: Error>(error: E, kept: &mut Option<E>) -> Halt {
    let text = text_of(&error);
    *kept = Some(error);
    halt(Halted { text, why: Why::Kept })
}
#[cold]
fn missed() -> Halt { Halt::custom("a value was deserialized out of order") }

// ---- hiding types: each holds one, and the last error of its own type

struct Held<T, E> { it: Option<T>, kept: Option<E> }
impl<T, E> Held<T, E> {
    #[inline]
    fn new(it: T) -> Self { Held { it: Some(it), kept: None } }
    #[inline]
    fn take(&mut self) -> Result<T, Halt> { self.it.take().ok_or_else(missed) }
}
struct Made<T, V> { it: Option<T>, value: Option<V> }
impl<T, V> Made<T, V> {
    #[inline]
    fn new(it: T) -> Self { Made { it: Some(it), value: None } }
}

impl<'de, T: DeserializeSeed<'de>> Made<T, T::Value> {
    #[inline]
    fn item(&mut self) -> Item<'_, 'de> {
        // A match, since Rattle has no pointer to a function that needs a bound with a lifetime.
        let kind = match &self.it {
            Some(it) => it.__kind(),
            None => Kind::Other,
        };
        match kind {
            Kind::Other => Item::Other(self),
            kind => Item::Plain(kind),
        }
    }
    #[inline]
    fn finish(self, plain: Plain<'de>) -> Result<T::Value, Halt> {
        match (plain, self.it) {
            (Plain::Kept, _) => self.value.ok_or_else(missed),
            (plain, Some(it)) => it.__from_plain(plain).ok_or_else(missed),
            _ => Err(missed()),
        }
    }
}
impl<'de, V: AnyAccept<'de>> AnyVisitor<'de> for Made<V, V::Value> {
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match &self.it { Some(it) => it.accept_expecting(formatter), None => Ok(()) }
    }
    fn visit(&mut self, call: Call<'_, 'de>) -> Result<(), Halt> {
        self.value = Some(self.it.take().ok_or_else(missed)?.accept(call)?);
        Ok(())
    }
}
impl<'de, T: DeserializeSeed<'de>> AnySeed<'de> for Made<T, T::Value> {
    fn seed(&mut self, from: &mut dyn AnyDeserializer<'de>) -> Result<(), Halt> {
        self.value = Some(self.it.take().ok_or_else(missed)?.deserialize(From(from))?);
        Ok(())
    }
}
impl<'de, D: Deserializer<'de>> AnyDeserializer<'de> for Held<D, D::Error> {
    fn ask(&mut self, ask: Ask, v: &mut dyn AnyVisitor<'de>) -> Result<(), Halt> {
        let (it, v) = (self.take()?, Into(v));
        let result = match ask {
            Ask::Any => it.deserialize_any(v),
            Ask::Bool => it.deserialize_bool(v),
            Ask::I8 => it.deserialize_i8(v),
            Ask::I16 => it.deserialize_i16(v),
            Ask::I32 => it.deserialize_i32(v),
            Ask::I64 => it.deserialize_i64(v),
            Ask::I128 => it.deserialize_i128(v),
            Ask::U8 => it.deserialize_u8(v),
            Ask::U16 => it.deserialize_u16(v),
            Ask::U32 => it.deserialize_u32(v),
            Ask::U64 => it.deserialize_u64(v),
            Ask::U128 => it.deserialize_u128(v),
            Ask::F32 => it.deserialize_f32(v),
            Ask::F64 => it.deserialize_f64(v),
            Ask::Char => it.deserialize_char(v),
            Ask::Str => it.deserialize_str(v),
            Ask::String => it.deserialize_string(v),
            Ask::Bytes => it.deserialize_bytes(v),
            Ask::ByteBuf => it.deserialize_byte_buf(v),
            Ask::Option => it.deserialize_option(v),
            Ask::Unit => it.deserialize_unit(v),
            Ask::UnitStruct(name) => it.deserialize_unit_struct(name, v),
            Ask::Newtype(name) => it.deserialize_newtype_struct(name, v),
            Ask::Seq => it.deserialize_seq(v),
            Ask::Tuple(len) => it.deserialize_tuple(len, v),
            Ask::TupleStruct(name, len) => it.deserialize_tuple_struct(name, len, v),
            Ask::Map => it.deserialize_map(v),
            Ask::Struct(name, fields) => it.deserialize_struct(name, fields, v),
            Ask::Enum(name, variants) => it.deserialize_enum(name, variants, v),
            Ask::Identifier => it.deserialize_identifier(v),
            Ask::Ignored => it.deserialize_ignored_any(v),
        };
        keep(result, &mut self.kept)
    }
    #[cfg(any(feature = "std", feature = "alloc"))]
    fn content(&mut self, v: &mut dyn AnyVisitor<'de>) -> Result<Content<'de>, Halt> {
        let result = self.take()?.__deserialize_content_v1(Into(ForContent(v)));
        keep(result, &mut self.kept)
    }
    fn is_human_readable(&self) -> bool {
        match &self.it { Some(it) => it.is_human_readable(), None => true }
    }
}
impl<'de, A: SeqAccess<'de>> AnySeq<'de> for Held<A, A::Error> {
    fn next(&mut self, seed: Item<'_, 'de>) -> Result<Option<Plain<'de>>, Halt> {
        let Some(it) = &mut self.it else { return Err(missed()) };
        keep(it.next_element_seed(seed), &mut self.kept)
    }
    fn size_hint(&self) -> Option<usize> { self.it.as_ref()?.size_hint() }
}
impl<'de, A: MapAccess<'de>> AnyMap<'de> for Held<A, A::Error> {
    fn key(&mut self, seed: Item<'_, 'de>) -> Result<Option<Plain<'de>>, Halt> {
        let Some(it) = &mut self.it else { return Err(missed()) };
        keep(it.next_key_seed(seed), &mut self.kept)
    }
    fn value(&mut self, seed: Item<'_, 'de>) -> Result<Plain<'de>, Halt> {
        let Some(it) = &mut self.it else { return Err(missed()) };
        keep(it.next_value_seed(seed), &mut self.kept)
    }
    fn entry(&mut self, key: Item<'_, 'de>, value: Item<'_, 'de>) -> Result<Option<(Plain<'de>, Plain<'de>)>, Halt> {
        let Some(it) = &mut self.it else { return Err(missed()) };
        keep(it.next_entry_seed(key, value), &mut self.kept)
    }
    fn size_hint(&self) -> Option<usize> { self.it.as_ref()?.size_hint() }
}
struct HeldEnum<'de, A: EnumAccess<'de>> { data: Option<A>, rest: Option<A::Variant>, kept: Option<A::Error> }
impl<'de, A: EnumAccess<'de>> HeldEnum<'de, A> {
    fn rest(&mut self) -> Result<A::Variant, Halt> { self.rest.take().ok_or_else(missed) }
}
impl<'de, A: EnumAccess<'de>> AnyEnum<'de> for HeldEnum<'de, A> {
    fn variant(&mut self, seed: Item<'_, 'de>) -> Result<Plain<'de>, Halt> {
        let result = self.data.take().ok_or_else(missed)?.variant_seed(seed);
        let (value, rest) = keep(result, &mut self.kept)?;
        self.rest = Some(rest);
        Ok(value)
    }
    fn unit(&mut self) -> Result<(), Halt> {
        let result = self.rest()?.unit_variant();
        keep(result, &mut self.kept)
    }
    fn newtype(&mut self, seed: Item<'_, 'de>) -> Result<Plain<'de>, Halt> {
        let result = self.rest()?.newtype_variant_seed(seed);
        keep(result, &mut self.kept)
    }
    fn tuple(&mut self, len: usize, visitor: &mut dyn AnyVisitor<'de>) -> Result<(), Halt> {
        let result = self.rest()?.tuple_variant(len, Into(visitor));
        keep(result, &mut self.kept)
    }
    fn structure(&mut self, fields: &'static [&'static str], visitor: &mut dyn AnyVisitor<'de>) -> Result<(), Halt> {
        let result = self.rest()?.struct_variant(fields, Into(visitor));
        keep(result, &mut self.kept)
    }
}

// ---- using hidden types: `Into` takes a value, and `From` gives one

#[allow(missing_docs)]
pub struct Into<T>(T);
pub(super) struct From<T>(pub(super) T);
/// Hides the types of `from`, and gives its own error back.
pub(super) fn seed_of<'de, T: crate::de::AnyGrab<'de>, D: Deserializer<'de>>(seed: T, from: D) -> Result<T::Value, D::Error> {
    let mut from = Held::<D, D::Error>::new(from);
    match seed.grab_any(&mut from) {
        Ok(it) => Ok(it),
        Err(halt) => Err(halt.settle(from.kept)),
    }
}

/// A hidden visitor, and what `Into` of it makes.
pub trait IntoAny<'de> {
    type Value;
    fn into_expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result;
    fn into_visit(self, call: Call<'_, 'de>) -> Result<Self::Value, Halt>;
}
impl<'a, 'de> IntoAny<'de> for &'a mut (dyn AnyVisitor<'de> + 'a) {
    type Value = ();
    fn into_expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { self.expecting(formatter) }
    fn into_visit(self, call: Call<'_, 'de>) -> Result<(), Halt> { self.visit(call) }
}
pub struct ForContent<T>(T);
#[cfg(any(feature = "std", feature = "alloc"))]
impl<'a, 'de> IntoAny<'de> for ForContent<&'a mut (dyn AnyVisitor<'de> + 'a)> {
    type Value = Content<'de>;
    fn into_expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { self.0.expecting(formatter) }
    fn into_visit(self, call: Call<'_, 'de>) -> Result<Content<'de>, Halt> { self.0.visit(call)?; Ok(Content::Unit) }
}
impl<'de, V: IntoAny<'de>> AnyAccept<'de> for Into<V> {
    type Value = V::Value;
    fn accept_expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { self.0.into_expecting(formatter) }
    fn accept(self, call: Call<'_, 'de>) -> Result<V::Value, Halt> { self.0.into_visit(call) }
}
pub(super) fn keep_of<T, E: Error>(result: Result<T, Halt>) -> Result<T, E> {
    match result {
        Ok(it) => Ok(it),
        Err(halt) => Err(halt.settle(None)),
    }
}

macro_rules! asked {
    ($($method:ident($($argument:ident: $ty:ty),*) $ask:expr;)*) => {$(
        #[inline]
        fn $method<V: Accept<'de, NoRaw<Halt>>>(self, $($argument: $ty,)* visitor: V) -> Result<V::Value, Halt> {
            let mut made = Made::<V, V::Value>::new(visitor);
            self.0.ask($ask, &mut made)?;
            made.value.ok_or_else(missed)
        }
    )*};
}
impl<'a, 'de> Deserializer<'de> for From<&'a mut (dyn AnyDeserializer<'de> + 'a)> {
    type Error = Halt;
    type Raw = NoRaw<Halt>;
    asked! {
        deserialize_any() Ask::Any;
        deserialize_bool() Ask::Bool;
        deserialize_i8() Ask::I8;
        deserialize_i16() Ask::I16;
        deserialize_i32() Ask::I32;
        deserialize_i64() Ask::I64;
        deserialize_i128() Ask::I128;
        deserialize_u8() Ask::U8;
        deserialize_u16() Ask::U16;
        deserialize_u32() Ask::U32;
        deserialize_u64() Ask::U64;
        deserialize_u128() Ask::U128;
        deserialize_f32() Ask::F32;
        deserialize_f64() Ask::F64;
        deserialize_char() Ask::Char;
        deserialize_str() Ask::Str;
        deserialize_string() Ask::String;
        deserialize_bytes() Ask::Bytes;
        deserialize_byte_buf() Ask::ByteBuf;
        deserialize_option() Ask::Option;
        deserialize_unit() Ask::Unit;
        deserialize_unit_struct(name: &'static str) Ask::UnitStruct(name);
        deserialize_newtype_struct(name: &'static str) Ask::Newtype(name);
        deserialize_seq() Ask::Seq;
        deserialize_tuple(len: usize) Ask::Tuple(len);
        deserialize_tuple_struct(name: &'static str, len: usize) Ask::TupleStruct(name, len);
        deserialize_map() Ask::Map;
        deserialize_struct(name: &'static str, fields: &'static [&'static str]) Ask::Struct(name, fields);
        deserialize_enum(name: &'static str, variants: &'static [&'static str]) Ask::Enum(name, variants);
        deserialize_identifier() Ask::Identifier;
        deserialize_ignored_any() Ask::Ignored;
    }
    #[cfg(any(feature = "std", feature = "alloc"))]
    fn __deserialize_content_v1<V: Accept<'de, NoRaw<Halt>, Value = Content<'de>>>(self, visitor: V) -> Result<Content<'de>, Halt> {
        let mut made = Made::<V, V::Value>::new(visitor);
        let content = self.0.content(&mut made)?;
        Ok(made.value.unwrap_or(content))
    }
    fn is_human_readable(&self) -> bool { self.0.is_human_readable() }
}
impl<'a, 'de> SeqAccess<'de> for From<&'a mut (dyn AnySeq<'de> + 'a)> {
    type Error = Halt;
    #[inline]
    fn next_element_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, Halt> {
        let mut made = Made::<T, T::Value>::new(seed);
        match self.0.next(made.item())? {
            Some(plain) => made.finish(plain).map(Some),
            None => Ok(None),
        }
    }
    fn size_hint(&self) -> Option<usize> { self.0.size_hint() }
}
impl<'a, 'de> MapAccess<'de> for From<&'a mut (dyn AnyMap<'de> + 'a)> {
    type Error = Halt;
    #[inline]
    fn next_key_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, Halt> {
        let mut made = Made::<T, T::Value>::new(seed);
        match self.0.key(made.item())? {
            Some(plain) => made.finish(plain).map(Some),
            None => Ok(None),
        }
    }
    #[inline]
    fn next_value_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<T::Value, Halt> {
        let mut made = Made::<T, T::Value>::new(seed);
        let plain = self.0.value(made.item())?;
        made.finish(plain)
    }
    #[inline]
    fn next_entry_seed<K: DeserializeSeed<'de>, V: DeserializeSeed<'de>>(&mut self, key: K, value: V) -> Result<Option<(K::Value, V::Value)>, Halt> {
        let (mut key, mut value) = (Made::<K, K::Value>::new(key), Made::<V, V::Value>::new(value));
        match self.0.entry(key.item(), value.item())? {
            Some((first, second)) => Ok(Some((key.finish(first)?, value.finish(second)?))),
            None => Ok(None),
        }
    }
    fn size_hint(&self) -> Option<usize> { self.0.size_hint() }
}
impl<'a, 'de> EnumAccess<'de> for From<&'a mut (dyn AnyEnum<'de> + 'a)> {
    type Error = Halt;
    type Variant = Self;
    #[inline]
    fn variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<(T::Value, Self), Halt> {
        let mut made = Made::<T, T::Value>::new(seed);
        let plain = self.0.variant(made.item())?;
        Ok((made.finish(plain)?, self))
    }
}
impl<'a, 'de> VariantAccess<'de> for From<&'a mut (dyn AnyEnum<'de> + 'a)> {
    type Error = Halt;
    type Raw = NoRaw<Halt>;
    fn unit_variant(self) -> Result<(), Halt> { self.0.unit() }
    #[inline]
    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, Halt> {
        let mut made = Made::<T, T::Value>::new(seed);
        let plain = self.0.newtype(made.item())?;
        made.finish(plain)
    }
    fn tuple_variant<V: Accept<'de, NoRaw<Halt>>>(self, len: usize, visitor: V) -> Result<V::Value, Halt> {
        let mut made = Made::<V, V::Value>::new(visitor);
        self.0.tuple(len, &mut made)?;
        made.value.ok_or_else(missed)
    }
    fn struct_variant<V: Accept<'de, NoRaw<Halt>>>(self, fields: &'static [&'static str], visitor: V) -> Result<V::Value, Halt> {
        let mut made = Made::<V, V::Value>::new(visitor);
        self.0.structure(fields, &mut made)?;
        made.value.ok_or_else(missed)
    }
}

// ---- between `Visitor` and `AnyAccept`

/// Makes a `Visitor` of what a `Deserializer`'s method was given.
pub struct Host<V>(pub V);

macro_rules! plain {
    ($($(#[$attribute:meta])* $method:ident $call:ident $ty:ty;)*) => {
        impl<'de, V: Visitor<'de>> AnyAccept<'de> for V {
            type Value = V::Value;
            fn accept_expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { self.expecting(formatter) }
            #[inline]
            fn accept(self, call: Call<'_, 'de>) -> Result<V::Value, Halt> {
                match call {
                    $($(#[$attribute])* Call::$call(it) => self.$method(it),)*
                    Call::I128(it) => self.visit_i128(*it),
                    Call::U128(it) => self.visit_u128(*it),
                    Call::None => self.visit_none(),
                    Call::Unit => self.visit_unit(),
                    Call::Some(it) => self.visit_some(From(it)),
                    Call::Newtype(it) => self.visit_newtype_struct(From(it)),
                    Call::Untagged(it) => self.__private_visit_untagged_option(From(it)).map_err(|()| missed()),
                    Call::Seq(it) => self.visit_seq(From(it)),
                    Call::Map(it) => self.visit_map(From(it)),
                    Call::Enum(it) => self.visit_enum(From(it)),
                }
            }
        }
        impl<'de, V: AnyAccept<'de>> Visitor<'de> for Host<V> {
            type Value = V::Value;
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { self.0.accept_expecting(formatter) }
            $($(#[$attribute])* #[inline]
            fn $method<E: Error>(self, it: $ty) -> Result<V::Value, E> {
                self.0.accept(Call::$call(it)).map_err(|halt| halt.settle(None))
            })*
            #[inline]
            fn visit_i128<E: Error>(self, it: i128) -> Result<V::Value, E> { self.0.accept(Call::I128(&it)).map_err(|halt| halt.settle(None)) }
            #[inline]
            fn visit_u128<E: Error>(self, it: u128) -> Result<V::Value, E> { self.0.accept(Call::U128(&it)).map_err(|halt| halt.settle(None)) }
            #[inline]
            fn visit_none<E: Error>(self) -> Result<V::Value, E> { self.0.accept(Call::None).map_err(|halt| halt.settle(None)) }
            #[inline]
            fn visit_unit<E: Error>(self) -> Result<V::Value, E> { self.0.accept(Call::Unit).map_err(|halt| halt.settle(None)) }
            #[inline]
            fn visit_some<D: Deserializer<'de>>(self, it: D) -> Result<V::Value, D::Error> {
                let mut it = Held::<D, D::Error>::new(it);
                let result = self.0.accept(Call::Some(&mut it));
                result.map_err(|halt| halt.settle(it.kept))
            }
            #[inline]
            fn visit_newtype_struct<D: Deserializer<'de>>(self, it: D) -> Result<V::Value, D::Error> {
                let mut it = Held::<D, D::Error>::new(it);
                let result = self.0.accept(Call::Newtype(&mut it));
                result.map_err(|halt| halt.settle(it.kept))
            }
            #[inline]
            fn __private_visit_untagged_option<D: Deserializer<'de>>(self, it: D) -> Result<V::Value, ()> {
                self.0.accept(Call::Untagged(&mut Held::<D, D::Error>::new(it))).map_err(|_| ())
            }
            #[inline]
            fn visit_seq<A: SeqAccess<'de>>(self, it: A) -> Result<V::Value, A::Error> {
                let mut it = Held::<A, A::Error>::new(it);
                let result = self.0.accept(Call::Seq(&mut it));
                result.map_err(|halt| halt.settle(it.kept))
            }
            #[inline]
            fn visit_map<A: MapAccess<'de>>(self, it: A) -> Result<V::Value, A::Error> {
                let mut it = Held::<A, A::Error>::new(it);
                let result = self.0.accept(Call::Map(&mut it));
                result.map_err(|halt| halt.settle(it.kept))
            }
            #[inline]
            fn visit_enum<A: EnumAccess<'de>>(self, it: A) -> Result<V::Value, A::Error> {
                let mut it = HeldEnum { data: Some(it), rest: None, kept: None };
                let result = self.0.accept(Call::Enum(&mut it));
                result.map_err(|halt| halt.settle(it.kept))
            }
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
