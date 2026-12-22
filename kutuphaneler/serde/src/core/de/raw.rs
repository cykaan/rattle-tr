//! Deserializing with no `dyn`: a format that is one type without a lifetime of its own, as `Raw`. See `ser::Raw`.
//!
//! `Deserializer` takes a `V: Accept<'de, Self::Raw>`, and a `Raw` takes seeds as `T: Grab<'de, Self>`. Neither has a
//! generic method, so no cycle goes through them. `Source` and `Parts` make a `Deserializer`, a `SeqAccess` and so on of
//! a `&mut Raw` again. A format without a `Raw` says `type Raw = NoRaw<Self::Error>;`, and `let visitor = Host(visitor);`.

use crate::de::accept::{keep_of, IntoAny};
use crate::de::{
    AnyAccept, Call, DeserializeSeed, Deserializer, EnumAccess, Error, Halt, MapAccess, SeqAccess, VariantAccess, Visitor,
};
use crate::lib::*;
#[cfg(any(feature = "std", feature = "alloc"))]
use crate::private::Content;

/// Makes a `Deserializer` of a format.
pub struct Source<'a, R>(pub &'a mut R);
/// The same for the key of a map.
pub struct KeySource<'a, R>(pub &'a mut R);
/// The parts of a sequence, a map or an enum.
pub struct Parts<'a, 'de, R: Raw<'de>> {
    from: &'a mut R,
    state: R::State,
}

/// The parts of a sequence or a map, for a format that looks at what is left of them afterwards.
pub struct Lent<'a, 'de, R: Raw<'de>> {
    from: &'a mut R,
    state: &'a mut R::State,
}

/// A seed whose types are hidden from it. Implement `DeserializeSeed` instead, which gives this.
pub trait AnyGrab<'de>: Sized {
    /// What it makes.
    type Value;
    /// Makes it of any deserializer.
    fn grab_any(self, from: &mut dyn crate::de::AnyDeserializer<'de>) -> Result<Self::Value, Halt>;
}
impl<'de, T: DeserializeSeed<'de>> AnyGrab<'de> for T {
    type Value = T::Value;
    fn grab_any(self, from: &mut dyn crate::de::AnyDeserializer<'de>) -> Result<T::Value, Halt> { self.deserialize(crate::de::accept::From(from)) }
}
/// A seed that an `R` can fill. Implement `DeserializeSeed` instead, which gives this.
#[allow(missing_docs)]
pub trait Grab<'de, R: Raw<'de>>: AnyGrab<'de> {
    /// Makes it of the next value.
    fn grab(self, from: &mut R) -> Result<Self::Value, R::Error>;
    /// Makes it of a map's next key.
    fn grab_key(self, from: &mut R) -> Result<Self::Value, R::Error>;
    fn grab_str(self, v: &str) -> Result<Self::Value, R::Error>;
    fn grab_borrowed_str(self, v: &'de str) -> Result<Self::Value, R::Error>;
    #[cfg(any(feature = "std", feature = "alloc"))]
    fn grab_string(self, v: String) -> Result<Self::Value, R::Error>;
    fn grab_bytes(self, v: &[u8]) -> Result<Self::Value, R::Error>;
    fn grab_borrowed_bytes(self, v: &'de [u8]) -> Result<Self::Value, R::Error>;
    fn grab_u8(self, v: u8) -> Result<Self::Value, R::Error>;
    fn grab_u16(self, v: u16) -> Result<Self::Value, R::Error>;
    fn grab_u32(self, v: u32) -> Result<Self::Value, R::Error>;
    fn grab_u64(self, v: u64) -> Result<Self::Value, R::Error>;
    fn grab_usize(self, v: usize) -> Result<Self::Value, R::Error>;
}
impl<'de, T: DeserializeSeed<'de>, R: Raw<'de>> Grab<'de, R> for T {
    #[inline]
    fn grab(self, from: &mut R) -> Result<T::Value, R::Error> { self.deserialize(Source(from)) }
    #[inline]
    fn grab_key(self, from: &mut R) -> Result<T::Value, R::Error> { self.deserialize(KeySource(from)) }
    #[inline]
    fn grab_str(self, v: &str) -> Result<T::Value, R::Error> { self.deserialize(crate::de::value::StrDeserializer::new(v)) }
    #[inline]
    fn grab_borrowed_str(self, v: &'de str) -> Result<T::Value, R::Error> { self.deserialize(crate::de::value::BorrowedStrDeserializer::new(v)) }
    #[cfg(any(feature = "std", feature = "alloc"))]
    #[inline]
    fn grab_string(self, v: String) -> Result<T::Value, R::Error> { self.deserialize(crate::de::value::StringDeserializer::new(v)) }
    #[inline]
    fn grab_bytes(self, v: &[u8]) -> Result<T::Value, R::Error> { self.deserialize(crate::de::value::BytesDeserializer::new(v)) }
    #[inline]
    fn grab_borrowed_bytes(self, v: &'de [u8]) -> Result<T::Value, R::Error> { self.deserialize(crate::de::value::BorrowedBytesDeserializer::new(v)) }
    #[inline]
    fn grab_u8(self, v: u8) -> Result<T::Value, R::Error> { self.deserialize(crate::de::value::U8Deserializer::new(v)) }
    #[inline]
    fn grab_u16(self, v: u16) -> Result<T::Value, R::Error> { self.deserialize(crate::de::value::U16Deserializer::new(v)) }
    #[inline]
    fn grab_u32(self, v: u32) -> Result<T::Value, R::Error> { self.deserialize(crate::de::value::U32Deserializer::new(v)) }
    #[inline]
    fn grab_u64(self, v: u64) -> Result<T::Value, R::Error> { self.deserialize(crate::de::value::U64Deserializer::new(v)) }
    #[inline]
    fn grab_usize(self, v: usize) -> Result<T::Value, R::Error> { self.deserialize(crate::de::value::UsizeDeserializer::new(v)) }
}
/// serde's own deserializers of one string, bytes or number, which any `R`'s seed takes.
pub trait Ready<'de, R: Raw<'de>> {
    /// Gives it to the seed.
    fn feed<T: Grab<'de, R>>(self, seed: T) -> Result<T::Value, R::Error>;
}
/// Makes a `DeserializeSeed` of a seed again, for a deserializer that is not an `R`.
pub struct Seed<T>(pub T);
impl<'de, T: AnyGrab<'de>> DeserializeSeed<'de> for Seed<T> {
    type Value = T::Value;
    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<T::Value, D::Error> { crate::de::accept::seed_of(self.0, from) }
}

/// A visitor, as the `Expected` of an error.
pub struct Wanted<'a, 'de, V> {
    visitor: &'a V,
    lifetime: PhantomData<&'de ()>,
}
impl<'a, 'de, V: AnyAccept<'de>> Wanted<'a, 'de, V> {
    /// Borrows it.
    pub fn new(visitor: &'a V) -> Self { Wanted { visitor, lifetime: PhantomData } }
}
/// A `Visitor` for what it expects alone, since some formats ask that of one. That makes it `Expected` too.
impl<'a, 'de, V: AnyAccept<'de>> Visitor<'de> for Wanted<'a, 'de, V> {
    type Value = ();
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { self.visitor.accept_expecting(formatter) }
}

macro_rules! takes {
    ($($(#[$attribute:meta])* $take:ident $visit:ident $call:ident $ty:ty;)*) => {
        /// A visitor that takes an `R`'s values. Implement `Visitor` instead, which gives this. The methods are its own.
        #[allow(missing_docs)]
        pub trait Accept<'de, R: Raw<'de>>: AnyAccept<'de> {
            $($(#[$attribute])* fn $take(self, v: $ty) -> Result<Self::Value, R::Error>;)*
            fn take_i128(self, v: i128) -> Result<Self::Value, R::Error>;
            fn take_u128(self, v: u128) -> Result<Self::Value, R::Error>;
            fn take_none(self) -> Result<Self::Value, R::Error>;
            fn take_unit(self) -> Result<Self::Value, R::Error>;
            fn take_some(self, from: &mut R) -> Result<Self::Value, R::Error>;
            fn take_newtype(self, from: &mut R) -> Result<Self::Value, R::Error>;
            fn take_key_some(self, from: &mut R) -> Result<Self::Value, R::Error>;
            fn take_key_newtype(self, from: &mut R) -> Result<Self::Value, R::Error>;
            fn take_seq(self, from: &mut R, state: R::State) -> Result<Self::Value, R::Error>;
            fn take_map(self, from: &mut R, state: R::State) -> Result<Self::Value, R::Error>;
            fn take_enum(self, from: &mut R, state: R::State) -> Result<Self::Value, R::Error>;
            fn take_seq_lent(self, from: &mut R, state: &mut R::State) -> Result<Self::Value, R::Error>;
            fn take_map_lent(self, from: &mut R, state: &mut R::State) -> Result<Self::Value, R::Error>;
        }
        impl<'de, V: Visitor<'de>, R: Raw<'de>> Accept<'de, R> for V {
            $($(#[$attribute])* #[inline]
            fn $take(self, v: $ty) -> Result<V::Value, R::Error> { self.$visit(v) })*
            #[inline]
            fn take_i128(self, v: i128) -> Result<V::Value, R::Error> { self.visit_i128(v) }
            #[inline]
            fn take_u128(self, v: u128) -> Result<V::Value, R::Error> { self.visit_u128(v) }
            #[inline]
            fn take_none(self) -> Result<V::Value, R::Error> { self.visit_none() }
            #[inline]
            fn take_unit(self) -> Result<V::Value, R::Error> { self.visit_unit() }
            #[inline]
            fn take_some(self, from: &mut R) -> Result<V::Value, R::Error> { self.visit_some(Source(from)) }
            #[inline]
            fn take_newtype(self, from: &mut R) -> Result<V::Value, R::Error> { self.visit_newtype_struct(Source(from)) }
            #[inline]
            fn take_key_some(self, from: &mut R) -> Result<V::Value, R::Error> { self.visit_some(KeySource(from)) }
            #[inline]
            fn take_key_newtype(self, from: &mut R) -> Result<V::Value, R::Error> { self.visit_newtype_struct(KeySource(from)) }
            #[inline]
            fn take_seq(self, from: &mut R, state: R::State) -> Result<V::Value, R::Error> { self.visit_seq(Parts { from, state }) }
            #[inline]
            fn take_map(self, from: &mut R, state: R::State) -> Result<V::Value, R::Error> { self.visit_map(Parts { from, state }) }
            #[inline]
            fn take_enum(self, from: &mut R, state: R::State) -> Result<V::Value, R::Error> { self.visit_enum(Parts { from, state }) }
            #[inline]
            fn take_seq_lent(self, from: &mut R, state: &mut R::State) -> Result<V::Value, R::Error> { self.visit_seq(Lent { from, state }) }
            #[inline]
            fn take_map_lent(self, from: &mut R, state: &mut R::State) -> Result<V::Value, R::Error> { self.visit_map(Lent { from, state }) }
        }
        /// A visitor whose types are hidden. It comes from a format without a `Raw`.
        impl<'de, V: IntoAny<'de>, R: Raw<'de>> Accept<'de, R> for crate::de::accept::Into<V> {
            $($(#[$attribute])* fn $take(self, v: $ty) -> Result<Self::Value, R::Error> { settled(self.accept(Call::$call(v))) })*
            fn take_i128(self, v: i128) -> Result<Self::Value, R::Error> { settled(self.accept(Call::I128(&v))) }
            fn take_u128(self, v: u128) -> Result<Self::Value, R::Error> { settled(self.accept(Call::U128(&v))) }
            fn take_none(self) -> Result<Self::Value, R::Error> { settled(self.accept(Call::None)) }
            fn take_unit(self) -> Result<Self::Value, R::Error> { settled(self.accept(Call::Unit)) }
            fn take_some(self, from: &mut R) -> Result<Self::Value, R::Error> { crate::de::Host(self).visit_some(Source(from)) }
            fn take_newtype(self, from: &mut R) -> Result<Self::Value, R::Error> { crate::de::Host(self).visit_newtype_struct(Source(from)) }
            fn take_key_some(self, from: &mut R) -> Result<Self::Value, R::Error> { crate::de::Host(self).visit_some(KeySource(from)) }
            fn take_key_newtype(self, from: &mut R) -> Result<Self::Value, R::Error> { crate::de::Host(self).visit_newtype_struct(KeySource(from)) }
            fn take_seq(self, from: &mut R, state: R::State) -> Result<Self::Value, R::Error> { crate::de::Host(self).visit_seq(Parts { from, state }) }
            fn take_map(self, from: &mut R, state: R::State) -> Result<Self::Value, R::Error> { crate::de::Host(self).visit_map(Parts { from, state }) }
            fn take_enum(self, from: &mut R, state: R::State) -> Result<Self::Value, R::Error> { crate::de::Host(self).visit_enum(Parts { from, state }) }
            fn take_seq_lent(self, from: &mut R, state: &mut R::State) -> Result<Self::Value, R::Error> { crate::de::Host(self).visit_seq(Lent { from, state }) }
            fn take_map_lent(self, from: &mut R, state: &mut R::State) -> Result<Self::Value, R::Error> { crate::de::Host(self).visit_map(Lent { from, state }) }
        }
    };
}
fn settled<T, E: Error>(result: Result<T, Halt>) -> Result<T, E> { keep_of(result) }

takes! {
    take_bool visit_bool Bool bool;
    take_i8 visit_i8 I8 i8;
    take_i16 visit_i16 I16 i16;
    take_i32 visit_i32 I32 i32;
    take_i64 visit_i64 I64 i64;
    take_u8 visit_u8 U8 u8;
    take_u16 visit_u16 U16 u16;
    take_u32 visit_u32 U32 u32;
    take_u64 visit_u64 U64 u64;
    take_f32 visit_f32 F32 f32;
    take_f64 visit_f64 F64 f64;
    take_char visit_char Char char;
    take_str visit_str Str &str;
    take_borrowed_str visit_borrowed_str BorrowedStr &'de str;
    #[cfg(any(feature = "std", feature = "alloc"))]
    take_string visit_string String String;
    take_bytes visit_bytes Bytes &[u8];
    take_borrowed_bytes visit_borrowed_bytes BorrowedBytes &'de [u8];
    #[cfg(any(feature = "std", feature = "alloc"))]
    take_byte_buf visit_byte_buf ByteBuf Vec<u8>;
}

macro_rules! raw {
    ($($deserialize:ident $raw:ident $key:ident($($argument:ident: $ty:ty),*);)*) => {
        /// A format, or its state while it reads a value. Its methods are those of `Deserializer`, of the traits for a
        /// value's parts, and of a map key's `Deserializer`.
        #[allow(missing_docs)]
        pub trait Raw<'de>: Sized {
            type Error: Error;
            /// How far it is in a sequence, a map or an enum.
            type State;
            $(fn $raw<V: Accept<'de, Self>>(&mut self, $($argument: $ty,)* visitor: V) -> Result<V::Value, Self::Error>;)*
            $(fn $key<V: Accept<'de, Self>>(&mut self, $($argument: $ty,)* visitor: V) -> Result<V::Value, Self::Error>;)*
            fn raw_next_element<T: Grab<'de, Self>>(&mut self, state: &mut Self::State, seed: T) -> Result<Option<T::Value>, Self::Error>;
            fn raw_next_key<T: Grab<'de, Self>>(&mut self, state: &mut Self::State, seed: T) -> Result<Option<T::Value>, Self::Error>;
            fn raw_next_value<T: Grab<'de, Self>>(&mut self, state: &mut Self::State, seed: T) -> Result<T::Value, Self::Error>;
            fn raw_size_hint(&self, _: &Self::State) -> Option<usize> { None }
            fn raw_variant<T: Grab<'de, Self>>(&mut self, state: &mut Self::State, seed: T) -> Result<T::Value, Self::Error>;
            fn raw_unit_variant(&mut self, state: Self::State) -> Result<(), Self::Error>;
            fn raw_newtype_variant<T: Grab<'de, Self>>(&mut self, state: Self::State, seed: T) -> Result<T::Value, Self::Error>;
            fn raw_tuple_variant<V: Accept<'de, Self>>(&mut self, state: Self::State, len: usize, visitor: V) -> Result<V::Value, Self::Error>;
            fn raw_struct_variant<V: Accept<'de, Self>>(&mut self, state: Self::State, fields: &'static [&'static str], visitor: V) -> Result<V::Value, Self::Error>;
            fn raw_is_human_readable(&self) -> bool { true }
            #[doc(hidden)]
            #[cfg(any(feature = "std", feature = "alloc"))]
            fn raw_content<V: Accept<'de, Self, Value = Content<'de>>>(&mut self, visitor: V) -> Result<Content<'de>, Self::Error> { self.raw_any(visitor) }
        }
        impl<'a, 'de, R: Raw<'de>> Deserializer<'de> for Source<'a, R> {
            type Error = R::Error;
            type Raw = R;
            $(#[inline]
            fn $deserialize<V: Accept<'de, R>>(self, $($argument: $ty,)* visitor: V) -> Result<V::Value, R::Error> { self.0.$raw($($argument,)* visitor) })*
            #[inline]
            fn is_human_readable(&self) -> bool { self.0.raw_is_human_readable() }
            #[cfg(any(feature = "std", feature = "alloc"))]
            fn __deserialize_content_v1<V: Accept<'de, R, Value = Content<'de>>>(self, visitor: V) -> Result<Content<'de>, R::Error> { self.0.raw_content(visitor) }
        }
        impl<'a, 'de, R: Raw<'de>> Deserializer<'de> for KeySource<'a, R> {
            type Error = R::Error;
            type Raw = R;
            $(#[inline]
            fn $deserialize<V: Accept<'de, R>>(self, $($argument: $ty,)* visitor: V) -> Result<V::Value, R::Error> { self.0.$key($($argument,)* visitor) })*
            #[inline]
            fn is_human_readable(&self) -> bool { self.0.raw_is_human_readable() }
        }
        impl<'de, E: Error> Raw<'de> for NoRaw<E> {
            type Error = E;
            type State = Never;
            $(fn $raw<V: Accept<'de, Self>>(&mut self, $(_: $ty,)* _: V) -> Result<V::Value, E> { match self.never {} })*
            $(fn $key<V: Accept<'de, Self>>(&mut self, $(_: $ty,)* _: V) -> Result<V::Value, E> { match self.never {} })*
            fn raw_next_element<T: Grab<'de, Self>>(&mut self, _: &mut Never, _: T) -> Result<Option<T::Value>, E> { match self.never {} }
            fn raw_next_key<T: Grab<'de, Self>>(&mut self, _: &mut Never, _: T) -> Result<Option<T::Value>, E> { match self.never {} }
            fn raw_next_value<T: Grab<'de, Self>>(&mut self, _: &mut Never, _: T) -> Result<T::Value, E> { match self.never {} }
            fn raw_variant<T: Grab<'de, Self>>(&mut self, _: &mut Never, _: T) -> Result<T::Value, E> { match self.never {} }
            fn raw_unit_variant(&mut self, _: Never) -> Result<(), E> { match self.never {} }
            fn raw_newtype_variant<T: Grab<'de, Self>>(&mut self, _: Never, _: T) -> Result<T::Value, E> { match self.never {} }
            fn raw_tuple_variant<V: Accept<'de, Self>>(&mut self, _: Never, _: usize, _: V) -> Result<V::Value, E> { match self.never {} }
            fn raw_struct_variant<V: Accept<'de, Self>>(&mut self, _: Never, _: &'static [&'static str], _: V) -> Result<V::Value, E> { match self.never {} }
        }
        impl<'a, 'de, R: Raw<'de>> SeqAccess<'de> for Parts<'a, 'de, R> {
            type Error = R::Error;
            #[inline]
            fn next_element_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, R::Error> { self.from.raw_next_element(&mut self.state, seed) }
            #[inline]
            fn size_hint(&self) -> Option<usize> { self.from.raw_size_hint(&self.state) }
        }
        impl<'a, 'de, R: Raw<'de>> MapAccess<'de> for Parts<'a, 'de, R> {
            type Error = R::Error;
            #[inline]
            fn next_key_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, R::Error> { self.from.raw_next_key(&mut self.state, seed) }
            #[inline]
            fn next_value_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<T::Value, R::Error> { self.from.raw_next_value(&mut self.state, seed) }
            #[inline]
            fn size_hint(&self) -> Option<usize> { self.from.raw_size_hint(&self.state) }
        }
        impl<'a, 'de, R: Raw<'de>> SeqAccess<'de> for Lent<'a, 'de, R> {
            type Error = R::Error;
            #[inline]
            fn next_element_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, R::Error> { self.from.raw_next_element(self.state, seed) }
            #[inline]
            fn size_hint(&self) -> Option<usize> { self.from.raw_size_hint(self.state) }
        }
        impl<'a, 'de, R: Raw<'de>> MapAccess<'de> for Lent<'a, 'de, R> {
            type Error = R::Error;
            #[inline]
            fn next_key_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, R::Error> { self.from.raw_next_key(self.state, seed) }
            #[inline]
            fn next_value_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<T::Value, R::Error> { self.from.raw_next_value(self.state, seed) }
            #[inline]
            fn size_hint(&self) -> Option<usize> { self.from.raw_size_hint(self.state) }
        }
        impl<'a, 'de, R: Raw<'de>> EnumAccess<'de> for Parts<'a, 'de, R> {
            type Error = R::Error;
            type Variant = Self;
            #[inline]
            fn variant_seed<T: DeserializeSeed<'de>>(mut self, seed: T) -> Result<(T::Value, Self), R::Error> {
                let value = tri!(self.from.raw_variant(&mut self.state, seed));
                Ok((value, self))
            }
        }
        impl<'a, 'de, R: Raw<'de>> VariantAccess<'de> for Parts<'a, 'de, R> {
            type Error = R::Error;
            type Raw = R;
            #[inline]
            fn unit_variant(self) -> Result<(), R::Error> { self.from.raw_unit_variant(self.state) }
            #[inline]
            fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, R::Error> { self.from.raw_newtype_variant(self.state, seed) }
            #[inline]
            fn tuple_variant<V: Accept<'de, R>>(self, len: usize, visitor: V) -> Result<V::Value, R::Error> { self.from.raw_tuple_variant(self.state, len, visitor) }
            #[inline]
            fn struct_variant<V: Accept<'de, R>>(self, fields: &'static [&'static str], visitor: V) -> Result<V::Value, R::Error> { self.from.raw_struct_variant(self.state, fields, visitor) }
        }
    };
}

/// The `Raw` of a format that has none. It has no values.
pub struct NoRaw<E> {
    never: Never,
    error: PhantomData<E>,
}
/// It has no values.
pub enum Never {}

raw! {
    deserialize_any raw_any key_any();
    deserialize_bool raw_bool key_bool();
    deserialize_i8 raw_i8 key_i8();
    deserialize_i16 raw_i16 key_i16();
    deserialize_i32 raw_i32 key_i32();
    deserialize_i64 raw_i64 key_i64();
    deserialize_i128 raw_i128 key_i128();
    deserialize_u8 raw_u8 key_u8();
    deserialize_u16 raw_u16 key_u16();
    deserialize_u32 raw_u32 key_u32();
    deserialize_u64 raw_u64 key_u64();
    deserialize_u128 raw_u128 key_u128();
    deserialize_f32 raw_f32 key_f32();
    deserialize_f64 raw_f64 key_f64();
    deserialize_char raw_char key_char();
    deserialize_str raw_str key_str();
    deserialize_string raw_string key_string();
    deserialize_bytes raw_bytes key_bytes();
    deserialize_byte_buf raw_byte_buf key_byte_buf();
    deserialize_option raw_option key_option();
    deserialize_unit raw_unit key_unit();
    deserialize_unit_struct raw_unit_struct key_unit_struct(name: &'static str);
    deserialize_newtype_struct raw_newtype_struct key_newtype_struct(name: &'static str);
    deserialize_seq raw_seq key_seq();
    deserialize_tuple raw_tuple key_tuple(len: usize);
    deserialize_tuple_struct raw_tuple_struct key_tuple_struct(name: &'static str, len: usize);
    deserialize_map raw_map key_map();
    deserialize_struct raw_struct key_struct(name: &'static str, fields: &'static [&'static str]);
    deserialize_enum raw_enum key_enum(name: &'static str, variants: &'static [&'static str]);
    deserialize_identifier raw_identifier key_identifier();
    deserialize_ignored_any raw_ignored_any key_ignored_any();
}

