//! Definition of a TOML [value][Value]

use alloc::collections::BTreeMap;
use alloc::vec;
use core::fmt;
use core::hash::Hash;
use core::mem::discriminant;
use core::ops;
#[cfg(feature = "std")]
use std::collections::HashMap;

use serde_core::de;
use serde_core::de::IntoDeserializer;
use serde_core::ser;

use crate::alloc_prelude::*;

pub use toml_datetime::{Date, Datetime, DatetimeParseError, Offset, Time};

/// Type representing a TOML array, payload of the `Value::Array` variant
pub type Array = Vec<Value>;

#[doc(no_inline)]
pub use crate::Table;

/// Representation of a TOML value.
#[derive(PartialEq, Clone, Debug)]
pub enum Value {
    /// Represents a TOML string
    String(String),
    /// Represents a TOML integer
    Integer(i64),
    /// Represents a TOML float
    Float(f64),
    /// Represents a TOML boolean
    Boolean(bool),
    /// Represents a TOML datetime
    Datetime(Datetime),
    /// Represents a TOML array
    Array(Array),
    /// Represents a TOML table
    Table(Table),
}

impl Value {
    /// Convert a `T` into `toml::Value` which is an enum that can represent
    /// any valid TOML data.
    ///
    /// This conversion can fail if `T`'s implementation of `Serialize` decides to
    /// fail, or if `T` contains a map with non-string keys.
    pub fn try_from<T>(value: T) -> Result<Self, crate::ser::Error>
    where
        T: ser::Serialize,
    {
        value.serialize(ValueSerializer)
    }

    /// Interpret a `toml::Value` as an instance of type `T`.
    ///
    /// This conversion can fail if the structure of the `Value` does not match the
    /// structure expected by `T`, for example if `T` is a struct type but the
    /// `Value` contains something other than a TOML table. It can also fail if the
    /// structure is correct but `T`'s implementation of `Deserialize` decides that
    /// something is wrong with the data, for example required struct fields are
    /// missing from the TOML map or some number is too big to fit in the expected
    /// primitive type.
    pub fn try_into<'de, T>(self) -> Result<T, crate::de::Error>
    where
        T: de::Deserialize<'de>,
    {
        de::Deserialize::deserialize(self)
    }

    /// Index into a TOML array or map. A string index can be used to access a
    /// value in a map, and a usize index can be used to access an element of an
    /// array.
    ///
    /// Returns `None` if the type of `self` does not match the type of the
    /// index, for example if the index is a string and `self` is an array or a
    /// number. Also returns `None` if the given key does not exist in the map
    /// or the given index is not within the bounds of the array.
    pub fn get<I: Index>(&self, index: I) -> Option<&Self> {
        index.index(self)
    }

    /// Mutably index into a TOML array or map. A string index can be used to
    /// access a value in a map, and a usize index can be used to access an
    /// element of an array.
    ///
    /// Returns `None` if the type of `self` does not match the type of the
    /// index, for example if the index is a string and `self` is an array or a
    /// number. Also returns `None` if the given key does not exist in the map
    /// or the given index is not within the bounds of the array.
    pub fn get_mut<I: Index>(&mut self, index: I) -> Option<&mut Self> {
        index.index_mut(self)
    }

    /// Extracts the integer value if it is an integer.
    pub fn as_integer(&self) -> Option<i64> {
        match *self {
            Self::Integer(i) => Some(i),
            _ => None,
        }
    }

    /// Tests whether this value is an integer.
    pub fn is_integer(&self) -> bool {
        self.as_integer().is_some()
    }

    /// Extracts the float value if it is a float.
    pub fn as_float(&self) -> Option<f64> {
        match *self {
            Self::Float(f) => Some(f),
            _ => None,
        }
    }

    /// Tests whether this value is a float.
    pub fn is_float(&self) -> bool {
        self.as_float().is_some()
    }

    /// Extracts the boolean value if it is a boolean.
    pub fn as_bool(&self) -> Option<bool> {
        match *self {
            Self::Boolean(b) => Some(b),
            _ => None,
        }
    }

    /// Tests whether this value is a boolean.
    pub fn is_bool(&self) -> bool {
        self.as_bool().is_some()
    }

    /// Extracts the string of this value if it is a string.
    pub fn as_str(&self) -> Option<&str> {
        match *self {
            Self::String(ref s) => Some(&**s),
            _ => None,
        }
    }

    /// Tests if this value is a string.
    pub fn is_str(&self) -> bool {
        self.as_str().is_some()
    }

    /// Extracts the datetime value if it is a datetime.
    ///
    /// Note that a parsed TOML value will only contain ISO 8601 dates. An
    /// example date is:
    ///
    /// ```notrust
    /// 1979-05-27T07:32:00Z
    /// ```
    pub fn as_datetime(&self) -> Option<&Datetime> {
        match *self {
            Self::Datetime(ref s) => Some(s),
            _ => None,
        }
    }

    /// Tests whether this value is a datetime.
    pub fn is_datetime(&self) -> bool {
        self.as_datetime().is_some()
    }

    /// Extracts the array value if it is an array.
    pub fn as_array(&self) -> Option<&Vec<Self>> {
        match *self {
            Self::Array(ref s) => Some(s),
            _ => None,
        }
    }

    /// Extracts the array value if it is an array.
    pub fn as_array_mut(&mut self) -> Option<&mut Vec<Self>> {
        match *self {
            Self::Array(ref mut s) => Some(s),
            _ => None,
        }
    }

    /// Tests whether this value is an array.
    pub fn is_array(&self) -> bool {
        self.as_array().is_some()
    }

    /// Extracts the table value if it is a table.
    pub fn as_table(&self) -> Option<&Table> {
        match *self {
            Self::Table(ref s) => Some(s),
            _ => None,
        }
    }

    /// Extracts the table value if it is a table.
    pub fn as_table_mut(&mut self) -> Option<&mut Table> {
        match *self {
            Self::Table(ref mut s) => Some(s),
            _ => None,
        }
    }

    /// Tests whether this value is a table.
    pub fn is_table(&self) -> bool {
        self.as_table().is_some()
    }

    /// Tests whether this and another value have the same type.
    pub fn same_type(&self, other: &Self) -> bool {
        discriminant(self) == discriminant(other)
    }

    /// Returns a human-readable representation of the type of this value.
    pub fn type_str(&self) -> &'static str {
        match *self {
            Self::String(..) => "string",
            Self::Integer(..) => "integer",
            Self::Float(..) => "float",
            Self::Boolean(..) => "boolean",
            Self::Datetime(..) => "datetime",
            Self::Array(..) => "array",
            Self::Table(..) => "table",
        }
    }
}

impl<I> ops::Index<I> for Value
where
    I: Index,
{
    type Output = Self;

    fn index(&self, index: I) -> &Self {
        self.get(index).expect("index not found")
    }
}

impl<I> ops::IndexMut<I> for Value
where
    I: Index,
{
    fn index_mut(&mut self, index: I) -> &mut Self {
        self.get_mut(index).expect("index not found")
    }
}

impl<'a> From<&'a str> for Value {
    #[inline]
    fn from(val: &'a str) -> Self {
        Self::String(val.to_owned())
    }
}

impl<V: Into<Self>> From<Vec<V>> for Value {
    fn from(val: Vec<V>) -> Self {
        Self::Array(val.into_iter().map(|v| v.into()).collect())
    }
}

impl<S: Into<String>, V: Into<Self>> From<BTreeMap<S, V>> for Value {
    fn from(val: BTreeMap<S, V>) -> Self {
        let table = val.into_iter().map(|(s, v)| (s.into(), v.into())).collect();

        Self::Table(table)
    }
}

#[cfg(feature = "std")]
impl<S: Into<String> + Hash + Eq, V: Into<Self>> From<HashMap<S, V>> for Value {
    fn from(val: HashMap<S, V>) -> Self {
        let table = val.into_iter().map(|(s, v)| (s.into(), v.into())).collect();

        Self::Table(table)
    }
}

macro_rules! impl_into_value {
    ($variant:ident : $T:ty) => {
        impl From<$T> for Value {
            #[inline]
            fn from(val: $T) -> Value {
                Value::$variant(val.into())
            }
        }
    };
}

impl_into_value!(String: String);
impl_into_value!(Integer: i64);
impl_into_value!(Integer: i32);
impl_into_value!(Integer: i8);
impl_into_value!(Integer: u8);
impl_into_value!(Integer: u32);
impl_into_value!(Float: f64);
impl_into_value!(Float: f32);
impl_into_value!(Boolean: bool);
impl_into_value!(Datetime: Datetime);
impl_into_value!(Table: Table);

/// Types that can be used to index a `toml::Value`
///
/// Currently this is implemented for `usize` to index arrays and `str` to index
/// tables.
///
/// This trait is sealed and not intended for implementation outside of the
/// `toml` crate.
pub trait Index: Sealed {
    #[doc(hidden)]
    fn index<'a>(&self, val: &'a Value) -> Option<&'a Value>;
    #[doc(hidden)]
    fn index_mut<'a>(&self, val: &'a mut Value) -> Option<&'a mut Value>;
}

/// An implementation detail that should not be implemented, this will change in
/// the future and break code otherwise.
#[doc(hidden)]
pub trait Sealed {}
impl Sealed for usize {}
impl Sealed for str {}
impl Sealed for String {}
#[cfg(not(feature = "rattle"))]
impl<T: Sealed + ?Sized> Sealed for &T {}
// rattle-tr: Rattle'da `Cow`/`Box` biçim biçim ayrı tip; asıl genel impl'in `str` biçimi (rust2rattle).
# [cfg (feature = "rattle")] impl Sealed for & str { }
// rattle-tr: Rattle'da `Cow`/`Box` biçim biçim ayrı tip; asıl genel impl'in `boyutlu` biçimi (rust2rattle).
# [cfg (feature = "rattle")] impl < __R2rT > Sealed for & __R2rT where __R2rT : Sealed { }

impl Index for usize {
    fn index<'a>(&self, val: &'a Value) -> Option<&'a Value> {
        match *val {
            Value::Array(ref a) => a.get(*self),
            _ => None,
        }
    }

    fn index_mut<'a>(&self, val: &'a mut Value) -> Option<&'a mut Value> {
        match *val {
            Value::Array(ref mut a) => a.get_mut(*self),
            _ => None,
        }
    }
}

impl Index for str {
    fn index<'a>(&self, val: &'a Value) -> Option<&'a Value> {
        match *val {
            Value::Table(ref a) => a.get(self),
            _ => None,
        }
    }

    fn index_mut<'a>(&self, val: &'a mut Value) -> Option<&'a mut Value> {
        match *val {
            Value::Table(ref mut a) => a.get_mut(self),
            _ => None,
        }
    }
}

impl Index for String {
    fn index<'a>(&self, val: &'a Value) -> Option<&'a Value> {
        self[..].index(val)
    }

    fn index_mut<'a>(&self, val: &'a mut Value) -> Option<&'a mut Value> {
        self[..].index_mut(val)
    }
}

#[cfg(not(feature = "rattle"))]
impl<T> Index for &T
where
    T: Index + ?Sized,
{
    fn index<'a>(&self, val: &'a Value) -> Option<&'a Value> {
        (**self).index(val)
    }

    fn index_mut<'a>(&self, val: &'a mut Value) -> Option<&'a mut Value> {
        (**self).index_mut(val)
    }
}
// rattle-tr: Rattle'da `Cow`/`Box` biçim biçim ayrı tip; asıl genel impl'in `str` biçimi (rust2rattle).
# [cfg (feature = "rattle")] impl Index for & str { fn index < 'a > (& self , val : & 'a Value) -> Option < & 'a Value > { (* * self) . index (val) } fn index_mut < 'a > (& self , val : & 'a mut Value) -> Option < & 'a mut Value > { (* * self) . index_mut (val) } }
// rattle-tr: Rattle'da `Cow`/`Box` biçim biçim ayrı tip; asıl genel impl'in `boyutlu` biçimi (rust2rattle).
# [cfg (feature = "rattle")] impl < __R2rT > Index for & __R2rT where __R2rT : Index { fn index < 'a > (& self , val : & 'a Value) -> Option < & 'a Value > { (* * self) . index (val) } fn index_mut < 'a > (& self , val : & 'a mut Value) -> Option < & 'a mut Value > { (* * self) . index_mut (val) } }

#[cfg(feature = "display")]
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use serde_core::Serialize as _;

        let mut output = String::new();
        let serializer = crate::ser::ValueSerializer::new(&mut output);
        self.serialize(serializer).unwrap();
        output.fmt(f)
    }
}

#[cfg(feature = "parse")]
impl core::str::FromStr for Value {
    type Err = crate::de::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use serde_core::Deserialize as _;
        Self::deserialize(crate::de::ValueDeserializer::parse(s)?)
    }
}

impl ser::Serialize for Value {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ser::Serializer,
    {
        match *self {
            Self::String(ref s) => serializer.serialize_str(s),
            Self::Integer(i) => serializer.serialize_i64(i),
            Self::Float(f) => serializer.serialize_f64(f),
            Self::Boolean(b) => serializer.serialize_bool(b),
            Self::Datetime(ref s) => s.serialize(serializer),
            Self::Array(ref a) => a.serialize(serializer),
            Self::Table(ref t) => t.serialize(serializer),
        }
    }
}

impl<'de> de::Deserialize<'de> for Value {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        struct ValueVisitor;

        impl<'de> de::Visitor<'de> for ValueVisitor {
            type Value = Value;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any valid TOML value")
            }

            fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
                Ok(Value::Boolean(value))
            }

            fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
                Ok(Value::Integer(value))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Value, E> {
                if i64::try_from(value).is_ok() {
                    Ok(Value::Integer(value as i64))
                } else {
                    Err(de::Error::custom("u64 value was too large"))
                }
            }

            fn visit_u32<E>(self, value: u32) -> Result<Value, E> {
                Ok(Value::Integer(value.into()))
            }

            fn visit_i32<E>(self, value: i32) -> Result<Value, E> {
                Ok(Value::Integer(value.into()))
            }

            fn visit_f64<E>(self, value: f64) -> Result<Value, E> {
                Ok(Value::Float(value))
            }

            fn visit_str<E>(self, value: &str) -> Result<Value, E> {
                Ok(Value::String(value.into()))
            }

            fn visit_string<E>(self, value: String) -> Result<Value, E> {
                Ok(Value::String(value))
            }

            fn visit_some<D>(self, deserializer: D) -> Result<Value, D::Error>
            where
                D: de::Deserializer<'de>,
            {
                de::Deserialize::deserialize(deserializer)
            }

            fn visit_seq<V>(self, mut visitor: V) -> Result<Value, V::Error>
            where
                V: de::SeqAccess<'de>,
            {
                let mut vec = Vec::new();
                while let Some(elem) = visitor.next_element()? {
                    vec.push(elem);
                }
                Ok(Value::Array(vec))
            }

            fn visit_map<V>(self, mut visitor: V) -> Result<Value, V::Error>
            where
                V: de::MapAccess<'de>,
            {
                let key = match toml_datetime::de::VisitMap::next_key_seed(&mut visitor)? {
                    Some(toml_datetime::de::VisitMap::Datetime(datetime)) => {
                        return Ok(Value::Datetime(datetime));
                    }
                    None => return Ok(Value::Table(Table::new())),
                    Some(toml_datetime::de::VisitMap::Key(key)) => key,
                };
                let mut map = Table::new();
                map.insert(key.into_owned(), visitor.next_value()?);
                while let Some(key) = visitor.next_key::<String>()? {
                    match map.entry(key) {
                        crate::map::Entry::Vacant(vacant) => {
                            vacant.insert(visitor.next_value()?);
                        }
                        crate::map::Entry::Occupied(occupied) => {
                            let key = occupied.key();
                            let msg = format!("duplicate key: `{key}`");
                            return Err(de::Error::custom(msg));
                        }
                    }
                }
                Ok(Value::Table(map))
            }
        }

        deserializer.deserialize_any(ValueVisitor)
    }
}

// This is wrapped by `Table` and any trait methods implemented here need to be wrapped there.
impl<'de> de::Deserializer<'de> for Value {
    type Error = crate::de::Error;
    type Raw = crate::value::__Yer4<'de>;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, crate::de::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        match self {
            Self::Boolean(v) => visitor.take(::serde_core::de::Take::Bool(v)),
            Self::Integer(n) => visitor.take(::serde_core::de::Take::I64(n)),
            Self::Float(n) => visitor.take(::serde_core::de::Take::F64(n)),
            Self::String(v) => visitor.take(::serde_core::de::Take::String(v)),
            Self::Datetime(v) => visitor.take(::serde_core::de::Take::String(v.to_string())),
            Self::Array(v) => {
                let len = v.len();
                let mut deserializer = SeqDeserializer::new(v);
                let seq = { let mut __s = <crate::value::__Durum4<'_> as ::core::convert::From<_>>::from(deserializer); let __o = visitor.take_lent(&mut crate::value::__Yer4::__bos(), &mut __s, ::serde_core::de::Walk::Seq); deserializer = crate::value::__Geri4::__geri(__s); __o }?;
                let remaining = deserializer.iter.len();
                if remaining == 0 {
                    Ok(seq)
                } else {
                    Err(de::Error::invalid_length(len, &"fewer elements in array"))
                }
            }
            Self::Table(v) => {
                let len = v.len();
                let mut deserializer = MapDeserializer::new(v);
                let map = { let mut __s = <crate::value::__Durum4<'_> as ::core::convert::From<_>>::from(deserializer); let __o = visitor.take_lent(&mut crate::value::__Yer4::__bos(), &mut __s, ::serde_core::de::Walk::Map); deserializer = crate::value::__Geri4::__geri(__s); __o }?;
                let remaining = deserializer.iter.len();
                if remaining == 0 {
                    Ok(map)
                } else {
                    Err(de::Error::invalid_length(len, &"fewer elements in map"))
                }
            }
        }
    }

    #[inline]
    fn deserialize_enum<V>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, crate::de::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        match self {
            Self::String(variant) => ::serde_core::de::Host(visitor).visit_enum(variant.into_deserializer()),
            Self::Table(variant) => {
                if variant.is_empty() {
                    Err(crate::de::Error::custom(
                        "wanted exactly 1 element, found 0 elements",
                        None,
                    ))
                } else if variant.len() != 1 {
                    Err(crate::de::Error::custom(
                        "wanted exactly 1 element, more than 1 element",
                        None,
                    ))
                } else {
                    let deserializer = MapDeserializer::new(variant);
                    { let (__d, __s) = (&mut crate::value::__Yer4::__bos(), <crate::value::__Durum4<'_> as ::core::convert::From<_>>::from(deserializer)); visitor.take_whole(__d, __s, ::serde_core::de::Whole::Enum) }
                }
            }
            _ => Err(de::Error::invalid_type(
                de::Unexpected::UnitVariant,
                &"string only",
            )),
        }
    }

    // `None` is interpreted as a missing field so be sure to implement `Some`
    // as a present field.
    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, crate::de::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        visitor.take_over(&mut <crate::value::__Yer4<'_> as ::core::convert::From<_>>::from(self), ::serde_core::de::Over::Some)
    }

    fn deserialize_newtype_struct<V>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, crate::de::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        visitor.take_over(&mut <crate::value::__Yer4<'_> as ::core::convert::From<_>>::from(self), ::serde_core::de::Over::Newtype)
    }

    fn deserialize_struct<V>(
        self,
        name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, crate::de::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        match (toml_datetime::de::is_datetime(name), self) {
            (true, Self::Datetime(v)) => {
                ::serde_core::de::Host(visitor).visit_map(toml_datetime::de::DatetimeDeserializer::new(v))
            }
            (_, value) => value.deserialize_any(visitor),
        }
    }

    serde_core::forward_to_deserialize_any! {
        bool u8 u16 u32 u64 i8 i16 i32 i64 f32 f64 char str string unit seq
        bytes byte_buf map unit_struct tuple_struct
        tuple ignored_any identifier
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub enum __Yer4<'de> {
    D0(::core::option::Option<crate::value::Value>),
    __Bos(::core::marker::PhantomData<&'de ()>),
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Yer4<'de> { #[inline] pub fn __bos() -> Self { __Yer4::__Bos(::core::marker::PhantomData) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::Value> for __Yer4<'de> { #[inline] fn from(it: crate::value::Value) -> Self { __Yer4::D0(::core::option::Option::Some(it)) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub enum __Durum4<'de> {
    P0(crate::value::SeqDeserializer),
    P1(crate::value::MapDeserializer),
    P2(crate::value::MapEnumDeserializer),
    __Bos(::core::marker::PhantomData<&'de ()>),
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::SeqDeserializer> for __Durum4<'de> { #[inline] fn from(it: crate::value::SeqDeserializer) -> Self { __Durum4::P0(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri4<'de> for crate::value::SeqDeserializer { #[inline] fn __geri(s: __Durum4<'de>) -> Self { match s { __Durum4::P0(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::MapDeserializer> for __Durum4<'de> { #[inline] fn from(it: crate::value::MapDeserializer) -> Self { __Durum4::P1(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri4<'de> for crate::value::MapDeserializer { #[inline] fn __geri(s: __Durum4<'de>) -> Self { match s { __Durum4::P1(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::core::convert::From<crate::value::MapEnumDeserializer> for __Durum4<'de> { #[inline] fn from(it: crate::value::MapEnumDeserializer) -> Self { __Durum4::P2(it) } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> __Geri4<'de> for crate::value::MapEnumDeserializer { #[inline] fn __geri(s: __Durum4<'de>) -> Self { match s { __Durum4::P2(it) => it, _ => ::core::unreachable!() } } }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub trait __Geri4<'de>: Sized { fn __geri(s: __Durum4<'de>) -> Self; }
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> ::serde_core::de::Raw<'de> for __Yer4<'de> {
    type Error = crate::de::Error;
    type State = __Durum4<'de>;
    #[inline]
    fn raw_any<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_any(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_any<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_any(visitor) }
    #[inline]
    fn raw_bool<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_bool(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_bool<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_bool(visitor) }
    #[inline]
    fn raw_i8<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i8(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i8<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_i8(visitor) }
    #[inline]
    fn raw_i16<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i16(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i16<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_i16(visitor) }
    #[inline]
    fn raw_i32<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i32<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_i32(visitor) }
    #[inline]
    fn raw_i64<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i64<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_i64(visitor) }
    #[inline]
    fn raw_i128<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_i128(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_i128<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_i128(visitor) }
    #[inline]
    fn raw_u8<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u8(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u8<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_u8(visitor) }
    #[inline]
    fn raw_u16<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u16(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u16<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_u16(visitor) }
    #[inline]
    fn raw_u32<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u32<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_u32(visitor) }
    #[inline]
    fn raw_u64<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u64<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_u64(visitor) }
    #[inline]
    fn raw_u128<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_u128(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_u128<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_u128(visitor) }
    #[inline]
    fn raw_f32<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_f32(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_f32<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_f32(visitor) }
    #[inline]
    fn raw_f64<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_f64(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_f64<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_f64(visitor) }
    #[inline]
    fn raw_char<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_char(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_char<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_char(visitor) }
    #[inline]
    fn raw_str<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_str(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_str<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_str(visitor) }
    #[inline]
    fn raw_string<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_string(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_string<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_string(visitor) }
    #[inline]
    fn raw_bytes<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_bytes(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_bytes<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_bytes(visitor) }
    #[inline]
    fn raw_byte_buf<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_byte_buf(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_byte_buf<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_byte_buf(visitor) }
    #[inline]
    fn raw_option<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_option(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_option<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_option(visitor) }
    #[inline]
    fn raw_unit<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_unit(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_unit<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_unit(visitor) }
    #[inline]
    fn raw_unit_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_unit_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_unit_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_unit_struct(name, visitor) }
    #[inline]
    fn raw_newtype_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_newtype_struct(it, name, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_newtype_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_newtype_struct(name, visitor) }
    #[inline]
    fn raw_seq<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_seq(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_seq<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_seq(visitor) }
    #[inline]
    fn raw_tuple<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_tuple(it, len, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_tuple<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_tuple(len, visitor) }
    #[inline]
    fn raw_tuple_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_tuple_struct(it, name, len, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_tuple_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_tuple_struct(name, len, visitor) }
    #[inline]
    fn raw_map<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_map(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_map<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_map(visitor) }
    #[inline]
    fn raw_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, fields: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_struct(it, name, fields, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_struct<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, fields: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_struct(name, fields, visitor) }
    #[inline]
    fn raw_enum<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, variants: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_enum(it, name, variants, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_enum<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, name: &'static str, variants: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_enum(name, variants, visitor) }
    #[inline]
    fn raw_identifier<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_identifier(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_identifier<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_identifier(visitor) }
    #[inline]
    fn raw_ignored_any<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match self {
            __Yer4::D0(it) => match it.take() { ::core::option::Option::Some(it) => ::serde_core::de::Deserializer::deserialize_ignored_any(it, visitor), _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")) },
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn key_ignored_any<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> { self.raw_ignored_any(visitor) }
    #[inline]
    fn raw_next_element<__T: ::serde_core::de::Grab<'de, Self>>(&mut self, state: &mut __Durum4<'de>, seed: __T) -> ::core::result::Result<::core::option::Option<__T::Value>, crate::de::Error> {
        match state {
            __Durum4::P0(it) => it.__grab_next_element_seed(seed),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_next_key<__T: ::serde_core::de::Grab<'de, Self>>(&mut self, state: &mut __Durum4<'de>, seed: __T) -> ::core::result::Result<::core::option::Option<__T::Value>, crate::de::Error> {
        match state {
            __Durum4::P1(it) => it.__grab_next_key_seed(seed),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_next_value<__T: ::serde_core::de::Grab<'de, Self>>(&mut self, state: &mut __Durum4<'de>, seed: __T) -> ::core::result::Result<__T::Value, crate::de::Error> {
        match state {
            __Durum4::P1(it) => it.__grab_next_value_seed(seed),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_size_hint(&self, state: &__Durum4<'de>) -> ::core::option::Option<usize> {
        match state {
            __Durum4::P0(it) => ::serde_core::de::SeqAccess::size_hint(it),
            __Durum4::P1(it) => ::serde_core::de::MapAccess::size_hint(it),
            _ => ::core::option::Option::None,
        }
    }
    #[inline]
    fn raw_variant<__T: ::serde_core::de::Grab<'de, Self>>(&mut self, state: &mut __Durum4<'de>, seed: __T) -> ::core::result::Result<__T::Value, crate::de::Error> {
        match ::core::mem::replace(state, __Durum4::__Bos(::core::marker::PhantomData)) {
            __Durum4::P1(it) => { let (__v, __w) = it.__grab_variant_seed(seed)?; *state = ::core::convert::From::from(__w); ::core::result::Result::Ok(__v) }
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_unit_variant(&mut self, state: __Durum4<'de>) -> ::core::result::Result<(), crate::de::Error> {
        match state {
            __Durum4::P2(it) => ::serde_core::de::VariantAccess::unit_variant(it),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_newtype_variant<__T: ::serde_core::de::Grab<'de, Self>>(&mut self, state: __Durum4<'de>, seed: __T) -> ::core::result::Result<__T::Value, crate::de::Error> {
        match state {
            __Durum4::P2(it) => (it).__grab_newtype_variant_seed(seed),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_tuple_variant<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, state: __Durum4<'de>, len: usize, visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match state {
            __Durum4::P2(it) => ::serde_core::de::VariantAccess::tuple_variant(it, len, visitor),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_struct_variant<__V: ::serde_core::de::Accept<'de, Self>>(&mut self, state: __Durum4<'de>, fields: &'static [&'static str], visitor: __V) -> ::core::result::Result<__V::Value, crate::de::Error> {
        match state {
            __Durum4::P2(it) => ::serde_core::de::VariantAccess::struct_variant(it, fields, visitor),
            _ => ::core::result::Result::Err(::serde_core::de::Error::custom("a value was used out of order")),
        }
    }
    fn raw_is_human_readable(&self) -> bool { match self { _ => true } }
}


pub(crate) struct SeqDeserializer {
    iter: vec::IntoIter<Value>,
}

impl SeqDeserializer {
    fn new(vec: Vec<Value>) -> Self {
        Self {
            iter: vec.into_iter(),
        }
    }
}

impl<'de> de::SeqAccess<'de> for SeqDeserializer {
    type Error = crate::de::Error;

    fn next_element_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, crate::de::Error>
    where
        T: de::DeserializeSeed<'de>,
    {
        match self.iter.next() {
            Some(value) => seed.deserialize(value).map(Some),
            None => Ok(None),
        }
    }

    fn size_hint(&self) -> Option<usize> {
        match self.iter.size_hint() {
            (lower, Some(upper)) if lower == upper => Some(upper),
            _ => None,
        }
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> SeqDeserializer  {
    #[inline]
    pub fn __grab_next_element_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, crate::de::Error>
    where
        T: ::serde_core::de::Grab<'de, crate::value::__Yer4<'de>>,
    { #[allow(unused_imports)] use ::serde_core::de::{DeserializeSeed as _, Grab as _}; 
        match self.iter.next() {
            Some(value) => ::serde_core::de::Grab::grab(seed, &mut <crate::value::__Yer4<'_> as ::core::convert::From<_>>::from(value)).map(Some),
            None => Ok(None),
        }
    }
}


pub(crate) struct MapDeserializer {
    iter: <Table as IntoIterator>::IntoIter,
    value: Option<(String, Value)>,
}

impl MapDeserializer {
    fn new(map: Table) -> Self {
        Self {
            iter: map.into_iter(),
            value: None,
        }
    }
}

impl<'de> de::MapAccess<'de> for MapDeserializer {
    type Error = crate::de::Error;

    fn next_key_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, crate::de::Error>
    where
        T: de::DeserializeSeed<'de>,
    {
        match self.iter.next() {
            Some((key, value)) => {
                self.value = Some((key.clone(), value));
                seed.deserialize(Value::String(key)).map(Some)
            }
            None => Ok(None),
        }
    }

    fn next_value_seed<T>(&mut self, seed: T) -> Result<T::Value, crate::de::Error>
    where
        T: de::DeserializeSeed<'de>,
    {
        let (key, res) = match self.value.take() {
            Some((key, value)) => (key, seed.deserialize(value)),
            None => return Err(de::Error::custom("value is missing")),
        };
        res.map_err(|mut error| {
            error.add_key(key);
            error
        })
    }

    fn size_hint(&self) -> Option<usize> {
        match self.iter.size_hint() {
            (lower, Some(upper)) if lower == upper => Some(upper),
            _ => None,
        }
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> MapDeserializer  {
    #[inline]
    pub fn __grab_next_key_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, crate::de::Error>
    where
        T: ::serde_core::de::Grab<'de, crate::value::__Yer4<'de>>,
    { #[allow(unused_imports)] use ::serde_core::de::{DeserializeSeed as _, Grab as _}; 
        match self.iter.next() {
            Some((key, value)) => {
                self.value = Some((key.clone(), value));
                ::serde_core::de::Grab::grab(seed, &mut <crate::value::__Yer4<'_> as ::core::convert::From<_>>::from(Value::String(key))).map(Some)
            }
            None => Ok(None),
        }
    }
}

#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> MapDeserializer  {
    #[inline]
    pub fn __grab_next_value_seed<T>(&mut self, seed: T) -> Result<T::Value, crate::de::Error>
    where
        T: ::serde_core::de::Grab<'de, crate::value::__Yer4<'de>>,
    { #[allow(unused_imports)] use ::serde_core::de::{DeserializeSeed as _, Grab as _}; 
        let (key, res) = match self.value.take() {
            Some((key, value)) => (key, ::serde_core::de::Grab::grab(seed, &mut <crate::value::__Yer4<'_> as ::core::convert::From<_>>::from(value))),
            None => return Err(de::Error::custom("value is missing")),
        };
        res.map_err(|mut error| {
            error.add_key(key);
            error
        })
    }
}


impl<'de> de::EnumAccess<'de> for MapDeserializer {
    type Error = crate::de::Error;
    type Variant = MapEnumDeserializer;

    fn variant_seed<V>(mut self, seed: V) -> Result<(V::Value, Self::Variant), Self::Error>
    where
        V: de::DeserializeSeed<'de>,
    {
        use de::Error;
        let (key, value) = match self.iter.next() {
            Some(pair) => pair,
            None => {
                return Err(Error::custom(
                    "expected table with exactly 1 entry, found empty table",
                ));
            }
        };

        let val = seed.deserialize(key.into_deserializer())?;

        let variant = MapEnumDeserializer::new(value);

        Ok((val, variant))
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> MapDeserializer  {
    #[inline]
    pub fn __grab_variant_seed<V>(mut self, seed: V) -> Result<(V::Value, MapEnumDeserializer), crate::de::Error>
    where
        V: ::serde_core::de::Grab<'de, crate::value::__Yer4<'de>>,
    { #[allow(unused_imports)] use ::serde_core::de::{DeserializeSeed as _, Grab as _}; 
        use de::Error;
        let (key, value) = match self.iter.next() {
            Some(pair) => pair,
            None => {
                return Err(Error::custom(
                    "expected table with exactly 1 entry, found empty table",
                ));
            }
        };

        let val = ::serde_core::de::Ready::feed(key.into_deserializer(), seed)?;

        let variant = MapEnumDeserializer::new(value);

        Ok((val, variant))
    }
}


/// Deserializes table values into enum variants.
pub(crate) struct MapEnumDeserializer {
    value: Value,
}

impl MapEnumDeserializer {
    pub(crate) fn new(value: Value) -> Self {
        Self { value }
    }
}

impl<'de> de::VariantAccess<'de> for MapEnumDeserializer {
    type Error = crate::de::Error;
    type Raw = crate::value::__Yer4<'de>;

    fn unit_variant(self) -> Result<(), Self::Error> {
        use de::Error;
        match self.value {
            Value::Array(values) => {
                if values.is_empty() {
                    Ok(())
                } else {
                    Err(Error::custom("expected empty array"))
                }
            }
            Value::Table(values) => {
                if values.is_empty() {
                    Ok(())
                } else {
                    Err(Error::custom("expected empty table"))
                }
            }
            e => Err(Error::custom(format!(
                "expected table, found {}",
                e.type_str()
            ))),
        }
    }

    fn newtype_variant_seed<T>(self, seed: T) -> Result<T::Value, Self::Error>
    where
        T: de::DeserializeSeed<'de>,
    {
        seed.deserialize(self.value.into_deserializer())
    }

    fn tuple_variant<V>(self, len: usize, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        use de::Error;
        match self.value {
            Value::Array(values) => {
                if values.len() == len {
                    de::Deserializer::deserialize_seq(values.into_deserializer(), ::serde_core::de::Host(visitor))
                } else {
                    Err(Error::custom(format!("expected tuple with length {len}")))
                }
            }
            Value::Table(values) => {
                let tuple_values: Result<Vec<_>, _> = values
                    .into_iter()
                    .enumerate()
                    .map(|(index, (key, value))| match key.parse::<usize>() {
                        Ok(key_index) if key_index == index => Ok(value),
                        Ok(_) | Err(_) => Err(Error::custom(format!(
                            "expected table key `{index}`, but was `{key}`"
                        ))),
                    })
                    .collect();
                let tuple_values = tuple_values?;

                if tuple_values.len() == len {
                    de::Deserializer::deserialize_seq(tuple_values.into_deserializer(), ::serde_core::de::Host(visitor))
                } else {
                    Err(Error::custom(format!("expected tuple with length {len}")))
                }
            }
            e => Err(Error::custom(format!(
                "expected table, found {}",
                e.type_str()
            ))),
        }
    }

    fn struct_variant<V>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _;
        de::Deserializer::deserialize_struct(
            self.value.into_deserializer(),
            "", // TODO: this should be the variant name
            fields,
            ::serde_core::de::Host(visitor),
        )
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl<'de> MapEnumDeserializer  {
    #[inline]
    pub fn __grab_newtype_variant_seed<T>(self, seed: T) -> Result<T::Value, crate::de::Error>
    where
        T: ::serde_core::de::Grab<'de, crate::value::__Yer4<'de>>,
    { #[allow(unused_imports)] use ::serde_core::de::{DeserializeSeed as _, Grab as _}; 
        ::serde_core::de::Grab::grab(seed, &mut <crate::value::__Yer4<'_> as ::core::convert::From<_>>::from(self.value.into_deserializer()))
    }
}


impl IntoDeserializer<'_, crate::de::Error> for Value {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

pub(crate) struct ValueSerializer;

impl ser::Serializer for ValueSerializer {
    type Ok = Value;
    type Error = crate::ser::Error;
    type Raw = crate::value::__Yer2;

    type SerializeSeq = ValueSerializeVec;
    type SerializeTuple = ValueSerializeVec;
    type SerializeTupleStruct = ValueSerializeVec;
    type SerializeTupleVariant = ValueSerializeTupleVariant;
    type SerializeMap = ValueSerializeMap;
    type SerializeStruct = ValueSerializeMap;
    type SerializeStructVariant = ValueSerializeStructVariant;

    fn serialize_bool(self, value: bool) -> Result<Value, crate::ser::Error> {
        Ok(Value::Boolean(value))
    }

    fn serialize_i8(self, value: i8) -> Result<Value, crate::ser::Error> {
        self.serialize_i64(value.into())
    }

    fn serialize_i16(self, value: i16) -> Result<Value, crate::ser::Error> {
        self.serialize_i64(value.into())
    }

    fn serialize_i32(self, value: i32) -> Result<Value, crate::ser::Error> {
        self.serialize_i64(value.into())
    }

    fn serialize_i64(self, value: i64) -> Result<Value, crate::ser::Error> {
        Ok(Value::Integer(value))
    }

    fn serialize_u8(self, value: u8) -> Result<Value, crate::ser::Error> {
        self.serialize_i64(value.into())
    }

    fn serialize_u16(self, value: u16) -> Result<Value, crate::ser::Error> {
        self.serialize_i64(value.into())
    }

    fn serialize_u32(self, value: u32) -> Result<Value, crate::ser::Error> {
        self.serialize_i64(value.into())
    }

    fn serialize_u64(self, value: u64) -> Result<Value, crate::ser::Error> {
        if i64::try_from(value).is_ok() {
            self.serialize_i64(value as i64)
        } else {
            Err(ser::Error::custom("u64 value was too large"))
        }
    }

    fn serialize_f32(self, value: f32) -> Result<Value, crate::ser::Error> {
        self.serialize_f64(value as f64)
    }

    fn serialize_f64(self, mut value: f64) -> Result<Value, crate::ser::Error> {
        // Discard sign of NaN. See ValueSerializer::serialize_f64.
        if value.is_nan() {
            value = value.copysign(1.0);
        }
        Ok(Value::Float(value))
    }

    fn serialize_char(self, value: char) -> Result<Value, crate::ser::Error> {
        let mut s = String::new();
        s.push(value);
        self.serialize_str(&s)
    }

    fn serialize_str(self, value: &str) -> Result<Value, crate::ser::Error> {
        Ok(Value::String(value.to_owned()))
    }

    fn serialize_bytes(self, value: &[u8]) -> Result<Value, crate::ser::Error> {
        let vec = value.iter().map(|&b| Value::Integer(b.into())).collect();
        Ok(Value::Array(vec))
    }

    fn serialize_unit(self) -> Result<Value, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(Some("unit")))
    }

    fn serialize_unit_struct(self, name: &'static str) -> Result<Value, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(Some(name)))
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
    ) -> Result<Value, crate::ser::Error> {
        self.serialize_str(_variant)
    }

    fn serialize_newtype_struct<T>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<Value, crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        value.emit_raw(&mut crate::value::__Yer2::of(self))
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Value, crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        let value = value.emit_raw(&mut crate::value::__Yer2::of(Self))?;
        let mut table = Table::new();
        table.insert(variant.to_owned(), value);
        Ok(table.into())
    }

    fn serialize_none(self) -> Result<Value, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_none())
    }

    fn serialize_some<T>(self, value: &T) -> Result<Value, crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        value.emit_raw(&mut crate::value::__Yer2::of(self))
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, crate::ser::Error> {
        Ok(ValueSerializeVec {
            vec: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple, crate::ser::Error> {
        self.serialize_seq(Some(len))
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct, crate::ser::Error> {
        self.serialize_seq(Some(len))
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleVariant, crate::ser::Error> {
        Ok(ValueSerializeTupleVariant::tuple(variant, len))
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, crate::ser::Error> {
        Ok(ValueSerializeMap {
            ser: crate::table::SerializeMap::new(),
        })
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, crate::ser::Error> {
        self.serialize_map(Some(len))
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, crate::ser::Error> {
        Ok(ValueSerializeStructVariant::struct_(variant, len))
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub(crate) enum __Durum2  {
    Seq(ValueSerializeVec),
    Tuple(ValueSerializeVec),
    TupleStruct(ValueSerializeVec),
    TupleVariant(ValueSerializeVariant<ValueSerializeVec>),
    Map(ValueSerializeMap),
    Struct(ValueSerializeMap),
    StructVariant(ValueSerializeVariant<ValueSerializeMap>),
    __Bos(::core::marker::PhantomData<()>),
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub(crate) struct __Yer2(::core::option::Option<ValueSerializer>);
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl __Yer2 {
    #[inline]
    pub fn of(it: ValueSerializer) -> Self { __Yer2(::core::option::Option::Some(it)) }
    #[inline]
    fn al(&mut self) -> ValueSerializer { self.0.take().expect("a value was used out of order") }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl ::serde_core::ser::Raw for __Yer2  {
    type Ok = Value;
    type Error = crate::ser::Error;
    type State = __Durum2;
    #[inline]
    fn raw_bool(&mut self, v: bool) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_bool(self.al(), v, ) }
    #[inline]
    fn raw_i8(&mut self, v: i8) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_i8(self.al(), v, ) }
    #[inline]
    fn raw_i16(&mut self, v: i16) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_i16(self.al(), v, ) }
    #[inline]
    fn raw_i32(&mut self, v: i32) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_i32(self.al(), v, ) }
    #[inline]
    fn raw_i64(&mut self, v: i64) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_i64(self.al(), v, ) }
    #[inline]
    fn raw_i128(&mut self, v: i128) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_i128(self.al(), v, ) }
    #[inline]
    fn raw_u8(&mut self, v: u8) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_u8(self.al(), v, ) }
    #[inline]
    fn raw_u16(&mut self, v: u16) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_u16(self.al(), v, ) }
    #[inline]
    fn raw_u32(&mut self, v: u32) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_u32(self.al(), v, ) }
    #[inline]
    fn raw_u64(&mut self, v: u64) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_u64(self.al(), v, ) }
    #[inline]
    fn raw_u128(&mut self, v: u128) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_u128(self.al(), v, ) }
    #[inline]
    fn raw_f32(&mut self, v: f32) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_f32(self.al(), v, ) }
    #[inline]
    fn raw_f64(&mut self, v: f64) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_f64(self.al(), v, ) }
    #[inline]
    fn raw_char(&mut self, v: char) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_char(self.al(), v, ) }
    #[inline]
    fn raw_str(&mut self, v: &str) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_str(self.al(), v, ) }
    #[inline]
    fn raw_bytes(&mut self, v: &[u8]) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_bytes(self.al(), v, ) }
    #[inline]
    fn raw_none(&mut self, ) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_none(self.al(), ) }
    #[inline]
    fn raw_unit(&mut self, ) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_unit(self.al(), ) }
    #[inline]
    fn raw_unit_struct(&mut self, name: &'static str) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_unit_struct(self.al(), name, ) }
    #[inline]
    fn raw_unit_variant(&mut self, name: &'static str, index: u32, variant: &'static str) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_unit_variant(self.al(), name, index, variant, ) }
    fn raw_text<__T: ?Sized + ::core::fmt::Display>(&mut self, v: &__T) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::collect_str(self.al(), v) }
    #[inline]
    fn raw_some<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, value: &__T) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_some(self.al(), value) }
    #[inline]
    fn raw_newtype_struct<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, name: &'static str, value: &__T) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_newtype_struct(self.al(), name, value) }
    #[inline]
    fn raw_newtype_variant<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, name: &'static str, index: u32, variant: &'static str, value: &__T) -> ::core::result::Result<Value, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_newtype_variant(self.al(), name, index, variant, value) }
    #[inline]
    fn raw_seq(&mut self, len: ::core::option::Option<usize>) -> ::core::result::Result<__Durum2, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_seq(self.al(), len, )?; ::core::result::Result::Ok(__Durum2::Seq(__it)) }
    #[inline]
    fn raw_tuple(&mut self, len: usize) -> ::core::result::Result<__Durum2, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_tuple(self.al(), len, )?; ::core::result::Result::Ok(__Durum2::Tuple(__it)) }
    #[inline]
    fn raw_tuple_struct(&mut self, name: &'static str, len: usize) -> ::core::result::Result<__Durum2, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_tuple_struct(self.al(), name, len, )?; ::core::result::Result::Ok(__Durum2::TupleStruct(__it)) }
    #[inline]
    fn raw_tuple_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> ::core::result::Result<__Durum2, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_tuple_variant(self.al(), name, index, variant, len, )?; ::core::result::Result::Ok(__Durum2::TupleVariant(__it)) }
    #[inline]
    fn raw_map(&mut self, len: ::core::option::Option<usize>) -> ::core::result::Result<__Durum2, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_map(self.al(), len, )?; ::core::result::Result::Ok(__Durum2::Map(__it)) }
    #[inline]
    fn raw_struct(&mut self, name: &'static str, len: usize) -> ::core::result::Result<__Durum2, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_struct(self.al(), name, len, )?; ::core::result::Result::Ok(__Durum2::Struct(__it)) }
    #[inline]
    fn raw_struct_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> ::core::result::Result<__Durum2, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_struct_variant(self.al(), name, index, variant, len, )?; ::core::result::Result::Ok(__Durum2::StructVariant(__it)) }
    #[inline]
    fn raw_element<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum2, _: ::serde_core::ser::Shape, value: &__T) -> ::core::result::Result<(), crate::ser::Error> {
        match state {
            __Durum2::Seq(__r) => ::serde_core::ser::SerializeSeq::serialize_element(__r, value),
            __Durum2::Tuple(__r) => ::serde_core::ser::SerializeTuple::serialize_element(__r, value),
            __Durum2::TupleStruct(__r) => ::serde_core::ser::SerializeTupleStruct::serialize_field(__r, value),
            __Durum2::TupleVariant(__r) => ::serde_core::ser::SerializeTupleVariant::serialize_field(__r, value),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_key<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum2, key: &__T) -> ::core::result::Result<(), crate::ser::Error> {
        match state {
            __Durum2::Map(__r) => ::serde_core::ser::SerializeMap::serialize_key(__r, key),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_value<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum2, value: &__T) -> ::core::result::Result<(), crate::ser::Error> {
        match state {
            __Durum2::Map(__r) => ::serde_core::ser::SerializeMap::serialize_value(__r, value),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_entry<__K: ?Sized + ::serde_core::ser::Emit<Self>, __V: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum2, key: &__K, value: &__V) -> ::core::result::Result<(), crate::ser::Error> {
        match state {
            __Durum2::Map(__r) => ::serde_core::ser::SerializeMap::serialize_entry(__r, key, value),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_field<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum2, _: ::serde_core::ser::Shape, key: &'static str, value: &__T) -> ::core::result::Result<(), crate::ser::Error> {
        match state {
            __Durum2::Struct(__r) => ::serde_core::ser::SerializeStruct::serialize_field(__r, key, value),
            __Durum2::StructVariant(__r) => ::serde_core::ser::SerializeStructVariant::serialize_field(__r, key, value),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_skip(&mut self, state: &mut __Durum2, _: ::serde_core::ser::Shape, key: &'static str) -> ::core::result::Result<(), crate::ser::Error> {
        match state {
            __Durum2::Struct(__r) => ::serde_core::ser::SerializeStruct::skip_field(__r, key),
            __Durum2::StructVariant(__r) => ::serde_core::ser::SerializeStructVariant::skip_field(__r, key),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_end(&mut self, state: __Durum2, _: ::serde_core::ser::Shape) -> ::core::result::Result<Value, crate::ser::Error> {
        match state {
            __Durum2::Seq(__r) => ::serde_core::ser::SerializeSeq::end(__r),
            __Durum2::Tuple(__r) => ::serde_core::ser::SerializeTuple::end(__r),
            __Durum2::TupleStruct(__r) => ::serde_core::ser::SerializeTupleStruct::end(__r),
            __Durum2::TupleVariant(__r) => ::serde_core::ser::SerializeTupleVariant::end(__r),
            __Durum2::Map(__r) => ::serde_core::ser::SerializeMap::end(__r),
            __Durum2::Struct(__r) => ::serde_core::ser::SerializeStruct::end(__r),
            __Durum2::StructVariant(__r) => ::serde_core::ser::SerializeStructVariant::end(__r),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    fn raw_is_human_readable(&self) -> bool { true }
}


pub(crate) struct ValueSerializeVec {
    vec: Vec<Value>,
}

impl ser::SerializeSeq for ValueSerializeVec {
    type Ok = Value;
    type Error = crate::ser::Error;
    type Raw = crate::value::__Yer2;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        self.vec.push(Value::try_from((&::serde_core::ser::ByRef(value)))?);
        Ok(())
    }

    fn end(self) -> Result<Value, crate::ser::Error> {
        Ok(Value::Array(self.vec))
    }
}

impl ser::SerializeTuple for ValueSerializeVec {
    type Ok = Value;
    type Error = crate::ser::Error;
    type Raw = crate::value::__Yer2;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        ser::SerializeSeq::serialize_element(self, value)
    }

    fn end(self) -> Result<Value, crate::ser::Error> {
        ser::SerializeSeq::end(self)
    }
}

impl ser::SerializeTupleStruct for ValueSerializeVec {
    type Ok = Value;
    type Error = crate::ser::Error;
    type Raw = crate::value::__Yer2;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        ser::SerializeSeq::serialize_element(self, value)
    }

    fn end(self) -> Result<Value, crate::ser::Error> {
        ser::SerializeSeq::end(self)
    }
}

impl ser::SerializeTupleVariant for ValueSerializeVec {
    type Ok = Value;
    type Error = crate::ser::Error;
    type Raw = ::serde_core::ser::NoRaw<Self::Error>;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; let value = &::serde_core::ser::ByRef(value);
        ser::SerializeSeq::serialize_element(self, value)
    }

    fn end(self) -> Result<Value, crate::ser::Error> {
        ser::SerializeSeq::end(self)
    }
}

pub(crate) struct ValueSerializeMap {
    ser: crate::table::SerializeMap,
}

impl ser::SerializeMap for ValueSerializeMap {
    type Ok = Value;
    type Error = crate::ser::Error;
    type Raw = crate::value::__Yer2;

    fn serialize_key<T>(&mut self, key: &T) -> Result<(), crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        self.ser.serialize_key((&::serde_core::ser::ByRef(key)))
    }

    fn serialize_value<T>(&mut self, value: &T) -> Result<(), crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        self.ser.serialize_value((&::serde_core::ser::ByRef(value)))
    }

    fn serialize_entry<K, V>(&mut self, key: &K, value: &V) -> Result<(), Self::Error>
    where
        K: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
        V: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _; use ::serde_core::ser::Emit as _;
        self.ser.serialize_entry((&::serde_core::ser::ByRef(key)), (&::serde_core::ser::ByRef(value)))
    }

    fn end(self) -> Result<Value, crate::ser::Error> {
        self.ser.end().map(Value::Table)
    }
}

impl ser::SerializeStruct for ValueSerializeMap {
    type Ok = Value;
    type Error = crate::ser::Error;
    type Raw = crate::value::__Yer2;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        ser::SerializeMap::serialize_entry(self, &key, value)
    }

    fn end(self) -> Result<Value, crate::ser::Error> {
        ser::SerializeMap::end(self)
    }
}

type ValueSerializeTupleVariant = ValueSerializeVariant<ValueSerializeVec>;
type ValueSerializeStructVariant = ValueSerializeVariant<ValueSerializeMap>;

pub(crate) struct ValueSerializeVariant<T> {
    variant: &'static str,
    inner: T,
}

impl ValueSerializeVariant<ValueSerializeVec> {
    pub(crate) fn tuple(variant: &'static str, len: usize) -> Self {
        Self {
            variant,
            inner: ValueSerializeVec {
                vec: Vec::with_capacity(len),
            },
        }
    }
}

impl ValueSerializeVariant<ValueSerializeMap> {
    pub(crate) fn struct_(variant: &'static str, len: usize) -> Self {
        Self {
            variant,
            inner: ValueSerializeMap {
                ser: crate::table::SerializeMap::with_capacity(len),
            },
        }
    }
}

impl ser::SerializeTupleVariant for ValueSerializeVariant<ValueSerializeVec> {
    type Ok = Value;
    type Error = crate::ser::Error;
    type Raw = crate::value::__Yer2;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        ser::SerializeSeq::serialize_element(&mut self.inner, value)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        let inner = ser::SerializeSeq::end(self.inner)?;
        let mut table = Table::new();
        table.insert(self.variant.to_owned(), inner);
        Ok(Value::Table(table))
    }
}

impl ser::SerializeStructVariant for ValueSerializeVariant<ValueSerializeMap> {
    type Ok = Value;
    type Error = crate::ser::Error;
    type Raw = crate::value::__Yer2;

    #[inline]
    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        ser::SerializeStruct::serialize_field(&mut self.inner, key, value)
    }

    #[inline]
    fn end(self) -> Result<Self::Ok, Self::Error> {
        let inner = ser::SerializeStruct::end(self.inner)?;
        let mut table = Table::new();
        table.insert(self.variant.to_owned(), inner);
        Ok(Value::Table(table))
    }
}
