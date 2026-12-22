//! Serialization support for [`Datetime`][crate::Datetime]

/// Check if serializing a [`Datetime`][crate::Datetime]
pub fn is_datetime(name: &'static str) -> bool {
    crate::datetime::is_datetime(name)
}

/// See [`DatetimeSerializer`]
#[derive(Debug)]
#[non_exhaustive]
pub enum SerializerError {
    /// Unsupported datetime format
    InvalidFormat(crate::DatetimeParseError),
    /// Unsupported serialization protocol
    InvalidProtocol,
}

impl serde_core::ser::Error for SerializerError {
    fn custom<T>(_msg: T) -> Self
    where
        T: core::fmt::Display,
    {
        Self::InvalidProtocol
    }
}

impl core::fmt::Display for SerializerError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidFormat(e) => e.fmt(formatter),
            Self::InvalidProtocol => "invalid serialization protocol".fmt(formatter),
        }
    }
}

impl core::error::Error for SerializerError {}

/// Serializer / format support for emitting [`Datetime`][crate::Datetime]
#[derive(Default)]
pub struct DatetimeSerializer {
    value: Option<crate::Datetime>,
}

impl DatetimeSerializer {
    /// Create a serializer to emit [`Datetime`][crate::Datetime]
    pub fn new() -> Self {
        Self { value: None }
    }

    /// See [`serde_core::ser::SerializeStruct::serialize_field`]
    pub fn serialize_field<T>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), SerializerError>
    where
        T: serde_core::ser::Serialize + ?Sized,
    {
        if key == crate::datetime::FIELD {
            self.value = Some(value.serialize(DatetimeFieldSerializer::default())?);
        }

        Ok(())
    }

    /// See [`serde_core::ser::SerializeStruct::end`]
    pub fn end(self) -> Result<crate::Datetime, SerializerError> {
        self.value.ok_or(SerializerError::InvalidProtocol)
    }
}

#[derive(Default)]
struct DatetimeFieldSerializer {}

impl serde_core::ser::Serializer for DatetimeFieldSerializer {
    type Ok = crate::Datetime;
    type Error = SerializerError;
    type Raw = crate::ser::__Yer0;
    type SerializeSeq = serde_core::ser::Impossible<Self::Ok, Self::Error>;
    type SerializeTuple = serde_core::ser::Impossible<Self::Ok, Self::Error>;
    type SerializeTupleStruct = serde_core::ser::Impossible<Self::Ok, Self::Error>;
    type SerializeTupleVariant = serde_core::ser::Impossible<Self::Ok, Self::Error>;
    type SerializeMap = serde_core::ser::Impossible<Self::Ok, Self::Error>;
    type SerializeStruct = serde_core::ser::Impossible<Self::Ok, Self::Error>;
    type SerializeStructVariant = serde_core::ser::Impossible<Self::Ok, Self::Error>;

    fn serialize_bool(self, _value: bool) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_i8(self, _value: i8) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_i16(self, _value: i16) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_i32(self, _value: i32) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_i64(self, _value: i64) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_u8(self, _value: u8) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_u16(self, _value: u16) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_u32(self, _value: u32) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_u64(self, _value: u64) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_f32(self, _value: f32) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_f64(self, _value: f64) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_char(self, _value: char) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> {
        v.parse::<crate::Datetime>()
            .map_err(SerializerError::InvalidFormat)
    }

    fn serialize_bytes(self, _value: &[u8]) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_some<T>(self, _value: &T) -> Result<Self::Ok, Self::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_newtype_struct<T>(
        self,
        _name: &'static str,
        _value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: ::serde_core::ser::Emit<Self::Raw> + ?Sized,
    {
        Err(SerializerError::InvalidProtocol)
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
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        Err(SerializerError::InvalidProtocol)
    }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub(crate) enum __Durum0  {
    Seq(serde_core::ser::Impossible<crate::Datetime, SerializerError>),
    Tuple(serde_core::ser::Impossible<crate::Datetime, SerializerError>),
    TupleStruct(serde_core::ser::Impossible<crate::Datetime, SerializerError>),
    TupleVariant(serde_core::ser::Impossible<crate::Datetime, SerializerError>),
    Map(serde_core::ser::Impossible<crate::Datetime, SerializerError>),
    Struct(serde_core::ser::Impossible<crate::Datetime, SerializerError>),
    StructVariant(serde_core::ser::Impossible<crate::Datetime, SerializerError>),
    __Bos(::core::marker::PhantomData<()>),
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
pub(crate) struct __Yer0(::core::option::Option<DatetimeFieldSerializer>);
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl __Yer0 {
    #[inline]
    pub fn of(it: DatetimeFieldSerializer) -> Self { __Yer0(::core::option::Option::Some(it)) }
    #[inline]
    fn al(&mut self) -> DatetimeFieldSerializer { self.0.take().expect("a value was used out of order") }
}
#[doc(hidden)]
#[allow(warnings, clippy::all)]
impl ::serde_core::ser::Raw for __Yer0  {
    type Ok = crate::Datetime;
    type Error = SerializerError;
    type State = __Durum0;
    #[inline]
    fn raw_bool(&mut self, v: bool) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_bool(self.al(), v, ) }
    #[inline]
    fn raw_i8(&mut self, v: i8) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_i8(self.al(), v, ) }
    #[inline]
    fn raw_i16(&mut self, v: i16) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_i16(self.al(), v, ) }
    #[inline]
    fn raw_i32(&mut self, v: i32) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_i32(self.al(), v, ) }
    #[inline]
    fn raw_i64(&mut self, v: i64) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_i64(self.al(), v, ) }
    #[inline]
    fn raw_i128(&mut self, v: i128) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_i128(self.al(), v, ) }
    #[inline]
    fn raw_u8(&mut self, v: u8) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_u8(self.al(), v, ) }
    #[inline]
    fn raw_u16(&mut self, v: u16) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_u16(self.al(), v, ) }
    #[inline]
    fn raw_u32(&mut self, v: u32) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_u32(self.al(), v, ) }
    #[inline]
    fn raw_u64(&mut self, v: u64) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_u64(self.al(), v, ) }
    #[inline]
    fn raw_u128(&mut self, v: u128) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_u128(self.al(), v, ) }
    #[inline]
    fn raw_f32(&mut self, v: f32) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_f32(self.al(), v, ) }
    #[inline]
    fn raw_f64(&mut self, v: f64) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_f64(self.al(), v, ) }
    #[inline]
    fn raw_char(&mut self, v: char) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_char(self.al(), v, ) }
    #[inline]
    fn raw_str(&mut self, v: &str) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_str(self.al(), v, ) }
    #[inline]
    fn raw_bytes(&mut self, v: &[u8]) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_bytes(self.al(), v, ) }
    #[inline]
    fn raw_none(&mut self, ) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_none(self.al(), ) }
    #[inline]
    fn raw_unit(&mut self, ) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_unit(self.al(), ) }
    #[inline]
    fn raw_unit_struct(&mut self, name: &'static str) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_unit_struct(self.al(), name, ) }
    #[inline]
    fn raw_unit_variant(&mut self, name: &'static str, index: u32, variant: &'static str) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_unit_variant(self.al(), name, index, variant, ) }
    fn raw_text<__T: ?Sized + ::core::fmt::Display>(&mut self, v: &__T) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::collect_str(self.al(), v) }
    #[inline]
    fn raw_some<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, value: &__T) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_some(self.al(), value) }
    #[inline]
    fn raw_newtype_struct<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, name: &'static str, value: &__T) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_newtype_struct(self.al(), name, value) }
    #[inline]
    fn raw_newtype_variant<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, name: &'static str, index: u32, variant: &'static str, value: &__T) -> ::core::result::Result<crate::Datetime, SerializerError> { ::serde_core::ser::Serializer::serialize_newtype_variant(self.al(), name, index, variant, value) }
    #[inline]
    fn raw_seq(&mut self, len: ::core::option::Option<usize>) -> ::core::result::Result<__Durum0, SerializerError> { let __it = ::serde_core::ser::Serializer::serialize_seq(self.al(), len, )?; ::core::result::Result::Ok(__Durum0::Seq(__it)) }
    #[inline]
    fn raw_tuple(&mut self, len: usize) -> ::core::result::Result<__Durum0, SerializerError> { let __it = ::serde_core::ser::Serializer::serialize_tuple(self.al(), len, )?; ::core::result::Result::Ok(__Durum0::Tuple(__it)) }
    #[inline]
    fn raw_tuple_struct(&mut self, name: &'static str, len: usize) -> ::core::result::Result<__Durum0, SerializerError> { let __it = ::serde_core::ser::Serializer::serialize_tuple_struct(self.al(), name, len, )?; ::core::result::Result::Ok(__Durum0::TupleStruct(__it)) }
    #[inline]
    fn raw_tuple_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> ::core::result::Result<__Durum0, SerializerError> { let __it = ::serde_core::ser::Serializer::serialize_tuple_variant(self.al(), name, index, variant, len, )?; ::core::result::Result::Ok(__Durum0::TupleVariant(__it)) }
    #[inline]
    fn raw_map(&mut self, len: ::core::option::Option<usize>) -> ::core::result::Result<__Durum0, SerializerError> { let __it = ::serde_core::ser::Serializer::serialize_map(self.al(), len, )?; ::core::result::Result::Ok(__Durum0::Map(__it)) }
    #[inline]
    fn raw_struct(&mut self, name: &'static str, len: usize) -> ::core::result::Result<__Durum0, SerializerError> { let __it = ::serde_core::ser::Serializer::serialize_struct(self.al(), name, len, )?; ::core::result::Result::Ok(__Durum0::Struct(__it)) }
    #[inline]
    fn raw_struct_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> ::core::result::Result<__Durum0, SerializerError> { let __it = ::serde_core::ser::Serializer::serialize_struct_variant(self.al(), name, index, variant, len, )?; ::core::result::Result::Ok(__Durum0::StructVariant(__it)) }
    #[inline]
    fn raw_element<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum0, _: ::serde_core::ser::Shape, value: &__T) -> ::core::result::Result<(), SerializerError> {
        match state {
            __Durum0::Seq(__r) => ::serde_core::ser::SerializeSeq::serialize_element(__r, &::serde_core::ser::ByRef(value)),
            __Durum0::Tuple(__r) => ::serde_core::ser::SerializeTuple::serialize_element(__r, &::serde_core::ser::ByRef(value)),
            __Durum0::TupleStruct(__r) => ::serde_core::ser::SerializeTupleStruct::serialize_field(__r, &::serde_core::ser::ByRef(value)),
            __Durum0::TupleVariant(__r) => ::serde_core::ser::SerializeTupleVariant::serialize_field(__r, &::serde_core::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_key<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum0, key: &__T) -> ::core::result::Result<(), SerializerError> {
        match state {
            __Durum0::Map(__r) => ::serde_core::ser::SerializeMap::serialize_key(__r, &::serde_core::ser::ByRef(key)),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_value<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum0, value: &__T) -> ::core::result::Result<(), SerializerError> {
        match state {
            __Durum0::Map(__r) => ::serde_core::ser::SerializeMap::serialize_value(__r, &::serde_core::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_entry<__K: ?Sized + ::serde_core::ser::Emit<Self>, __V: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum0, key: &__K, value: &__V) -> ::core::result::Result<(), SerializerError> {
        match state {
            __Durum0::Map(__r) => ::serde_core::ser::SerializeMap::serialize_entry(__r, &::serde_core::ser::ByRef(key), &::serde_core::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_field<__T: ?Sized + ::serde_core::ser::Emit<Self>>(&mut self, state: &mut __Durum0, _: ::serde_core::ser::Shape, key: &'static str, value: &__T) -> ::core::result::Result<(), SerializerError> {
        match state {
            __Durum0::Struct(__r) => ::serde_core::ser::SerializeStruct::serialize_field(__r, key, &::serde_core::ser::ByRef(value)),
            __Durum0::StructVariant(__r) => ::serde_core::ser::SerializeStructVariant::serialize_field(__r, key, &::serde_core::ser::ByRef(value)),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_skip(&mut self, state: &mut __Durum0, _: ::serde_core::ser::Shape, key: &'static str) -> ::core::result::Result<(), SerializerError> {
        match state {
            __Durum0::Struct(__r) => ::serde_core::ser::SerializeStruct::skip_field(__r, key),
            __Durum0::StructVariant(__r) => ::serde_core::ser::SerializeStructVariant::skip_field(__r, key),
            _ => ::core::result::Result::Err(::serde_core::ser::Error::custom("a value was used out of order")),
        }
    }
    #[inline]
    fn raw_end(&mut self, state: __Durum0, _: ::serde_core::ser::Shape) -> ::core::result::Result<crate::Datetime, SerializerError> {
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

