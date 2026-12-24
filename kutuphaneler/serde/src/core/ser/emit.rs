//! The one edge of serde's serialize cycle that is cut.
//!
//! `Serialize::serialize<S: Serializer>` and `Serializer::serialize_some<T: Serialize>` are two generic
//! methods whose bounds lead to each other. Here a `Serializer` takes a `T: Emit` instead, and `Emit` has
//! no generic method. Every `Serialize` type is `Emit`, so code that only implements or derives
//! `Serialize` is unchanged. A `Serializer` writes `emit_to(value, serializer)` for `value.serialize(serializer)`.

use crate::lib::*;
use crate::ser::{
    self, Emit, NoRaw, Serialize, SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant,
    SerializeTuple, SerializeTupleStruct, SerializeTupleVariant, Serializer,
};

/// A value that can be serialized. Implement `Serialize` instead, which gives this.
pub trait AnyEmit {
    /// The value itself, if serializing it is a single call.
    fn plain(&self) -> Option<Plain<'_>>;
    /// Writes the value into any serializer.
    fn emit(&self, out: &mut dyn Sink) -> Result<(), Stop>;
}

impl<T: ?Sized + Serialize> AnyEmit for T {
    #[inline]
    fn plain(&self) -> Option<Plain<'_>> {
        self.__plain()
    }
    fn emit(&self, out: &mut dyn Sink) -> Result<(), Stop> {
        self.__emit(out)
    }
}

/// A borrowed value of any size, as a sized one.
struct Ref<'a, T: ?Sized>(&'a T);

impl<'a, T: ?Sized + AnyEmit> AnyEmit for Ref<'a, T> {
    #[inline]
    fn plain(&self) -> Option<Plain<'_>> {
        self.0.plain()
    }
    fn emit(&self, out: &mut dyn Sink) -> Result<(), Stop> {
        self.0.emit(out)
    }
}

/// A value that takes one call to serialize. It crosses a `dyn` by itself, which saves two calls.
#[allow(missing_docs)]
#[derive(Clone, Copy)]
pub enum Plain<'a> {
    Bool(bool),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    F32(f32),
    F64(f64),
    Char(char),
    Str(&'a str),
}

impl<'a> Plain<'a> {
    #[inline(always)]
    fn write<S: Serializer>(self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Plain::Bool(it) => serializer.serialize_bool(it),
            Plain::I8(it) => serializer.serialize_i8(it),
            Plain::I16(it) => serializer.serialize_i16(it),
            Plain::I32(it) => serializer.serialize_i32(it),
            Plain::I64(it) => serializer.serialize_i64(it),
            Plain::U8(it) => serializer.serialize_u8(it),
            Plain::U16(it) => serializer.serialize_u16(it),
            Plain::U32(it) => serializer.serialize_u32(it),
            Plain::U64(it) => serializer.serialize_u64(it),
            Plain::F32(it) => serializer.serialize_f32(it),
            Plain::F64(it) => serializer.serialize_f64(it),
            Plain::Char(it) => serializer.serialize_char(it),
            Plain::Str(it) => serializer.serialize_str(it),
        }
    }
}

impl<'a> Serialize for Plain<'a> {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.write(serializer)
    }
    #[inline]
    fn __plain(&self) -> Option<Plain<'_>> {
        Some(*self)
    }
}

/// A part of a value, as a `Sink` takes it.
#[allow(missing_docs)]
pub enum Item<'a> {
    Plain(Plain<'a>),
    Other(&'a dyn AnyEmit),
}

impl<'a> Item<'a> {
    #[inline]
    fn new<T: ?Sized + AnyEmit>(it: &'a Ref<'a, T>) -> Self {
        match it.0.plain() {
            Some(plain) => Item::Plain(plain),
            None => Item::Other(it),
        }
    }
}

/// One that is known not to be plain.
struct Other<'a>(&'a dyn AnyEmit);

impl<'a> Serialize for Other<'a> {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        emit_by_calls(self, serializer)
    }
    fn __emit(&self, out: &mut dyn Sink) -> Result<(), Stop> {
        self.0.emit(out)
    }
}

impl<'a> Serialize for Item<'a> {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match *self {
            Item::Plain(it) => it.write(serializer),
            Item::Other(it) => emit_by_calls(&Other(it), serializer),
        }
    }
    #[inline]
    fn __plain(&self) -> Option<Plain<'_>> {
        match *self {
            Item::Plain(it) => Some(it),
            Item::Other(_) => None,
        }
    }
    fn __emit(&self, out: &mut dyn Sink) -> Result<(), Stop> {
        match *self {
            Item::Plain(it) => it.__emit(out),
            Item::Other(it) => it.emit(out),
        }
    }
}

/// Says that serializing failed. The serializer keeps its own error.
#[cfg(any(feature = "std", feature = "alloc"))]
pub struct Stop(Box<Stopped>);
/// Says that serializing failed. The serializer keeps its own error.
#[cfg(not(any(feature = "std", feature = "alloc")))]
pub struct Stop(Stopped);

/// Boxed, since each result that may hold one is moved many times.
struct Stopped {
    #[cfg(any(feature = "std", feature = "alloc"))]
    text: String,
    is_kept: bool,
}

impl Stop {
    #[cfg(any(feature = "std", feature = "alloc"))]
    fn new<T: Display>(is_kept: bool, message: T) -> Self {
        Stop(Box::new(Stopped {
            text: message.to_string(),
            is_kept,
        }))
    }
    #[cfg(not(any(feature = "std", feature = "alloc")))]
    fn new<T: Display>(is_kept: bool, _: T) -> Self {
        Stop(Stopped { is_kept })
    }
}

impl Display for Stop {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        #[cfg(any(feature = "std", feature = "alloc"))]
        return formatter.write_str(&self.0.text);
        #[cfg(not(any(feature = "std", feature = "alloc")))]
        formatter.write_str("serialization failed")
    }
}

impl Debug for Stop {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        Display::fmt(self, formatter)
    }
}

impl crate::ser::StdError for Stop {}

impl ser::Error for Stop {
    fn custom<T: Display>(message: T) -> Self {
        Stop::new(false, message)
    }
}

macro_rules! sink {
    ($($name:ident $method:ident($($argument:ident: $ty:ty),*) $serialize:ident;)*) => {
        /// A serializer with its types hidden, and with no generic method.
        #[allow(missing_docs)]
        pub trait Sink {
            $(fn $method(&mut self, $($argument: $ty),*) -> Result<(), Stop>;)*
            fn text(&mut self, v: &dyn Display) -> Result<(), Stop>;
            fn some(&mut self, value: Item<'_>) -> Result<(), Stop>;
            fn newtype_struct(&mut self, name: &'static str, value: Item<'_>) -> Result<(), Stop>;
            fn newtype_variant(&mut self, name: &'static str, index: u32, variant: &'static str, value: Item<'_>) -> Result<(), Stop>;
            fn seq(&mut self, len: Option<usize>) -> Result<(), Stop>;
            fn tuple(&mut self, len: usize) -> Result<(), Stop>;
            fn tuple_struct(&mut self, name: &'static str, len: usize) -> Result<(), Stop>;
            fn tuple_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> Result<(), Stop>;
            fn map(&mut self, len: Option<usize>) -> Result<(), Stop>;
            fn structure(&mut self, name: &'static str, len: usize) -> Result<(), Stop>;
            fn struct_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> Result<(), Stop>;
            fn element(&mut self, value: Item<'_>) -> Result<(), Stop>;
            fn key(&mut self, key: Item<'_>) -> Result<(), Stop>;
            fn value(&mut self, value: Item<'_>) -> Result<(), Stop>;
            fn entry(&mut self, key: Item<'_>, value: Item<'_>) -> Result<(), Stop>;
            fn field(&mut self, key: &'static str, value: Item<'_>) -> Result<(), Stop>;
            fn skip(&mut self, key: &'static str) -> Result<(), Stop>;
            fn end(&mut self) -> Result<(), Stop>;
            fn is_human_readable(&self) -> bool;
        }

        impl<S: Serializer> Sink for Machine<S> {
            $(fn $method(&mut self, $($argument: $ty),*) -> Result<(), Stop> {
                let result = self.start()?.$serialize($($argument),*);
                self.finish(result)
            })*
            fn text(&mut self, v: &dyn Display) -> Result<(), Stop> {
                let result = self.start()?.collect_str(&v);
                self.finish(result)
            }
            fn some(&mut self, value: Item<'_>) -> Result<(), Stop> {
                let start = self.start()?;
                let result = start.serialize_some(&value);
                self.finish(result)
            }
            fn newtype_struct(&mut self, name: &'static str, value: Item<'_>) -> Result<(), Stop> {
                let start = self.start()?;
                let result = start.serialize_newtype_struct(name, &value);
                self.finish(result)
            }
            fn newtype_variant(&mut self, name: &'static str, index: u32, variant: &'static str, value: Item<'_>) -> Result<(), Stop> {
                let start = self.start()?;
                let result = start.serialize_newtype_variant(name, index, variant, &value);
                self.finish(result)
            }
            fn seq(&mut self, len: Option<usize>) -> Result<(), Stop> {
                let result = self.start()?.serialize_seq(len);
                self.open(result.map(|it| Open::Seq(Seq(it))))
            }
            fn tuple(&mut self, len: usize) -> Result<(), Stop> {
                let result = self.start()?.serialize_tuple(len);
                self.open(result.map(|it| Open::Tuple(Tuple(it))))
            }
            fn tuple_struct(&mut self, name: &'static str, len: usize) -> Result<(), Stop> {
                let result = self.start()?.serialize_tuple_struct(name, len);
                self.open(result.map(|it| Open::TupleStruct(TupleStruct(it))))
            }
            fn tuple_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> Result<(), Stop> {
                let result = self.start()?.serialize_tuple_variant(name, index, variant, len);
                self.open(result.map(|it| Open::TupleVariant(TupleVariant(it))))
            }
            fn map(&mut self, len: Option<usize>) -> Result<(), Stop> {
                let result = self.start()?.serialize_map(len);
                self.open(result.map(|it| Open::Map(Map(it))))
            }
            fn structure(&mut self, name: &'static str, len: usize) -> Result<(), Stop> {
                let result = self.start()?.serialize_struct(name, len);
                self.open(result.map(|it| Open::Struct(Struct(it))))
            }
            fn struct_variant(&mut self, name: &'static str, index: u32, variant: &'static str, len: usize) -> Result<(), Stop> {
                let result = self.start()?.serialize_struct_variant(name, index, variant, len);
                self.open(result.map(|it| Open::StructVariant(StructVariant(it))))
            }
            fn element(&mut self, value: Item<'_>) -> Result<(), Stop> {
                let result = self.opened()?.element(value);
                self.kept(result)
            }
            fn key(&mut self, key: Item<'_>) -> Result<(), Stop> {
                let result = self.opened()?.key(key);
                self.kept(result)
            }
            fn value(&mut self, value: Item<'_>) -> Result<(), Stop> {
                let result = self.opened()?.value(value);
                self.kept(result)
            }
            fn entry(&mut self, key: Item<'_>, value: Item<'_>) -> Result<(), Stop> {
                let result = self.opened()?.entry(key, value);
                self.kept(result)
            }
            fn field(&mut self, key: &'static str, value: Item<'_>) -> Result<(), Stop> {
                let result = self.opened()?.field(key, value);
                self.kept(result)
            }
            fn skip(&mut self, key: &'static str) -> Result<(), Stop> {
                let result = self.opened()?.skip(key);
                self.kept(result)
            }
            fn end(&mut self) -> Result<(), Stop> {
                match mem::replace(&mut self.state, State::Moved) {
                    State::Open(it) => {
                        let result = it.end();
                        self.finish(result)
                    }
                    _ => Err(out_of_order()),
                }
            }
            fn is_human_readable(&self) -> bool {
                // Only a serializer that wasn't used yet can be asked.
                match &self.state {
                    State::Start(it) => it.is_human_readable(),
                    _ => true,
                }
            }
        }

        impl<'a> Serializer for ToSink<'a> {
            type Ok = ();
            type Error = Stop;
            type Raw = NoRaw<Stop>;
            type SerializeSeq = Self;
            type SerializeTuple = Self;
            type SerializeTupleStruct = Self;
            type SerializeTupleVariant = Self;
            type SerializeMap = Self;
            type SerializeStruct = Self;
            type SerializeStructVariant = Self;
            $(fn $serialize(self, $($argument: $ty),*) -> Result<(), Stop> { self.out.$method($($argument),*) })*
            fn collect_str<T: ?Sized + Display>(self, v: &T) -> Result<(), Stop> { self.out.text(&v) }
            fn serialize_some<T: ?Sized + Emit<NoRaw<Stop>>>(self, value: &T) -> Result<(), Stop> { self.out.some(Item::new(&Ref(value))) }
            fn serialize_newtype_struct<T: ?Sized + Emit<NoRaw<Stop>>>(self, name: &'static str, value: &T) -> Result<(), Stop> { self.out.newtype_struct(name, Item::new(&Ref(value))) }
            fn serialize_newtype_variant<T: ?Sized + Emit<NoRaw<Stop>>>(self, name: &'static str, index: u32, variant: &'static str, value: &T) -> Result<(), Stop> { self.out.newtype_variant(name, index, variant, Item::new(&Ref(value))) }
            fn serialize_seq(self, len: Option<usize>) -> Result<Self, Stop> { self.out.seq(len)?; Ok(self) }
            fn serialize_tuple(self, len: usize) -> Result<Self, Stop> { self.out.tuple(len)?; Ok(self) }
            fn serialize_tuple_struct(self, name: &'static str, len: usize) -> Result<Self, Stop> { self.out.tuple_struct(name, len)?; Ok(self) }
            fn serialize_tuple_variant(self, name: &'static str, index: u32, variant: &'static str, len: usize) -> Result<Self, Stop> { self.out.tuple_variant(name, index, variant, len)?; Ok(self) }
            fn serialize_map(self, len: Option<usize>) -> Result<Self, Stop> { self.out.map(len)?; Ok(self) }
            fn serialize_struct(self, name: &'static str, len: usize) -> Result<Self, Stop> { self.out.structure(name, len)?; Ok(self) }
            fn serialize_struct_variant(self, name: &'static str, index: u32, variant: &'static str, len: usize) -> Result<Self, Stop> { self.out.struct_variant(name, index, variant, len)?; Ok(self) }
            fn is_human_readable(&self) -> bool { self.out.is_human_readable() }
        }
    };
}

sink! {
    Bool bool(v: bool) serialize_bool;
    I8 i8(v: i8) serialize_i8;
    I16 i16(v: i16) serialize_i16;
    I32 i32(v: i32) serialize_i32;
    I64 i64(v: i64) serialize_i64;
    I128 i128(v: i128) serialize_i128;
    U8 u8(v: u8) serialize_u8;
    U16 u16(v: u16) serialize_u16;
    U32 u32(v: u32) serialize_u32;
    U64 u64(v: u64) serialize_u64;
    U128 u128(v: u128) serialize_u128;
    F32 f32(v: f32) serialize_f32;
    F64 f64(v: f64) serialize_f64;
    Char char(v: char) serialize_char;
    Str str(v: &str) serialize_str;
    Bytes bytes(v: &[u8]) serialize_bytes;
    None none() serialize_none;
    Unit unit() serialize_unit;
    UnitStruct unit_struct(name: &'static str) serialize_unit_struct;
    UnitVariant unit_variant(name: &'static str, index: u32, variant: &'static str) serialize_unit_variant;
}

/// Hands a value's calls to a sink.
pub(super) struct ToSink<'a> {
    pub(super) out: &'a mut dyn Sink,
}

macro_rules! listed {
    ($($of:ident $serialize:ident)*) => {$(
        impl<'a> $of for ToSink<'a> {
            type Ok = ();
            type Error = Stop;
            type Raw = NoRaw<Stop>;
            fn $serialize<T: ?Sized + Emit<NoRaw<Stop>>>(&mut self, value: &T) -> Result<(), Stop> { self.out.element(Item::new(&Ref(value))) }
            fn end(self) -> Result<(), Stop> { self.out.end() }
        }
    )*};
}
listed! {
    SerializeSeq serialize_element SerializeTuple serialize_element
    SerializeTupleStruct serialize_field SerializeTupleVariant serialize_field
}

macro_rules! fielded {
    ($($of:ident)*) => {$(
        impl<'a> $of for ToSink<'a> {
            type Ok = ();
            type Error = Stop;
            type Raw = NoRaw<Stop>;
            fn serialize_field<T: ?Sized + Emit<NoRaw<Stop>>>(&mut self, key: &'static str, value: &T) -> Result<(), Stop> { self.out.field(key, Item::new(&Ref(value))) }
            fn skip_field(&mut self, key: &'static str) -> Result<(), Stop> { self.out.skip(key) }
            fn end(self) -> Result<(), Stop> { self.out.end() }
        }
    )*};
}
fielded! { SerializeStruct SerializeStructVariant }

impl<'a> SerializeMap for ToSink<'a> {
    type Ok = ();
    type Error = Stop;
            type Raw = NoRaw<Stop>;
    fn serialize_key<T: ?Sized + Emit<NoRaw<Stop>>>(&mut self, key: &T) -> Result<(), Stop> { self.out.key(Item::new(&Ref(key))) }
    fn serialize_value<T: ?Sized + Emit<NoRaw<Stop>>>(&mut self, value: &T) -> Result<(), Stop> { self.out.value(Item::new(&Ref(value))) }
    fn serialize_entry<K: ?Sized + Emit<NoRaw<Stop>>, V: ?Sized + Emit<NoRaw<Stop>>>(&mut self, key: &K, value: &V) -> Result<(), Stop> { self.out.entry(Item::new(&Ref(key)), Item::new(&Ref(value))) }
    fn end(self) -> Result<(), Stop> { self.out.end() }
}

// What is open: a sequence, a map and so on. Each kind is a type of its own with only the calls that it takes, and
// none of them knows the `Serializer`, so that a proof about one has nothing of the others in it.

/// A sequence or a tuple that is being written.
trait Listed {
    type Ok;
    type Error;
    fn element(&mut self, value: Item<'_>) -> Result<(), Self::Error>;
    fn end(self) -> Result<Self::Ok, Self::Error>;
}
/// A map that is being written.
trait Paired {
    type Ok;
    type Error;
    fn key(&mut self, key: Item<'_>) -> Result<(), Self::Error>;
    fn value(&mut self, value: Item<'_>) -> Result<(), Self::Error>;
    fn entry(&mut self, key: Item<'_>, value: Item<'_>) -> Result<(), Self::Error>;
    fn end(self) -> Result<Self::Ok, Self::Error>;
}
/// A struct that is being written.
trait Fielded {
    type Ok;
    type Error;
    fn field(&mut self, key: &'static str, value: Item<'_>) -> Result<(), Self::Error>;
    fn skip(&mut self, key: &'static str) -> Result<(), Self::Error>;
    fn end(self) -> Result<Self::Ok, Self::Error>;
}

struct Seq<T>(T);
struct Tuple<T>(T);
struct TupleStruct<T>(T);
struct TupleVariant<T>(T);
struct Map<T>(T);
struct Struct<T>(T);
struct StructVariant<T>(T);

macro_rules! listed_part {
    ($($name:ident $of:ident $serialize:ident)*) => {$(
        impl<T: $of> Listed for $name<T> {
            type Ok = T::Ok;
            type Error = T::Error;
            #[inline]
            fn element(&mut self, value: Item<'_>) -> Result<(), T::Error> { self.0.$serialize(&value) }
            #[inline]
            fn end(self) -> Result<T::Ok, T::Error> { self.0.end() }
        }
    )*};
}
listed_part! {
    Seq SerializeSeq serialize_element
    Tuple SerializeTuple serialize_element
    TupleStruct SerializeTupleStruct serialize_field
    TupleVariant SerializeTupleVariant serialize_field
}
macro_rules! fielded_part {
    ($($name:ident $of:ident)*) => {$(
        impl<T: $of> Fielded for $name<T> {
            type Ok = T::Ok;
            type Error = T::Error;
            #[inline]
            fn field(&mut self, key: &'static str, value: Item<'_>) -> Result<(), T::Error> { self.0.serialize_field(key, &value) }
            #[inline]
            fn skip(&mut self, key: &'static str) -> Result<(), T::Error> { self.0.skip_field(key) }
            #[inline]
            fn end(self) -> Result<T::Ok, T::Error> { self.0.end() }
        }
    )*};
}
fielded_part! {
    Struct SerializeStruct
    StructVariant SerializeStructVariant
}
impl<T: SerializeMap> Paired for Map<T> {
    type Ok = T::Ok;
    type Error = T::Error;
    #[inline]
    fn key(&mut self, key: Item<'_>) -> Result<(), T::Error> { self.0.serialize_key(&key) }
    #[inline]
    fn value(&mut self, value: Item<'_>) -> Result<(), T::Error> { self.0.serialize_value(&value) }
    #[inline]
    fn entry(&mut self, key: Item<'_>, value: Item<'_>) -> Result<(), T::Error> { self.0.serialize_entry(&key, &value) }
    #[inline]
    fn end(self) -> Result<T::Ok, T::Error> { self.0.end() }
}

/// One of them. The calls that it does not take give `None`.
enum Open<A, B, C, D, M, F, G> {
    Seq(A),
    Tuple(B),
    TupleStruct(C),
    TupleVariant(D),
    Map(M),
    Struct(F),
    StructVariant(G),
}

impl<A, B, C, D, M, F, G> Open<A, B, C, D, M, F, G>
where
    A: Listed,
    B: Listed<Ok = A::Ok, Error = A::Error>,
    C: Listed<Ok = A::Ok, Error = A::Error>,
    D: Listed<Ok = A::Ok, Error = A::Error>,
    M: Paired<Ok = A::Ok, Error = A::Error>,
    F: Fielded<Ok = A::Ok, Error = A::Error>,
    G: Fielded<Ok = A::Ok, Error = A::Error>,
{
    #[inline]
    fn element(&mut self, value: Item<'_>) -> Option<Result<(), A::Error>> {
        match self {
            Open::Seq(it) => Some(it.element(value)),
            Open::Tuple(it) => Some(it.element(value)),
            Open::TupleStruct(it) => Some(it.element(value)),
            Open::TupleVariant(it) => Some(it.element(value)),
            _ => None,
        }
    }
    #[inline]
    fn key(&mut self, key: Item<'_>) -> Option<Result<(), A::Error>> {
        match self {
            Open::Map(it) => Some(it.key(key)),
            _ => None,
        }
    }
    #[inline]
    fn value(&mut self, value: Item<'_>) -> Option<Result<(), A::Error>> {
        match self {
            Open::Map(it) => Some(it.value(value)),
            _ => None,
        }
    }
    #[inline]
    fn entry(&mut self, key: Item<'_>, value: Item<'_>) -> Option<Result<(), A::Error>> {
        match self {
            Open::Map(it) => Some(it.entry(key, value)),
            _ => None,
        }
    }
    #[inline]
    fn field(&mut self, key: &'static str, value: Item<'_>) -> Option<Result<(), A::Error>> {
        match self {
            Open::Struct(it) => Some(it.field(key, value)),
            Open::StructVariant(it) => Some(it.field(key, value)),
            _ => None,
        }
    }
    #[inline]
    fn skip(&mut self, key: &'static str) -> Option<Result<(), A::Error>> {
        match self {
            Open::Struct(it) => Some(it.skip(key)),
            Open::StructVariant(it) => Some(it.skip(key)),
            _ => None,
        }
    }
    #[inline]
    fn end(self) -> Result<A::Ok, A::Error> {
        match self {
            Open::Seq(it) => it.end(),
            Open::Tuple(it) => it.end(),
            Open::TupleStruct(it) => it.end(),
            Open::TupleVariant(it) => it.end(),
            Open::Map(it) => it.end(),
            Open::Struct(it) => it.end(),
            Open::StructVariant(it) => it.end(),
        }
    }
}

type OpenOf<S> = Open<
    Seq<<S as Serializer>::SerializeSeq>,
    Tuple<<S as Serializer>::SerializeTuple>,
    TupleStruct<<S as Serializer>::SerializeTupleStruct>,
    TupleVariant<<S as Serializer>::SerializeTupleVariant>,
    Map<<S as Serializer>::SerializeMap>,
    Struct<<S as Serializer>::SerializeStruct>,
    StructVariant<<S as Serializer>::SerializeStructVariant>,
>;

enum State<S: Serializer> {
    Start(S),
    Open(OpenOf<S>),
    Done(S::Ok),
    Moved,
}

/// How far one value has been written.
struct Machine<S: Serializer> {
    state: State<S>,
    failed: Option<S::Error>,
}

#[cold]
fn out_of_order() -> Stop {
    Stop::new(false, "a value was serialized out of order")
}

impl<S: Serializer> Machine<S> {
    #[inline]
    fn start(&mut self) -> Result<S, Stop> {
        match mem::replace(&mut self.state, State::Moved) {
            State::Start(it) => Ok(it),
            _ => Err(out_of_order()),
        }
    }

    #[inline]
    fn keep<T>(&mut self, result: Result<T, S::Error>) -> Result<T, Stop> {
        match result {
            Ok(it) => Ok(it),
            Err(error) => Err(self.fail(error)),
        }
    }

    #[cold]
    fn fail(&mut self, error: S::Error) -> Stop {
        let stop = Stop::new(true, &error);
        self.failed = Some(error);
        stop
    }

    #[inline]
    fn finish(&mut self, result: Result<S::Ok, S::Error>) -> Result<(), Stop> {
        self.state = State::Done(self.keep(result)?);
        Ok(())
    }

    #[inline]
    fn open(&mut self, result: Result<OpenOf<S>, S::Error>) -> Result<(), Stop> {
        self.state = State::Open(self.keep(result)?);
        Ok(())
    }

    #[inline]
    fn opened(&mut self) -> Result<&mut OpenOf<S>, Stop> {
        match &mut self.state {
            State::Open(it) => Ok(it),
            _ => Err(out_of_order()),
        }
    }

    #[inline]
    fn kept(&mut self, result: Option<Result<(), S::Error>>) -> Result<(), Stop> {
        match result {
            Some(result) => self.keep(result),
            None => Err(out_of_order()),
        }
    }

    /// What came of it all.
    #[inline]
    fn result(self, emitted: Result<(), Stop>) -> Result<S::Ok, S::Error> {
        let Machine { state, failed } = self;
        let stop = match emitted {
            Ok(()) => match state {
                State::Done(it) => return Ok(it),
                _ => out_of_order(),
            },
            Err(stop) => {
                if stop.0.is_kept {
                    if let Some(error) = failed {
                        return Err(error);
                    }
                }
                stop
            }
        };
        Err(ser::Error::custom(stop))
    }
}

/// Serializes the value into the serializer, as `value.serialize(serializer)` does.
#[inline(always)]
pub fn emit_to<T: ?Sized + AnyEmit, S: Serializer>(value: &T, serializer: S) -> Result<S::Ok, S::Error> {
    match value.plain() {
        Some(plain) => plain.write(serializer),
        None => emit_by_calls(value, serializer),
    }
}

fn emit_by_calls<T: ?Sized + AnyEmit, S: Serializer>(value: &T, serializer: S) -> Result<S::Ok, S::Error> {
    let mut machine = Machine { state: State::Start(serializer), failed: None };
    let emitted = value.emit(&mut machine);
    machine.result(emitted)
}

/// A borrowed `AnyEmit` value as a `Serialize` one, for a serializer that wraps its values.
pub struct ByRef<'a, T: ?Sized>(pub &'a T);

impl<'a, T: ?Sized + AnyEmit> Serialize for ByRef<'a, T> {
    fn __plain(&self) -> Option<Plain<'_>> {
        self.0.plain()
    }
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        emit_to(self.0, serializer)
    }
    fn __emit(&self, out: &mut dyn Sink) -> Result<(), Stop> {
        self.0.emit(out)
    }
}

/// An owned `AnyEmit` value as a `Serialize` one, for a serializer that wraps the items of a `collect_seq`.
pub struct ByValue<T>(pub T);

impl<T: AnyEmit> Serialize for ByValue<T> {
    fn __plain(&self) -> Option<Plain<'_>> {
        self.0.plain()
    }
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        emit_to(&self.0, serializer)
    }
    fn __emit(&self, out: &mut dyn Sink) -> Result<(), Stop> {
        self.0.emit(out)
    }
}
