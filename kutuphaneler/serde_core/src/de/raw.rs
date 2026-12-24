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
    ($($(#[$attribute:meta])* $take:ident $visit:ident $ty:ty;)*) => {
        /// A `Visitor`'s method that takes a value which is all there, with that value. See `Call`.
        #[allow(missing_docs)]
        pub enum Take<'a, 'de> {
            $($(#[$attribute])* $take($ty),)*
            I128(&'a i128),
            U128(&'a u128),
            None,
            Unit,
        }
        /// What an `R` goes on with: the value in an option or a newtype struct, or in a map's key that is one.
        #[allow(missing_docs)]
        #[derive(Clone, Copy)]
        pub enum Over { Some, Newtype, KeySome, KeyNewtype }
        /// What the visitor takes the parts of.
        #[allow(missing_docs)]
        #[derive(Clone, Copy)]
        pub enum Whole { Seq, Map, Enum }
        /// The same, where the format looks at what is left of them afterwards.
        #[allow(missing_docs)]
        #[derive(Clone, Copy)]
        pub enum Walk { Seq, Map }
        /// A visitor that takes an `R`'s values. Implement `Visitor` instead, which gives this.
        ///
        /// It has few methods, since a proof states all of them for each `V: Accept` of a generic method. `Take` has
        /// no `R` in it, since a borrowed `R` there would need a bound that Rattle can't pass on.
        pub trait Accept<'de, R: Raw<'de>>: AnyAccept<'de> {
            /// Takes a value that is all there.
            fn take(self, value: Take<'_, 'de>) -> Result<Self::Value, R::Error>;
            /// Takes a value that has another one in it, which comes next.
            fn take_over(self, from: &mut R, of: Over) -> Result<Self::Value, R::Error>;
            /// Takes the parts of a value.
            fn take_whole(self, from: &mut R, state: R::State, of: Whole) -> Result<Self::Value, R::Error>;
            /// Takes the parts of a value, and leaves the rest.
            fn take_lent(self, from: &mut R, state: &mut R::State, of: Walk) -> Result<Self::Value, R::Error>;
        }
        impl<'de, V: Visitor<'de>, R: Raw<'de>> Accept<'de, R> for V {
            // Each caller knows which value it is, so nothing is left of the `match` there.
            #[inline(always)]
            fn take(self, value: Take<'_, 'de>) -> Result<V::Value, R::Error> {
                match value {
                    $($(#[$attribute])* Take::$take(v) => self.$visit(v),)*
                    Take::I128(v) => self.visit_i128(*v),
                    Take::U128(v) => self.visit_u128(*v),
                    Take::None => self.visit_none(),
                    Take::Unit => self.visit_unit(),
                }
            }
            #[inline(always)]
            fn take_over(self, from: &mut R, of: Over) -> Result<V::Value, R::Error> {
                match of {
                    Over::Some => self.visit_some(Source(from)),
                    Over::Newtype => self.visit_newtype_struct(Source(from)),
                    Over::KeySome => self.visit_some(KeySource(from)),
                    Over::KeyNewtype => self.visit_newtype_struct(KeySource(from)),
                }
            }
            #[inline(always)]
            fn take_whole(self, from: &mut R, state: R::State, of: Whole) -> Result<V::Value, R::Error> {
                match of {
                    Whole::Seq => self.visit_seq(Parts { from, state }),
                    Whole::Map => self.visit_map(Parts { from, state }),
                    Whole::Enum => self.visit_enum(Parts { from, state }),
                }
            }
            #[inline(always)]
            fn take_lent(self, from: &mut R, state: &mut R::State, of: Walk) -> Result<V::Value, R::Error> {
                match of {
                    Walk::Seq => self.visit_seq(Lent { from, state }),
                    Walk::Map => self.visit_map(Lent { from, state }),
                }
            }
        }
        /// A visitor whose types are hidden. It comes from a format without a `Raw`.
        impl<'de, V: IntoAny<'de>, R: Raw<'de>> Accept<'de, R> for crate::de::accept::Into<V> {
            fn take(self, value: Take<'_, 'de>) -> Result<Self::Value, R::Error> {
                settled(self.accept(match value {
                    $($(#[$attribute])* Take::$take(v) => Call::$take(v),)*
                    Take::I128(v) => Call::I128(v),
                    Take::U128(v) => Call::U128(v),
                    Take::None => Call::None,
                    Take::Unit => Call::Unit,
                }))
            }
            fn take_over(self, from: &mut R, of: Over) -> Result<Self::Value, R::Error> { crate::de::Host(self).take_over(from, of) }
            fn take_whole(self, from: &mut R, state: R::State, of: Whole) -> Result<Self::Value, R::Error> { crate::de::Host(self).take_whole(from, state, of) }
            fn take_lent(self, from: &mut R, state: &mut R::State, of: Walk) -> Result<Self::Value, R::Error> { crate::de::Host(self).take_lent(from, state, of) }
        }
    };
}
fn settled<T, E: Error>(result: Result<T, Halt>) -> Result<T, E> { keep_of(result) }

takes! {
    Bool visit_bool bool;
    I8 visit_i8 i8;
    I16 visit_i16 i16;
    I32 visit_i32 i32;
    I64 visit_i64 i64;
    U8 visit_u8 u8;
    U16 visit_u16 u16;
    U32 visit_u32 u32;
    U64 visit_u64 u64;
    F32 visit_f32 f32;
    F64 visit_f64 f64;
    Char visit_char char;
    Str visit_str &'a str;
    BorrowedStr visit_borrowed_str &'de str;
    #[cfg(any(feature = "std", feature = "alloc"))]
    String visit_string String;
    Bytes visit_bytes &'a [u8];
    BorrowedBytes visit_borrowed_bytes &'de [u8];
    #[cfg(any(feature = "std", feature = "alloc"))]
    ByteBuf visit_byte_buf Vec<u8>;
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

