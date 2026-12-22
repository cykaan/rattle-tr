#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum SerializationStrategy {
    Value,
    Table,
    ArrayOfTables,
    Skip,
    Unknown,
}

impl<T> From<&T> for SerializationStrategy
where
    T: serde_core::ser::Serialize + ?Sized,
{
    fn from(value: &T) -> Self {
        value.serialize(WalkValue).unwrap_err()
    }
}

impl serde_core::ser::Error for SerializationStrategy {
    fn custom<T>(_msg: T) -> Self
    where
        T: core::fmt::Display,
    {
        Self::Unknown
    }
}

impl core::fmt::Display for SerializationStrategy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        "error".fmt(f)
    }
}

impl core::error::Error for SerializationStrategy {}

struct WalkValue;

impl serde_core::ser::Serializer for WalkValue {
    type Ok = core::convert::Infallible;
    type Error = SerializationStrategy;
    type Raw = crate::ser::document::strategy::__Yer0;
    type SerializeSeq = ArrayWalkValue;
    type SerializeTuple = ArrayWalkValue;
    type SerializeTupleStruct = ArrayWalkValue;
    type SerializeTupleVariant = serde_core::ser::Impossible<Self::Ok, Self::Error>;
    type SerializeMap = serde_core::ser::Impossible<Self::Ok, Self::Error>;
    type SerializeStruct = StructWalkValue;
    type SerializeStructVariant = serde_core::ser::Impossible<Self::Ok, Self::Error>;

    fn serialize_bool(self, _v: bool) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_i8(self, _v: i8) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_i16(self, _v: i16) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_i32(self, _v: i32) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_i64(self, _v: i64) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_i128(self, _v: i128) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_u8(self, _v: u8) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_u16(self, _v: u16) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_u32(self, _v: u32) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_u64(self, _v: u64) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_u128(self, _v: u128) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_f32(self, _v: f32) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_f64(self, _v: f64) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_char(self, _v: char) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_str(self, _v: &str) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_bytes(self, _v: &[u8]) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Skip)
    }

    fn serialize_some<T>(self, v: &T) -> Result<Self::Ok, Self::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        v.emit_raw(&mut crate::ser::document::strategy::__Yer0::of(self))
    }

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        Err(SerializationStrategy::Value)
    }

    fn serialize_newtype_struct<T>(
        self,
        _name: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        v.emit_raw(&mut crate::ser::document::strategy::__Yer0::of(self))
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    {
        Err(SerializationStrategy::Table)
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        Ok(ArrayWalkValue::new())
    }

    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple, Self::Error> {
        self.serialize_seq(Some(len))
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct, Self::Error> {
        self.serialize_seq(Some(len))
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> {
        Err(SerializationStrategy::Table)
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        Err(SerializationStrategy::Table)
    }

    fn serialize_struct(
        self,
        name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        if toml_datetime::ser::is_datetime(name) {
            Ok(StructWalkValue)
        } else {
            Err(SerializationStrategy::Table)
        }
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        Err(SerializationStrategy::Table)
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub(crate) enum __Durum0  {
    Seq(ArrayWalkValue),
    Tuple(ArrayWalkValue),
    TupleStruct(ArrayWalkValue),
    TupleVariant(serde_core::ser::Impossible<core::convert::Infallible, SerializationStrategy>),
    Map(serde_core::ser::Impossible<core::convert::Infallible, SerializationStrategy>),
    Struct(StructWalkValue),
    StructVariant(serde_core::ser::Impossible<core::convert::Infallible, SerializationStrategy>),
    __Bos(::core::marker::PhantomData<()>),
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub(crate) struct __Yer0(::core::option::Option<WalkValue>);
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl __Yer0 {
    #[inline]
    pub fn of(it: WalkValue) -> Self { __Yer0(::core::option::Option::Some(it)) }
    #[inline]
    fn al(&mut self) -> WalkValue { self.0.take().expect("a value was used out of order") }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl ::serde_core::ser::Raw for __Yer0  {
    type Ok = core::convert::Infallible;
    type Error = SerializationStrategy;
    type State = __Durum0;
    #[inline]
    fn raw_bool(&mut self, v: bool) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_bool(self.al(), v, ) }
    #[inline]
    fn raw_i8(&mut self, v: i8) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_i8(self.al(), v, ) }
    #[inline]
    fn raw_i16(&mut self, v: i16) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_i16(self.al(), v, ) }
    #[inline]
    fn raw_i32(&mut self, v: i32) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_i32(self.al(), v, ) }
    #[inline]
    fn raw_i64(&mut self, v: i64) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_i64(self.al(), v, ) }
    #[inline]
    fn raw_i128(&mut self, v: i128) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_i128(self.al(), v, ) }
    #[inline]
    fn raw_u8(&mut self, v: u8) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_u8(self.al(), v, ) }
    #[inline]
    fn raw_u16(&mut self, v: u16) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_u16(self.al(), v, ) }
    #[inline]
    fn raw_u32(&mut self, v: u32) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_u32(self.al(), v, ) }
    #[inline]
    fn raw_u64(&mut self, v: u64) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_u64(self.al(), v, ) }
    #[inline]
    fn raw_u128(&mut self, v: u128) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_u128(self.al(), v, ) }
    #[inline]
    fn raw_f32(&mut self, v: f32) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_f32(self.al(), v, ) }
    #[inline]
    fn raw_f64(&mut self, v: f64) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_f64(self.al(), v, ) }
    #[inline]
    fn raw_char(&mut self, v: char) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_char(self.al(), v, ) }
    #[inline]
    fn raw_str(&mut self, v: &str) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_str(self.al(), v, ) }
    #[inline]
    fn raw_bytes(&mut self, v: &[u8]) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_bytes(self.al(), v, ) }
    #[inline]
    fn raw_none(&mut self, ) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_none(self.al(), ) }
    #[inline]
    fn raw_unit(&mut self, ) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_unit(self.al(), ) }
    #[inline]
    fn raw_unit_struct(&mut self, name: &'static str) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_unit_struct(self.al(), name, ) }
    #[inline]
    fn raw_unit_variant(&mut self, name: &'static str, index: u32, variant: &'static str) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_unit_variant(self.al(), name, index, variant, ) }
    fn raw_text<__T: ?Sized + ::core::fmt::Display>(&mut self, v: &__T) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::collect_str(self.al(), v) }
    #[inline]
    fn raw_some<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, value: &__T) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_some(self.al(), value) }
    #[inline]
    fn raw_newtype_struct<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, name: &'static str, value: &__T) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_newtype_struct(self.al(), name, value) }
    #[inline]
    fn raw_newtype_variant<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, name: &'static str, index: u32, variant: &'static str, value: &__T) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> { ::serde_core::ser::Serializer::serialize_newtype_variant(self.al(), name, index, variant, value) }
    #[inline]
    fn raw_seq(&mut self, len: ::core::option::Option<usize>) -> ::core::result::Result<__Durum0, SerializationStrategy> { let __it = ::serde_core::ser::Serializer::serialize_seq(self.al(), len, )?; ::core::result::Result::Ok(__Durum0::Seq(__it)) }
    #[inline]
    fn raw_tuple(&mut self, len: usize) -> ::core::result::Result<__Durum0, SerializationStrategy> { let __it = ::serde_core::ser::Serializer::serialize_tuple(self.al(), len, )?; ::core::result::Result::Ok(__Durum0::Tuple(__it)) }
    #[inline]
    fn raw_tuple_struct(&mut self, name: &'static str, len: usize) -> ::core::result::Result<__Durum0, SerializationStrategy> { let __it = ::serde_core::ser::Serializer::serialize_tuple_struct(self.al(), name, len, )?; ::core::result::Result::Ok(__Durum0::TupleStruct(__it)) }
    #[inline]
    fn raw_tuple_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> ::core::result::Result<__Durum0, SerializationStrategy> { let __it = ::serde_core::ser::Serializer::serialize_tuple_variant(self.al(), name, index, variant, len, )?; ::core::result::Result::Ok(__Durum0::TupleVariant(__it)) }
    #[inline]
    fn raw_map(&mut self, len: ::core::option::Option<usize>) -> ::core::result::Result<__Durum0, SerializationStrategy> { let __it = ::serde_core::ser::Serializer::serialize_map(self.al(), len, )?; ::core::result::Result::Ok(__Durum0::Map(__it)) }
    #[inline]
    fn raw_struct(&mut self, name: &'static str, len: usize) -> ::core::result::Result<__Durum0, SerializationStrategy> { let __it = ::serde_core::ser::Serializer::serialize_struct(self.al(), name, len, )?; ::core::result::Result::Ok(__Durum0::Struct(__it)) }
    #[inline]
    fn raw_struct_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> ::core::result::Result<__Durum0, SerializationStrategy> { let __it = ::serde_core::ser::Serializer::serialize_struct_variant(self.al(), name, index, variant, len, )?; ::core::result::Result::Ok(__Durum0::StructVariant(__it)) }
    #[inline]
    fn raw_element<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum0, _: ::serde_core::ser::Shape, value: &__T) -> ::core::result::Result<(), SerializationStrategy> {
        match state {
            __Durum0::Seq(__r) => ::serde_core::ser::SerializeSeq::serialize_element(__r, value),
            __Durum0::Tuple(__r) => ::serde_core::ser::SerializeTuple::serialize_element(__r, value),
            __Durum0::TupleStruct(__r) => ::serde_core::ser::SerializeTupleStruct::serialize_field(__r, value),
            __Durum0::TupleVariant(__r) => ::serde_core::ser::SerializeTupleVariant::serialize_field(__r, &::serde_core::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_key<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum0, key: &__T) -> ::core::result::Result<(), SerializationStrategy> {
        match state {
            __Durum0::Map(__r) => ::serde_core::ser::SerializeMap::serialize_key(__r, &::serde_core::ser::ByRef(key)),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_value<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum0, value: &__T) -> ::core::result::Result<(), SerializationStrategy> {
        match state {
            __Durum0::Map(__r) => ::serde_core::ser::SerializeMap::serialize_value(__r, &::serde_core::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_entry<__K: ?Sized + ::serde_core::ser::Emit<Self>, __V: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum0, key: &__K, value: &__V) -> ::core::result::Result<(), SerializationStrategy> {
        match state {
            __Durum0::Map(__r) => ::serde_core::ser::SerializeMap::serialize_entry(__r, &::serde_core::ser::ByRef(key), &::serde_core::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_field<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum0, _: ::serde_core::ser::Shape, key: &'static str, value: &__T) -> ::core::result::Result<(), SerializationStrategy> {
        match state {
            __Durum0::Struct(__r) => ::serde_core::ser::SerializeStruct::serialize_field(__r, key, value),
            __Durum0::StructVariant(__r) => ::serde_core::ser::SerializeStructVariant::serialize_field(__r, key, &::serde_core::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_skip(&mut self, state: &mut __Durum0, _: ::serde_core::ser::Shape, key: &'static str) -> ::core::result::Result<(), SerializationStrategy> {
        match state {
            __Durum0::Struct(__r) => ::serde_core::ser::SerializeStruct::skip_field(__r, key),
            __Durum0::StructVariant(__r) => ::serde_core::ser::SerializeStructVariant::skip_field(__r, key),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_end(&mut self, state: __Durum0, _: ::serde_core::ser::Shape) -> ::core::result::Result<core::convert::Infallible, SerializationStrategy> {
        match state {
            __Durum0::Seq(__r) => ::serde_core::ser::SerializeSeq::end(__r),
            __Durum0::Tuple(__r) => ::serde_core::ser::SerializeTuple::end(__r),
            __Durum0::TupleStruct(__r) => ::serde_core::ser::SerializeTupleStruct::end(__r),
            __Durum0::TupleVariant(__r) => ::serde_core::ser::SerializeTupleVariant::end(__r),
            __Durum0::Map(__r) => ::serde_core::ser::SerializeMap::end(__r),
            __Durum0::Struct(__r) => ::serde_core::ser::SerializeStruct::end(__r),
            __Durum0::StructVariant(__r) => ::serde_core::ser::SerializeStructVariant::end(__r),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    fn raw_is_human_readable(&self) -> bool { true }
}


#[doc(hidden)]
pub(crate) struct ArrayWalkValue {
    is_empty: bool,
}

impl ArrayWalkValue {
    fn new() -> Self {
        Self { is_empty: true }
    }

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), SerializationStrategy>
    where
        T: serde_core::ser::Serialize + ?Sized,
    {
        self.is_empty = false;
        match SerializationStrategy::from(value) {
            SerializationStrategy::Value
            | SerializationStrategy::ArrayOfTables
            | SerializationStrategy::Unknown
            | SerializationStrategy::Skip => Err(SerializationStrategy::Value),
            SerializationStrategy::Table => Ok(()),
        }
    }

    fn end(self) -> Result<core::convert::Infallible, SerializationStrategy> {
        if self.is_empty {
            Err(SerializationStrategy::Value)
        } else {
            Err(SerializationStrategy::ArrayOfTables)
        }
    }
}

impl serde_core::ser::SerializeSeq for ArrayWalkValue {
    type Ok = core::convert::Infallible;
    type Error = SerializationStrategy;
    type Raw = crate::ser::document::strategy::__Yer0;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        self.serialize_element((&::serde_core::ser::ByRef(value)))
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        self.end()
    }
}

impl serde_core::ser::SerializeTuple for ArrayWalkValue {
    type Ok = core::convert::Infallible;
    type Error = SerializationStrategy;
    type Raw = crate::ser::document::strategy::__Yer0;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        self.serialize_element((&::serde_core::ser::ByRef(value)))
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        self.end()
    }
}

impl serde_core::ser::SerializeTupleStruct for ArrayWalkValue {
    type Ok = core::convert::Infallible;
    type Error = SerializationStrategy;
    type Raw = crate::ser::document::strategy::__Yer0;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    { #[allow(unused_imports)] use ::serde_core::ser::Serialize as _; use ::serde_core::ser::Emit as _;
        self.serialize_element((&::serde_core::ser::ByRef(value)))
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        self.end()
    }
}

pub(crate) struct StructWalkValue;

impl serde_core::ser::SerializeMap for StructWalkValue {
    type Ok = core::convert::Infallible;
    type Error = SerializationStrategy;
    type Raw = ::serde_core::ser::NoRaw<Self::Error>;

    fn serialize_key<T>(&mut self, _input: &T) -> Result<(), Self::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    {
        Ok(())
    }

    fn serialize_value<T>(&mut self, _value: &T) -> Result<(), Self::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        // is date time
        Err(SerializationStrategy::Value)
    }
}

impl serde_core::ser::SerializeStruct for StructWalkValue {
    type Ok = core::convert::Infallible;
    type Error = SerializationStrategy;
    type Raw = crate::ser::document::strategy::__Yer0;

    fn serialize_field<T>(&mut self, _key: &'static str, _value: &T) -> Result<(), Self::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        // is date time
        Err(SerializationStrategy::Value)
    }
}
