#![allow(unused)]

use crate::de::accept::{keep_of, IntoAny};
use crate::de::{
    AnyAccept, Call, DeserializeSeed, Deserializer, EnumAccess, Error, Halt, MapAccess, SeqAccess, VariantAccess, Visitor,
};
use crate::lib::*;
#[cfg(any(feature = "std", feature = "alloc"))]
use crate::private::Content;
pub struct Source<'a, R>(pub &'a mut R);
pub struct KeySource<'a, R>(pub &'a mut R);
pub struct Parts<'a, 'de, R: Raw<'de>> {
    from: &'a mut R,
    state: R::State,
}
pub struct Lent<'a, 'de, R: Raw<'de>> {
    from: &'a mut R,
    state: &'a mut R::State,
}
pub trait AnyGrab<'de>: Sized {
    type Value;
    fn grab_any(self, from: &mut dyn crate::de::AnyDeserializer<'de>) -> Result<Self::Value, Halt>;
}
impl<'de, T: DeserializeSeed<'de>> AnyGrab<'de> for T {
    type Value = T::Value;
    fn grab_any(self, from: &mut dyn crate::de::AnyDeserializer<'de>) -> Result<T::Value, Halt> { loop {} }
}
#[allow(missing_docs)]
pub trait Grab<'de, R: Raw<'de>>: AnyGrab<'de> {
    fn grab(self, from: &mut R) -> Result<Self::Value, R::Error>;
    fn grab_key(self, from: &mut R) -> Result<Self::Value, R::Error>;
}
impl<'de, T: DeserializeSeed<'de>, R: Raw<'de>> Grab<'de, R> for T {
    #[inline]
    fn grab(self, from: &mut R) -> Result<T::Value, R::Error> { loop {} }
    #[inline]
    fn grab_key(self, from: &mut R) -> Result<T::Value, R::Error> { loop {} }
}
pub trait Ready<'de, R: Raw<'de>> {
    fn feed<T: Grab<'de, R>>(self, seed: T) -> Result<T::Value, R::Error>;
}
pub struct Seed<T>(pub T);
impl<'de, T: AnyGrab<'de>> DeserializeSeed<'de> for Seed<T> {
    type Value = T::Value;
    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<T::Value, D::Error> { loop {} }
}
pub struct Wanted<'a, 'de, V> {
    visitor: &'a V,
    lifetime: PhantomData<&'de ()>,
}
impl<'a, 'de, V: AnyAccept<'de>> Wanted<'a, 'de, V> {
    pub fn new(visitor: &'a V) -> Self { loop {} }
}
impl<'a, 'de, V: AnyAccept<'de>> Visitor<'de> for Wanted<'a, 'de, V> {
    type Value = ();
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { loop {} }
}

macro_rules! takes {
    ($($(#[$attribute:meta])* $take:ident $visit:ident $ty:ty;)*) => {
        #[allow(missing_docs)]
        pub enum Take<'a, 'de> {
            $($(#[$attribute])* $take($ty),)*
            I128(&'a i128),
            U128(&'a u128),
            None,
            Unit,
        }
        #[allow(missing_docs)]
        #[derive(Clone, Copy)]
        pub enum Over { Some, Newtype, KeySome, KeyNewtype }
        #[allow(missing_docs)]
        #[derive(Clone, Copy)]
        pub enum Whole { Seq, Map, Enum }
        #[allow(missing_docs)]
        #[derive(Clone, Copy)]
        pub enum Walk { Seq, Map }
        pub trait Accept<'de, R: Raw<'de>>: AnyAccept<'de> {
            fn take(self, value: Take<'_, 'de>) -> Result<Self::Value, R::Error>;
            fn take_over(self, from: &mut R, of: Over) -> Result<Self::Value, R::Error>;
            fn take_whole(self, from: &mut R, state: R::State, of: Whole) -> Result<Self::Value, R::Error>;
            fn take_lent(self, from: &mut R, state: &mut R::State, of: Walk) -> Result<Self::Value, R::Error>;
        }
        impl<'de, V: Visitor<'de>, R: Raw<'de>> Accept<'de, R> for V {
            #[inline(always)]
            fn take(self, value: Take<'_, 'de>) -> Result<V::Value, R::Error> { loop {} }
            #[inline(always)]
            fn take_over(self, from: &mut R, of: Over) -> Result<V::Value, R::Error> { loop {} }
            #[inline(always)]
            fn take_whole(self, from: &mut R, state: R::State, of: Whole) -> Result<V::Value, R::Error> { loop {} }
            #[inline(always)]
            fn take_lent(self, from: &mut R, state: &mut R::State, of: Walk) -> Result<V::Value, R::Error> { loop {} }
        }
        impl<'de, V: IntoAny<'de>, R: Raw<'de>> Accept<'de, R> for crate::de::accept::Into<V> {
            fn take(self, value: Take<'_, 'de>) -> Result<Self::Value, R::Error> { loop {} }
            fn take_over(self, from: &mut R, of: Over) -> Result<Self::Value, R::Error> { loop {} }
            fn take_whole(self, from: &mut R, state: R::State, of: Whole) -> Result<Self::Value, R::Error> { loop {} }
            fn take_lent(self, from: &mut R, state: &mut R::State, of: Walk) -> Result<Self::Value, R::Error> { loop {} }
        }
    };
}
fn settled<T, E: Error>(result: Result<T, Halt>) -> Result<T, E> { loop {} }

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
    ($($deserialize:ident ($ask:ident $(($($word:ident),*))?) ($($argument:ident: $ty:ty),*);)*) => {
        #[allow(missing_docs)]
        pub trait Raw<'de>: Sized {
            type Error: Error;
            type State;
            fn raw_read<V: Accept<'de, Self>>(&mut self, ask: crate::de::Ask, is_key: bool, visitor: V) -> Result<V::Value, Self::Error>;
            fn raw_next_element<T: Grab<'de, Self>>(&mut self, state: &mut Self::State, seed: T) -> Result<Option<T::Value>, Self::Error>;
            fn raw_next_key<T: Grab<'de, Self>>(&mut self, state: &mut Self::State, seed: T) -> Result<Option<T::Value>, Self::Error>;
            fn raw_next_value<T: Grab<'de, Self>>(&mut self, state: &mut Self::State, seed: T) -> Result<T::Value, Self::Error>;
            fn raw_size_hint(&self, _: &Self::State) -> Option<usize> { loop {} }
            fn raw_variant<T: Grab<'de, Self>>(&mut self, state: &mut Self::State, seed: T) -> Result<T::Value, Self::Error>;
            fn raw_unit_variant(&mut self, state: Self::State) -> Result<(), Self::Error>;
            fn raw_newtype_variant<T: Grab<'de, Self>>(&mut self, state: Self::State, seed: T) -> Result<T::Value, Self::Error>;
            fn raw_tuple_variant<V: Accept<'de, Self>>(&mut self, state: Self::State, len: usize, visitor: V) -> Result<V::Value, Self::Error>;
            fn raw_struct_variant<V: Accept<'de, Self>>(&mut self, state: Self::State, fields: &'static [&'static str], visitor: V) -> Result<V::Value, Self::Error>;
            fn raw_is_human_readable(&self) -> bool { loop {} }
            #[doc(hidden)]
            #[cfg(any(feature = "std", feature = "alloc"))]
            fn raw_content<V: Accept<'de, Self, Value = Content<'de>>>(&mut self, visitor: V) -> Result<Content<'de>, Self::Error> { loop {} }
        }
        impl<'a, 'de, R: Raw<'de>> Deserializer<'de> for Source<'a, R> {
            type Error = R::Error;
            type Raw = R;
            $(#[inline]
            fn $deserialize<V: Accept<'de, R>>(self, $($argument: $ty,)* visitor: V) -> Result<V::Value, R::Error> { loop {} })*
            #[inline]
            fn is_human_readable(&self) -> bool { loop {} }
            #[cfg(any(feature = "std", feature = "alloc"))]
            fn __deserialize_content_v1<V: Accept<'de, R, Value = Content<'de>>>(self, visitor: V) -> Result<Content<'de>, R::Error> { loop {} }
        }

        impl<'de, E: Error> Raw<'de> for NoRaw<E> {
            type Error = E;
            type State = Never;
            fn raw_read<V: Accept<'de, Self>>(&mut self, _: crate::de::Ask, _: bool, _: V) -> Result<V::Value, E> { loop {} }
            fn raw_next_element<T: Grab<'de, Self>>(&mut self, _: &mut Never, _: T) -> Result<Option<T::Value>, E> { loop {} }
            fn raw_next_key<T: Grab<'de, Self>>(&mut self, _: &mut Never, _: T) -> Result<Option<T::Value>, E> { loop {} }
            fn raw_next_value<T: Grab<'de, Self>>(&mut self, _: &mut Never, _: T) -> Result<T::Value, E> { loop {} }
            fn raw_variant<T: Grab<'de, Self>>(&mut self, _: &mut Never, _: T) -> Result<T::Value, E> { loop {} }
            fn raw_unit_variant(&mut self, _: Never) -> Result<(), E> { loop {} }
            fn raw_newtype_variant<T: Grab<'de, Self>>(&mut self, _: Never, _: T) -> Result<T::Value, E> { loop {} }
            fn raw_tuple_variant<V: Accept<'de, Self>>(&mut self, _: Never, _: usize, _: V) -> Result<V::Value, E> { loop {} }
            fn raw_struct_variant<V: Accept<'de, Self>>(&mut self, _: Never, _: &'static [&'static str], _: V) -> Result<V::Value, E> { loop {} }
        }






    };
}
pub struct NoRaw<E> {
    never: Never,
    error: PhantomData<E>,
}
pub enum Never {}

raw! {
    deserialize_any (Any) ();
    deserialize_bool (Bool) ();
    deserialize_i8 (I8) ();
    deserialize_i16 (I16) ();
    deserialize_i32 (I32) ();
    deserialize_i64 (I64) ();
    deserialize_i128 (I128) ();
    deserialize_u8 (U8) ();
    deserialize_u16 (U16) ();
    deserialize_u32 (U32) ();
    deserialize_u64 (U64) ();
    deserialize_u128 (U128) ();
    deserialize_f32 (F32) ();
    deserialize_f64 (F64) ();
    deserialize_char (Char) ();
    deserialize_str (Str) ();
    deserialize_string (String) ();
    deserialize_bytes (Bytes) ();
    deserialize_byte_buf (ByteBuf) ();
    deserialize_option (Option) ();
    deserialize_unit (Unit) ();
    deserialize_unit_struct (UnitStruct(name)) (name: &'static str);
    deserialize_newtype_struct (Newtype(name)) (name: &'static str);
    deserialize_seq (Seq) ();
    deserialize_tuple (Tuple(len)) (len: usize);
    deserialize_tuple_struct (TupleStruct(name, len)) (name: &'static str, len: usize);
    deserialize_map (Map) ();
    deserialize_struct (Struct(name, fields)) (name: &'static str, fields: &'static [&'static str]);
    deserialize_enum (Enum(name, variants)) (name: &'static str, variants: &'static [&'static str]);
    deserialize_identifier (Identifier) ();
    deserialize_ignored_any (Ignored) ();
}

