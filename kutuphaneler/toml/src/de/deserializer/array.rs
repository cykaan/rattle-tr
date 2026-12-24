use serde_spanned::Spanned;

use crate::de::DeArray;
use crate::de::DeValue;
use crate::de::Error;

pub(crate) struct ArrayDeserializer<'i> {
    input: DeArray<'i>,
    span: core::ops::Range<usize>,
}

impl<'i> ArrayDeserializer<'i> {
    pub(crate) fn new(input: DeArray<'i>, span: core::ops::Range<usize>) -> Self {
        Self { input, span }
    }
}

impl<'de> serde_core::Deserializer<'de> for ArrayDeserializer<'de> {
    type Error = Error;
    type Raw = crate::de::deserializer::array::__Yer3<'de>;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        { let (__d, __s) = (&mut crate::de::deserializer::array::__Yer3::__bos(), <crate::de::deserializer::array::__Durum3<'_> as ::core::convert::From<_>>::from(ArraySeqAccess::new(self.input))); visitor.take_whole(__d, __s, ::serde_core::de::Whole::Seq) }
    }

    fn deserialize_struct<V>(
        self,
        name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        if serde_spanned::de::is_spanned(name) {
            let span = self.span.clone();
            return ::serde_core::de::Host(visitor).visit_map(super::SpannedDeserializer::new(self, span));
        }

        self.deserialize_any(visitor)
    }

    serde_core::forward_to_deserialize_any! {
        bool u8 u16 u32 u64 i8 i16 i32 i64 f32 f64 char str string seq
        bytes byte_buf map option unit newtype_struct
        ignored_any unit_struct tuple_struct tuple enum identifier
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub enum __Yer3<'de> {
    D0(::core::option::Option<crate::de::deserializer::array::ArrayDeserializer<'de>>),
    D1(::core::option::Option<crate::de::deserializer::key::KeyDeserializer<'de>>),
    D2(::core::option::Option<crate::de::deserializer::Deserializer<'de>>),
    D3(::core::option::Option<crate::de::deserializer::table::TableDeserializer<'de>>),
    D4(::core::option::Option<crate::de::deserializer::value::ValueDeserializer<'de>>),
    __Bos(::core::marker::PhantomData<&'de ()>),
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Yer3<'de> { #[inline] pub fn __bos() -> Self { __Yer3::__Bos(::core::marker::PhantomData) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::de::deserializer::array::ArrayDeserializer<'de>> for __Yer3<'de> { #[inline] fn from(it: crate::de::deserializer::array::ArrayDeserializer<'de>) -> Self { __Yer3::D0(::core::option::Option::Some(it)) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::de::deserializer::key::KeyDeserializer<'de>> for __Yer3<'de> { #[inline] fn from(it: crate::de::deserializer::key::KeyDeserializer<'de>) -> Self { __Yer3::D1(::core::option::Option::Some(it)) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::de::deserializer::Deserializer<'de>> for __Yer3<'de> { #[inline] fn from(it: crate::de::deserializer::Deserializer<'de>) -> Self { __Yer3::D2(::core::option::Option::Some(it)) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::de::deserializer::table::TableDeserializer<'de>> for __Yer3<'de> { #[inline] fn from(it: crate::de::deserializer::table::TableDeserializer<'de>) -> Self { __Yer3::D3(::core::option::Option::Some(it)) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::de::deserializer::value::ValueDeserializer<'de>> for __Yer3<'de> { #[inline] fn from(it: crate::de::deserializer::value::ValueDeserializer<'de>) -> Self { __Yer3::D4(::core::option::Option::Some(it)) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub enum __Durum3<'de> {
    P0(crate::de::deserializer::array::ArraySeqAccess<'de>),
    P1(crate::de::deserializer::key::KeyDeserializer<'de>),
    P2(crate::de::deserializer::table::TableMapAccess<'de>),
    P3(crate::de::deserializer::table_enum::TableEnumDeserializer<'de>),
    P4(<crate::de::deserializer::key::KeyDeserializer<'de> as ::serde_core::de::EnumAccess<'de>>::Variant),
    __Bos(::core::marker::PhantomData<&'de ()>),
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::de::deserializer::array::ArraySeqAccess<'de>> for __Durum3<'de> { #[inline] fn from(it: crate::de::deserializer::array::ArraySeqAccess<'de>) -> Self { __Durum3::P0(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri3<'de> for crate::de::deserializer::array::ArraySeqAccess<'de> { #[inline] fn __geri(s: __Durum3<'de>) -> Self { match s { __Durum3::P0(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::de::deserializer::key::KeyDeserializer<'de>> for __Durum3<'de> { #[inline] fn from(it: crate::de::deserializer::key::KeyDeserializer<'de>) -> Self { __Durum3::P1(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri3<'de> for crate::de::deserializer::key::KeyDeserializer<'de> { #[inline] fn __geri(s: __Durum3<'de>) -> Self { match s { __Durum3::P1(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::de::deserializer::table::TableMapAccess<'de>> for __Durum3<'de> { #[inline] fn from(it: crate::de::deserializer::table::TableMapAccess<'de>) -> Self { __Durum3::P2(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri3<'de> for crate::de::deserializer::table::TableMapAccess<'de> { #[inline] fn __geri(s: __Durum3<'de>) -> Self { match s { __Durum3::P2(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::de::deserializer::table_enum::TableEnumDeserializer<'de>> for __Durum3<'de> { #[inline] fn from(it: crate::de::deserializer::table_enum::TableEnumDeserializer<'de>) -> Self { __Durum3::P3(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri3<'de> for crate::de::deserializer::table_enum::TableEnumDeserializer<'de> { #[inline] fn __geri(s: __Durum3<'de>) -> Self { match s { __Durum3::P3(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<<crate::de::deserializer::key::KeyDeserializer<'de> as ::serde_core::de::EnumAccess<'de>>::Variant> for __Durum3<'de> { #[inline] fn from(it: <crate::de::deserializer::key::KeyDeserializer<'de> as ::serde_core::de::EnumAccess<'de>>::Variant) -> Self { __Durum3::P4(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub trait __Geri3<'de>: Sized { fn __geri(s: __Durum3<'de>) -> Self; }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::serde_core::de::Raw<'de> for __Yer3<'de> {
    type Error = Error;
    type State = __Durum3<'de>;
    #[inline]
    fn raw_any<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_any(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_any(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_any(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_any(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_any(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_any<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_any(visitor) }
    #[inline]
    fn raw_bool<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_bool(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_bool(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_bool(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_bool(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_bool(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_bool<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_bool(visitor) }
    #[inline]
    fn raw_i8<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i8(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i8(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i8(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i8(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i8(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i8<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_i8(visitor) }
    #[inline]
    fn raw_i16<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i16(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i16(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i16(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i16(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i16(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i16<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_i16(visitor) }
    #[inline]
    fn raw_i32<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i32<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_i32(visitor) }
    #[inline]
    fn raw_i64<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i64<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_i64(visitor) }
    #[inline]
    fn raw_i128<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i128(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i128(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i128(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i128(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i128(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i128<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_i128(visitor) }
    #[inline]
    fn raw_u8<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u8(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u8(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u8(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u8(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u8(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u8<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_u8(visitor) }
    #[inline]
    fn raw_u16<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u16(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u16(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u16(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u16(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u16(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u16<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_u16(visitor) }
    #[inline]
    fn raw_u32<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u32<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_u32(visitor) }
    #[inline]
    fn raw_u64<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u64<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_u64(visitor) }
    #[inline]
    fn raw_u128<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u128(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u128(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u128(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u128(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u128(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u128<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_u128(visitor) }
    #[inline]
    fn raw_f32<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_f32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_f32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_f32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_f32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_f32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_f32<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_f32(visitor) }
    #[inline]
    fn raw_f64<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_f64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_f64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_f64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_f64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_f64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_f64<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_f64(visitor) }
    #[inline]
    fn raw_char<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_char(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_char(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_char(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_char(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_char(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_char<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_char(visitor) }
    #[inline]
    fn raw_str<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_str(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_str(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_str(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_str(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_str(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_str<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_str(visitor) }
    #[inline]
    fn raw_string<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_string(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_string(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_string(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_string(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_string(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_string<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_string(visitor) }
    #[inline]
    fn raw_bytes<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_bytes(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_bytes(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_bytes(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_bytes(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_bytes(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_bytes<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_bytes(visitor) }
    #[inline]
    fn raw_byte_buf<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_byte_buf(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_byte_buf(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_byte_buf(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_byte_buf(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_byte_buf(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_byte_buf<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_byte_buf(visitor) }
    #[inline]
    fn raw_option<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_option(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_option(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_option(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_option(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_option(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_option<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_option(visitor) }
    #[inline]
    fn raw_unit<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_unit(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_unit(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_unit(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_unit(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_unit(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_unit<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_unit(visitor) }
    #[inline]
    fn raw_unit_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_unit_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_unit_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_unit_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_unit_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_unit_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_unit_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_unit_struct(name, visitor) }
    #[inline]
    fn raw_newtype_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_newtype_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_newtype_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_newtype_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_newtype_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_newtype_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_newtype_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_newtype_struct(name, visitor) }
    #[inline]
    fn raw_seq<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_seq(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_seq(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_seq(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_seq(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_seq(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_seq<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_seq(visitor) }
    #[inline]
    fn raw_tuple<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_tuple(it, len, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_tuple(it, len, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_tuple(it, len, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_tuple(it, len, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_tuple(it, len, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_tuple<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_tuple(len, visitor) }
    #[inline]
    fn raw_tuple_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_tuple_struct(it, name, len, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_tuple_struct(it, name, len, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_tuple_struct(it, name, len, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_tuple_struct(it, name, len, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_tuple_struct(it, name, len, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_tuple_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_tuple_struct(name, len, visitor) }
    #[inline]
    fn raw_map<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_map(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_map(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_map(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_map(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_map(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_map<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_map(visitor) }
    #[inline]
    fn raw_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, fields: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_struct(it, name, fields, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_struct(it, name, fields, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_struct(it, name, fields, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_struct(it, name, fields, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_struct(it, name, fields, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, fields: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_struct(name, fields, visitor) }
    #[inline]
    fn raw_enum<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, variants: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_enum(it, name, variants, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_enum(it, name, variants, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_enum(it, name, variants, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_enum(it, name, variants, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_enum(it, name, variants, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_enum<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, variants: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_enum(name, variants, visitor) }
    #[inline]
    fn raw_identifier<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_identifier(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_identifier(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_identifier(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_identifier(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_identifier(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_identifier<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_identifier(visitor) }
    #[inline]
    fn raw_ignored_any<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer3::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_ignored_any(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_ignored_any(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_ignored_any(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_ignored_any(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            __Yer3::D4(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_ignored_any(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_ignored_any<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_ignored_any(visitor) }
    #[inline]
    fn raw_next_element<__T: ::serde_core::de::Grab<'de, Self>>(&mut self, state: &mut __Durum3<'de>, seed: __T) -> ::core::result::Result<::core::option::Option<__T::Value>, Error> {
        match state {
            __Durum3::P0(it) => it.__grab_next_element_seed(seed),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_next_key<__T: ::serde_core::de::Grab<'de, Self>>(&mut self, state: &mut __Durum3<'de>, seed: __T) -> ::core::result::Result<::core::option::Option<__T::Value>, Error> {
        match state {
            __Durum3::P2(it) => it.__grab_next_key_seed(seed),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_next_value<__T: ::serde_core::de::Grab<'de, Self>>(&mut self, state: &mut __Durum3<'de>, seed: __T) -> ::core::result::Result<__T::Value, Error> {
        match state {
            __Durum3::P2(it) => it.__grab_next_value_seed(seed),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_size_hint(&self, state: &__Durum3<'de>) -> ::core::option::Option<usize> {
        match state {
            __Durum3::P0(it) => ::serde_core::de::SeqAccess::size_hint(it),
            __Durum3::P2(it) => ::serde_core::de::MapAccess::size_hint(it),
            _ => ::core::option::Option::None,
        }
    }
    #[inline]
    fn raw_variant<__T: ::serde_core::de::Grab<'de, Self>>(&mut self, state: &mut __Durum3<'de>, seed: __T) -> ::core::result::Result<__T::Value, Error> {
        match ::core::mem::replace(state, __Durum3::__Bos(::core::marker::PhantomData)) {
            __Durum3::P1(it) => { let (__v, __w) = it.__grab_variant_seed(seed)?; *state = ::core::convert::From::from(__w); ::core::result::Result::Ok(__v) }
            __Durum3::P2(it) => { let (__v, __w) = it.__grab_variant_seed(seed)?; *state = ::core::convert::From::from(__w); ::core::result::Result::Ok(__v) }
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_unit_variant(&mut self, state: __Durum3<'de>) -> ::core::result::Result<(), Error> {
        match state {
            __Durum3::P3(it) => ::serde_core::de::VariantAccess::unit_variant(it),
            __Durum3::P4(it) => ::serde_core::de::VariantAccess::unit_variant(it),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_newtype_variant<__T: ::serde_core::de::Grab<'de, Self>>(&mut self, state: __Durum3<'de>, seed: __T) -> ::core::result::Result<__T::Value, Error> {
        match state {
            __Durum3::P3(it) => (it).__grab_newtype_variant_seed(seed),
            __Durum3::P4(it) => ::serde_core::de::VariantAccess::newtype_variant_seed(it, ::serde_core::de::Seed(seed)),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_tuple_variant<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, state: __Durum3<'de>, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match state {
            __Durum3::P3(it) => ::serde_core::de::VariantAccess::tuple_variant(it, len, visitor),
            __Durum3::P4(it) => ::serde_core::de::VariantAccess::tuple_variant(it, len, ::serde_core::de::Host(visitor)),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_struct_variant<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, state: __Durum3<'de>, fields: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match state {
            __Durum3::P3(it) => ::serde_core::de::VariantAccess::struct_variant(it, fields, visitor),
            __Durum3::P4(it) => ::serde_core::de::VariantAccess::struct_variant(it, fields, ::serde_core::de::Host(visitor)),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    fn raw_is_human_readable(&self) -> bool { match self { _ => true } }
}


impl<'de> serde_core::de::IntoDeserializer<'de, Error> for ArrayDeserializer<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self::Deserializer {
        self
    }
}

pub(crate) struct ArraySeqAccess<'i> {
    iter: alloc::vec::IntoIter<Spanned<DeValue<'i>>>,
}

impl<'i> ArraySeqAccess<'i> {
    pub(crate) fn new(input: DeArray<'i>) -> Self {
        Self {
            iter: input.into_iter(),
        }
    }
}

impl<'de> serde_core::de::SeqAccess<'de> for ArraySeqAccess<'de> {
    type Error = Error;

    fn next_element_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, Self::Error>
    where
        T: serde_core::de::DeserializeSeed<'de>,
    {
        match self.iter.next() {
            Some(v) => {
                let span = v.span();
                let v = v.into_inner();
                seed.deserialize(crate::de::ValueDeserializer::with_parts(v, span))
                    .map(Some)
            }
            None => Ok(None),
        }
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.iter.len())
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ArraySeqAccess<'de>  {
    #[inline]
    pub fn __grab_next_element_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, Error>
    where
        T: ::serde_core::de::Grab<'de, crate::de::deserializer::array::__Yer3<'de>>,
    { #[allow(unused_imports)] use ::serde_core::de::{DeserializeSeed as _, Grab as _}; 
        match self.iter.next() {
            Some(v) => {
                let span = v.span();
                let v = v.into_inner();
                ::serde_core::de::Grab::grab(seed, &mut <crate::de::deserializer::array::__Yer3<'_> as ::core::convert::From<_>>::from(crate::de::ValueDeserializer::with_parts(v, span)))
                    .map(Some)
            }
            None => Ok(None),
        }
    }
}

