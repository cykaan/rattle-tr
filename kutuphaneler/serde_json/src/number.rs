use crate::de::ParserNumber;
use crate::error::Error;
#[cfg(feature = "arbitrary_precision")]
use crate::error::ErrorCode;
#[cfg(feature = "arbitrary_precision")]
use alloc::borrow::ToOwned;
#[cfg(feature = "arbitrary_precision")]
use alloc::string::{String, ToString};
use core::fmt::{self, Debug, Display};
#[cfg(not(feature = "arbitrary_precision"))]
use core::hash::{Hash, Hasher};
use serde::de::{self, Unexpected, Visitor};
#[cfg(feature = "arbitrary_precision")]
use serde::de::{IntoDeserializer, MapAccess};
use serde::{forward_to_deserialize_any, Deserialize, Deserializer, Serialize, Serializer};

#[cfg(feature = "arbitrary_precision")]
pub(crate) const TOKEN: &str = "$serde_json::private::Number";

/// Represents a JSON number, whether integer or floating point.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Number {
    n: N,
}

#[cfg(not(feature = "arbitrary_precision"))]
#[derive(Copy, Clone)]
enum N {
    PosInt(u64),
    /// Always less than zero.
    NegInt(i64),
    /// Always finite.
    Float(f64),
}

#[cfg(not(feature = "arbitrary_precision"))]
impl PartialEq for N {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (N::PosInt(a), N::PosInt(b)) => a == b,
            (N::NegInt(a), N::NegInt(b)) => a == b,
            (N::Float(a), N::Float(b)) => a == b,
            _ => false,
        }
    }
}

// Implementing Eq is fine since any float values are always finite.
#[cfg(not(feature = "arbitrary_precision"))]
impl Eq for N {}

#[cfg(not(feature = "arbitrary_precision"))]
impl Hash for N {
    fn hash<H: Hasher>(&self, h: &mut H) {
        match *self {
            N::PosInt(i) => i.hash(h),
            N::NegInt(i) => i.hash(h),
            N::Float(f) => {
                if f == 0.0f64 {
                    // There are 2 zero representations, +0 and -0, which
                    // compare equal but have different bits. We use the +0 hash
                    // for both so that hash(+0) == hash(-0).
                    0.0f64.to_bits().hash(h);
                } else {
                    f.to_bits().hash(h);
                }
            }
        }
    }
}

#[cfg(feature = "arbitrary_precision")]
type N = String;

impl Number {
    /// Returns true if the `Number` is an integer between `i64::MIN` and
    /// `i64::MAX`.
    ///
    /// For any Number on which `is_i64` returns true, `as_i64` is guaranteed to
    /// return the integer value.
    pub fn is_i64(&self) -> bool {
        #[cfg(not(feature = "arbitrary_precision"))]
        match self.n {
            N::PosInt(v) => v <= i64::MAX as u64,
            N::NegInt(_) => true,
            N::Float(_) => false,
        }
        #[cfg(feature = "arbitrary_precision")]
        self.as_i64().is_some()
    }

    /// Returns true if the `Number` is an integer between zero and `u64::MAX`.
    ///
    /// For any Number on which `is_u64` returns true, `as_u64` is guaranteed to
    /// return the integer value.
    pub fn is_u64(&self) -> bool {
        #[cfg(not(feature = "arbitrary_precision"))]
        match self.n {
            N::PosInt(_) => true,
            N::NegInt(_) | N::Float(_) => false,
        }
        #[cfg(feature = "arbitrary_precision")]
        self.as_u64().is_some()
    }

    /// Returns true if the `Number` can be represented by f64.
    ///
    /// For any Number on which `is_f64` returns true, `as_f64` is guaranteed to
    /// return the floating point value.
    ///
    /// Currently this function returns true if and only if both `is_i64` and
    /// `is_u64` return false but this is not a guarantee in the future.
    pub fn is_f64(&self) -> bool {
        #[cfg(not(feature = "arbitrary_precision"))]
        match self.n {
            N::Float(_) => true,
            N::PosInt(_) | N::NegInt(_) => false,
        }
        #[cfg(feature = "arbitrary_precision")]
        {
            for c in self.n.chars() {
                if c == '.' || c == 'e' || c == 'E' {
                    return self.n.parse::<f64>().is_ok_and(f64::is_finite);
                }
            }
            false
        }
    }

    /// If the `Number` is an integer, represent it as i64 if possible. Returns
    /// None otherwise.
    pub fn as_i64(&self) -> Option<i64> {
        #[cfg(not(feature = "arbitrary_precision"))]
        match self.n {
            N::PosInt(n) => {
                if n <= i64::MAX as u64 {
                    Some(n as i64)
                } else {
                    None
                }
            }
            N::NegInt(n) => Some(n),
            N::Float(_) => None,
        }
        #[cfg(feature = "arbitrary_precision")]
        self.n.parse().ok()
    }

    /// If the `Number` is an integer, represent it as u64 if possible. Returns
    /// None otherwise.
    pub fn as_u64(&self) -> Option<u64> {
        #[cfg(not(feature = "arbitrary_precision"))]
        match self.n {
            N::PosInt(n) => Some(n),
            N::NegInt(_) | N::Float(_) => None,
        }
        #[cfg(feature = "arbitrary_precision")]
        self.n.parse().ok()
    }

    /// Represents the number as f64 if possible. Returns None otherwise.
    pub fn as_f64(&self) -> Option<f64> {
        #[cfg(not(feature = "arbitrary_precision"))]
        match self.n {
            N::PosInt(n) => Some(n as f64),
            N::NegInt(n) => Some(n as f64),
            N::Float(n) => Some(n),
        }
        #[cfg(feature = "arbitrary_precision")]
        self.n.parse::<f64>().ok().filter(|float| float.is_finite())
    }

    /// Converts a finite `f64` to a `Number`. Infinite or NaN values are not JSON
    /// numbers.
    ///
    /// ```
    /// # use serde_json::Number;
    /// #
    /// assert!(Number::from_f64(256.0).is_some());
    ///
    /// assert!(Number::from_f64(f64::NAN).is_none());
    /// ```
    pub fn from_f64(f: f64) -> Option<Number> {
        if f.is_finite() {
            let n = {
                #[cfg(not(feature = "arbitrary_precision"))]
                {
                    N::Float(f)
                }
                #[cfg(feature = "arbitrary_precision")]
                {
                    zmij::Buffer::new().format_finite(f).to_owned()
                }
            };
            Some(Number { n })
        } else {
            None
        }
    }

    /// If the `Number` is an integer, represent it as i128 if possible. Returns
    /// None otherwise.
    pub fn as_i128(&self) -> Option<i128> {
        #[cfg(not(feature = "arbitrary_precision"))]
        match self.n {
            N::PosInt(n) => Some(n as i128),
            N::NegInt(n) => Some(n as i128),
            N::Float(_) => None,
        }
        #[cfg(feature = "arbitrary_precision")]
        self.n.parse().ok()
    }

    /// If the `Number` is an integer, represent it as u128 if possible. Returns
    /// None otherwise.
    pub fn as_u128(&self) -> Option<u128> {
        #[cfg(not(feature = "arbitrary_precision"))]
        match self.n {
            N::PosInt(n) => Some(n as u128),
            N::NegInt(_) | N::Float(_) => None,
        }
        #[cfg(feature = "arbitrary_precision")]
        self.n.parse().ok()
    }

    /// Converts an `i128` to a `Number`. Numbers smaller than i64::MIN or
    /// larger than u64::MAX can only be represented in `Number` if serde_json's
    /// "arbitrary_precision" feature is enabled.
    ///
    /// ```
    /// # use serde_json::Number;
    /// #
    /// assert!(Number::from_i128(256).is_some());
    /// ```
    pub fn from_i128(i: i128) -> Option<Number> {
        let n = {
            #[cfg(not(feature = "arbitrary_precision"))]
            {
                if let Ok(u) = u64::try_from(i) {
                    N::PosInt(u)
                } else if let Ok(i) = i64::try_from(i) {
                    N::NegInt(i)
                } else {
                    return None;
                }
            }
            #[cfg(feature = "arbitrary_precision")]
            {
                i.to_string()
            }
        };
        Some(Number { n })
    }

    /// Converts a `u128` to a `Number`. Numbers greater than u64::MAX can only
    /// be represented in `Number` if serde_json's "arbitrary_precision" feature
    /// is enabled.
    ///
    /// ```
    /// # use serde_json::Number;
    /// #
    /// assert!(Number::from_u128(256).is_some());
    /// ```
    pub fn from_u128(i: u128) -> Option<Number> {
        let n = {
            #[cfg(not(feature = "arbitrary_precision"))]
            {
                if let Ok(u) = u64::try_from(i) {
                    N::PosInt(u)
                } else {
                    return None;
                }
            }
            #[cfg(feature = "arbitrary_precision")]
            {
                i.to_string()
            }
        };
        Some(Number { n })
    }

    /// Returns the JSON representation that this Number was parsed from.
    ///
    /// When parsing with serde_json's `arbitrary_precision` feature enabled,
    /// positive exponents are normalized to include an explicit `+` sign so
    /// that `1e140` becomes `1e+140`.
    ///
    /// For numbers constructed not via parsing, such as by `From<i32>`, returns
    /// the JSON representation that serde\_json would serialize for this
    /// number.
    ///
    /// ```
    /// # use serde_json::Number;
    /// for value in [
    ///     "7",
    ///     "12.34",
    ///     "34e-56789",
    ///     "0.0123456789000000012345678900000001234567890000123456789",
    ///     "343412345678910111213141516171819202122232425262728293034",
    ///     "-343412345678910111213141516171819202122232425262728293031",
    /// ] {
    ///     let number: Number = serde_json::from_str(value).unwrap();
    ///     assert_eq!(number.as_str(), value);
    /// }
    /// ```
    #[cfg(feature = "arbitrary_precision")]
    #[cfg_attr(docsrs, doc(cfg(feature = "arbitrary_precision")))]
    pub fn as_str(&self) -> &str {
        &self.n
    }

    pub(crate) fn as_f32(&self) -> Option<f32> {
        #[cfg(not(feature = "arbitrary_precision"))]
        match self.n {
            N::PosInt(n) => Some(n as f32),
            N::NegInt(n) => Some(n as f32),
            N::Float(n) => Some(n as f32).filter(|float| float.is_finite()),
        }
        #[cfg(feature = "arbitrary_precision")]
        self.n.parse::<f32>().ok().filter(|float| float.is_finite())
    }

    pub(crate) fn from_f32(f: f32) -> Option<Number> {
        if f.is_finite() {
            let n = {
                #[cfg(not(feature = "arbitrary_precision"))]
                {
                    N::Float(f as f64)
                }
                #[cfg(feature = "arbitrary_precision")]
                {
                    zmij::Buffer::new().format_finite(f).to_owned()
                }
            };
            Some(Number { n })
        } else {
            None
        }
    }
}

/// Not public API. Only tests use this.
#[cfg(feature = "arbitrary_precision")]
#[doc(hidden)]
pub trait NumberTestingExt {
    fn from_string_unchecked(n: String) -> Self;
}

#[cfg(feature = "arbitrary_precision")]
impl NumberTestingExt for Number {
    fn from_string_unchecked(n: String) -> Self {
        Number { n }
    }
}

impl Display for Number {
    #[cfg(not(feature = "arbitrary_precision"))]
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self.n {
            N::PosInt(u) => formatter.write_str(itoa::Buffer::new().format(u)),
            N::NegInt(i) => formatter.write_str(itoa::Buffer::new().format(i)),
            N::Float(f) => formatter.write_str(zmij::Buffer::new().format_finite(f)),
        }
    }

    #[cfg(feature = "arbitrary_precision")]
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        Display::fmt(&self.n, formatter)
    }
}

impl Debug for Number {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "Number({})", self)
    }
}

impl Serialize for Number {
    #[cfg(not(feature = "arbitrary_precision"))]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self.n {
            N::PosInt(u) => serializer.serialize_u64(u),
            N::NegInt(i) => serializer.serialize_i64(i),
            N::Float(f) => serializer.serialize_f64(f),
        }
    }

    #[cfg(feature = "arbitrary_precision")]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeStruct;

        let mut s = tri!(serializer.serialize_struct(TOKEN, 1));
        tri!(s.serialize_field(TOKEN, &self.n));
        s.end()
    }
}

impl<'de> Deserialize<'de> for Number {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Number, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct NumberVisitor;

        impl<'de> Visitor<'de> for NumberVisitor {
            type Value = Number;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a JSON number")
            }

            fn visit_i64<E>(self, value: i64) -> Result<Number, E> {
                Ok(value.into())
            }

            fn visit_i128<E>(self, value: i128) -> Result<Number, E>
            where
                E: de::Error,
            {
                Number::from_i128(value)
                    .ok_or_else(|| de::Error::custom("JSON number out of range"))
            }

            fn visit_u64<E>(self, value: u64) -> Result<Number, E> {
                Ok(value.into())
            }

            fn visit_u128<E>(self, value: u128) -> Result<Number, E>
            where
                E: de::Error,
            {
                Number::from_u128(value)
                    .ok_or_else(|| de::Error::custom("JSON number out of range"))
            }

            fn visit_f64<E>(self, value: f64) -> Result<Number, E>
            where
                E: de::Error,
            {
                Number::from_f64(value).ok_or_else(|| de::Error::custom("not a JSON number"))
            }

            #[cfg(feature = "arbitrary_precision")]
            fn visit_map<V>(self, mut visitor: V) -> Result<Number, V::Error>
            where
                V: de::MapAccess<'de>,
            {
                let value = tri!(visitor.next_key::<NumberKey>());
                if value.is_none() {
                    return Err(de::Error::invalid_type(Unexpected::Map, &self));
                }
                let v: NumberFromString = tri!(visitor.next_value());
                Ok(v.value)
            }
        }

        deserializer.deserialize_any(NumberVisitor)
    }
}

#[cfg(feature = "arbitrary_precision")]
struct NumberKey;

#[cfg(feature = "arbitrary_precision")]
impl<'de> de::Deserialize<'de> for NumberKey {
    fn deserialize<D>(deserializer: D) -> Result<NumberKey, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        struct FieldVisitor;

        impl<'de> de::Visitor<'de> for FieldVisitor {
            type Value = ();

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a valid number field")
            }

            fn visit_str<E>(self, s: &str) -> Result<(), E>
            where
                E: de::Error,
            {
                if s == TOKEN {
                    Ok(())
                } else {
                    Err(de::Error::custom("expected field with custom name"))
                }
            }
        }

        tri!(deserializer.deserialize_identifier(FieldVisitor));
        Ok(NumberKey)
    }
}

#[cfg(feature = "arbitrary_precision")]
pub struct NumberFromString {
    pub value: Number,
}

#[cfg(feature = "arbitrary_precision")]
impl<'de> de::Deserialize<'de> for NumberFromString {
    fn deserialize<D>(deserializer: D) -> Result<NumberFromString, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        struct Visitor;

        impl<'de> de::Visitor<'de> for Visitor {
            type Value = NumberFromString;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("string containing a number")
            }

            fn visit_str<E>(self, s: &str) -> Result<NumberFromString, E>
            where
                E: de::Error,
            {
                let n = tri!(s.parse().map_err(de::Error::custom));
                Ok(NumberFromString { value: n })
            }
        }

        deserializer.deserialize_str(Visitor)
    }
}

#[cfg(feature = "arbitrary_precision")]
fn invalid_number() -> Error {
    Error::syntax(ErrorCode::InvalidNumber, 0, 0)
}

macro_rules! deserialize_any {
    (@expand [$($num_string:tt)*]) => {
        #[cfg(not(feature = "arbitrary_precision"))]
        fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Error>
        where
            V: ::serde::de::Accept<'de, Self::Raw>,
        { #[allow(unused_imports)] use ::serde::de::Visitor as _; let visitor = ::serde::de::Host(visitor);
            match self.n {
                N::PosInt(u) => visitor.visit_u64(u),
                N::NegInt(i) => visitor.visit_i64(i),
                N::Float(f) => visitor.visit_f64(f),
            }
        }

        #[cfg(feature = "arbitrary_precision")]
        fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Error>
            where V: ::serde::de::Accept<'de, Self::Raw>
        { #[allow(unused_imports)] use ::serde::de::Visitor as _; let visitor = ::serde::de::Host(visitor);
            if let Some(u) = self.as_u64() {
                return visitor.visit_u64(u);
            } else if let Some(i) = self.as_i64() {
                return visitor.visit_i64(i);
            } else if let Some(u) = self.as_u128() {
                return visitor.visit_u128(u);
            } else if let Some(i) = self.as_i128() {
                return visitor.visit_i128(i);
            } else if let Some(f) = self.as_f64() {
                if zmij::Buffer::new().format_finite(f) == self.n {
                    return visitor.visit_f64(f);
                }
            }

            visitor.visit_map(NumberDeserializer {
                number: Some(self.$($num_string)*),
            })
        }
    };

    (owned) => {
        deserialize_any!(@expand [n]);
    };

    (ref) => {
        deserialize_any!(@expand [n.clone()]);
    };
}

macro_rules! deserialize_number {
    ($deserialize:ident => $visit:ident) => {
        #[cfg(not(feature = "arbitrary_precision"))]
        fn $deserialize<V>(self, visitor: V) -> Result<V::Value, Error>
        where
            V: ::serde::de::Accept<'de, Self::Raw>,
        { #[allow(unused_imports)] use ::serde::de::Visitor as _; let visitor = ::serde::de::Host(visitor);
            self.deserialize_any(visitor.0)
        }

        #[cfg(feature = "arbitrary_precision")]
        fn $deserialize<V>(self, visitor: V) -> Result<V::Value, Error>
        where
            V: ::serde::de::Accept<'de, Self::Raw>,
        { #[allow(unused_imports)] use ::serde::de::Visitor as _; let visitor = ::serde::de::Host(visitor);
            visitor.$visit(tri!(self.n.parse().map_err(|_| invalid_number())))
        }
    };
}

impl<'de> Deserializer<'de> for Number {
    type Error = Error;
    type Raw = crate::number::__Yer5<'de>;

    deserialize_any!(owned);

    deserialize_number!(deserialize_i8 => visit_i8);
    deserialize_number!(deserialize_i16 => visit_i16);
    deserialize_number!(deserialize_i32 => visit_i32);
    deserialize_number!(deserialize_i64 => visit_i64);
    deserialize_number!(deserialize_i128 => visit_i128);
    deserialize_number!(deserialize_u8 => visit_u8);
    deserialize_number!(deserialize_u16 => visit_u16);
    deserialize_number!(deserialize_u32 => visit_u32);
    deserialize_number!(deserialize_u64 => visit_u64);
    deserialize_number!(deserialize_u128 => visit_u128);
    deserialize_number!(deserialize_f32 => visit_f32);
    deserialize_number!(deserialize_f64 => visit_f64);

    forward_to_deserialize_any! {
        bool char str string bytes byte_buf option unit unit_struct
        newtype_struct seq tuple tuple_struct map struct enum identifier
        ignored_any
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub enum __Yer5<'de> {
    D0(::core::option::Option<crate::number::Number>),
    D1(::core::option::Option<crate::value::Value>),
    D2(::core::option::Option<crate::value::de::MapKeyDeserializer<'de>>),
    D3(::core::option::Option<crate::value::de::BorrowedCowStrDeserializer<'de>>),
    __Bos(::core::marker::PhantomData<&'de ()>),
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Yer5<'de> { #[inline] pub fn __bos() -> Self { __Yer5::__Bos(::core::marker::PhantomData) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::number::Number> for __Yer5<'de> { #[inline] fn from(it: crate::number::Number) -> Self { __Yer5::D0(::core::option::Option::Some(it)) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::Value> for __Yer5<'de> { #[inline] fn from(it: crate::value::Value) -> Self { __Yer5::D1(::core::option::Option::Some(it)) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::de::MapKeyDeserializer<'de>> for __Yer5<'de> { #[inline] fn from(it: crate::value::de::MapKeyDeserializer<'de>) -> Self { __Yer5::D2(::core::option::Option::Some(it)) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::de::BorrowedCowStrDeserializer<'de>> for __Yer5<'de> { #[inline] fn from(it: crate::value::de::BorrowedCowStrDeserializer<'de>) -> Self { __Yer5::D3(::core::option::Option::Some(it)) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub enum __Durum5<'de> {
    P0(crate::value::de::EnumDeserializer),
    P1(crate::value::de::VariantDeserializer),
    P2(crate::value::de::SeqDeserializer),
    P3(crate::value::de::MapDeserializer),
    P4(crate::value::de::EnumRefDeserializer<'de>),
    P5(crate::value::de::VariantRefDeserializer<'de>),
    P6(crate::value::de::SeqRefDeserializer<'de>),
    P7(crate::value::de::MapRefDeserializer<'de>),
    P8(crate::value::de::BorrowedCowStrDeserializer<'de>),
    P9(crate::value::de::UnitOnly),
    __Bos(::core::marker::PhantomData<&'de ()>),
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::de::EnumDeserializer> for __Durum5<'de> { #[inline] fn from(it: crate::value::de::EnumDeserializer) -> Self { __Durum5::P0(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri5<'de> for crate::value::de::EnumDeserializer { #[inline] fn __geri(s: __Durum5<'de>) -> Self { match s { __Durum5::P0(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::de::VariantDeserializer> for __Durum5<'de> { #[inline] fn from(it: crate::value::de::VariantDeserializer) -> Self { __Durum5::P1(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri5<'de> for crate::value::de::VariantDeserializer { #[inline] fn __geri(s: __Durum5<'de>) -> Self { match s { __Durum5::P1(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::de::SeqDeserializer> for __Durum5<'de> { #[inline] fn from(it: crate::value::de::SeqDeserializer) -> Self { __Durum5::P2(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri5<'de> for crate::value::de::SeqDeserializer { #[inline] fn __geri(s: __Durum5<'de>) -> Self { match s { __Durum5::P2(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::de::MapDeserializer> for __Durum5<'de> { #[inline] fn from(it: crate::value::de::MapDeserializer) -> Self { __Durum5::P3(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri5<'de> for crate::value::de::MapDeserializer { #[inline] fn __geri(s: __Durum5<'de>) -> Self { match s { __Durum5::P3(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::de::EnumRefDeserializer<'de>> for __Durum5<'de> { #[inline] fn from(it: crate::value::de::EnumRefDeserializer<'de>) -> Self { __Durum5::P4(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri5<'de> for crate::value::de::EnumRefDeserializer<'de> { #[inline] fn __geri(s: __Durum5<'de>) -> Self { match s { __Durum5::P4(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::de::VariantRefDeserializer<'de>> for __Durum5<'de> { #[inline] fn from(it: crate::value::de::VariantRefDeserializer<'de>) -> Self { __Durum5::P5(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri5<'de> for crate::value::de::VariantRefDeserializer<'de> { #[inline] fn __geri(s: __Durum5<'de>) -> Self { match s { __Durum5::P5(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::de::SeqRefDeserializer<'de>> for __Durum5<'de> { #[inline] fn from(it: crate::value::de::SeqRefDeserializer<'de>) -> Self { __Durum5::P6(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri5<'de> for crate::value::de::SeqRefDeserializer<'de> { #[inline] fn __geri(s: __Durum5<'de>) -> Self { match s { __Durum5::P6(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::de::MapRefDeserializer<'de>> for __Durum5<'de> { #[inline] fn from(it: crate::value::de::MapRefDeserializer<'de>) -> Self { __Durum5::P7(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri5<'de> for crate::value::de::MapRefDeserializer<'de> { #[inline] fn __geri(s: __Durum5<'de>) -> Self { match s { __Durum5::P7(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::de::BorrowedCowStrDeserializer<'de>> for __Durum5<'de> { #[inline] fn from(it: crate::value::de::BorrowedCowStrDeserializer<'de>) -> Self { __Durum5::P8(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri5<'de> for crate::value::de::BorrowedCowStrDeserializer<'de> { #[inline] fn __geri(s: __Durum5<'de>) -> Self { match s { __Durum5::P8(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::de::UnitOnly> for __Durum5<'de> { #[inline] fn from(it: crate::value::de::UnitOnly) -> Self { __Durum5::P9(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri5<'de> for crate::value::de::UnitOnly { #[inline] fn __geri(s: __Durum5<'de>) -> Self { match s { __Durum5::P9(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub trait __Geri5<'de>: Sized { fn __geri(s: __Durum5<'de>) -> Self; }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::serde::de::Raw<'de> for __Yer5<'de> {
    type Error = Error;
    type State = __Durum5<'de>;
    #[inline]
    fn raw_any<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_any(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_any(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_any(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_any(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_any<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_any(visitor) }
    #[inline]
    fn raw_bool<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_bool(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_bool(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_bool(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_bool(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_bool<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_bool(visitor) }
    #[inline]
    fn raw_i8<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i8(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i8(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i8(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i8(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i8<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_i8(visitor) }
    #[inline]
    fn raw_i16<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i16(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i16(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i16(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i16(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i16<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_i16(visitor) }
    #[inline]
    fn raw_i32<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i32(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i32(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i32(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i32(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i32<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_i32(visitor) }
    #[inline]
    fn raw_i64<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i64(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i64(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i64(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i64(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i64<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_i64(visitor) }
    #[inline]
    fn raw_i128<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i128(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i128(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i128(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_i128(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i128<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_i128(visitor) }
    #[inline]
    fn raw_u8<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u8(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u8(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u8(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u8(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u8<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_u8(visitor) }
    #[inline]
    fn raw_u16<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u16(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u16(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u16(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u16(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u16<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_u16(visitor) }
    #[inline]
    fn raw_u32<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u32(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u32(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u32(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u32(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u32<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_u32(visitor) }
    #[inline]
    fn raw_u64<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u64(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u64(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u64(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u64(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u64<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_u64(visitor) }
    #[inline]
    fn raw_u128<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u128(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u128(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u128(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_u128(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u128<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_u128(visitor) }
    #[inline]
    fn raw_f32<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_f32(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_f32(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_f32(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_f32(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_f32<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_f32(visitor) }
    #[inline]
    fn raw_f64<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_f64(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_f64(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_f64(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_f64(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_f64<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_f64(visitor) }
    #[inline]
    fn raw_char<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_char(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_char(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_char(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_char(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_char<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_char(visitor) }
    #[inline]
    fn raw_str<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_str(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_str(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_str(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_str(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_str<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_str(visitor) }
    #[inline]
    fn raw_string<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_string(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_string(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_string(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_string(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_string<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_string(visitor) }
    #[inline]
    fn raw_bytes<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_bytes(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_bytes(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_bytes(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_bytes(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_bytes<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_bytes(visitor) }
    #[inline]
    fn raw_byte_buf<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_byte_buf(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_byte_buf(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_byte_buf(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_byte_buf(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_byte_buf<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_byte_buf(visitor) }
    #[inline]
    fn raw_option<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_option(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_option(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_option(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_option(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_option<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_option(visitor) }
    #[inline]
    fn raw_unit<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_unit(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_unit(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_unit(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_unit(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_unit<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_unit(visitor) }
    #[inline]
    fn raw_unit_struct<__V: ::serde::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_unit_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_unit_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_unit_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_unit_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_unit_struct<__V: ::serde::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_unit_struct(name, visitor) }
    #[inline]
    fn raw_newtype_struct<__V: ::serde::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_newtype_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_newtype_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_newtype_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_newtype_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_newtype_struct<__V: ::serde::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_newtype_struct(name, visitor) }
    #[inline]
    fn raw_seq<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_seq(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_seq(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_seq(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_seq(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_seq<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_seq(visitor) }
    #[inline]
    fn raw_tuple<__V: ::serde::de::Accept<'de, Self>>(&mut self, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_tuple(it, len, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_tuple(it, len, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_tuple(it, len, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_tuple(it, len, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_tuple<__V: ::serde::de::Accept<'de, Self>>(&mut self, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_tuple(len, visitor) }
    #[inline]
    fn raw_tuple_struct<__V: ::serde::de::Accept<'de, Self>>(&mut self, name: &'static str, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_tuple_struct(it, name, len, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_tuple_struct(it, name, len, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_tuple_struct(it, name, len, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_tuple_struct(it, name, len, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_tuple_struct<__V: ::serde::de::Accept<'de, Self>>(&mut self, name: &'static str, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_tuple_struct(name, len, visitor) }
    #[inline]
    fn raw_map<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_map(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_map(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_map(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_map(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_map<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_map(visitor) }
    #[inline]
    fn raw_struct<__V: ::serde::de::Accept<'de, Self>>(&mut self, name: &'static str, fields: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_struct(it, name, fields, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_struct(it, name, fields, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_struct(it, name, fields, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_struct(it, name, fields, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_struct<__V: ::serde::de::Accept<'de, Self>>(&mut self, name: &'static str, fields: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_struct(name, fields, visitor) }
    #[inline]
    fn raw_enum<__V: ::serde::de::Accept<'de, Self>>(&mut self, name: &'static str, variants: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_enum(it, name, variants, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_enum(it, name, variants, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_enum(it, name, variants, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_enum(it, name, variants, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_enum<__V: ::serde::de::Accept<'de, Self>>(&mut self, name: &'static str, variants: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_enum(name, variants, visitor) }
    #[inline]
    fn raw_identifier<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_identifier(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_identifier(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_identifier(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_identifier(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_identifier<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_identifier(visitor) }
    #[inline]
    fn raw_ignored_any<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match self {
            __Yer5::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_ignored_any(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D1(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_ignored_any(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D2(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_ignored_any(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            __Yer5::D3(it) => match it.take() { ::core::option::Option::Some(it) => ::serde::de::Deserializer::deserialize_ignored_any(it, visitor), _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_ignored_any<__V: ::serde::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, Error> { self.raw_ignored_any(visitor) }
    #[inline]
    fn raw_next_element<__T: ::serde::de::Grab<'de, Self>>(&mut self, state: &mut __Durum5<'de>, seed: __T) -> ::core::result::Result<::core::option::Option<__T::Value>, Error> {
        match state {
            __Durum5::P2(it) => it.__grab_next_element_seed(seed),
            __Durum5::P6(it) => it.__grab_next_element_seed(seed),
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_next_key<__T: ::serde::de::Grab<'de, Self>>(&mut self, state: &mut __Durum5<'de>, seed: __T) -> ::core::result::Result<::core::option::Option<__T::Value>, Error> {
        match state {
            __Durum5::P3(it) => it.__grab_next_key_seed(seed),
            __Durum5::P7(it) => it.__grab_next_key_seed(seed),
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_next_value<__T: ::serde::de::Grab<'de, Self>>(&mut self, state: &mut __Durum5<'de>, seed: __T) -> ::core::result::Result<__T::Value, Error> {
        match state {
            __Durum5::P3(it) => it.__grab_next_value_seed(seed),
            __Durum5::P7(it) => it.__grab_next_value_seed(seed),
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_size_hint(&self, state: &__Durum5<'de>) -> ::core::option::Option<usize> {
        match state {
            __Durum5::P2(it) => ::serde::de::SeqAccess::size_hint(it),
            __Durum5::P3(it) => ::serde::de::MapAccess::size_hint(it),
            __Durum5::P6(it) => ::serde::de::SeqAccess::size_hint(it),
            __Durum5::P7(it) => ::serde::de::MapAccess::size_hint(it),
            _ => ::core::option::Option::None,
        }
    }
    #[inline]
    fn raw_variant<__T: ::serde::de::Grab<'de, Self>>(&mut self, state: &mut __Durum5<'de>, seed: __T) -> ::core::result::Result<__T::Value, Error> {
        match ::core::mem::replace(state, __Durum5::__Bos(::core::marker::PhantomData)) {
            __Durum5::P0(it) => { let (__v, __w) = it.__grab_variant_seed(seed)?; *state = ::core::convert::From::from(__w); ::core::result::Result::Ok(__v) }
            __Durum5::P4(it) => { let (__v, __w) = it.__grab_variant_seed(seed)?; *state = ::core::convert::From::from(__w); ::core::result::Result::Ok(__v) }
            __Durum5::P8(it) => { let (__v, __w) = it.__grab_variant_seed(seed)?; *state = ::core::convert::From::from(__w); ::core::result::Result::Ok(__v) }
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_unit_variant(&mut self, state: __Durum5<'de>) -> ::core::result::Result<(), Error> {
        match state {
            __Durum5::P1(it) => ::serde::de::VariantAccess::unit_variant(it),
            __Durum5::P5(it) => ::serde::de::VariantAccess::unit_variant(it),
            __Durum5::P9(it) => ::serde::de::VariantAccess::unit_variant(it),
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_newtype_variant<__T: ::serde::de::Grab<'de, Self>>(&mut self, state: __Durum5<'de>, seed: __T) -> ::core::result::Result<__T::Value, Error> {
        match state {
            __Durum5::P1(it) => (it).__grab_newtype_variant_seed(seed),
            __Durum5::P5(it) => (it).__grab_newtype_variant_seed(seed),
            __Durum5::P9(it) => (it).__grab_newtype_variant_seed(seed),
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_tuple_variant<__V: ::serde::de::Accept<'de, Self>>(&mut self, state: __Durum5<'de>, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match state {
            __Durum5::P1(it) => ::serde::de::VariantAccess::tuple_variant(it, len, visitor),
            __Durum5::P5(it) => ::serde::de::VariantAccess::tuple_variant(it, len, visitor),
            __Durum5::P9(it) => ::serde::de::VariantAccess::tuple_variant(it, len, visitor),
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_struct_variant<__V: ::serde::de::Accept<'de, Self>>(&mut self, state: __Durum5<'de>, fields: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, Error> {
        match state {
            __Durum5::P1(it) => ::serde::de::VariantAccess::struct_variant(it, fields, visitor),
            __Durum5::P5(it) => ::serde::de::VariantAccess::struct_variant(it, fields, visitor),
            __Durum5::P9(it) => ::serde::de::VariantAccess::struct_variant(it, fields, visitor),
            _ => ::core::result::Result::Err(::serde::de::Error::custom("a value was used out of order")),
        }
    }
    fn raw_is_human_readable(&self) -> bool { match self { _ => true } }
}


impl<'de> Deserializer<'de> for &Number {
    type Error = Error;
    type Raw = ::serde::de::NoRaw<Self::Error>;

    deserialize_any!(ref);

    deserialize_number!(deserialize_i8 => visit_i8);
    deserialize_number!(deserialize_i16 => visit_i16);
    deserialize_number!(deserialize_i32 => visit_i32);
    deserialize_number!(deserialize_i64 => visit_i64);
    deserialize_number!(deserialize_i128 => visit_i128);
    deserialize_number!(deserialize_u8 => visit_u8);
    deserialize_number!(deserialize_u16 => visit_u16);
    deserialize_number!(deserialize_u32 => visit_u32);
    deserialize_number!(deserialize_u64 => visit_u64);
    deserialize_number!(deserialize_u128 => visit_u128);
    deserialize_number!(deserialize_f32 => visit_f32);
    deserialize_number!(deserialize_f64 => visit_f64);

    forward_to_deserialize_any! {
        bool char str string bytes byte_buf option unit unit_struct
        newtype_struct seq tuple tuple_struct map struct enum identifier
        ignored_any
    }
}

#[cfg(feature = "arbitrary_precision")]
pub(crate) struct NumberDeserializer {
    pub number: Option<String>,
}

#[cfg(feature = "arbitrary_precision")]
impl<'de> MapAccess<'de> for NumberDeserializer {
    type Error = Error;

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Error>
    where
        K: de::DeserializeSeed<'de>,
    {
        if self.number.is_none() {
            return Ok(None);
        }
        seed.deserialize(NumberFieldDeserializer).map(Some)
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Error>
    where
        V: de::DeserializeSeed<'de>,
    {
        seed.deserialize(self.number.take().unwrap().into_deserializer())
    }
}

#[cfg(feature = "arbitrary_precision")]
struct NumberFieldDeserializer;

#[cfg(feature = "arbitrary_precision")]
impl<'de> Deserializer<'de> for NumberFieldDeserializer {
    type Error = Error;
    type Raw = ::serde::de::NoRaw<Self::Error>;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Error>
    where
        V: ::serde::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde::de::Visitor as _; let visitor = ::serde::de::Host(visitor);
        visitor.visit_borrowed_str(TOKEN)
    }

    forward_to_deserialize_any! {
        bool u8 u16 u32 u64 u128 i8 i16 i32 i64 i128 f32 f64 char str string seq
        bytes byte_buf map struct option unit newtype_struct ignored_any
        unit_struct tuple_struct tuple enum identifier
    }
}

impl From<ParserNumber> for Number {
    fn from(value: ParserNumber) -> Self {
        let n = match value {
            ParserNumber::F64(f) => {
                #[cfg(not(feature = "arbitrary_precision"))]
                {
                    N::Float(f)
                }
                #[cfg(feature = "arbitrary_precision")]
                {
                    zmij::Buffer::new().format_finite(f).to_owned()
                }
            }
            ParserNumber::U64(u) => {
                #[cfg(not(feature = "arbitrary_precision"))]
                {
                    N::PosInt(u)
                }
                #[cfg(feature = "arbitrary_precision")]
                {
                    itoa::Buffer::new().format(u).to_owned()
                }
            }
            ParserNumber::I64(i) => {
                #[cfg(not(feature = "arbitrary_precision"))]
                {
                    N::NegInt(i)
                }
                #[cfg(feature = "arbitrary_precision")]
                {
                    itoa::Buffer::new().format(i).to_owned()
                }
            }
            #[cfg(feature = "arbitrary_precision")]
            ParserNumber::String(s) => s,
        };
        Number { n }
    }
}

macro_rules! impl_from_unsigned {
    (
        $($ty:ty),*
    ) => {
        $(
            impl From<$ty> for Number {
                fn from(u: $ty) -> Self {
                    let n = {
                        #[cfg(not(feature = "arbitrary_precision"))]
                        { N::PosInt(u as u64) }
                        #[cfg(feature = "arbitrary_precision")]
                        {
                            itoa::Buffer::new().format(u).to_owned()
                        }
                    };
                    Number { n }
                }
            }
        )*
    };
}

macro_rules! impl_from_signed {
    (
        $($ty:ty),*
    ) => {
        $(
            impl From<$ty> for Number {
                fn from(i: $ty) -> Self {
                    let n = {
                        #[cfg(not(feature = "arbitrary_precision"))]
                        {
                            if i < 0 {
                                N::NegInt(i as i64)
                            } else {
                                N::PosInt(i as u64)
                            }
                        }
                        #[cfg(feature = "arbitrary_precision")]
                        {
                            itoa::Buffer::new().format(i).to_owned()
                        }
                    };
                    Number { n }
                }
            }
        )*
    };
}

impl_from_unsigned!(u8, u16, u32, u64, usize);
impl_from_signed!(i8, i16, i32, i64, isize);

#[cfg(feature = "arbitrary_precision")]
impl_from_unsigned!(u128);
#[cfg(feature = "arbitrary_precision")]
impl_from_signed!(i128);

impl Number {
    #[cfg(not(feature = "arbitrary_precision"))]
    #[cold]
    pub(crate) fn unexpected(&self) -> Unexpected {
        match self.n {
            N::PosInt(u) => Unexpected::Unsigned(u),
            N::NegInt(i) => Unexpected::Signed(i),
            N::Float(f) => Unexpected::Float(f),
        }
    }

    #[cfg(feature = "arbitrary_precision")]
    #[cold]
    pub(crate) fn unexpected(&self) -> Unexpected {
        Unexpected::Other("number")
    }
}
