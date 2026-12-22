use crate::error::{Error, ErrorCode, Result};
use crate::map::Map;
use crate::value::{to_value, Value};
use alloc::borrow::ToOwned;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Display;
use core::result;
use serde::ser::{Impossible, Serialize};

impl Serialize for Value {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> result::Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    {
        match self {
            Value::Null => serializer.serialize_unit(),
            Value::Bool(b) => serializer.serialize_bool(*b),
            Value::Number(n) => n.serialize(serializer),
            Value::String(s) => serializer.serialize_str(s),
            Value::Array(v) => v.serialize(serializer),
            #[cfg(any(feature = "std", feature = "alloc"))]
            Value::Object(m) => {
                use serde::ser::SerializeMap;
                let mut map = tri!(serializer.serialize_map(Some(m.len())));
                for (k, v) in m {
                    tri!(map.serialize_entry(k, v));
                }
                map.end()
            }
            #[cfg(not(any(feature = "std", feature = "alloc")))]
            Value::Object(_) => unreachable!(),
        }
    }
}

/// Serializer whose output is a `Value`.
///
/// This is the serializer that backs [`serde_json::to_value`][crate::to_value].
/// Unlike the main serde_json serializer which goes from some serializable
/// value of type `T` to JSON text, this one goes from `T` to
/// `serde_json::Value`.
///
/// The `to_value` function is implementable as:
///
/// ```
/// use serde::Serialize;
/// use serde_json::{Error, Value};
///
/// pub fn to_value<T>(input: T) -> Result<Value, Error>
/// where
///     T: Serialize,
/// {
///     input.serialize(serde_json::value::Serializer)
/// }
/// ```
pub struct Serializer;

impl serde::Serializer for Serializer {
    type Ok = Value;
    type Error = Error;
    type Raw = crate::value::ser::__Yer2;

    type SerializeSeq = SerializeVec;
    type SerializeTuple = SerializeVec;
    type SerializeTupleStruct = SerializeVec;
    type SerializeTupleVariant = SerializeTupleVariant;
    type SerializeMap = SerializeMap;
    type SerializeStruct = SerializeMap;
    type SerializeStructVariant = SerializeStructVariant;

    #[inline]
    fn serialize_bool(self, value: bool) -> Result<Value> {
        Ok(Value::Bool(value))
    }

    #[inline]
    fn serialize_i8(self, value: i8) -> Result<Value> {
        self.serialize_i64(value as i64)
    }

    #[inline]
    fn serialize_i16(self, value: i16) -> Result<Value> {
        self.serialize_i64(value as i64)
    }

    #[inline]
    fn serialize_i32(self, value: i32) -> Result<Value> {
        self.serialize_i64(value as i64)
    }

    fn serialize_i64(self, value: i64) -> Result<Value> {
        Ok(Value::Number(value.into()))
    }

    fn serialize_i128(self, value: i128) -> Result<Value> {
        #[cfg(feature = "arbitrary_precision")]
        {
            Ok(Value::Number(value.into()))
        }

        #[cfg(not(feature = "arbitrary_precision"))]
        {
            if let Ok(value) = u64::try_from(value) {
                Ok(Value::Number(value.into()))
            } else if let Ok(value) = i64::try_from(value) {
                Ok(Value::Number(value.into()))
            } else {
                Err(Error::syntax(ErrorCode::NumberOutOfRange, 0, 0))
            }
        }
    }

    #[inline]
    fn serialize_u8(self, value: u8) -> Result<Value> {
        self.serialize_u64(value as u64)
    }

    #[inline]
    fn serialize_u16(self, value: u16) -> Result<Value> {
        self.serialize_u64(value as u64)
    }

    #[inline]
    fn serialize_u32(self, value: u32) -> Result<Value> {
        self.serialize_u64(value as u64)
    }

    #[inline]
    fn serialize_u64(self, value: u64) -> Result<Value> {
        Ok(Value::Number(value.into()))
    }

    fn serialize_u128(self, value: u128) -> Result<Value> {
        #[cfg(feature = "arbitrary_precision")]
        {
            Ok(Value::Number(value.into()))
        }

        #[cfg(not(feature = "arbitrary_precision"))]
        {
            if let Ok(value) = u64::try_from(value) {
                Ok(Value::Number(value.into()))
            } else {
                Err(Error::syntax(ErrorCode::NumberOutOfRange, 0, 0))
            }
        }
    }

    #[inline]
    fn serialize_f32(self, float: f32) -> Result<Value> {
        Ok(Value::from(float))
    }

    #[inline]
    fn serialize_f64(self, float: f64) -> Result<Value> {
        Ok(Value::from(float))
    }

    #[inline]
    fn serialize_char(self, value: char) -> Result<Value> {
        let mut s = String::new();
        s.push(value);
        Ok(Value::String(s))
    }

    #[inline]
    fn serialize_str(self, value: &str) -> Result<Value> {
        Ok(Value::String(value.to_owned()))
    }

    fn serialize_bytes(self, value: &[u8]) -> Result<Value> {
        let vec = value.iter().map(|&b| Value::Number(b.into())).collect();
        Ok(Value::Array(vec))
    }

    #[inline]
    fn serialize_unit(self) -> Result<Value> {
        Ok(Value::Null)
    }

    #[inline]
    fn serialize_unit_struct(self, _name: &'static str) -> Result<Value> {
        self.serialize_unit()
    }

    #[inline]
    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<Value> {
        self.serialize_str(variant)
    }

    #[inline]
    fn serialize_newtype_struct<T>(self, _name: &'static str, value: &T) -> Result<Value>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    { #[allow(unused_imports)] use ::serde::ser::Serialize as _; use ::serde::ser::Emit as _;
        value.emit_raw(&mut crate::value::ser::__Yer2::of(self))
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Value>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    { #[allow(unused_imports)] use ::serde::ser::Serialize as _; use ::serde::ser::Emit as _;
        let mut values = Map::new();
        values.insert(String::from(variant), tri!(to_value((&::serde::ser::ByRef(value)))));
        Ok(Value::Object(values))
    }

    #[inline]
    fn serialize_none(self) -> Result<Value> {
        self.serialize_unit()
    }

    #[inline]
    fn serialize_some<T>(self, value: &T) -> Result<Value>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    { #[allow(unused_imports)] use ::serde::ser::Serialize as _; use ::serde::ser::Emit as _;
        value.emit_raw(&mut crate::value::ser::__Yer2::of(self))
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq> {
        Ok(SerializeVec {
            vec: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple> {
        self.serialize_seq(Some(len))
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct> {
        self.serialize_seq(Some(len))
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleVariant> {
        Ok(SerializeTupleVariant {
            name: String::from(variant),
            vec: Vec::with_capacity(len),
        })
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap> {
        Ok(SerializeMap::Map {
            map: Map::with_capacity(len.unwrap_or(0)),
            next_key: None,
        })
    }

    fn serialize_struct(self, name: &'static str, len: usize) -> Result<Self::SerializeStruct> {
        match name {
            #[cfg(feature = "arbitrary_precision")]
            crate::number::TOKEN => Ok(SerializeMap::Number { out_value: None }),
            #[cfg(feature = "raw_value")]
            crate::raw::TOKEN => Ok(SerializeMap::RawValue { out_value: None }),
            _ => self.serialize_map(Some(len)),
        }
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> {
        Ok(SerializeStructVariant {
            name: String::from(variant),
            map: Map::new(),
        })
    }

    fn collect_str<T>(self, value: &T) -> Result<Value>
    where
        T: ?Sized + Display,
    {
        Ok(Value::String(value.to_string()))
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub enum __Durum2  {
    Seq(SerializeVec),
    Tuple(SerializeVec),
    TupleStruct(SerializeVec),
    TupleVariant(SerializeTupleVariant),
    Map(SerializeMap),
    Struct(SerializeMap),
    StructVariant(SerializeStructVariant),
    __Bos(::core::marker::PhantomData<()>),
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub struct __Yer2(::core::option::Option<Serializer>);
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl __Yer2 {
    #[inline]
    pub fn of(it: Serializer) -> Self { __Yer2(::core::option::Option::Some(it)) }
    #[inline]
    fn al(&mut self) -> Serializer { self.0.take().expect("a value was used out of order") }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl ::serde::ser::Raw for __Yer2  {
    type Ok = Value;
    type Error = Error;
    type State = __Durum2;
    #[inline]
    fn raw_bool(&mut self, v: bool) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_bool(self.al(), v, ) }
    #[inline]
    fn raw_i8(&mut self, v: i8) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_i8(self.al(), v, ) }
    #[inline]
    fn raw_i16(&mut self, v: i16) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_i16(self.al(), v, ) }
    #[inline]
    fn raw_i32(&mut self, v: i32) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_i32(self.al(), v, ) }
    #[inline]
    fn raw_i64(&mut self, v: i64) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_i64(self.al(), v, ) }
    #[inline]
    fn raw_i128(&mut self, v: i128) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_i128(self.al(), v, ) }
    #[inline]
    fn raw_u8(&mut self, v: u8) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_u8(self.al(), v, ) }
    #[inline]
    fn raw_u16(&mut self, v: u16) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_u16(self.al(), v, ) }
    #[inline]
    fn raw_u32(&mut self, v: u32) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_u32(self.al(), v, ) }
    #[inline]
    fn raw_u64(&mut self, v: u64) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_u64(self.al(), v, ) }
    #[inline]
    fn raw_u128(&mut self, v: u128) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_u128(self.al(), v, ) }
    #[inline]
    fn raw_f32(&mut self, v: f32) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_f32(self.al(), v, ) }
    #[inline]
    fn raw_f64(&mut self, v: f64) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_f64(self.al(), v, ) }
    #[inline]
    fn raw_char(&mut self, v: char) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_char(self.al(), v, ) }
    #[inline]
    fn raw_str(&mut self, v: &str) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_str(self.al(), v, ) }
    #[inline]
    fn raw_bytes(&mut self, v: &[u8]) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_bytes(self.al(), v, ) }
    #[inline]
    fn raw_none(&mut self, ) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_none(self.al(), ) }
    #[inline]
    fn raw_unit(&mut self, ) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_unit(self.al(), ) }
    #[inline]
    fn raw_unit_struct(&mut self, name: &'static str) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_unit_struct(self.al(), name, ) }
    #[inline]
    fn raw_unit_variant(&mut self, name: &'static str, index: u32, variant: &'static str) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_unit_variant(self.al(), name, index, variant, ) }
    fn raw_text<__T: ?Sized + ::core::fmt::Display>(&mut self, v: &__T) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::collect_str(self.al(), v) }
    #[inline]
    fn raw_some<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, value: &__T) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_some(self.al(), value) }
    #[inline]
    fn raw_newtype_struct<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, name: &'static str, value: &__T) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_newtype_struct(self.al(), name, value) }
    #[inline]
    fn raw_newtype_variant<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, name: &'static str, index: u32, variant: &'static str, value: &__T) -> ::core::result::Result<Value, Error> { ::serde::ser::Serializer::serialize_newtype_variant(self.al(), name, index, variant, value) }
    #[inline]
    fn raw_seq(&mut self, len: ::core::option::Option<usize>) -> ::core::result::Result<__Durum2, Error> { let __it = ::serde::ser::Serializer::serialize_seq(self.al(), len, )?; ::core::result::Result::Ok(__Durum2::Seq(__it)) }
    #[inline]
    fn raw_tuple(&mut self, len: usize) -> ::core::result::Result<__Durum2, Error> { let __it = ::serde::ser::Serializer::serialize_tuple(self.al(), len, )?; ::core::result::Result::Ok(__Durum2::Tuple(__it)) }
    #[inline]
    fn raw_tuple_struct(&mut self, name: &'static str, len: usize) -> ::core::result::Result<__Durum2, Error> { let __it = ::serde::ser::Serializer::serialize_tuple_struct(self.al(), name, len, )?; ::core::result::Result::Ok(__Durum2::TupleStruct(__it)) }
    #[inline]
    fn raw_tuple_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> ::core::result::Result<__Durum2, Error> { let __it = ::serde::ser::Serializer::serialize_tuple_variant(self.al(), name, index, variant, len, )?; ::core::result::Result::Ok(__Durum2::TupleVariant(__it)) }
    #[inline]
    fn raw_map(&mut self, len: ::core::option::Option<usize>) -> ::core::result::Result<__Durum2, Error> { let __it = ::serde::ser::Serializer::serialize_map(self.al(), len, )?; ::core::result::Result::Ok(__Durum2::Map(__it)) }
    #[inline]
    fn raw_struct(&mut self, name: &'static str, len: usize) -> ::core::result::Result<__Durum2, Error> { let __it = ::serde::ser::Serializer::serialize_struct(self.al(), name, len, )?; ::core::result::Result::Ok(__Durum2::Struct(__it)) }
    #[inline]
    fn raw_struct_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> ::core::result::Result<__Durum2, Error> { let __it = ::serde::ser::Serializer::serialize_struct_variant(self.al(), name, index, variant, len, )?; ::core::result::Result::Ok(__Durum2::StructVariant(__it)) }
    #[inline]
    fn raw_element<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, state: &mut __Durum2, _: ::serde::ser::Shape, value: &__T) -> ::core::result::Result<(), Error> {
        match state {
            __Durum2::Seq(__r) => ::serde::ser::SerializeSeq::serialize_element(__r, value),
            __Durum2::Tuple(__r) => ::serde::ser::SerializeTuple::serialize_element(__r, value),
            __Durum2::TupleStruct(__r) => ::serde::ser::SerializeTupleStruct::serialize_field(__r, value),
            __Durum2::TupleVariant(__r) => ::serde::ser::SerializeTupleVariant::serialize_field(__r, value),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_key<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, state: &mut __Durum2, key: &__T) -> ::core::result::Result<(), Error> {
        match state {
            __Durum2::Map(__r) => ::serde::ser::SerializeMap::serialize_key(__r, key),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_value<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, state: &mut __Durum2, value: &__T) -> ::core::result::Result<(), Error> {
        match state {
            __Durum2::Map(__r) => ::serde::ser::SerializeMap::serialize_value(__r, value),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_entry<__K: ?Sized + ::serde::ser::Emit<Self>, __V: ?Sized + ::serde::ser::Emit<Self>>(&mut self, state: &mut __Durum2, key: &__K, value: &__V) -> ::core::result::Result<(), Error> {
        match state {
            __Durum2::Map(__r) => ::serde::ser::SerializeMap::serialize_entry(__r, key, value),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_field<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, state: &mut __Durum2, _: ::serde::ser::Shape, key: &'static str, value: &__T) -> ::core::result::Result<(), Error> {
        match state {
            __Durum2::Struct(__r) => ::serde::ser::SerializeStruct::serialize_field(__r, key, value),
            __Durum2::StructVariant(__r) => ::serde::ser::SerializeStructVariant::serialize_field(__r, key, value),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_skip(&mut self, state: &mut __Durum2, _: ::serde::ser::Shape, key: &'static str) -> ::core::result::Result<(), Error> {
        match state {
            __Durum2::Struct(__r) => ::serde::ser::SerializeStruct::skip_field(__r, key),
            __Durum2::StructVariant(__r) => ::serde::ser::SerializeStructVariant::skip_field(__r, key),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_end(&mut self, state: __Durum2, _: ::serde::ser::Shape) -> ::core::result::Result<Value, Error> {
        match state {
            __Durum2::Seq(__r) => ::serde::ser::SerializeSeq::end(__r),
            __Durum2::Tuple(__r) => ::serde::ser::SerializeTuple::end(__r),
            __Durum2::TupleStruct(__r) => ::serde::ser::SerializeTupleStruct::end(__r),
            __Durum2::TupleVariant(__r) => ::serde::ser::SerializeTupleVariant::end(__r),
            __Durum2::Map(__r) => ::serde::ser::SerializeMap::end(__r),
            __Durum2::Struct(__r) => ::serde::ser::SerializeStruct::end(__r),
            __Durum2::StructVariant(__r) => ::serde::ser::SerializeStructVariant::end(__r),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    fn raw_is_human_readable(&self) -> bool { true }
}


pub struct SerializeVec {
    vec: Vec<Value>,
}

pub struct SerializeTupleVariant {
    name: String,
    vec: Vec<Value>,
}

pub enum SerializeMap {
    Map {
        map: Map<String, Value>,
        next_key: Option<String>,
    },
    #[cfg(feature = "arbitrary_precision")]
    Number { out_value: Option<Value> },
    #[cfg(feature = "raw_value")]
    RawValue { out_value: Option<Value> },
}

pub struct SerializeStructVariant {
    name: String,
    map: Map<String, Value>,
}

impl serde::ser::SerializeSeq for SerializeVec {
    type Ok = Value;
    type Error = Error;
    type Raw = crate::value::ser::__Yer2;

    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    { #[allow(unused_imports)] use ::serde::ser::Serialize as _; use ::serde::ser::Emit as _;
        self.vec.push(tri!(to_value((&::serde::ser::ByRef(value)))));
        Ok(())
    }

    fn end(self) -> Result<Value> {
        Ok(Value::Array(self.vec))
    }
}

impl serde::ser::SerializeTuple for SerializeVec {
    type Ok = Value;
    type Error = Error;
    type Raw = crate::value::ser::__Yer2;

    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    { #[allow(unused_imports)] use ::serde::ser::Serialize as _; use ::serde::ser::Emit as _;
        serde::ser::SerializeSeq::serialize_element(self, value)
    }

    fn end(self) -> Result<Value> {
        serde::ser::SerializeSeq::end(self)
    }
}

impl serde::ser::SerializeTupleStruct for SerializeVec {
    type Ok = Value;
    type Error = Error;
    type Raw = crate::value::ser::__Yer2;

    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    { #[allow(unused_imports)] use ::serde::ser::Serialize as _; use ::serde::ser::Emit as _;
        serde::ser::SerializeSeq::serialize_element(self, value)
    }

    fn end(self) -> Result<Value> {
        serde::ser::SerializeSeq::end(self)
    }
}

impl serde::ser::SerializeTupleVariant for SerializeTupleVariant {
    type Ok = Value;
    type Error = Error;
    type Raw = crate::value::ser::__Yer2;

    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    { #[allow(unused_imports)] use ::serde::ser::Serialize as _; use ::serde::ser::Emit as _;
        self.vec.push(tri!(to_value((&::serde::ser::ByRef(value)))));
        Ok(())
    }

    fn end(self) -> Result<Value> {
        let mut object = Map::new();

        object.insert(self.name, Value::Array(self.vec));

        Ok(Value::Object(object))
    }
}

impl serde::ser::SerializeMap for SerializeMap {
    type Ok = Value;
    type Error = Error;
    type Raw = crate::value::ser::__Yer2;

    fn serialize_key<T>(&mut self, key: &T) -> Result<()>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    { #[allow(unused_imports)] use ::serde::ser::Serialize as _; let key = &::serde::ser::ByRef(key);
        match self {
            SerializeMap::Map { next_key, .. } => {
                *next_key = Some(tri!(key.serialize(MapKeySerializer)));
                Ok(())
            }
            #[cfg(feature = "arbitrary_precision")]
            SerializeMap::Number { .. } => unreachable!(),
            #[cfg(feature = "raw_value")]
            SerializeMap::RawValue { .. } => unreachable!(),
        }
    }

    fn serialize_value<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    { #[allow(unused_imports)] use ::serde::ser::Serialize as _; use ::serde::ser::Emit as _;
        match self {
            SerializeMap::Map { map, next_key } => {
                let key = next_key.take();
                // Panic because this indicates a bug in the program rather than an
                // expected failure.
                let key = key.expect("serialize_value called before serialize_key");
                map.insert(key, tri!(to_value((&::serde::ser::ByRef(value)))));
                Ok(())
            }
            #[cfg(feature = "arbitrary_precision")]
            SerializeMap::Number { .. } => unreachable!(),
            #[cfg(feature = "raw_value")]
            SerializeMap::RawValue { .. } => unreachable!(),
        }
    }

    fn end(self) -> Result<Value> {
        match self {
            SerializeMap::Map { map, .. } => Ok(Value::Object(map)),
            #[cfg(feature = "arbitrary_precision")]
            SerializeMap::Number { .. } => unreachable!(),
            #[cfg(feature = "raw_value")]
            SerializeMap::RawValue { .. } => unreachable!(),
        }
    }
}

struct MapKeySerializer;

fn key_must_be_a_string() -> Error {
    Error::syntax(ErrorCode::KeyMustBeAString, 0, 0)
}

fn float_key_must_be_finite() -> Error {
    Error::syntax(ErrorCode::FloatKeyMustBeFinite, 0, 0)
}

impl serde::Serializer for MapKeySerializer {
    type Ok = String;
    type Error = Error;
    type Raw = crate::value::ser::__Yer3;

    type SerializeSeq = Impossible<String, Error>;
    type SerializeTuple = Impossible<String, Error>;
    type SerializeTupleStruct = Impossible<String, Error>;
    type SerializeTupleVariant = Impossible<String, Error>;
    type SerializeMap = Impossible<String, Error>;
    type SerializeStruct = Impossible<String, Error>;
    type SerializeStructVariant = Impossible<String, Error>;

    #[inline]
    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<String> {
        Ok(variant.to_owned())
    }

    #[inline]
    fn serialize_newtype_struct<T>(self, _name: &'static str, value: &T) -> Result<String>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    { #[allow(unused_imports)] use ::serde::ser::Serialize as _; use ::serde::ser::Emit as _;
        value.emit_raw(&mut crate::value::ser::__Yer3::of(self))
    }

    fn serialize_bool(self, value: bool) -> Result<String> {
        Ok(if value { "true" } else { "false" }.to_owned())
    }

    fn serialize_i8(self, value: i8) -> Result<String> {
        Ok(itoa::Buffer::new().format(value).to_owned())
    }

    fn serialize_i16(self, value: i16) -> Result<String> {
        Ok(itoa::Buffer::new().format(value).to_owned())
    }

    fn serialize_i32(self, value: i32) -> Result<String> {
        Ok(itoa::Buffer::new().format(value).to_owned())
    }

    fn serialize_i64(self, value: i64) -> Result<String> {
        Ok(itoa::Buffer::new().format(value).to_owned())
    }

    fn serialize_i128(self, value: i128) -> Result<String> {
        Ok(itoa::Buffer::new().format(value).to_owned())
    }

    fn serialize_u8(self, value: u8) -> Result<String> {
        Ok(itoa::Buffer::new().format(value).to_owned())
    }

    fn serialize_u16(self, value: u16) -> Result<String> {
        Ok(itoa::Buffer::new().format(value).to_owned())
    }

    fn serialize_u32(self, value: u32) -> Result<String> {
        Ok(itoa::Buffer::new().format(value).to_owned())
    }

    fn serialize_u64(self, value: u64) -> Result<String> {
        Ok(itoa::Buffer::new().format(value).to_owned())
    }

    fn serialize_u128(self, value: u128) -> Result<String> {
        Ok(itoa::Buffer::new().format(value).to_owned())
    }

    fn serialize_f32(self, value: f32) -> Result<String> {
        if value.is_finite() {
            Ok(zmij::Buffer::new().format_finite(value).to_owned())
        } else {
            Err(float_key_must_be_finite())
        }
    }

    fn serialize_f64(self, value: f64) -> Result<String> {
        if value.is_finite() {
            Ok(zmij::Buffer::new().format_finite(value).to_owned())
        } else {
            Err(float_key_must_be_finite())
        }
    }

    #[inline]
    fn serialize_char(self, value: char) -> Result<String> {
        Ok({
            let mut s = String::new();
            s.push(value);
            s
        })
    }

    #[inline]
    fn serialize_str(self, value: &str) -> Result<String> {
        Ok(value.to_owned())
    }

    fn serialize_bytes(self, _value: &[u8]) -> Result<String> {
        Err(key_must_be_a_string())
    }

    fn serialize_unit(self) -> Result<String> {
        Err(key_must_be_a_string())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<String> {
        Err(key_must_be_a_string())
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<String>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    {
        Err(key_must_be_a_string())
    }

    fn serialize_none(self) -> Result<String> {
        Err(key_must_be_a_string())
    }

    fn serialize_some<T>(self, _value: &T) -> Result<String>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    {
        Err(key_must_be_a_string())
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq> {
        Err(key_must_be_a_string())
    }

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple> {
        Err(key_must_be_a_string())
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct> {
        Err(key_must_be_a_string())
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant> {
        Err(key_must_be_a_string())
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap> {
        Err(key_must_be_a_string())
    }

    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<Self::SerializeStruct> {
        Err(key_must_be_a_string())
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> {
        Err(key_must_be_a_string())
    }

    fn collect_str<T>(self, value: &T) -> Result<String>
    where
        T: ?Sized + Display,
    {
        Ok(value.to_string())
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub(crate) enum __Durum3  {
    Seq(Impossible<String, Error>),
    Tuple(Impossible<String, Error>),
    TupleStruct(Impossible<String, Error>),
    TupleVariant(Impossible<String, Error>),
    Map(Impossible<String, Error>),
    Struct(Impossible<String, Error>),
    StructVariant(Impossible<String, Error>),
    __Bos(::core::marker::PhantomData<()>),
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub(crate) struct __Yer3(::core::option::Option<MapKeySerializer>);
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl __Yer3 {
    #[inline]
    pub fn of(it: MapKeySerializer) -> Self { __Yer3(::core::option::Option::Some(it)) }
    #[inline]
    fn al(&mut self) -> MapKeySerializer { self.0.take().expect("a value was used out of order") }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl ::serde::ser::Raw for __Yer3  {
    type Ok = String;
    type Error = Error;
    type State = __Durum3;
    #[inline]
    fn raw_bool(&mut self, v: bool) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_bool(self.al(), v, ) }
    #[inline]
    fn raw_i8(&mut self, v: i8) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_i8(self.al(), v, ) }
    #[inline]
    fn raw_i16(&mut self, v: i16) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_i16(self.al(), v, ) }
    #[inline]
    fn raw_i32(&mut self, v: i32) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_i32(self.al(), v, ) }
    #[inline]
    fn raw_i64(&mut self, v: i64) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_i64(self.al(), v, ) }
    #[inline]
    fn raw_i128(&mut self, v: i128) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_i128(self.al(), v, ) }
    #[inline]
    fn raw_u8(&mut self, v: u8) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_u8(self.al(), v, ) }
    #[inline]
    fn raw_u16(&mut self, v: u16) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_u16(self.al(), v, ) }
    #[inline]
    fn raw_u32(&mut self, v: u32) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_u32(self.al(), v, ) }
    #[inline]
    fn raw_u64(&mut self, v: u64) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_u64(self.al(), v, ) }
    #[inline]
    fn raw_u128(&mut self, v: u128) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_u128(self.al(), v, ) }
    #[inline]
    fn raw_f32(&mut self, v: f32) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_f32(self.al(), v, ) }
    #[inline]
    fn raw_f64(&mut self, v: f64) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_f64(self.al(), v, ) }
    #[inline]
    fn raw_char(&mut self, v: char) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_char(self.al(), v, ) }
    #[inline]
    fn raw_str(&mut self, v: &str) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_str(self.al(), v, ) }
    #[inline]
    fn raw_bytes(&mut self, v: &[u8]) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_bytes(self.al(), v, ) }
    #[inline]
    fn raw_none(&mut self, ) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_none(self.al(), ) }
    #[inline]
    fn raw_unit(&mut self, ) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_unit(self.al(), ) }
    #[inline]
    fn raw_unit_struct(&mut self, name: &'static str) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_unit_struct(self.al(), name, ) }
    #[inline]
    fn raw_unit_variant(&mut self, name: &'static str, index: u32, variant: &'static str) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_unit_variant(self.al(), name, index, variant, ) }
    fn raw_text<__T: ?Sized + ::core::fmt::Display>(&mut self, v: &__T) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::collect_str(self.al(), v) }
    #[inline]
    fn raw_some<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, value: &__T) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_some(self.al(), value) }
    #[inline]
    fn raw_newtype_struct<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, name: &'static str, value: &__T) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_newtype_struct(self.al(), name, value) }
    #[inline]
    fn raw_newtype_variant<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, name: &'static str, index: u32, variant: &'static str, value: &__T) -> ::core::result::Result<String, Error> { ::serde::ser::Serializer::serialize_newtype_variant(self.al(), name, index, variant, value) }
    #[inline]
    fn raw_seq(&mut self, len: ::core::option::Option<usize>) -> ::core::result::Result<__Durum3, Error> { let __it = ::serde::ser::Serializer::serialize_seq(self.al(), len, )?; ::core::result::Result::Ok(__Durum3::Seq(__it)) }
    #[inline]
    fn raw_tuple(&mut self, len: usize) -> ::core::result::Result<__Durum3, Error> { let __it = ::serde::ser::Serializer::serialize_tuple(self.al(), len, )?; ::core::result::Result::Ok(__Durum3::Tuple(__it)) }
    #[inline]
    fn raw_tuple_struct(&mut self, name: &'static str, len: usize) -> ::core::result::Result<__Durum3, Error> { let __it = ::serde::ser::Serializer::serialize_tuple_struct(self.al(), name, len, )?; ::core::result::Result::Ok(__Durum3::TupleStruct(__it)) }
    #[inline]
    fn raw_tuple_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> ::core::result::Result<__Durum3, Error> { let __it = ::serde::ser::Serializer::serialize_tuple_variant(self.al(), name, index, variant, len, )?; ::core::result::Result::Ok(__Durum3::TupleVariant(__it)) }
    #[inline]
    fn raw_map(&mut self, len: ::core::option::Option<usize>) -> ::core::result::Result<__Durum3, Error> { let __it = ::serde::ser::Serializer::serialize_map(self.al(), len, )?; ::core::result::Result::Ok(__Durum3::Map(__it)) }
    #[inline]
    fn raw_struct(&mut self, name: &'static str, len: usize) -> ::core::result::Result<__Durum3, Error> { let __it = ::serde::ser::Serializer::serialize_struct(self.al(), name, len, )?; ::core::result::Result::Ok(__Durum3::Struct(__it)) }
    #[inline]
    fn raw_struct_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> ::core::result::Result<__Durum3, Error> { let __it = ::serde::ser::Serializer::serialize_struct_variant(self.al(), name, index, variant, len, )?; ::core::result::Result::Ok(__Durum3::StructVariant(__it)) }
    #[inline]
    fn raw_element<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, state: &mut __Durum3, _: ::serde::ser::Shape, value: &__T) -> ::core::result::Result<(), Error> {
        match state {
            __Durum3::Seq(__r) => ::serde::ser::SerializeSeq::serialize_element(__r, &::serde::ser::ByRef(value)),
            __Durum3::Tuple(__r) => ::serde::ser::SerializeTuple::serialize_element(__r, &::serde::ser::ByRef(value)),
            __Durum3::TupleStruct(__r) => ::serde::ser::SerializeTupleStruct::serialize_field(__r, &::serde::ser::ByRef(value)),
            __Durum3::TupleVariant(__r) => ::serde::ser::SerializeTupleVariant::serialize_field(__r, &::serde::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_key<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, state: &mut __Durum3, key: &__T) -> ::core::result::Result<(), Error> {
        match state {
            __Durum3::Map(__r) => ::serde::ser::SerializeMap::serialize_key(__r, &::serde::ser::ByRef(key)),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_value<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, state: &mut __Durum3, value: &__T) -> ::core::result::Result<(), Error> {
        match state {
            __Durum3::Map(__r) => ::serde::ser::SerializeMap::serialize_value(__r, &::serde::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_entry<__K: ?Sized + ::serde::ser::Emit<Self>, __V: ?Sized + ::serde::ser::Emit<Self>>(&mut self, state: &mut __Durum3, key: &__K, value: &__V) -> ::core::result::Result<(), Error> {
        match state {
            __Durum3::Map(__r) => ::serde::ser::SerializeMap::serialize_entry(__r, &::serde::ser::ByRef(key), &::serde::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_field<__T: ?Sized + ::serde::ser::Emit<Self>>(&mut self, state: &mut __Durum3, _: ::serde::ser::Shape, key: &'static str, value: &__T) -> ::core::result::Result<(), Error> {
        match state {
            __Durum3::Struct(__r) => ::serde::ser::SerializeStruct::serialize_field(__r, key, &::serde::ser::ByRef(value)),
            __Durum3::StructVariant(__r) => ::serde::ser::SerializeStructVariant::serialize_field(__r, key, &::serde::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_skip(&mut self, state: &mut __Durum3, _: ::serde::ser::Shape, key: &'static str) -> ::core::result::Result<(), Error> {
        match state {
            __Durum3::Struct(__r) => ::serde::ser::SerializeStruct::skip_field(__r, key),
            __Durum3::StructVariant(__r) => ::serde::ser::SerializeStructVariant::skip_field(__r, key),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_end(&mut self, state: __Durum3, _: ::serde::ser::Shape) -> ::core::result::Result<String, Error> {
        match state {
            __Durum3::Seq(__r) => ::serde::ser::SerializeSeq::end(__r),
            __Durum3::Tuple(__r) => ::serde::ser::SerializeTuple::end(__r),
            __Durum3::TupleStruct(__r) => ::serde::ser::SerializeTupleStruct::end(__r),
            __Durum3::TupleVariant(__r) => ::serde::ser::SerializeTupleVariant::end(__r),
            __Durum3::Map(__r) => ::serde::ser::SerializeMap::end(__r),
            __Durum3::Struct(__r) => ::serde::ser::SerializeStruct::end(__r),
            __Durum3::StructVariant(__r) => ::serde::ser::SerializeStructVariant::end(__r),
            _ => ::core::result::Result::Err(::serde::ser::Error::custom("a value was used out of order")),
        }
    }
    fn raw_is_human_readable(&self) -> bool { true }
}


impl serde::ser::SerializeStruct for SerializeMap {
    type Ok = Value;
    type Error = Error;
    type Raw = crate::value::ser::__Yer2;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    { #[allow(unused_imports)] use ::serde::ser::Serialize as _; use ::serde::ser::Emit as _;
        match self {
            SerializeMap::Map { .. } => serde::ser::SerializeMap::serialize_entry(self, &key, value),
            #[cfg(feature = "arbitrary_precision")]
            SerializeMap::Number { out_value } => {
                if key == crate::number::TOKEN {
                    *out_value = Some(tri!(::serde::ser::ByRef(value).serialize(NumberValueEmitter)));
                    Ok(())
                } else {
                    Err(invalid_number())
                }
            }
            #[cfg(feature = "raw_value")]
            SerializeMap::RawValue { out_value } => {
                if key == crate::raw::TOKEN {
                    *out_value = Some(tri!(::serde::ser::ByRef(value).serialize(RawValueEmitter)));
                    Ok(())
                } else {
                    Err(invalid_raw_value())
                }
            }
        }
    }

    fn end(self) -> Result<Value> {
        match self {
            SerializeMap::Map { .. } => serde::ser::SerializeMap::end(self),
            #[cfg(feature = "arbitrary_precision")]
            SerializeMap::Number { out_value, .. } => {
                Ok(out_value.expect("number value was not emitted"))
            }
            #[cfg(feature = "raw_value")]
            SerializeMap::RawValue { out_value, .. } => {
                Ok(out_value.expect("raw value was not emitted"))
            }
        }
    }
}

impl serde::ser::SerializeStructVariant for SerializeStructVariant {
    type Ok = Value;
    type Error = Error;
    type Raw = crate::value::ser::__Yer2;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    { #[allow(unused_imports)] use ::serde::ser::Serialize as _; use ::serde::ser::Emit as _;
        self.map.insert(String::from(key), tri!(to_value((&::serde::ser::ByRef(value)))));
        Ok(())
    }

    fn end(self) -> Result<Value> {
        let mut object = Map::new();

        object.insert(self.name, Value::Object(self.map));

        Ok(Value::Object(object))
    }
}

#[cfg(feature = "arbitrary_precision")]
struct NumberValueEmitter;

#[cfg(feature = "arbitrary_precision")]
fn invalid_number() -> Error {
    Error::syntax(ErrorCode::InvalidNumber, 0, 0)
}

#[cfg(feature = "arbitrary_precision")]
impl serde::ser::Serializer for NumberValueEmitter {
    type Ok = Value;
    type Error = Error;
    type Raw = ::serde::ser::NoRaw<Self::Error>;

    type SerializeSeq = Impossible<Value, Error>;
    type SerializeTuple = Impossible<Value, Error>;
    type SerializeTupleStruct = Impossible<Value, Error>;
    type SerializeTupleVariant = Impossible<Value, Error>;
    type SerializeMap = Impossible<Value, Error>;
    type SerializeStruct = Impossible<Value, Error>;
    type SerializeStructVariant = Impossible<Value, Error>;

    fn serialize_bool(self, _v: bool) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_i8(self, _v: i8) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_i16(self, _v: i16) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_i32(self, _v: i32) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_i64(self, _v: i64) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_u8(self, _v: u8) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_u16(self, _v: u16) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_u32(self, _v: u32) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_u64(self, _v: u64) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_f32(self, _v: f32) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_f64(self, _v: f64) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_char(self, _v: char) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_str(self, value: &str) -> Result<Value> {
        let n = tri!(value.to_owned().parse());
        Ok(Value::Number(n))
    }

    fn serialize_bytes(self, _value: &[u8]) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_none(self) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_some<T>(self, _value: &T) -> Result<Value>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    {
        Err(invalid_number())
    }

    fn serialize_unit(self) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
    ) -> Result<Value> {
        Err(invalid_number())
    }

    fn serialize_newtype_struct<T>(self, _name: &'static str, _value: &T) -> Result<Value>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    {
        Err(invalid_number())
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<Value>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    {
        Err(invalid_number())
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq> {
        Err(invalid_number())
    }

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple> {
        Err(invalid_number())
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct> {
        Err(invalid_number())
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant> {
        Err(invalid_number())
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap> {
        Err(invalid_number())
    }

    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<Self::SerializeStruct> {
        Err(invalid_number())
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> {
        Err(invalid_number())
    }
}

#[cfg(feature = "raw_value")]
struct RawValueEmitter;

#[cfg(feature = "raw_value")]
fn invalid_raw_value() -> Error {
    Error::syntax(ErrorCode::ExpectedSomeValue, 0, 0)
}

#[cfg(feature = "raw_value")]
impl serde::ser::Serializer for RawValueEmitter {
    type Ok = Value;
    type Error = Error;
    type Raw = ::serde::ser::NoRaw<Self::Error>;

    type SerializeSeq = Impossible<Value, Error>;
    type SerializeTuple = Impossible<Value, Error>;
    type SerializeTupleStruct = Impossible<Value, Error>;
    type SerializeTupleVariant = Impossible<Value, Error>;
    type SerializeMap = Impossible<Value, Error>;
    type SerializeStruct = Impossible<Value, Error>;
    type SerializeStructVariant = Impossible<Value, Error>;

    fn serialize_bool(self, _v: bool) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_i8(self, _v: i8) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_i16(self, _v: i16) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_i32(self, _v: i32) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_i64(self, _v: i64) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_u8(self, _v: u8) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_u16(self, _v: u16) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_u32(self, _v: u32) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_u64(self, _v: u64) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_f32(self, _v: f32) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_f64(self, _v: f64) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_char(self, _v: char) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_str(self, value: &str) -> Result<Value> {
        crate::from_str(value)
    }

    fn serialize_bytes(self, _value: &[u8]) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_none(self) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_some<T>(self, _value: &T) -> Result<Value>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    {
        Err(invalid_raw_value())
    }

    fn serialize_unit(self) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
    ) -> Result<Value> {
        Err(invalid_raw_value())
    }

    fn serialize_newtype_struct<T>(self, _name: &'static str, _value: &T) -> Result<Value>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    {
        Err(invalid_raw_value())
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<Value>
    where
        T: ?Sized + ::serde::ser::Emit<Self::Raw>,
    {
        Err(invalid_raw_value())
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq> {
        Err(invalid_raw_value())
    }

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple> {
        Err(invalid_raw_value())
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct> {
        Err(invalid_raw_value())
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant> {
        Err(invalid_raw_value())
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap> {
        Err(invalid_raw_value())
    }

    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<Self::SerializeStruct> {
        Err(invalid_raw_value())
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> {
        Err(invalid_raw_value())
    }

    fn collect_str<T>(self, value: &T) -> Result<Self::Ok>
    where
        T: ?Sized + Display,
    {
        self.serialize_str(&value.to_string())
    }
}
