use serde_core::de::IntoDeserializer;

use crate::de::DeString;
use crate::de::Error;

pub(crate) struct KeyDeserializer<'i> {
    span: Option<core::ops::Range<usize>>,
    key: DeString<'i>,
}

impl<'i> KeyDeserializer<'i> {
    pub(crate) fn new(key: DeString<'i>, span: Option<core::ops::Range<usize>>) -> Self {
        KeyDeserializer { span, key }
    }
}

impl<'de> IntoDeserializer<'de, Error> for KeyDeserializer<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self::Deserializer {
        self
    }
}

impl<'de> serde_core::de::Deserializer<'de> for KeyDeserializer<'de> {
    type Error = Error;
    type Raw = crate::de::deserializer::array::__Yer3<'de>;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        self.key.into_deserializer().deserialize_any(::serde_core::de::Host(visitor))
    }

    fn deserialize_bool<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        let key: bool = self.key.parse().map_err(serde_core::de::Error::custom)?;
        key.into_deserializer().deserialize_bool(::serde_core::de::Host(visitor))
    }

    fn deserialize_i8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        let key: i8 = self.key.parse().map_err(serde_core::de::Error::custom)?;
        key.into_deserializer().deserialize_i8(::serde_core::de::Host(visitor))
    }

    fn deserialize_i16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        let key: i16 = self.key.parse().map_err(serde_core::de::Error::custom)?;
        key.into_deserializer().deserialize_i16(::serde_core::de::Host(visitor))
    }

    fn deserialize_i32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        let key: i32 = self.key.parse().map_err(serde_core::de::Error::custom)?;
        key.into_deserializer().deserialize_i32(::serde_core::de::Host(visitor))
    }

    fn deserialize_i64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        let key: i64 = self.key.parse().map_err(serde_core::de::Error::custom)?;
        key.into_deserializer().deserialize_i64(::serde_core::de::Host(visitor))
    }

    fn deserialize_i128<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        let key: i128 = self.key.parse().map_err(serde_core::de::Error::custom)?;
        key.into_deserializer().deserialize_i128(::serde_core::de::Host(visitor))
    }

    fn deserialize_u8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        let key: u8 = self.key.parse().map_err(serde_core::de::Error::custom)?;
        key.into_deserializer().deserialize_u8(::serde_core::de::Host(visitor))
    }

    fn deserialize_u16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        let key: u16 = self.key.parse().map_err(serde_core::de::Error::custom)?;
        key.into_deserializer().deserialize_u16(::serde_core::de::Host(visitor))
    }

    fn deserialize_u32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        let key: u32 = self.key.parse().map_err(serde_core::de::Error::custom)?;
        key.into_deserializer().deserialize_u32(::serde_core::de::Host(visitor))
    }

    fn deserialize_u64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        let key: u64 = self.key.parse().map_err(serde_core::de::Error::custom)?;
        key.into_deserializer().deserialize_u64(::serde_core::de::Host(visitor))
    }

    fn deserialize_u128<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        let key: u128 = self.key.parse().map_err(serde_core::de::Error::custom)?;
        key.into_deserializer().deserialize_u128(::serde_core::de::Host(visitor))
    }

    fn deserialize_char<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        let key: char = self.key.parse().map_err(serde_core::de::Error::custom)?;
        key.into_deserializer().deserialize_char(::serde_core::de::Host(visitor))
    }

    fn deserialize_str<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        match self.key {
            DeString::Borrowed(s) => visitor.take(::serde_core::de::Take::BorrowedStr(s)),
            DeString::Owned(s) => visitor.take(::serde_core::de::Take::String(s)),
        }
    }

    fn deserialize_enum<V>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        let _ = name;
        let _ = variants;
        { let (__d, __s) = (&mut crate::de::deserializer::array::__Yer3::__bos(), <crate::de::deserializer::array::__Durum3<'_> as ::core::convert::From<_>>::from(self)); visitor.take_whole(__d, __s, ::serde_core::de::Whole::Enum) }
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
            if let Some(span) = self.span.clone() {
                return ::serde_core::de::Host(visitor).visit_map(super::SpannedDeserializer::new(self.key, span));
            } else {
                return Err(Error::custom("value is missing a span", None));
            }
        }
        self.deserialize_any(visitor)
    }

    fn deserialize_newtype_struct<V>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        visitor.take_over(&mut <crate::de::deserializer::array::__Yer3<'_> as ::core::convert::From<_>>::from(self), ::serde_core::de::Over::Newtype)
    }

    serde_core::forward_to_deserialize_any! {
        f32 f64 seq string
        bytes byte_buf map option unit
        ignored_any unit_struct tuple_struct tuple identifier
    }
}

impl<'de> serde_core::de::EnumAccess<'de> for KeyDeserializer<'de> {
    type Error = Error;
    type Variant = UnitOnly<Self::Error>;

    fn variant_seed<T>(self, seed: T) -> Result<(T::Value, Self::Variant), Self::Error>
    where
        T: serde_core::de::DeserializeSeed<'de>,
    {
        seed.deserialize(self).map(unit_only)
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> KeyDeserializer<'de>  {
    #[inline]
    pub fn __grab_variant_seed<T>(self, seed: T) -> Result<(T::Value, UnitOnly<Error>), Error>
    where
        T: ::serde_core::de::Grab<'de, crate::de::deserializer::array::__Yer3<'de>>,
    { #[allow(unused_imports)] use ::serde_core::de::{DeserializeSeed as _, Grab as _}; 
        ::serde_core::de::Grab::grab(seed, &mut <crate::de::deserializer::array::__Yer3<'_> as ::core::convert::From<_>>::from(self)).map(unit_only)
    }
}


pub(crate) struct UnitOnly<E> {
    marker: core::marker::PhantomData<E>,
}

fn unit_only<T, E>(t: T) -> (T, UnitOnly<E>) {
    (
        t,
        UnitOnly {
            marker: core::marker::PhantomData,
        },
    )
}

impl<'de, E> serde_core::de::VariantAccess<'de> for UnitOnly<E>
where
    E: serde_core::de::Error,
{
    type Error = E;
    type Raw = ::serde_core::de::NoRaw<Self::Error>;

    fn unit_variant(self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn newtype_variant_seed<T>(self, _seed: T) -> Result<T::Value, Self::Error>
    where
        T: serde_core::de::DeserializeSeed<'de>,
    {
        Err(serde_core::de::Error::invalid_type(
            serde_core::de::Unexpected::UnitVariant,
            &"newtype variant",
        ))
    }

    fn tuple_variant<V>(self, _len: usize, _visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    {
        Err(serde_core::de::Error::invalid_type(
            serde_core::de::Unexpected::UnitVariant,
            &"tuple variant",
        ))
    }

    fn struct_variant<V>(
        self,
        _fields: &'static [&'static str],
        _visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    {
        Err(serde_core::de::Error::invalid_type(
            serde_core::de::Unexpected::UnitVariant,
            &"struct variant",
        ))
    }
}
