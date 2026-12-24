// Super explicit first paragraph because this shows up at the top level and
// trips up people who are just looking for basic Serialize / Deserialize
// documentation.
/// Helper macro when implementing the `Deserializer` part of a new data format
/// for Serde.
///
/// Some [`Deserializer`] implementations for self-describing formats do not
/// care what hint the [`Visitor`] gives them, they just want to blindly call
/// the [`Visitor`] method corresponding to the data they can tell is in the
/// input. This requires repetitive implementations of all the [`Deserializer`]
/// trait methods.
///
/// ```edition2021
/// # use serde::forward_to_deserialize_any;
/// # use serde::de::{value, Deserializer, Visitor};
/// #
/// # struct MyDeserializer;
/// #
/// # impl<'de> Deserializer<'de> for MyDeserializer {
/// #     type Error = value::Error;
/// #
/// #     fn deserialize_any<V>(self, _: V) -> Result<V::Value, Self::Error>
/// #     where
/// #         V: Visitor<'de>,
/// #     {
/// #         unimplemented!()
/// #     }
/// #
/// #[inline]
/// fn deserialize_bool<V>(self, visitor: V) -> Result<V::Value, Self::Error>
/// where
///     V: Visitor<'de>,
/// {
///     self.deserialize_any(visitor)
/// }
/// #
/// #     forward_to_deserialize_any! {
/// #         i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
/// #         bytes byte_buf option unit unit_struct newtype_struct seq tuple
/// #         tuple_struct map struct enum identifier ignored_any
/// #     }
/// # }
/// ```
///
/// The `forward_to_deserialize_any!` macro implements these simple forwarding
/// methods so that they forward directly to [`Deserializer::deserialize_any`].
/// You can choose which methods to forward.
///
/// ```edition2021
/// # use serde::forward_to_deserialize_any;
/// # use serde::de::{value, Deserializer, Visitor};
/// #
/// # struct MyDeserializer;
/// #
/// impl<'de> Deserializer<'de> for MyDeserializer {
/// #   type Error = value::Error;
/// #
///     fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
///     where
///         V: Visitor<'de>,
///     {
///         /* ... */
/// #       let _ = visitor;
/// #       unimplemented!()
///     }
///
///     forward_to_deserialize_any! {
///         bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
///         bytes byte_buf option unit unit_struct newtype_struct seq tuple
///         tuple_struct map struct enum identifier ignored_any
///     }
/// }
/// ```
///
/// The macro assumes the convention that your `Deserializer` lifetime parameter
/// is called `'de` and that the `Visitor` type parameters on each method are
/// called `V`. A different type parameter and a different lifetime can be
/// specified explicitly if necessary.
///
/// ```edition2021
/// # use serde::forward_to_deserialize_any;
/// # use serde::de::{value, Deserializer, Visitor};
/// # use std::marker::PhantomData;
/// #
/// # struct MyDeserializer<V>(PhantomData<V>);
/// #
/// # impl<'q, V> Deserializer<'q> for MyDeserializer<V> {
/// #     type Error = value::Error;
/// #
/// #     fn deserialize_any<W>(self, visitor: W) -> Result<W::Value, Self::Error>
/// #     where
/// #         W: Visitor<'q>,
/// #     {
/// #         unimplemented!()
/// #     }
/// #
/// forward_to_deserialize_any! {
///     <W: Visitor<'q>>
///     bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
///     bytes byte_buf option unit unit_struct newtype_struct seq tuple
///     tuple_struct map struct enum identifier ignored_any
/// }
/// # }
/// ```
///
/// [`Deserializer`]: crate::Deserializer
/// [`Visitor`]: crate::de::Visitor
/// [`Deserializer::deserialize_any`]: crate::Deserializer::deserialize_any
#[macro_export(local_inner_macros)]
macro_rules! forward_to_deserialize_any {
    (<$visitor:ident: Visitor<$lifetime:tt>> $($func:ident)*) => {
        $(forward_to_deserialize_any_helper!{$func<$lifetime, $visitor>})*
    };
    // This case must be after the previous one.
    ($($func:ident)*) => {
        $(forward_to_deserialize_any_helper!{$func<'de, V>})*
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! forward_to_deserialize_any_method {
    ($func:ident<$l:tt, $v:ident>($($arg:ident : $ty:ty),*)) => {
        #[inline]
        fn $func<$v>(self, $($arg: $ty,)* visitor: $v) -> $crate::__private::Result<$v::Value, <Self as $crate::de::Deserializer<$l>>::Error>
        where
            $v: $crate::de::Accept<$l, <Self as $crate::de::Deserializer<$l>>::Raw>,
        {
            $(
                let _ = $arg;
            )*
            self.deserialize_any(visitor)
        }
    };
}

#[doc(hidden)]
#[macro_export(local_inner_macros)]
macro_rules! forward_to_deserialize_any_helper {
    (bool<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_bool<$l, $v>()}
    };
    (i8<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_i8<$l, $v>()}
    };
    (i16<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_i16<$l, $v>()}
    };
    (i32<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_i32<$l, $v>()}
    };
    (i64<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_i64<$l, $v>()}
    };
    (i128<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_i128<$l, $v>()}
    };
    (u8<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_u8<$l, $v>()}
    };
    (u16<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_u16<$l, $v>()}
    };
    (u32<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_u32<$l, $v>()}
    };
    (u64<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_u64<$l, $v>()}
    };
    (u128<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_u128<$l, $v>()}
    };
    (f32<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_f32<$l, $v>()}
    };
    (f64<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_f64<$l, $v>()}
    };
    (char<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_char<$l, $v>()}
    };
    (str<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_str<$l, $v>()}
    };
    (string<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_string<$l, $v>()}
    };
    (bytes<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_bytes<$l, $v>()}
    };
    (byte_buf<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_byte_buf<$l, $v>()}
    };
    (option<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_option<$l, $v>()}
    };
    (unit<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_unit<$l, $v>()}
    };
    (unit_struct<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_unit_struct<$l, $v>(name: &'static str)}
    };
    (newtype_struct<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_newtype_struct<$l, $v>(name: &'static str)}
    };
    (seq<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_seq<$l, $v>()}
    };
    (tuple<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_tuple<$l, $v>(len: usize)}
    };
    (tuple_struct<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_tuple_struct<$l, $v>(name: &'static str, len: usize)}
    };
    (map<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_map<$l, $v>()}
    };
    (struct<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_struct<$l, $v>(name: &'static str, fields: &'static [&'static str])}
    };
    (enum<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_enum<$l, $v>(name: &'static str, variants: &'static [&'static str])}
    };
    (identifier<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_identifier<$l, $v>()}
    };
    (ignored_any<$l:tt, $v:ident>) => {
        forward_to_deserialize_any_method!{deserialize_ignored_any<$l, $v>()}
    };
}

/// Makes a type a `Raw`, where `&mut` of it is a `Serializer` with that type as its `Raw`.
///
/// `parts` takes the state out of the `Serializer`'s value that has parts, and `with` puts one back.
#[macro_export]
macro_rules! raw_serializer {
    (impl[$($generics:tt)*] Raw for $format:ty {
        Ok = $ok:ty;
        Error = $error:ty;
        State = $state:ty;
        parts = |$it:ident| $parts:expr;
        with = |$held:ident, $out:ident| $with:expr;
        is_human_readable = $human:expr;
    }) => {
        impl<$($generics)*> $crate::ser::Raw for $format {
            type Ok = $ok;
            type Error = $error;
            type State = $state;
            #[inline]
            fn raw_bool(&mut self, v: bool) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_bool(self, v) }
            #[inline]
            fn raw_i8(&mut self, v: i8) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_i8(self, v) }
            #[inline]
            fn raw_i16(&mut self, v: i16) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_i16(self, v) }
            #[inline]
            fn raw_i32(&mut self, v: i32) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_i32(self, v) }
            #[inline]
            fn raw_i64(&mut self, v: i64) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_i64(self, v) }
            #[inline]
            fn raw_i128(&mut self, v: i128) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_i128(self, v) }
            #[inline]
            fn raw_u8(&mut self, v: u8) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_u8(self, v) }
            #[inline]
            fn raw_u16(&mut self, v: u16) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_u16(self, v) }
            #[inline]
            fn raw_u32(&mut self, v: u32) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_u32(self, v) }
            #[inline]
            fn raw_u64(&mut self, v: u64) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_u64(self, v) }
            #[inline]
            fn raw_u128(&mut self, v: u128) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_u128(self, v) }
            #[inline]
            fn raw_f32(&mut self, v: f32) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_f32(self, v) }
            #[inline]
            fn raw_f64(&mut self, v: f64) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_f64(self, v) }
            #[inline]
            fn raw_char(&mut self, v: char) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_char(self, v) }
            #[inline]
            fn raw_str(&mut self, v: &str) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_str(self, v) }
            #[inline]
            fn raw_bytes(&mut self, v: &[u8]) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_bytes(self, v) }
            #[inline]
            fn raw_none(&mut self) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_none(self) }
            #[inline]
            fn raw_unit(&mut self) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_unit(self) }
            #[inline]
            fn raw_unit_struct(&mut self, name: &'static str) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_unit_struct(self, name) }
            #[inline]
            fn raw_unit_variant(&mut self, name: &'static str, index: u32, variant: &'static str) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_unit_variant(self, name, index, variant) }
            #[inline]
            fn raw_text<T: ?Sized + $crate::__private::Display>(&mut self, v: &T) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::collect_str(self, v) }
            #[inline]
            fn raw_some<T: ?Sized + $crate::ser::Emit<Self>>(&mut self, value: &T) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_some(self, value) }
            #[inline]
            fn raw_newtype_struct<T: ?Sized + $crate::ser::Emit<Self>>(&mut self, name: &'static str, value: &T) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_newtype_struct(self, name, value) }
            #[inline]
            fn raw_newtype_variant<T: ?Sized + $crate::ser::Emit<Self>>(&mut self, name: &'static str, index: u32, variant: &'static str, value: &T) -> $crate::__private::Result<$ok, $error> { $crate::ser::Serializer::serialize_newtype_variant(self, name, index, variant, value) }
            #[inline]
            fn raw_seq(&mut self, len: $crate::__private::Option<usize>) -> $crate::__private::Result<$state, $error> { let $it = $crate::ser::Serializer::serialize_seq(self, len)?; $crate::__private::Ok($parts) }
            #[inline]
            fn raw_tuple(&mut self, len: usize) -> $crate::__private::Result<$state, $error> { let $it = $crate::ser::Serializer::serialize_tuple(self, len)?; $crate::__private::Ok($parts) }
            #[inline]
            fn raw_tuple_struct(&mut self, name: &'static str, len: usize) -> $crate::__private::Result<$state, $error> { let $it = $crate::ser::Serializer::serialize_tuple_struct(self, name, len)?; $crate::__private::Ok($parts) }
            #[inline]
            fn raw_tuple_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> $crate::__private::Result<$state, $error> { let $it = $crate::ser::Serializer::serialize_tuple_variant(self, name, index, variant, len)?; $crate::__private::Ok($parts) }
            #[inline]
            fn raw_map(&mut self, len: $crate::__private::Option<usize>) -> $crate::__private::Result<$state, $error> { let $it = $crate::ser::Serializer::serialize_map(self, len)?; $crate::__private::Ok($parts) }
            #[inline]
            fn raw_struct(&mut self, name: &'static str, len: usize) -> $crate::__private::Result<$state, $error> { let $it = $crate::ser::Serializer::serialize_struct(self, name, len)?; $crate::__private::Ok($parts) }
            #[inline]
            fn raw_struct_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> $crate::__private::Result<$state, $error> { let $it = $crate::ser::Serializer::serialize_struct_variant(self, name, index, variant, len)?; $crate::__private::Ok($parts) }
            #[inline]
            fn raw_element<T: ?Sized + $crate::ser::Emit<Self>>(&mut self, state: &mut $state, shape: $crate::ser::Shape, value: &T) -> $crate::__private::Result<(), $error> { let mut held = { let $out = self; let $held = &mut *state; $with }; let result = match shape { $crate::ser::Shape::Seq => $crate::ser::SerializeSeq::serialize_element(&mut held, value), $crate::ser::Shape::Tuple => $crate::ser::SerializeTuple::serialize_element(&mut held, value), $crate::ser::Shape::TupleStruct => $crate::ser::SerializeTupleStruct::serialize_field(&mut held, value), $crate::ser::Shape::TupleVariant => $crate::ser::SerializeTupleVariant::serialize_field(&mut held, value), _ => $crate::__private::unreachable!() }; { let $it = held; *state = $parts; } result }
            #[inline]
            fn raw_key<T: ?Sized + $crate::ser::Emit<Self>>(&mut self, state: &mut $state, key: &T) -> $crate::__private::Result<(), $error> { let mut held = { let $out = self; let $held = &mut *state; $with }; let result = $crate::ser::SerializeMap::serialize_key(&mut held, key); { let $it = held; *state = $parts; } result }
            #[inline]
            fn raw_value<T: ?Sized + $crate::ser::Emit<Self>>(&mut self, state: &mut $state, value: &T) -> $crate::__private::Result<(), $error> { let mut held = { let $out = self; let $held = &mut *state; $with }; let result = $crate::ser::SerializeMap::serialize_value(&mut held, value); { let $it = held; *state = $parts; } result }
            #[inline]
            fn raw_entry<K: ?Sized + $crate::ser::Emit<Self>, V: ?Sized + $crate::ser::Emit<Self>>(&mut self, state: &mut $state, key: &K, value: &V) -> $crate::__private::Result<(), $error> { let mut held = { let $out = self; let $held = &mut *state; $with }; let result = $crate::ser::SerializeMap::serialize_entry(&mut held, key, value); { let $it = held; *state = $parts; } result }
            #[inline]
            fn raw_field<T: ?Sized + $crate::ser::Emit<Self>>(&mut self, state: &mut $state, shape: $crate::ser::Shape, key: &'static str, value: &T) -> $crate::__private::Result<(), $error> { let mut held = { let $out = self; let $held = &mut *state; $with }; let result = match shape { $crate::ser::Shape::Struct => $crate::ser::SerializeStruct::serialize_field(&mut held, key, value), $crate::ser::Shape::StructVariant => $crate::ser::SerializeStructVariant::serialize_field(&mut held, key, value), _ => $crate::__private::unreachable!() }; { let $it = held; *state = $parts; } result }
            #[inline]
            fn raw_skip(&mut self, state: &mut $state, shape: $crate::ser::Shape, key: &'static str) -> $crate::__private::Result<(), $error> { let mut held = { let $out = self; let $held = &mut *state; $with }; let result = match shape { $crate::ser::Shape::Struct => $crate::ser::SerializeStruct::skip_field(&mut held, key), $crate::ser::Shape::StructVariant => $crate::ser::SerializeStructVariant::skip_field(&mut held, key), _ => $crate::__private::unreachable!() }; { let $it = held; *state = $parts; } result }
            #[inline]
            fn raw_end(&mut self, mut state: $state, shape: $crate::ser::Shape) -> $crate::__private::Result<$ok, $error> { let held = { let $out = self; let $held = &mut state; $with }; match shape { $crate::ser::Shape::Seq => $crate::ser::SerializeSeq::end(held), $crate::ser::Shape::Tuple => $crate::ser::SerializeTuple::end(held), $crate::ser::Shape::TupleStruct => $crate::ser::SerializeTupleStruct::end(held), $crate::ser::Shape::TupleVariant => $crate::ser::SerializeTupleVariant::end(held), $crate::ser::Shape::Map => $crate::ser::SerializeMap::end(held), $crate::ser::Shape::Struct => $crate::ser::SerializeStruct::end(held), $crate::ser::Shape::StructVariant => $crate::ser::SerializeStructVariant::end(held), } }
            #[inline]
            fn raw_is_human_readable(&self) -> bool { $human }
        }
    };
}

/// Makes a type a `Raw`, where `&mut` of it is a `Deserializer` with that type as its `Raw`.
///
/// `key` makes the `Deserializer` of a map's key. After that come the methods for a value's parts.
#[macro_export]
macro_rules! raw_deserializer {
    (impl[$($generics:tt)*] Raw<$l:lifetime> for $format:ty {
        Error = $error:ty;
        State = $state:ty;
        key = |$from:ident| $key:expr;
    } $($methods:tt)*) => {
        impl<$($generics)*> $crate::de::Raw<$l> for $format {
            type Error = $error;
            type State = $state;
            #[inline]
            fn raw_any<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_any(self, visitor) }
            #[inline]
            fn key_any<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_any($key, visitor) }
            #[inline]
            fn raw_bool<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_bool(self, visitor) }
            #[inline]
            fn key_bool<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_bool($key, visitor) }
            #[inline]
            fn raw_i8<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_i8(self, visitor) }
            #[inline]
            fn key_i8<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_i8($key, visitor) }
            #[inline]
            fn raw_i16<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_i16(self, visitor) }
            #[inline]
            fn key_i16<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_i16($key, visitor) }
            #[inline]
            fn raw_i32<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_i32(self, visitor) }
            #[inline]
            fn key_i32<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_i32($key, visitor) }
            #[inline]
            fn raw_i64<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_i64(self, visitor) }
            #[inline]
            fn key_i64<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_i64($key, visitor) }
            #[inline]
            fn raw_i128<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_i128(self, visitor) }
            #[inline]
            fn key_i128<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_i128($key, visitor) }
            #[inline]
            fn raw_u8<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_u8(self, visitor) }
            #[inline]
            fn key_u8<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_u8($key, visitor) }
            #[inline]
            fn raw_u16<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_u16(self, visitor) }
            #[inline]
            fn key_u16<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_u16($key, visitor) }
            #[inline]
            fn raw_u32<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_u32(self, visitor) }
            #[inline]
            fn key_u32<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_u32($key, visitor) }
            #[inline]
            fn raw_u64<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_u64(self, visitor) }
            #[inline]
            fn key_u64<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_u64($key, visitor) }
            #[inline]
            fn raw_u128<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_u128(self, visitor) }
            #[inline]
            fn key_u128<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_u128($key, visitor) }
            #[inline]
            fn raw_f32<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_f32(self, visitor) }
            #[inline]
            fn key_f32<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_f32($key, visitor) }
            #[inline]
            fn raw_f64<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_f64(self, visitor) }
            #[inline]
            fn key_f64<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_f64($key, visitor) }
            #[inline]
            fn raw_char<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_char(self, visitor) }
            #[inline]
            fn key_char<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_char($key, visitor) }
            #[inline]
            fn raw_str<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_str(self, visitor) }
            #[inline]
            fn key_str<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_str($key, visitor) }
            #[inline]
            fn raw_string<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_string(self, visitor) }
            #[inline]
            fn key_string<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_string($key, visitor) }
            #[inline]
            fn raw_bytes<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_bytes(self, visitor) }
            #[inline]
            fn key_bytes<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_bytes($key, visitor) }
            #[inline]
            fn raw_byte_buf<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_byte_buf(self, visitor) }
            #[inline]
            fn key_byte_buf<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_byte_buf($key, visitor) }
            #[inline]
            fn raw_option<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_option(self, visitor) }
            #[inline]
            fn key_option<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_option($key, visitor) }
            #[inline]
            fn raw_unit<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_unit(self, visitor) }
            #[inline]
            fn key_unit<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_unit($key, visitor) }
            #[inline]
            fn raw_unit_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_unit_struct(self, name, visitor) }
            #[inline]
            fn key_unit_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_unit_struct($key, name, visitor) }
            #[inline]
            fn raw_newtype_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_newtype_struct(self, name, visitor) }
            #[inline]
            fn key_newtype_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_newtype_struct($key, name, visitor) }
            #[inline]
            fn raw_seq<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_seq(self, visitor) }
            #[inline]
            fn key_seq<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_seq($key, visitor) }
            #[inline]
            fn raw_tuple<V: $crate::de::Accept<$l, Self>>(&mut self, len: usize, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_tuple(self, len, visitor) }
            #[inline]
            fn key_tuple<V: $crate::de::Accept<$l, Self>>(&mut self, len: usize, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_tuple($key, len, visitor) }
            #[inline]
            fn raw_tuple_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, len: usize, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_tuple_struct(self, name, len, visitor) }
            #[inline]
            fn key_tuple_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, len: usize, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_tuple_struct($key, name, len, visitor) }
            #[inline]
            fn raw_map<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_map(self, visitor) }
            #[inline]
            fn key_map<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_map($key, visitor) }
            #[inline]
            fn raw_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, fields: &'static [&'static str], visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_struct(self, name, fields, visitor) }
            #[inline]
            fn key_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, fields: &'static [&'static str], visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_struct($key, name, fields, visitor) }
            #[inline]
            fn raw_enum<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, variants: &'static [&'static str], visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_enum(self, name, variants, visitor) }
            #[inline]
            fn key_enum<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, variants: &'static [&'static str], visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_enum($key, name, variants, visitor) }
            #[inline]
            fn raw_identifier<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_identifier(self, visitor) }
            #[inline]
            fn key_identifier<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_identifier($key, visitor) }
            #[inline]
            fn raw_ignored_any<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { $crate::de::Deserializer::deserialize_ignored_any(self, visitor) }
            #[inline]
            fn key_ignored_any<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { let $from = self; $crate::de::Deserializer::deserialize_ignored_any($key, visitor) }
            $($methods)*
        }
    };
}

/// Makes a type that is a `Raw` for a format whose values are in memory, and are taken out one by one.
///
/// It is a value, a key, or what is left of a sequence, a map or an enum. The `value` and `key` types are
/// `Deserializer`s with it as their `Raw`. After that come the methods for an enum's variant.
#[doc(hidden)]
#[macro_export]
macro_rules! raw_values {
    ($(#[$attribute:meta])* $visible:vis enum $name:ident[$($parameters:tt)*][$($arguments:tt)*];
    impl[$l:lifetime $($generics:tt)*] {
        Error = $error:ty;
        Value = $value:ty;
        Key = $key:ty;
        Seq = $seq:ty;
        Map = $map:ty;
        value = |$it:ident| $of_value:expr;
        key = |$k:ident| $of_key:expr;
    } $($methods:tt)*) => {
        $(#[$attribute])*
        $visible enum $name<$($parameters)*> {
            Value($crate::__private::Option<$value>),
            Key($crate::__private::Option<$key>),
            Seq($seq),
            Map($map, $crate::__private::Option<$value>),
            Enum($key, $crate::__private::Option<$value>),
            Empty,
        }
        impl<$($parameters)*> $name<$($arguments)*> {
            /// Ends a value's place. It is empty by then, and saying so spares a call to drop it.
            #[inline]
            fn done(self) {
                if let $name::Value($crate::__private::Option::None) | $name::Key($crate::__private::Option::None) = self {
                    $crate::__private::forget(self);
                }
            }
            #[inline]
            fn value(&mut self) -> $crate::__private::Option<$value> {
                match self {
                    $name::Value(it) => it.take(),
                    _ => $crate::__private::Option::None,
                }
            }
            #[inline]
            fn key(&mut self) -> $crate::__private::Option<$key> {
                match self {
                    $name::Key(it) => it.take(),
                    _ => $crate::__private::Option::None,
                }
            }
        }
        impl<$l $($generics)*> $crate::de::Raw<$l> for $name<$($arguments)*> {
            type Error = $error;
            type State = ();
            #[inline]
            fn raw_any<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_any(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_any<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_any(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_bool<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_bool(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_bool<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_bool(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_i8<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_i8(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_i8<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_i8(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_i16<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_i16(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_i16<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_i16(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_i32<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_i32(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_i32<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_i32(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_i64<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_i64(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_i64<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_i64(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_i128<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_i128(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_i128<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_i128(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_u8<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_u8(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_u8<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_u8(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_u16<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_u16(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_u16<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_u16(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_u32<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_u32(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_u32<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_u32(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_u64<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_u64(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_u64<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_u64(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_u128<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_u128(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_u128<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_u128(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_f32<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_f32(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_f32<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_f32(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_f64<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_f64(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_f64<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_f64(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_char<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_char(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_char<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_char(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_str<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_str(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_str<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_str(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_string<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_string(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_string<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_string(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_bytes<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_bytes(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_bytes<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_bytes(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_byte_buf<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_byte_buf(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_byte_buf<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_byte_buf(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_option<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_option(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_option<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_option(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_unit<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_unit(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_unit<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_unit(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_unit_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_unit_struct(it, name, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_unit_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_unit_struct(it, name, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_newtype_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_newtype_struct(it, name, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_newtype_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_newtype_struct(it, name, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_seq<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_seq(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_seq<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_seq(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_tuple<V: $crate::de::Accept<$l, Self>>(&mut self, len: usize, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_tuple(it, len, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_tuple<V: $crate::de::Accept<$l, Self>>(&mut self, len: usize, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_tuple(it, len, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_tuple_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, len: usize, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_tuple_struct(it, name, len, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_tuple_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, len: usize, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_tuple_struct(it, name, len, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_map<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_map(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_map<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_map(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, fields: &'static [&'static str], visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_struct(it, name, fields, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_struct<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, fields: &'static [&'static str], visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_struct(it, name, fields, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_enum<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, variants: &'static [&'static str], visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_enum(it, name, variants, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_enum<V: $crate::de::Accept<$l, Self>>(&mut self, name: &'static str, variants: &'static [&'static str], visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_enum(it, name, variants, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_identifier<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_identifier(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_identifier<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_identifier(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_ignored_any<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_ignored_any(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn key_ignored_any<V: $crate::de::Accept<$l, Self>>(&mut self, visitor: V) -> $crate::__private::Result<V::Value, $error> { match self.key() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::deserialize_ignored_any(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            fn raw_content<V: $crate::de::Accept<$l, Self, Value = $crate::__private::Content<$l>>>(&mut self, visitor: V) -> $crate::__private::Result<$crate::__private::Content<$l>, $error> { match self.value() { $crate::__private::Option::Some(it) => $crate::de::Deserializer::__deserialize_content_v1(it, visitor), _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")) } }
            #[inline]
            fn raw_next_element<T: $crate::de::Grab<$l, Self>>(&mut self, _: &mut (), seed: T) -> $crate::__private::Result<$crate::__private::Option<T::Value>, $error> {
                match self {
                    $name::Seq(rest) => match $crate::__private::Iterator::next(rest) {
                        $crate::__private::Option::Some($it) => {
                            let mut place = $name::Value($crate::__private::Option::Some($of_value));
                            let value = seed.grab(&mut place)?;
                            place.done();
                            $crate::__private::Ok($crate::__private::Option::Some(value))
                        }
                        $crate::__private::Option::None => $crate::__private::Ok($crate::__private::Option::None),
                    },
                    _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")),
                }
            }
            #[inline]
            fn raw_next_key<T: $crate::de::Grab<$l, Self>>(&mut self, _: &mut (), seed: T) -> $crate::__private::Result<$crate::__private::Option<T::Value>, $error> {
                match self {
                    $name::Map(rest, held) => match $crate::__private::Iterator::next(rest) {
                        $crate::__private::Option::Some(($k, $it)) => {
                            *held = $crate::__private::Option::Some($of_value);
                            let mut place = $name::Key($crate::__private::Option::Some($of_key));
                            let key = seed.grab_key(&mut place)?;
                            place.done();
                            $crate::__private::Ok($crate::__private::Option::Some(key))
                        }
                        $crate::__private::Option::None => $crate::__private::Ok($crate::__private::Option::None),
                    },
                    _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")),
                }
            }
            #[inline]
            fn raw_next_value<T: $crate::de::Grab<$l, Self>>(&mut self, _: &mut (), seed: T) -> $crate::__private::Result<T::Value, $error> {
                match self {
                    $name::Map(_, held) => match held.take() {
                        $crate::__private::Option::Some(it) => {
                            let mut place = $name::Value($crate::__private::Option::Some(it));
                            let value = seed.grab(&mut place)?;
                            place.done();
                            $crate::__private::Ok(value)
                        }
                        $crate::__private::Option::None => $crate::__private::Err($crate::de::Error::custom("value is missing")),
                    },
                    _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")),
                }
            }
            fn raw_size_hint(&self, _: &()) -> $crate::__private::Option<usize> {
                let hint = match self {
                    $name::Seq(rest) => $crate::__private::Iterator::size_hint(rest),
                    $name::Map(rest, _) => $crate::__private::Iterator::size_hint(rest),
                    _ => return $crate::__private::Option::None,
                };
                match hint {
                    (lower, $crate::__private::Option::Some(upper)) if lower == upper => $crate::__private::Option::Some(upper),
                    _ => $crate::__private::Option::None,
                }
            }
            fn raw_variant<T: $crate::de::Grab<$l, Self>>(&mut self, _: &mut (), seed: T) -> $crate::__private::Result<T::Value, $error> {
                match $crate::__private::replace(self, $name::Empty) {
                    $name::Enum(variant, value) => {
                        *self = match value {
                            $crate::__private::Option::Some(value) => $name::Value($crate::__private::Option::Some(value)),
                            $crate::__private::Option::None => $name::Empty,
                        };
                        seed.grab_key(&mut $name::Key($crate::__private::Option::Some(variant)))
                    }
                    _ => $crate::__private::Err($crate::de::Error::custom("a value was deserialized out of order")),
                }
            }
            $($methods)*
        }
    };
}
