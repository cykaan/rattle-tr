use serde_core::de;
use serde_core::ser;

use crate::Value;
use crate::alloc_prelude::*;
use crate::map::Map;

/// Type representing a TOML table, payload of the `Value::Table` variant.
///
/// By default it entries are stored in
/// [lexicographic order](https://doc.rust-lang.org/std/primitive.str.html#impl-Ord-for-str)
/// of the keys. Enable the `preserve_order` feature to store entries in the order they appear in
/// the source file.
pub type Table = Map<String, Value>;

impl Table {
    /// Convert a `T` into `toml::Table`.
    ///
    /// This conversion can fail if `T`'s implementation of `Serialize` decides to
    /// fail, or if `T` contains a map with non-string keys.
    pub fn try_from<T>(value: T) -> Result<Self, crate::ser::Error>
    where
        T: ser::Serialize,
    {
        value.serialize(TableSerializer)
    }

    /// Interpret a `toml::Table` as an instance of type `T`.
    ///
    /// This conversion can fail if the structure of the `Table` does not match the structure
    /// expected by `T`, for example if `T` is a bool which can't be mapped to a `Table`. It can
    /// also fail if the structure is correct but `T`'s implementation of `Deserialize` decides
    /// that something is wrong with the data, for example required struct fields are missing from
    /// the TOML map or some number is too big to fit in the expected primitive type.
    pub fn try_into<'de, T>(self) -> Result<T, crate::de::Error>
    where
        T: de::Deserialize<'de>,
    {
        de::Deserialize::deserialize(self)
    }
}

#[cfg(feature = "display")]
impl core::fmt::Display for Table {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::ser::to_string(self)
            .expect("Unable to represent value as string")
            .fmt(f)
    }
}

#[cfg(feature = "parse")]
impl core::str::FromStr for Table {
    type Err = crate::de::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        crate::from_str(s)
    }
}
impl ser::Serialize for Table {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ser::Serializer,
    {
        use serde_core::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.len()))?;
        for (k, v) in self {
            map.serialize_entry(k, v)?;
        }
        map.end()
    }
}

impl<'de> de::Deserialize<'de> for Table {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        struct Visitor;

        impl<'de> de::Visitor<'de> for Visitor {
            type Value = Map<String, Value>;

            fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                formatter.write_str("a map")
            }

            #[inline]
            fn visit_unit<E>(self) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(Map::new())
            }

            #[inline]
            fn visit_map<V>(self, mut visitor: V) -> Result<Self::Value, V::Error>
            where
                V: de::MapAccess<'de>,
            {
                let mut values = Map::new();

                while let Some(key) = visitor.next_key::<String>()? {
                    match values.entry(key) {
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

                Ok(values)
            }
        }

        deserializer.deserialize_map(Visitor)
    }
}

impl<'de> de::Deserializer<'de> for Table {
    type Error = crate::de::Error;
    type Raw = ::serde_core::de::NoRaw<Self::Error>;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, crate::de::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _; let visitor = ::serde_core::de::Host(visitor);
        Value::Table(self).deserialize_any(visitor)
    }

    #[inline]
    fn deserialize_enum<V>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, crate::de::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _; let visitor = ::serde_core::de::Host(visitor);
        Value::Table(self).deserialize_enum(name, variants, visitor)
    }

    // `None` is interpreted as a missing field so be sure to implement `Some`
    // as a present field.
    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, crate::de::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _; let visitor = ::serde_core::de::Host(visitor);
        Value::Table(self).deserialize_option(visitor)
    }

    fn deserialize_newtype_struct<V>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, crate::de::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _; let visitor = ::serde_core::de::Host(visitor);
        Value::Table(self).deserialize_newtype_struct(name, visitor)
    }

    fn deserialize_struct<V>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, crate::de::Error>
    where
        V: ::serde_core::de::Accept<'de, Self::Raw>,
    { #[allow(unused_imports)] use ::serde_core::de::Visitor as _; let visitor = ::serde_core::de::Host(visitor);
        Value::Table(self).deserialize_struct(name, fields, visitor)
    }

    serde_core::forward_to_deserialize_any! {
        bool u8 u16 u32 u64 i8 i16 i32 i64 f32 f64 char str string unit seq
        bytes byte_buf map unit_struct tuple_struct
        tuple ignored_any identifier
    }
}

impl de::IntoDeserializer<'_, crate::de::Error> for Table {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

pub(crate) struct TableSerializer;

impl ser::Serializer for TableSerializer {
    type Ok = Table;
    type Error = crate::ser::Error;
    type Raw = crate::table::__Yer1;

    type SerializeSeq = ser::Impossible<Self::Ok, Self::Error>;
    type SerializeTuple = ser::Impossible<Self::Ok, Self::Error>;
    type SerializeTupleStruct = ser::Impossible<Self::Ok, Self::Error>;
    type SerializeTupleVariant = ser::Impossible<Self::Ok, Self::Error>;
    type SerializeMap = SerializeMap;
    type SerializeStruct = SerializeMap;
    type SerializeStructVariant = ser::Impossible<Self::Ok, Self::Error>;

    fn serialize_bool(self, _value: bool) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_i8(self, _value: i8) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_i16(self, _value: i16) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_i32(self, _value: i32) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_i64(self, _value: i64) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_u8(self, _value: u8) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_u16(self, _value: u16) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_u32(self, _value: u32) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_u64(self, _value: u64) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_f32(self, _value: f32) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_f64(self, _value: f64) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_char(self, _value: char) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_str(self, _value: &str) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_bytes(self, _value: &[u8]) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_unit(self) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_unit_variant(
        self,
        name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
    ) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(Some(name)))
    }

    fn serialize_newtype_struct<T>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<Table, crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        value.emit_raw(&mut crate::table::__Yer1::of(self))
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Table, crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; let value = &::serde_core::ser::ByRef(value);
        let value = value.serialize(crate::value::ValueSerializer)?;
        let mut table = Table::new();
        table.insert(variant.to_owned(), value);
        Ok(table)
    }

    fn serialize_none(self) -> Result<Table, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_none())
    }

    fn serialize_some<T>(self, value: &T) -> Result<Table, crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        value.emit_raw(&mut crate::table::__Yer1::of(self))
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(None))
    }

    fn serialize_tuple_struct(
        self,
        name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(Some(name)))
    }

    fn serialize_tuple_variant(
        self,
        name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(Some(name)))
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, crate::ser::Error> {
        Ok(SerializeMap::new())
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
        name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, crate::ser::Error> {
        Err(crate::ser::Error::unsupported_type(Some(name)))
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub(crate) enum __Durum1  {
    Seq(ser::Impossible<Table, crate::ser::Error>),
    Tuple(ser::Impossible<Table, crate::ser::Error>),
    TupleStruct(ser::Impossible<Table, crate::ser::Error>),
    TupleVariant(ser::Impossible<Table, crate::ser::Error>),
    Map(SerializeMap),
    Struct(SerializeMap),
    StructVariant(ser::Impossible<Table, crate::ser::Error>),
    __Bos(::core::marker::PhantomData<()>),
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub(crate) struct __Yer1(::core::option::Option<TableSerializer>);
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl __Yer1 {
    #[inline]
    pub fn of(it: TableSerializer) -> Self { __Yer1(::core::option::Option::Some(it)) }
    #[inline]
    fn al(&mut self) -> TableSerializer { self.0.take().expect("a value was used out of order") }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl ::serde_core::ser::Raw for __Yer1  {
    type Ok = Table;
    type Error = crate::ser::Error;
    type State = __Durum1;
    #[inline]
    fn raw_bool(&mut self, v: bool) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_bool(self.al(), v, ) }
    #[inline]
    fn raw_i8(&mut self, v: i8) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_i8(self.al(), v, ) }
    #[inline]
    fn raw_i16(&mut self, v: i16) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_i16(self.al(), v, ) }
    #[inline]
    fn raw_i32(&mut self, v: i32) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_i32(self.al(), v, ) }
    #[inline]
    fn raw_i64(&mut self, v: i64) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_i64(self.al(), v, ) }
    #[inline]
    fn raw_i128(&mut self, v: i128) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_i128(self.al(), v, ) }
    #[inline]
    fn raw_u8(&mut self, v: u8) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_u8(self.al(), v, ) }
    #[inline]
    fn raw_u16(&mut self, v: u16) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_u16(self.al(), v, ) }
    #[inline]
    fn raw_u32(&mut self, v: u32) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_u32(self.al(), v, ) }
    #[inline]
    fn raw_u64(&mut self, v: u64) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_u64(self.al(), v, ) }
    #[inline]
    fn raw_u128(&mut self, v: u128) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_u128(self.al(), v, ) }
    #[inline]
    fn raw_f32(&mut self, v: f32) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_f32(self.al(), v, ) }
    #[inline]
    fn raw_f64(&mut self, v: f64) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_f64(self.al(), v, ) }
    #[inline]
    fn raw_char(&mut self, v: char) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_char(self.al(), v, ) }
    #[inline]
    fn raw_str(&mut self, v: &str) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_str(self.al(), v, ) }
    #[inline]
    fn raw_bytes(&mut self, v: &[u8]) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_bytes(self.al(), v, ) }
    #[inline]
    fn raw_none(&mut self, ) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_none(self.al(), ) }
    #[inline]
    fn raw_unit(&mut self, ) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_unit(self.al(), ) }
    #[inline]
    fn raw_unit_struct(&mut self, name: &'static str) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_unit_struct(self.al(), name, ) }
    #[inline]
    fn raw_unit_variant(&mut self, name: &'static str, index: u32, variant: &'static str) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_unit_variant(self.al(), name, index, variant, ) }
    fn raw_text<__T: ?Sized + ::core::fmt::Display>(&mut self, v: &__T) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::collect_str(self.al(), v) }
    #[inline]
    fn raw_some<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, value: &__T) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_some(self.al(), value) }
    #[inline]
    fn raw_newtype_struct<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, name: &'static str, value: &__T) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_newtype_struct(self.al(), name, value) }
    #[inline]
    fn raw_newtype_variant<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, name: &'static str, index: u32, variant: &'static str, value: &__T) -> ::core::result::Result<Table, crate::ser::Error> { ::serde_core::ser::Serializer::serialize_newtype_variant(self.al(), name, index, variant, value) }
    #[inline]
    fn raw_seq(&mut self, len: ::core::option::Option<usize>) -> ::core::result::Result<__Durum1, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_seq(self.al(), len, )?; ::core::result::Result::Ok(__Durum1::Seq(__it)) }
    #[inline]
    fn raw_tuple(&mut self, len: usize) -> ::core::result::Result<__Durum1, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_tuple(self.al(), len, )?; ::core::result::Result::Ok(__Durum1::Tuple(__it)) }
    #[inline]
    fn raw_tuple_struct(&mut self, name: &'static str, len: usize) -> ::core::result::Result<__Durum1, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_tuple_struct(self.al(), name, len, )?; ::core::result::Result::Ok(__Durum1::TupleStruct(__it)) }
    #[inline]
    fn raw_tuple_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> ::core::result::Result<__Durum1, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_tuple_variant(self.al(), name, index, variant, len, )?; ::core::result::Result::Ok(__Durum1::TupleVariant(__it)) }
    #[inline]
    fn raw_map(&mut self, len: ::core::option::Option<usize>) -> ::core::result::Result<__Durum1, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_map(self.al(), len, )?; ::core::result::Result::Ok(__Durum1::Map(__it)) }
    #[inline]
    fn raw_struct(&mut self, name: &'static str, len: usize) -> ::core::result::Result<__Durum1, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_struct(self.al(), name, len, )?; ::core::result::Result::Ok(__Durum1::Struct(__it)) }
    #[inline]
    fn raw_struct_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> ::core::result::Result<__Durum1, crate::ser::Error> { let __it = ::serde_core::ser::Serializer::serialize_struct_variant(self.al(), name, index, variant, len, )?; ::core::result::Result::Ok(__Durum1::StructVariant(__it)) }
    #[inline]
    fn raw_element<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum1, _: ::serde_core::ser::Shape, value: &__T) -> ::core::result::Result<(), crate::ser::Error> {
        match state {
            __Durum1::Seq(__r) => ::serde_core::ser::SerializeSeq::serialize_element(__r, &::serde_core::ser::ByRef(value)),
            __Durum1::Tuple(__r) => ::serde_core::ser::SerializeTuple::serialize_element(__r, &::serde_core::ser::ByRef(value)),
            __Durum1::TupleStruct(__r) => ::serde_core::ser::SerializeTupleStruct::serialize_field(__r, &::serde_core::ser::ByRef(value)),
            __Durum1::TupleVariant(__r) => ::serde_core::ser::SerializeTupleVariant::serialize_field(__r, &::serde_core::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_key<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum1, key: &__T) -> ::core::result::Result<(), crate::ser::Error> {
        match state {
            __Durum1::Map(__r) => ::serde_core::ser::SerializeMap::serialize_key(__r, key),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_value<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum1, value: &__T) -> ::core::result::Result<(), crate::ser::Error> {
        match state {
            __Durum1::Map(__r) => ::serde_core::ser::SerializeMap::serialize_value(__r, value),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_entry<__K: ?Sized + ::serde_core::ser::Emit<Self>, __V: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum1, key: &__K, value: &__V) -> ::core::result::Result<(), crate::ser::Error> {
        match state {
            __Durum1::Map(__r) => ::serde_core::ser::SerializeMap::serialize_entry(__r, key, value),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_field<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum1, _: ::serde_core::ser::Shape, key: &'static str, value: &__T) -> ::core::result::Result<(), crate::ser::Error> {
        match state {
            __Durum1::Struct(__r) => ::serde_core::ser::SerializeStruct::serialize_field(__r, key, value),
            __Durum1::StructVariant(__r) => ::serde_core::ser::SerializeStructVariant::serialize_field(__r, key, &::serde_core::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_skip(&mut self, state: &mut __Durum1, _: ::serde_core::ser::Shape, key: &'static str) -> ::core::result::Result<(), crate::ser::Error> {
        match state {
            __Durum1::Struct(__r) => ::serde_core::ser::SerializeStruct::skip_field(__r, key),
            __Durum1::StructVariant(__r) => ::serde_core::ser::SerializeStructVariant::skip_field(__r, key),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_end(&mut self, state: __Durum1, _: ::serde_core::ser::Shape) -> ::core::result::Result<Table, crate::ser::Error> {
        match state {
            __Durum1::Seq(__r) => ::serde_core::ser::SerializeSeq::end(__r),
            __Durum1::Tuple(__r) => ::serde_core::ser::SerializeTuple::end(__r),
            __Durum1::TupleStruct(__r) => ::serde_core::ser::SerializeTupleStruct::end(__r),
            __Durum1::TupleVariant(__r) => ::serde_core::ser::SerializeTupleVariant::end(__r),
            __Durum1::Map(__r) => ::serde_core::ser::SerializeMap::end(__r),
            __Durum1::Struct(__r) => ::serde_core::ser::SerializeStruct::end(__r),
            __Durum1::StructVariant(__r) => ::serde_core::ser::SerializeStructVariant::end(__r),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    fn raw_is_human_readable(&self) -> bool { true }
}


pub(crate) struct SerializeMap {
    map: Table,
    next_key: Option<String>,
}

impl SerializeMap {
    pub(crate) fn new() -> Self {
        Self {
            map: Table::new(),
            next_key: None,
        }
    }

    pub(crate) fn with_capacity(capacity: usize) -> Self {
        Self {
            map: Table::with_capacity(capacity),
            next_key: None,
        }
    }

    fn write_entry<T>(&mut self, key: String, value: &T) -> Result<(), crate::ser::Error>
    where
        T: ser::Serialize + ?Sized,
    {
        match Value::try_from(value) {
            Ok(value) => {
                self.map.insert(key, value);
            }
            Err(crate::ser::Error {
                inner: crate::ser::ErrorInner::UnsupportedNone,
            }) => {}
            Err(e) => return Err(e),
        }
        Ok(())
    }
}

impl ser::SerializeMap for SerializeMap {
    type Ok = Table;
    type Error = crate::ser::Error;
    type Raw = crate::table::__Yer1;

    fn serialize_key<T>(&mut self, key: &T) -> Result<(), crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        match Value::try_from((&::serde_core::ser::ByRef(key)))? {
            Value::String(s) => self.next_key = Some(s),
            _ => return Err(crate::ser::Error::key_not_string()),
        };
        Ok(())
    }

    fn serialize_value<T>(&mut self, value: &T) -> Result<(), crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        let key = self.next_key.take();
        let key = key.expect("serialize_value called before serialize_key");
        self.write_entry(key, (&::serde_core::ser::ByRef(value)))
    }

    fn serialize_entry<K, V>(&mut self, key: &K, value: &V) -> Result<(), Self::Error>
    where
        K: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
        V: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _; use ::serde_core::ser::Emit as _;
        let Value::String(key) = Value::try_from((&::serde_core::ser::ByRef(key)))? else {
            return Err(crate::ser::Error::key_not_string());
        };
        self.write_entry(key, (&::serde_core::ser::ByRef(value)))
    }

    fn end(self) -> Result<Table, crate::ser::Error> {
        Ok(self.map)
    }
}

impl ser::SerializeStruct for SerializeMap {
    type Ok = Table;
    type Error = crate::ser::Error;
    type Raw = crate::table::__Yer1;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), crate::ser::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        ser::SerializeMap::serialize_entry(self, &key, value)
    }

    fn end(self) -> Result<Table, crate::ser::Error> {
        ser::SerializeMap::end(self)
    }
}
