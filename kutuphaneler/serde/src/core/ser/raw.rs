//! Serializing with no `dyn`: a format that is one type without a lifetime of its own, as `Raw`.
//!
//! `Serializer` takes a `T: Emit<Self::Raw>`, which has no generic method, so no cycle goes through it. `Out` makes a
//! `Serializer` of a `&mut Raw` again. No trait's bounds lead back to it, and each call is of a known function. A
//! format without a `Raw` says `type Raw = NoRaw<Self::Error>;` and gets its values by `emit_to`, through a `Sink`.

use crate::lib::*;
use crate::ser::{
    AnyEmit, Error, Serialize, SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant,
    SerializeTuple, SerializeTupleStruct, SerializeTupleVariant, Serializer,
};

/// A value that can be serialized by an `R`. Implement `Serialize` instead, which gives this.
pub trait Emit<R: Raw>: AnyEmit {
    /// Writes the value.
    fn emit_raw(&self, out: &mut R) -> Result<R::Ok, R::Error>;
}

impl<T: ?Sized + Serialize, R: Raw> Emit<R> for T {
    #[inline]
    fn emit_raw(&self, out: &mut R) -> Result<R::Ok, R::Error> {
        self.serialize(Out(out))
    }
}

/// What a value that has parts is.
#[allow(missing_docs)]
#[derive(Clone, Copy)]
pub enum Shape { Seq, Tuple, TupleStruct, TupleVariant, Map, Struct, StructVariant }

/// A `Serializer` that takes no lifetime.
pub struct Out<'a, R>(pub &'a mut R);

/// Its `SerializeSeq` and so on.
pub struct Parts<'a, R: Raw> {
    out: &'a mut R,
    state: R::State,
}

macro_rules! raw {
    ($($serialize:ident $raw:ident($($argument:ident: $ty:ty),*);)*) => {
        /// A format, or its state while it writes a value. Its methods are those of `Serializer`, and of the traits
        /// for a value's parts.
        #[allow(missing_docs)]
        pub trait Raw: Sized {
            type Ok;
            type Error: Error;
            /// How far it is in a value that has parts.
            type State;
            $(fn $raw(&mut self, $($argument: $ty),*) -> Result<Self::Ok, Self::Error>;)*
            fn raw_text<T: ?Sized + Display>(&mut self, v: &T) -> Result<Self::Ok, Self::Error>;
            fn raw_some<T: ?Sized + Emit<Self>>(&mut self, value: &T) -> Result<Self::Ok, Self::Error>;
            fn raw_newtype_struct<T: ?Sized + Emit<Self>>(&mut self, name: &'static str, value: &T) -> Result<Self::Ok, Self::Error>;
            fn raw_newtype_variant<T: ?Sized + Emit<Self>>(&mut self, name: &'static str, index: u32, variant: &'static str, value: &T) -> Result<Self::Ok, Self::Error>;
            fn raw_seq(&mut self, len: Option<usize>) -> Result<Self::State, Self::Error>;
            fn raw_tuple(&mut self, len: usize) -> Result<Self::State, Self::Error>;
            fn raw_tuple_struct(&mut self, name: &'static str, len: usize) -> Result<Self::State, Self::Error>;
            fn raw_tuple_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> Result<Self::State, Self::Error>;
            fn raw_map(&mut self, len: Option<usize>) -> Result<Self::State, Self::Error>;
            fn raw_struct(&mut self, name: &'static str, len: usize) -> Result<Self::State, Self::Error>;
            fn raw_struct_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> Result<Self::State, Self::Error>;
            fn raw_element<T: ?Sized + Emit<Self>>(&mut self, state: &mut Self::State, shape: Shape, value: &T) -> Result<(), Self::Error>;
            fn raw_key<T: ?Sized + Emit<Self>>(&mut self, state: &mut Self::State, key: &T) -> Result<(), Self::Error>;
            fn raw_value<T: ?Sized + Emit<Self>>(&mut self, state: &mut Self::State, value: &T) -> Result<(), Self::Error>;
            fn raw_entry<K: ?Sized + Emit<Self>, V: ?Sized + Emit<Self>>(&mut self, state: &mut Self::State, key: &K, value: &V) -> Result<(), Self::Error>;
            fn raw_field<T: ?Sized + Emit<Self>>(&mut self, state: &mut Self::State, shape: Shape, key: &'static str, value: &T) -> Result<(), Self::Error>;
            fn raw_skip(&mut self, state: &mut Self::State, shape: Shape, key: &'static str) -> Result<(), Self::Error>;
            fn raw_end(&mut self, state: Self::State, shape: Shape) -> Result<Self::Ok, Self::Error>;
            fn raw_is_human_readable(&self) -> bool;
        }

        impl<'a, R: Raw> Serializer for Out<'a, R> {
            type Ok = R::Ok;
            type Error = R::Error;
            type Raw = R;
            type SerializeSeq = Parts<'a, R>;
            type SerializeTuple = Parts<'a, R>;
            type SerializeTupleStruct = Parts<'a, R>;
            type SerializeTupleVariant = Parts<'a, R>;
            type SerializeMap = Parts<'a, R>;
            type SerializeStruct = Parts<'a, R>;
            type SerializeStructVariant = Parts<'a, R>;
            $(#[inline]
            fn $serialize(self, $($argument: $ty),*) -> Result<R::Ok, R::Error> { self.0.$raw($($argument),*) })*
            #[inline]
            fn collect_str<T: ?Sized + Display>(self, v: &T) -> Result<R::Ok, R::Error> { self.0.raw_text(v) }
            #[inline]
            fn serialize_some<T: ?Sized + Emit<R>>(self, value: &T) -> Result<R::Ok, R::Error> { self.0.raw_some(value) }
            #[inline]
            fn serialize_newtype_struct<T: ?Sized + Emit<R>>(self, name: &'static str, value: &T) -> Result<R::Ok, R::Error> { self.0.raw_newtype_struct(name, value) }
            #[inline]
            fn serialize_newtype_variant<T: ?Sized + Emit<R>>(self, name: &'static str, index: u32, variant: &'static str, value: &T) -> Result<R::Ok, R::Error> { self.0.raw_newtype_variant(name, index, variant, value) }
            #[inline]
            fn serialize_seq(self, len: Option<usize>) -> Result<Parts<'a, R>, R::Error> { let state = tri!(self.0.raw_seq(len)); Ok(Parts { out: self.0, state }) }
            #[inline]
            fn serialize_tuple(self, len: usize) -> Result<Parts<'a, R>, R::Error> { let state = tri!(self.0.raw_tuple(len)); Ok(Parts { out: self.0, state }) }
            #[inline]
            fn serialize_tuple_struct(self, name: &'static str, len: usize) -> Result<Parts<'a, R>, R::Error> { let state = tri!(self.0.raw_tuple_struct(name, len)); Ok(Parts { out: self.0, state }) }
            #[inline]
            fn serialize_tuple_variant(self, name: &'static str, index: u32, variant: &'static str, len: usize) -> Result<Parts<'a, R>, R::Error> { let state = tri!(self.0.raw_tuple_variant(name, index, variant, len)); Ok(Parts { out: self.0, state }) }
            #[inline]
            fn serialize_map(self, len: Option<usize>) -> Result<Parts<'a, R>, R::Error> { let state = tri!(self.0.raw_map(len)); Ok(Parts { out: self.0, state }) }
            #[inline]
            fn serialize_struct(self, name: &'static str, len: usize) -> Result<Parts<'a, R>, R::Error> { let state = tri!(self.0.raw_struct(name, len)); Ok(Parts { out: self.0, state }) }
            #[inline]
            fn serialize_struct_variant(self, name: &'static str, index: u32, variant: &'static str, len: usize) -> Result<Parts<'a, R>, R::Error> { let state = tri!(self.0.raw_struct_variant(name, index, variant, len)); Ok(Parts { out: self.0, state }) }
            #[inline]
            fn is_human_readable(&self) -> bool { self.0.raw_is_human_readable() }
        }

        impl<E: Error> Raw for NoRaw<E> {
            type Ok = ();
            type Error = E;
            type State = Never;
            $(fn $raw(&mut self, $(_: $ty),*) -> Result<(), E> { match self.never {} })*
            fn raw_text<T: ?Sized + Display>(&mut self, _: &T) -> Result<(), E> { match self.never {} }
            fn raw_some<T: ?Sized + Emit<Self>>(&mut self, _: &T) -> Result<(), E> { match self.never {} }
            fn raw_newtype_struct<T: ?Sized + Emit<Self>>(&mut self, _: &'static str, _: &T) -> Result<(), E> { match self.never {} }
            fn raw_newtype_variant<T: ?Sized + Emit<Self>>(&mut self, _: &'static str, _: u32, _: &'static str, _: &T) -> Result<(), E> { match self.never {} }
            fn raw_seq(&mut self, _: Option<usize>) -> Result<Never, E> { match self.never {} }
            fn raw_tuple(&mut self, _: usize) -> Result<Never, E> { match self.never {} }
            fn raw_tuple_struct(&mut self, _: &'static str, _: usize) -> Result<Never, E> { match self.never {} }
            fn raw_tuple_variant(&mut self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Never, E> { match self.never {} }
            fn raw_map(&mut self, _: Option<usize>) -> Result<Never, E> { match self.never {} }
            fn raw_struct(&mut self, _: &'static str, _: usize) -> Result<Never, E> { match self.never {} }
            fn raw_struct_variant(&mut self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Never, E> { match self.never {} }
            fn raw_element<T: ?Sized + Emit<Self>>(&mut self, _: &mut Never, _: Shape, _: &T) -> Result<(), E> { match self.never {} }
            fn raw_key<T: ?Sized + Emit<Self>>(&mut self, _: &mut Never, _: &T) -> Result<(), E> { match self.never {} }
            fn raw_value<T: ?Sized + Emit<Self>>(&mut self, _: &mut Never, _: &T) -> Result<(), E> { match self.never {} }
            fn raw_entry<K: ?Sized + Emit<Self>, V: ?Sized + Emit<Self>>(&mut self, _: &mut Never, _: &K, _: &V) -> Result<(), E> { match self.never {} }
            fn raw_field<T: ?Sized + Emit<Self>>(&mut self, _: &mut Never, _: Shape, _: &'static str, _: &T) -> Result<(), E> { match self.never {} }
            fn raw_skip(&mut self, _: &mut Never, _: Shape, _: &'static str) -> Result<(), E> { match self.never {} }
            fn raw_end(&mut self, _: Never, _: Shape) -> Result<(), E> { match self.never {} }
            fn raw_is_human_readable(&self) -> bool { match self.never {} }
        }
        impl<'a, R: Raw> SerializeMap for Parts<'a, R> {
            type Ok = R::Ok;
            type Error = R::Error;
            type Raw = R;
            #[inline]
            fn serialize_key<T: ?Sized + Emit<R>>(&mut self, key: &T) -> Result<(), R::Error> { self.out.raw_key(&mut self.state, key) }
            #[inline]
            fn serialize_value<T: ?Sized + Emit<R>>(&mut self, value: &T) -> Result<(), R::Error> { self.out.raw_value(&mut self.state, value) }
            #[inline]
            fn serialize_entry<K: ?Sized + Emit<R>, V: ?Sized + Emit<R>>(&mut self, key: &K, value: &V) -> Result<(), R::Error> { self.out.raw_entry(&mut self.state, key, value) }
            #[inline]
            fn end(self) -> Result<R::Ok, R::Error> { self.out.raw_end(self.state, Shape::Map) }
        }
    };
}

/// The `Raw` of a format that has none. It has no values.
pub struct NoRaw<E> {
    never: Never,
    error: PhantomData<E>,
}
/// It has no values.
pub enum Never {}

raw! {
    serialize_bool raw_bool(v: bool);
    serialize_i8 raw_i8(v: i8);
    serialize_i16 raw_i16(v: i16);
    serialize_i32 raw_i32(v: i32);
    serialize_i64 raw_i64(v: i64);
    serialize_i128 raw_i128(v: i128);
    serialize_u8 raw_u8(v: u8);
    serialize_u16 raw_u16(v: u16);
    serialize_u32 raw_u32(v: u32);
    serialize_u64 raw_u64(v: u64);
    serialize_u128 raw_u128(v: u128);
    serialize_f32 raw_f32(v: f32);
    serialize_f64 raw_f64(v: f64);
    serialize_char raw_char(v: char);
    serialize_str raw_str(v: &str);
    serialize_bytes raw_bytes(v: &[u8]);
    serialize_none raw_none();
    serialize_unit raw_unit();
    serialize_unit_struct raw_unit_struct(name: &'static str);
    serialize_unit_variant raw_unit_variant(name: &'static str, index: u32, variant: &'static str);
}

macro_rules! listed {
    ($($of:ident $serialize:ident $shape:ident;)*) => {$(
        impl<'a, R: Raw> $of for Parts<'a, R> {
            type Ok = R::Ok;
            type Error = R::Error;
            type Raw = R;
            #[inline]
            fn $serialize<T: ?Sized + Emit<R>>(&mut self, value: &T) -> Result<(), R::Error> { self.out.raw_element(&mut self.state, Shape::$shape, value) }
            #[inline]
            fn end(self) -> Result<R::Ok, R::Error> { self.out.raw_end(self.state, Shape::$shape) }
        }
    )*};
}
listed! {
    SerializeSeq serialize_element Seq;
    SerializeTuple serialize_element Tuple;
    SerializeTupleStruct serialize_field TupleStruct;
    SerializeTupleVariant serialize_field TupleVariant;
}

macro_rules! fielded {
    ($($of:ident $shape:ident;)*) => {$(
        impl<'a, R: Raw> $of for Parts<'a, R> {
            type Ok = R::Ok;
            type Error = R::Error;
            type Raw = R;
            #[inline]
            fn serialize_field<T: ?Sized + Emit<R>>(&mut self, key: &'static str, value: &T) -> Result<(), R::Error> { self.out.raw_field(&mut self.state, Shape::$shape, key, value) }
            #[inline]
            fn skip_field(&mut self, key: &'static str) -> Result<(), R::Error> { self.out.raw_skip(&mut self.state, Shape::$shape, key) }
            #[inline]
            fn end(self) -> Result<R::Ok, R::Error> { self.out.raw_end(self.state, Shape::$shape) }
        }
    )*};
}
fielded! {
    SerializeStruct Struct;
    SerializeStructVariant StructVariant;
}

