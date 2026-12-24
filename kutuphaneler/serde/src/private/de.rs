use crate::lib::*;

use crate::de::value::{BorrowedBytesDeserializer, BytesDeserializer};
use crate::de::{
    Deserialize, DeserializeSeed, Deserializer, EnumAccess, Error, IntoDeserializer, VariantAccess,
    Visitor,
};

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::de::Unexpected;

#[cfg(any(feature = "std", feature = "alloc"))]
pub use self::content::{
    content_as_str, Content, ContentDeserializer, ContentRefDeserializer, ContentVisitor, Held,
    InternallyTaggedUnitVisitor, TagContentOtherField,
    TagContentOtherFieldVisitor, TagOrContentField, TagOrContentFieldVisitor, TaggedContentVisitor,
    UntaggedUnitVisitor,
};

pub use crate::serde_core_private::InPlaceSeed;

/// If the missing field is of type `Option<T>` then treat is as `None`,
/// otherwise it is an error.
pub fn missing_field<'de, V, E>(field: &'static str) -> Result<V, E>
where
    V: Deserialize<'de>,
    E: Error,
{
    struct MissingFieldDeserializer<E>(&'static str, PhantomData<E>);

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de, E> Deserializer<'de> for MissingFieldDeserializer<E>
    where
        E: Error,
    {
        type Error = E;        type Raw = crate::de::NoRaw<Self::Error>;

        fn deserialize_any<V>(self, _visitor: V) -> Result<V::Value, E>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            Err(Error::missing_field(self.0))
        }

        fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, E>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        { let visitor = crate::de::Host(visitor);
            visitor.visit_none()
        }

        serde_core::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
            bytes byte_buf unit unit_struct newtype_struct seq tuple
            tuple_struct map struct enum identifier ignored_any
        }
    }

    let deserializer = MissingFieldDeserializer(field, PhantomData);
    Deserialize::deserialize(deserializer)
}

#[cfg(any(feature = "std", feature = "alloc"))]
pub fn borrow_cow_str<'de: 'a, 'a, D, R>(deserializer: D) -> Result<R, D::Error>
where
    D: Deserializer<'de>,
    R: From<Cow<'a, str>>,
{
    struct CowStrVisitor;

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'a> Visitor<'a> for CowStrVisitor {
        type Value = Cow<'a, str>;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a string")
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: Error,
        {
            Ok(Cow::Owned(v.to_owned()))
        }

        fn visit_borrowed_str<E>(self, v: &'a str) -> Result<Self::Value, E>
        where
            E: Error,
        {
            Ok(Cow::Borrowed(v))
        }

        fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
        where
            E: Error,
        {
            Ok(Cow::Owned(v))
        }

        fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
        where
            E: Error,
        {
            match str::from_utf8(v) {
                Ok(s) => Ok(Cow::Owned(s.to_owned())),
                Err(_) => Err(Error::invalid_value(Unexpected::Bytes(v), &self)),
            }
        }

        fn visit_borrowed_bytes<E>(self, v: &'a [u8]) -> Result<Self::Value, E>
        where
            E: Error,
        {
            match str::from_utf8(v) {
                Ok(s) => Ok(Cow::Borrowed(s)),
                Err(_) => Err(Error::invalid_value(Unexpected::Bytes(v), &self)),
            }
        }

        fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Self::Value, E>
        where
            E: Error,
        {
            match String::from_utf8(v) {
                Ok(s) => Ok(Cow::Owned(s)),
                Err(e) => Err(Error::invalid_value(
                    Unexpected::Bytes(&e.into_bytes()),
                    &self,
                )),
            }
        }
    }

    deserializer.deserialize_str(CowStrVisitor).map(From::from)
}

#[cfg(any(feature = "std", feature = "alloc"))]
pub fn borrow_cow_bytes<'de: 'a, 'a, D, R>(deserializer: D) -> Result<R, D::Error>
where
    D: Deserializer<'de>,
    R: From<Cow<'a, [u8]>>,
{
    struct CowBytesVisitor;

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'a> Visitor<'a> for CowBytesVisitor {
        type Value = Cow<'a, [u8]>;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a byte array")
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: Error,
        {
            Ok(Cow::Owned(v.as_bytes().to_vec()))
        }

        fn visit_borrowed_str<E>(self, v: &'a str) -> Result<Self::Value, E>
        where
            E: Error,
        {
            Ok(Cow::Borrowed(v.as_bytes()))
        }

        fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
        where
            E: Error,
        {
            Ok(Cow::Owned(v.into_bytes()))
        }

        fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
        where
            E: Error,
        {
            Ok(Cow::Owned(v.to_vec()))
        }

        fn visit_borrowed_bytes<E>(self, v: &'a [u8]) -> Result<Self::Value, E>
        where
            E: Error,
        {
            Ok(Cow::Borrowed(v))
        }

        fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Self::Value, E>
        where
            E: Error,
        {
            Ok(Cow::Owned(v))
        }
    }

    deserializer
        .deserialize_bytes(CowBytesVisitor)
        .map(From::from)
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod content {
    // This module is private and nothing here should be used outside of
    // generated code.
    //
    // We will iterate on the implementation for a few releases and only have to
    // worry about backward compatibility for the `untagged` and `tag` attributes
    // rather than for this entire mechanism.
    //
    // This issue is tracking making some of this stuff public:
    // https://github.com/serde-rs/serde/issues/741

    use crate::lib::*;

    use crate::de::{
        self, Deserialize, DeserializeSeed, Deserializer, EnumAccess, Expected, IgnoredAny,
        MapAccess, SeqAccess, Unexpected, Visitor,
    };
    use crate::serde_core_private::size_hint;
    pub use crate::serde_core_private::Content;

    pub fn content_as_str<'a, 'de>(content: &'a Content<'de>) -> Option<&'a str> {
        match *content {
            Content::Str(x) => Some(x),
            Content::String(ref x) => Some(x),
            Content::Bytes(x) => str::from_utf8(x).ok(),
            Content::ByteBuf(ref x) => str::from_utf8(x).ok(),
            _ => None,
        }
    }

    fn content_clone<'de>(content: &Content<'de>) -> Content<'de> {
        match content {
            Content::Bool(b) => Content::Bool(*b),
            Content::U8(n) => Content::U8(*n),
            Content::U16(n) => Content::U16(*n),
            Content::U32(n) => Content::U32(*n),
            Content::U64(n) => Content::U64(*n),
            Content::I8(n) => Content::I8(*n),
            Content::I16(n) => Content::I16(*n),
            Content::I32(n) => Content::I32(*n),
            Content::I64(n) => Content::I64(*n),
            Content::F32(f) => Content::F32(*f),
            Content::F64(f) => Content::F64(*f),
            Content::Char(c) => Content::Char(*c),
            Content::String(s) => Content::String(s.clone()),
            Content::Str(s) => Content::Str(*s),
            Content::ByteBuf(b) => Content::ByteBuf(b.clone()),
            Content::Bytes(b) => Content::Bytes(b),
            Content::None => Content::None,
            Content::Some(content) => Content::Some(Box::new(content_clone(content))),
            Content::Unit => Content::Unit,
            Content::Newtype(content) => Content::Newtype(Box::new(content_clone(content))),
            Content::Seq(seq) => Content::Seq(seq.iter().map(content_clone).collect()),
            Content::Map(map) => Content::Map(
                map.iter()
                    .map(|(k, v)| (content_clone(k), content_clone(v)))
                    .collect(),
            ),
        }
    }

    #[cold]
    fn content_unexpected<'a, 'de>(content: &'a Content<'de>) -> Unexpected<'a> {
        match *content {
            Content::Bool(b) => Unexpected::Bool(b),
            Content::U8(n) => Unexpected::Unsigned(n as u64),
            Content::U16(n) => Unexpected::Unsigned(n as u64),
            Content::U32(n) => Unexpected::Unsigned(n as u64),
            Content::U64(n) => Unexpected::Unsigned(n),
            Content::I8(n) => Unexpected::Signed(n as i64),
            Content::I16(n) => Unexpected::Signed(n as i64),
            Content::I32(n) => Unexpected::Signed(n as i64),
            Content::I64(n) => Unexpected::Signed(n),
            Content::F32(f) => Unexpected::Float(f as f64),
            Content::F64(f) => Unexpected::Float(f),
            Content::Char(c) => Unexpected::Char(c),
            Content::String(ref s) => Unexpected::Str(s),
            Content::Str(s) => Unexpected::Str(s),
            Content::ByteBuf(ref b) => Unexpected::Bytes(b),
            Content::Bytes(b) => Unexpected::Bytes(b),
            Content::None | Content::Some(_) => Unexpected::Option,
            Content::Unit => Unexpected::Unit,
            Content::Newtype(_) => Unexpected::NewtypeStruct,
            Content::Seq(_) => Unexpected::Seq,
            Content::Map(_) => Unexpected::Map,
        }
    }

    pub struct ContentVisitor<'de> {
        value: PhantomData<Content<'de>>,
    }

    impl<'de> ContentVisitor<'de> {
        pub fn new() -> Self {
            ContentVisitor { value: PhantomData }
        }
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de> DeserializeSeed<'de> for ContentVisitor<'de> {
        type Value = Content<'de>;

        fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
        where
            D: Deserializer<'de>,
        {
            deserializer.__deserialize_content_v1(self)
        }
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de> Visitor<'de> for ContentVisitor<'de> {
        type Value = Content<'de>;

        fn expecting(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
            fmt.write_str("any value")
        }

        fn visit_bool<F>(self, value: bool) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::Bool(value))
        }

        fn visit_i8<F>(self, value: i8) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::I8(value))
        }

        fn visit_i16<F>(self, value: i16) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::I16(value))
        }

        fn visit_i32<F>(self, value: i32) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::I32(value))
        }

        fn visit_i64<F>(self, value: i64) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::I64(value))
        }

        fn visit_u8<F>(self, value: u8) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::U8(value))
        }

        fn visit_u16<F>(self, value: u16) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::U16(value))
        }

        fn visit_u32<F>(self, value: u32) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::U32(value))
        }

        fn visit_u64<F>(self, value: u64) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::U64(value))
        }

        fn visit_f32<F>(self, value: f32) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::F32(value))
        }

        fn visit_f64<F>(self, value: f64) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::F64(value))
        }

        fn visit_char<F>(self, value: char) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::Char(value))
        }

        fn visit_str<F>(self, value: &str) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::String(value.into()))
        }

        fn visit_borrowed_str<F>(self, value: &'de str) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::Str(value))
        }

        fn visit_string<F>(self, value: String) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::String(value))
        }

        fn visit_bytes<F>(self, value: &[u8]) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::ByteBuf(value.into()))
        }

        fn visit_borrowed_bytes<F>(self, value: &'de [u8]) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::Bytes(value))
        }

        fn visit_byte_buf<F>(self, value: Vec<u8>) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::ByteBuf(value))
        }

        fn visit_unit<F>(self) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::Unit)
        }

        fn visit_none<F>(self) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            Ok(Content::None)
        }

        fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
        where
            D: Deserializer<'de>,
        {
            let v = tri!(ContentVisitor::new().deserialize(deserializer));
            Ok(Content::Some(Box::new(v)))
        }

        fn visit_newtype_struct<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
        where
            D: Deserializer<'de>,
        {
            let v = tri!(ContentVisitor::new().deserialize(deserializer));
            Ok(Content::Newtype(Box::new(v)))
        }

        fn visit_seq<V>(self, mut visitor: V) -> Result<Self::Value, V::Error>
        where
            V: SeqAccess<'de>,
        {
            let mut vec =
                Vec::<Content>::with_capacity(size_hint::cautious::<Content>(visitor.size_hint()));
            while let Some(e) = tri!(visitor.next_element_seed(ContentVisitor::new())) {
                vec.push(e);
            }
            Ok(Content::Seq(vec))
        }

        fn visit_map<V>(self, mut visitor: V) -> Result<Self::Value, V::Error>
        where
            V: MapAccess<'de>,
        {
            let mut vec =
                Vec::<(Content, Content)>::with_capacity(
                    size_hint::cautious::<(Content, Content)>(visitor.size_hint()),
                );
            while let Some(kv) =
                tri!(visitor.next_entry_seed(ContentVisitor::new(), ContentVisitor::new()))
            {
                vec.push(kv);
            }
            Ok(Content::Map(vec))
        }

        fn visit_enum<V>(self, _visitor: V) -> Result<Self::Value, V::Error>
        where
            V: EnumAccess<'de>,
        {
            Err(de::Error::custom(
                "untagged and internally tagged enums do not support enum input",
            ))
        }
    }

    /// This is the type of the map keys in an internally tagged enum.
    ///
    /// Not public API.
    pub enum TagOrContent<'de> {
        Tag,
        Content(Content<'de>),
    }

    /// Serves as a seed for deserializing a key of internally tagged enum.
    /// Cannot capture externally tagged enums, `i128` and `u128`.
    struct TagOrContentVisitor<'de> {
        name: &'static str,
        value: PhantomData<TagOrContent<'de>>,
    }

    impl<'de> TagOrContentVisitor<'de> {
        fn new(name: &'static str) -> Self {
            TagOrContentVisitor {
                name,
                value: PhantomData,
            }
        }
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de> DeserializeSeed<'de> for TagOrContentVisitor<'de> {
        type Value = TagOrContent<'de>;

        fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
        where
            D: Deserializer<'de>,
        {
            // Internally tagged enums are only supported in self-describing
            // formats.
            deserializer.deserialize_any(self)
        }
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de> Visitor<'de> for TagOrContentVisitor<'de> {
        type Value = TagOrContent<'de>;

        fn expecting(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
            write!(fmt, "a type tag `{}` or any other value", self.name)
        }

        fn visit_bool<F>(self, value: bool) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_bool(value)
                .map(TagOrContent::Content)
        }

        fn visit_i8<F>(self, value: i8) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_i8(value)
                .map(TagOrContent::Content)
        }

        fn visit_i16<F>(self, value: i16) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_i16(value)
                .map(TagOrContent::Content)
        }

        fn visit_i32<F>(self, value: i32) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_i32(value)
                .map(TagOrContent::Content)
        }

        fn visit_i64<F>(self, value: i64) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_i64(value)
                .map(TagOrContent::Content)
        }

        fn visit_u8<F>(self, value: u8) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_u8(value)
                .map(TagOrContent::Content)
        }

        fn visit_u16<F>(self, value: u16) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_u16(value)
                .map(TagOrContent::Content)
        }

        fn visit_u32<F>(self, value: u32) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_u32(value)
                .map(TagOrContent::Content)
        }

        fn visit_u64<F>(self, value: u64) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_u64(value)
                .map(TagOrContent::Content)
        }

        fn visit_f32<F>(self, value: f32) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_f32(value)
                .map(TagOrContent::Content)
        }

        fn visit_f64<F>(self, value: f64) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_f64(value)
                .map(TagOrContent::Content)
        }

        fn visit_char<F>(self, value: char) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_char(value)
                .map(TagOrContent::Content)
        }

        fn visit_str<F>(self, value: &str) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            if value == self.name {
                Ok(TagOrContent::Tag)
            } else {
                ContentVisitor::new()
                    .visit_str(value)
                    .map(TagOrContent::Content)
            }
        }

        fn visit_borrowed_str<F>(self, value: &'de str) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            if value == self.name {
                Ok(TagOrContent::Tag)
            } else {
                ContentVisitor::new()
                    .visit_borrowed_str(value)
                    .map(TagOrContent::Content)
            }
        }

        fn visit_string<F>(self, value: String) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            if value == self.name {
                Ok(TagOrContent::Tag)
            } else {
                ContentVisitor::new()
                    .visit_string(value)
                    .map(TagOrContent::Content)
            }
        }

        fn visit_bytes<F>(self, value: &[u8]) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            if value == self.name.as_bytes() {
                Ok(TagOrContent::Tag)
            } else {
                ContentVisitor::new()
                    .visit_bytes(value)
                    .map(TagOrContent::Content)
            }
        }

        fn visit_borrowed_bytes<F>(self, value: &'de [u8]) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            if value == self.name.as_bytes() {
                Ok(TagOrContent::Tag)
            } else {
                ContentVisitor::new()
                    .visit_borrowed_bytes(value)
                    .map(TagOrContent::Content)
            }
        }

        fn visit_byte_buf<F>(self, value: Vec<u8>) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            if value == self.name.as_bytes() {
                Ok(TagOrContent::Tag)
            } else {
                ContentVisitor::new()
                    .visit_byte_buf(value)
                    .map(TagOrContent::Content)
            }
        }

        fn visit_unit<F>(self) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_unit()
                .map(TagOrContent::Content)
        }

        fn visit_none<F>(self) -> Result<Self::Value, F>
        where
            F: de::Error,
        {
            ContentVisitor::new()
                .visit_none()
                .map(TagOrContent::Content)
        }

        fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
        where
            D: Deserializer<'de>,
        {
            ContentVisitor::new()
                .visit_some(deserializer)
                .map(TagOrContent::Content)
        }

        fn visit_newtype_struct<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
        where
            D: Deserializer<'de>,
        {
            ContentVisitor::new()
                .visit_newtype_struct(deserializer)
                .map(TagOrContent::Content)
        }

        fn visit_seq<V>(self, visitor: V) -> Result<Self::Value, V::Error>
        where
            V: SeqAccess<'de>,
        {
            ContentVisitor::new()
                .visit_seq(visitor)
                .map(TagOrContent::Content)
        }

        fn visit_map<V>(self, visitor: V) -> Result<Self::Value, V::Error>
        where
            V: MapAccess<'de>,
        {
            ContentVisitor::new()
                .visit_map(visitor)
                .map(TagOrContent::Content)
        }

        fn visit_enum<V>(self, visitor: V) -> Result<Self::Value, V::Error>
        where
            V: EnumAccess<'de>,
        {
            ContentVisitor::new()
                .visit_enum(visitor)
                .map(TagOrContent::Content)
        }
    }

    /// Used by generated code to deserialize an internally tagged enum.
    ///
    /// Captures map or sequence from the original deserializer and searches
    /// a tag in it (in case of sequence, tag is the first element of sequence).
    ///
    /// Not public API.
    pub struct TaggedContentVisitor<T> {
        tag_name: &'static str,
        expecting: &'static str,
        value: PhantomData<T>,
    }

    impl<T> TaggedContentVisitor<T> {
        /// Visitor for the content of an internally tagged enum with the given
        /// tag name.
        pub fn new(name: &'static str, expecting: &'static str) -> Self {
            TaggedContentVisitor {
                tag_name: name,
                expecting,
                value: PhantomData,
            }
        }
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de, T> Visitor<'de> for TaggedContentVisitor<T>
    where
        T: Deserialize<'de>,
    {
        type Value = (T, Content<'de>);

        fn expecting(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
            fmt.write_str(self.expecting)
        }

        fn visit_seq<S>(self, mut seq: S) -> Result<Self::Value, S::Error>
        where
            S: SeqAccess<'de>,
        {
            let tag = match tri!(seq.next_element()) {
                Some(tag) => tag,
                None => {
                    return Err(de::Error::missing_field(self.tag_name));
                }
            };
            let rest = de::value::SeqAccessDeserializer::new(seq);
            Ok((tag, tri!(ContentVisitor::new().deserialize(rest))))
        }

        fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
        where
            M: MapAccess<'de>,
        {
            let mut tag = None;
            let mut vec = Vec::<(Content, Content)>::with_capacity(size_hint::cautious::<(
                Content,
                Content,
            )>(map.size_hint()));
            while let Some(k) = tri!(map.next_key_seed(TagOrContentVisitor::new(self.tag_name))) {
                match k {
                    TagOrContent::Tag => {
                        if tag.is_some() {
                            return Err(de::Error::duplicate_field(self.tag_name));
                        }
                        tag = Some(tri!(map.next_value()));
                    }
                    TagOrContent::Content(k) => {
                        let v = tri!(map.next_value_seed(ContentVisitor::new()));
                        vec.push((k, v));
                    }
                }
            }
            match tag {
                None => Err(de::Error::missing_field(self.tag_name)),
                Some(tag) => Ok((tag, Content::Map(vec))),
            }
        }
    }

    /// Used by generated code to deserialize an adjacently tagged enum.
    ///
    /// Not public API.
    pub enum TagOrContentField {
        Tag,
        Content,
    }

    /// Not public API.
    pub struct TagOrContentFieldVisitor {
        /// Name of the tag field of the adjacently tagged enum
        pub tag: &'static str,
        /// Name of the content field of the adjacently tagged enum
        pub content: &'static str,
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de> DeserializeSeed<'de> for TagOrContentFieldVisitor {
        type Value = TagOrContentField;

        fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
        where
            D: Deserializer<'de>,
        {
            deserializer.deserialize_identifier(self)
        }
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de> Visitor<'de> for TagOrContentFieldVisitor {
        type Value = TagOrContentField;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            write!(formatter, "{:?} or {:?}", self.tag, self.content)
        }

        fn visit_u64<E>(self, field_index: u64) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            match field_index {
                0 => Ok(TagOrContentField::Tag),
                1 => Ok(TagOrContentField::Content),
                _ => Err(de::Error::invalid_value(
                    Unexpected::Unsigned(field_index),
                    &self,
                )),
            }
        }

        fn visit_str<E>(self, field: &str) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            if field == self.tag {
                Ok(TagOrContentField::Tag)
            } else if field == self.content {
                Ok(TagOrContentField::Content)
            } else {
                Err(de::Error::invalid_value(Unexpected::Str(field), &self))
            }
        }

        fn visit_bytes<E>(self, field: &[u8]) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            if field == self.tag.as_bytes() {
                Ok(TagOrContentField::Tag)
            } else if field == self.content.as_bytes() {
                Ok(TagOrContentField::Content)
            } else {
                Err(de::Error::invalid_value(Unexpected::Bytes(field), &self))
            }
        }
    }

    /// Used by generated code to deserialize an adjacently tagged enum when
    /// ignoring unrelated fields is allowed.
    ///
    /// Not public API.
    pub enum TagContentOtherField {
        Tag,
        Content,
        Other,
    }

    /// Not public API.
    pub struct TagContentOtherFieldVisitor {
        /// Name of the tag field of the adjacently tagged enum
        pub tag: &'static str,
        /// Name of the content field of the adjacently tagged enum
        pub content: &'static str,
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de> DeserializeSeed<'de> for TagContentOtherFieldVisitor {
        type Value = TagContentOtherField;

        fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
        where
            D: Deserializer<'de>,
        {
            deserializer.deserialize_identifier(self)
        }
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de> Visitor<'de> for TagContentOtherFieldVisitor {
        type Value = TagContentOtherField;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            write!(
                formatter,
                "{:?}, {:?}, or other ignored fields",
                self.tag, self.content
            )
        }

        fn visit_u64<E>(self, field_index: u64) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            match field_index {
                0 => Ok(TagContentOtherField::Tag),
                1 => Ok(TagContentOtherField::Content),
                _ => Ok(TagContentOtherField::Other),
            }
        }

        fn visit_str<E>(self, field: &str) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            self.visit_bytes(field.as_bytes())
        }

        fn visit_bytes<E>(self, field: &[u8]) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            if field == self.tag.as_bytes() {
                Ok(TagContentOtherField::Tag)
            } else if field == self.content.as_bytes() {
                Ok(TagContentOtherField::Content)
            } else {
                Ok(TagContentOtherField::Other)
            }
        }
    }

    type Entry<'de> = Option<(Content<'de>, Content<'de>)>;

    macro_rules! visit_content_seq {
        ($content:expr, $visitor:expr) => {{
            let content = $content;
            let len = content.len();
            let mut rest: Held<'_, '_, E> = Held::Seq(content.into_iter());
            match $visitor.take_whole(&mut rest, (), crate::de::Whole::Seq) {
                Ok(value) => match rest.len() {
                    0 => Ok(value),
                    // First argument is the number of elements in the data, second
                    // argument is the number of elements expected by the Deserialize.
                    left => Err(de::Error::invalid_length(len, &ExpectedInSeq(len - left))),
                },
                Err(err) => Err(err),
            }
        }};
    }

    macro_rules! visit_content_map {
        ($content:expr, $visitor:expr) => {{
            let content = $content;
            let len = content.len();
            let mut rest: Held<'_, '_, E> = Held::Map(content.into_iter(), None);
            match $visitor.take_whole(&mut rest, (), crate::de::Whole::Map) {
                Ok(value) => match rest.len() {
                    0 => Ok(value),
                    // First argument is the number of elements in the data, second
                    // argument is the number of elements expected by the Deserialize.
                    left => Err(de::Error::invalid_length(len, &ExpectedInMap(len - left))),
                },
                Err(err) => Err(err),
            }
        }};
    }

    macro_rules! visit_content_seq_ref {
        ($content:expr, $visitor:expr) => {{
            let content = $content;
            let len = content.len();
            let mut rest: Held<'_, '_, E> = Held::SeqRef(content.iter());
            match $visitor.take_whole(&mut rest, (), crate::de::Whole::Seq) {
                Ok(value) => match rest.len() {
                    0 => Ok(value),
                    // First argument is the number of elements in the data, second
                    // argument is the number of elements expected by the Deserialize.
                    left => Err(de::Error::invalid_length(len, &ExpectedInSeq(len - left))),
                },
                Err(err) => Err(err),
            }
        }};
    }

    macro_rules! visit_content_map_ref {
        ($content:expr, $visitor:expr) => {{
            let content = $content;
            let len = content.len();
            let mut rest: Held<'_, '_, E> = Held::MapRef(content.iter(), None);
            match $visitor.take_whole(&mut rest, (), crate::de::Whole::Map) {
                Ok(value) => match rest.len() {
                    0 => Ok(value),
                    // First argument is the number of elements in the data, second
                    // argument is the number of elements expected by the Deserialize.
                    left => Err(de::Error::invalid_length(len, &ExpectedInMap(len - left))),
                },
                Err(err) => Err(err),
            }
        }};
    }

    /// Buffered content while it is taken apart: a value, or what is left of a
    /// sequence, a map or an enum. The names in `Ref` borrow it.
    pub enum Held<'a, 'de: 'a, E> {
        Value(Option<Content<'de>>),
        Seq(<Vec<Content<'de>> as IntoIterator>::IntoIter),
        Map(<Vec<(Content<'de>, Content<'de>)> as IntoIterator>::IntoIter, Option<Content<'de>>),
        Enum(Content<'de>, Option<Content<'de>>),
        Ref(&'a Content<'de>),
        SeqRef(slice::Iter<'a, Content<'de>>),
        MapRef(slice::Iter<'a, (Content<'de>, Content<'de>)>, Option<&'a Content<'de>>),
        EnumRef(&'a Content<'de>, Option<&'a Content<'de>>),
        /// The fields that a struct with a flattened field leaves.
        Flat(Option<&'a mut Vec<Entry<'de>>>),
        FlatMap(slice::Iter<'a, Entry<'de>>, Option<&'a Content<'de>>),
        FlatStruct(slice::IterMut<'a, Entry<'de>>, Option<Content<'de>>, &'static [&'static str]),
        Empty(PhantomData<E>),
    }

    impl<'a, 'de, E> Held<'a, 'de, E> {
        #[inline]
        fn take(&mut self) -> Self {
            serde_core::__private::replace(self, Held::Empty(PhantomData))
        }

        /// Ends a value's place. It is empty by then, and saying so spares a call to drop it.
        #[inline]
        fn done(self) {
            if let Held::Value(None) | Held::Ref(_) | Held::Flat(None) = self {
                serde_core::__private::forget(self);
            }
        }

        fn len(&self) -> usize {
            match self {
                Held::Seq(rest) => rest.len(),
                Held::Map(rest, _) => rest.len(),
                Held::SeqRef(rest) => rest.len(),
                Held::MapRef(rest, _) => rest.len(),
                _ => 0,
            }
        }
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'a, 'de, E> crate::de::Raw<'de> for Held<'a, 'de, E>
    where
        E: de::Error,
    {
        type Error = E;
        type State = ();

        #[inline]
        fn raw_any<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_any(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_any(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_any(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_any<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_any(visitor)
        }
        #[inline]
        fn raw_bool<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_bool(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_bool(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_bool(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_bool<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_bool(visitor)
        }
        #[inline]
        fn raw_i8<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_i8(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_i8(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_i8(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_i8<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_i8(visitor)
        }
        #[inline]
        fn raw_i16<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_i16(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_i16(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_i16(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_i16<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_i16(visitor)
        }
        #[inline]
        fn raw_i32<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_i32(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_i32(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_i32(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_i32<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_i32(visitor)
        }
        #[inline]
        fn raw_i64<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_i64(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_i64(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_i64(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_i64<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_i64(visitor)
        }
        #[inline]
        fn raw_i128<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(_) => Err(de::Error::custom("i128 is not supported")),
                Held::Ref(it) => Deserializer::deserialize_i128(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_i128(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_i128<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_i128(visitor)
        }
        #[inline]
        fn raw_u8<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_u8(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_u8(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_u8(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_u8<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_u8(visitor)
        }
        #[inline]
        fn raw_u16<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_u16(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_u16(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_u16(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_u16<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_u16(visitor)
        }
        #[inline]
        fn raw_u32<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_u32(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_u32(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_u32(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_u32<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_u32(visitor)
        }
        #[inline]
        fn raw_u64<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_u64(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_u64(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_u64(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_u64<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_u64(visitor)
        }
        #[inline]
        fn raw_u128<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(_) => Err(de::Error::custom("u128 is not supported")),
                Held::Ref(it) => Deserializer::deserialize_u128(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_u128(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_u128<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_u128(visitor)
        }
        #[inline]
        fn raw_f32<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_f32(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_f32(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_f32(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_f32<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_f32(visitor)
        }
        #[inline]
        fn raw_f64<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_f64(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_f64(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_f64(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_f64<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_f64(visitor)
        }
        #[inline]
        fn raw_char<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_char(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_char(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_char(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_char<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_char(visitor)
        }
        #[inline]
        fn raw_str<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_str(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_str(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_str(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_str<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_str(visitor)
        }
        #[inline]
        fn raw_string<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_string(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_string(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_string(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_string<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_string(visitor)
        }
        #[inline]
        fn raw_bytes<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_bytes(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_bytes(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_bytes(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_bytes<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_bytes(visitor)
        }
        #[inline]
        fn raw_byte_buf<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_byte_buf(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_byte_buf(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_byte_buf(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_byte_buf<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_byte_buf(visitor)
        }
        #[inline]
        fn raw_option<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_option(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_option(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_option(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_option<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_option(visitor)
        }
        #[inline]
        fn raw_unit<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_unit(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_unit(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_unit(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_unit<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_unit(visitor)
        }
        #[inline]
        fn raw_unit_struct<V: crate::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_unit_struct(name, visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_unit_struct(ContentRefDeserializer::new(it), name, visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_unit_struct(super::FlatMapDeserializer(it, PhantomData), name, visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_unit_struct<V: crate::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: V) -> Result<V::Value, E> {
            self.raw_unit_struct(name, visitor)
        }
        #[inline]
        fn raw_newtype_struct<V: crate::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_newtype_struct(name, visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_newtype_struct(ContentRefDeserializer::new(it), name, visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_newtype_struct(super::FlatMapDeserializer(it, PhantomData), name, visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_newtype_struct<V: crate::de::Accept<'de, Self>>(&mut self, name: &'static str, visitor: V) -> Result<V::Value, E> {
            self.raw_newtype_struct(name, visitor)
        }
        #[inline]
        fn raw_seq<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_seq(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_seq(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_seq(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_seq<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_seq(visitor)
        }
        #[inline]
        fn raw_tuple<V: crate::de::Accept<'de, Self>>(&mut self, len: usize, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_tuple(len, visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_tuple(ContentRefDeserializer::new(it), len, visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_tuple(super::FlatMapDeserializer(it, PhantomData), len, visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_tuple<V: crate::de::Accept<'de, Self>>(&mut self, len: usize, visitor: V) -> Result<V::Value, E> {
            self.raw_tuple(len, visitor)
        }
        #[inline]
        fn raw_tuple_struct<V: crate::de::Accept<'de, Self>>(&mut self, name: &'static str, len: usize, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_tuple_struct(name, len, visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_tuple_struct(ContentRefDeserializer::new(it), name, len, visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_tuple_struct(super::FlatMapDeserializer(it, PhantomData), name, len, visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_tuple_struct<V: crate::de::Accept<'de, Self>>(&mut self, name: &'static str, len: usize, visitor: V) -> Result<V::Value, E> {
            self.raw_tuple_struct(name, len, visitor)
        }
        #[inline]
        fn raw_map<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_map(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_map(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_map(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_map<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_map(visitor)
        }
        #[inline]
        fn raw_struct<V: crate::de::Accept<'de, Self>>(&mut self, name: &'static str, fields: &'static [&'static str], visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_struct(name, fields, visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_struct(ContentRefDeserializer::new(it), name, fields, visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_struct(super::FlatMapDeserializer(it, PhantomData), name, fields, visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_struct<V: crate::de::Accept<'de, Self>>(&mut self, name: &'static str, fields: &'static [&'static str], visitor: V) -> Result<V::Value, E> {
            self.raw_struct(name, fields, visitor)
        }
        #[inline]
        fn raw_enum<V: crate::de::Accept<'de, Self>>(&mut self, name: &'static str, variants: &'static [&'static str], visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_enum(name, variants, visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_enum(ContentRefDeserializer::new(it), name, variants, visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_enum(super::FlatMapDeserializer(it, PhantomData), name, variants, visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_enum<V: crate::de::Accept<'de, Self>>(&mut self, name: &'static str, variants: &'static [&'static str], visitor: V) -> Result<V::Value, E> {
            self.raw_enum(name, variants, visitor)
        }
        #[inline]
        fn raw_identifier<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_identifier(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_identifier(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_identifier(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_identifier<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_identifier(visitor)
        }
        #[inline]
        fn raw_ignored_any<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            match self {
                Held::Value(it) => match it.take() {
                    Some(it) => ContentDeserializer::new(it).as_ignored_any(visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                Held::Ref(it) => Deserializer::deserialize_ignored_any(ContentRefDeserializer::new(it), visitor),
                Held::Flat(it) => match it.take() {
                    Some(it) => Deserializer::deserialize_ignored_any(super::FlatMapDeserializer(it, PhantomData), visitor),
                    None => Err(de::Error::custom("a value was deserialized out of order")),
                },
                _ => Err(de::Error::custom("a value was deserialized out of order")),
            }
        }
        #[inline]
        fn key_ignored_any<V: crate::de::Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, E> {
            self.raw_ignored_any(visitor)
        }
        fn raw_content<V: crate::de::Accept<'de, Self, Value = Content<'de>>>(&mut self, visitor: V) -> Result<Content<'de>, E> {
            match self {
                Held::Value(it) => it.take().ok_or_else(|| de::Error::custom("a value was deserialized out of order")),
                Held::Ref(it) => Ok(content_clone(it)),
                _ => self.raw_any(visitor),
            }
        }
        #[inline]
        fn raw_next_element<T: crate::de::Grab<'de, Self>>(&mut self, _: &mut (), seed: T) -> Result<Option<T::Value>, E> {
            let mut next = match self {
                Held::Seq(rest) => match rest.next() {
                    Some(it) => Held::Value(Some(it)),
                    None => return Ok(None),
                },
                Held::SeqRef(rest) => match rest.next() {
                    Some(it) => Held::Ref(it),
                    None => return Ok(None),
                },
                _ => return Err(de::Error::custom("a value was deserialized out of order")),
            };
            let value = tri!(seed.grab(&mut next));
            next.done();
            Ok(Some(value))
        }
        #[inline]
        fn raw_next_key<T: crate::de::Grab<'de, Self>>(&mut self, _: &mut (), seed: T) -> Result<Option<T::Value>, E> {
            let mut next = 'found: {
                match self {
                    Held::Map(rest, value) => {
                        if let Some((key, it)) = rest.next() {
                            *value = Some(it);
                            break 'found Held::Value(Some(key));
                        }
                    }
                    Held::MapRef(rest, value) => {
                        if let Some((key, it)) = rest.next() {
                            *value = Some(it);
                            break 'found Held::Ref(key);
                        }
                    }
                    Held::FlatStruct(rest, value, fields) => {
                        for entry in rest {
                            if let Some((key, it)) = super::flat_map_take_entry(entry, fields) {
                                *value = Some(it);
                                break 'found Held::Value(Some(key));
                            }
                        }
                    }
                    Held::FlatMap(rest, value) => {
                        for entry in rest {
                            // Items in the vector are nulled out when used by a struct.
                            if let Some((key, it)) = entry {
                                // Do not take(), instead borrow this entry. The internally tagged
                                // enum does its own buffering so we can't tell whether this entry
                                // is going to be consumed. Borrowing here leaves the entry
                                // available for later flattened fields.
                                *value = Some(it);
                                break 'found Held::Ref(key);
                            }
                        }
                    }
                    _ => return Err(de::Error::custom("a value was deserialized out of order")),
                }
                return Ok(None);
            };
            let value = tri!(seed.grab(&mut next));
            next.done();
            Ok(Some(value))
        }
        #[inline]
        fn raw_next_value<T: crate::de::Grab<'de, Self>>(&mut self, _: &mut (), seed: T) -> Result<T::Value, E> {
            let next = match self {
                Held::Map(_, value) | Held::FlatStruct(_, value, _) => match value.take() {
                    Some(it) => Some(Held::Value(Some(it))),
                    None => None,
                },
                Held::MapRef(_, value) | Held::FlatMap(_, value) => match value.take() {
                    Some(it) => Some(Held::Ref(it)),
                    None => None,
                },
                _ => None,
            };
            match next {
                Some(mut next) => {
                    let value = tri!(seed.grab(&mut next));
                    next.done();
                    Ok(value)
                }
                None => Err(de::Error::custom("value is missing")),
            }
        }
        fn raw_size_hint(&self, _: &()) -> Option<usize> {
            match self {
                Held::Seq(rest) => size_hint::from_bounds(rest),
                Held::Map(rest, _) => size_hint::from_bounds(rest),
                Held::SeqRef(rest) => size_hint::from_bounds(rest),
                Held::MapRef(rest, _) => size_hint::from_bounds(rest),
                _ => None,
            }
        }
        #[inline]
        fn raw_variant<T: crate::de::Grab<'de, Self>>(&mut self, _: &mut (), seed: T) -> Result<T::Value, E> {
            let mut variant = match self.take() {
                Held::Enum(variant, value) => {
                    if let Some(value) = value {
                        *self = Held::Value(Some(value));
                    }
                    Held::Value(Some(variant))
                }
                Held::EnumRef(variant, value) => {
                    if let Some(value) = value {
                        *self = Held::Ref(value);
                    }
                    Held::Ref(variant)
                }
                _ => return Err(de::Error::custom("a value was deserialized out of order")),
            };
            seed.grab(&mut variant)
        }
        fn raw_unit_variant(&mut self, _: ()) -> Result<(), E> {
            match self {
                // Covered by tests/test_annotations.rs
                //      test_partially_untagged_enum_desugared
                // Covered by tests/test_enum_untagged.rs
                //      newtype_enum::unit
                Held::Value(_) | Held::Ref(_) => de::Deserialize::deserialize(crate::de::Source(self)),
                _ => Ok(()),
            }
        }
        fn raw_newtype_variant<T: crate::de::Grab<'de, Self>>(&mut self, _: (), seed: T) -> Result<T::Value, E> {
            match self {
                // Covered by tests/test_annotations.rs
                //      test_partially_untagged_enum_desugared
                //      test_partially_untagged_enum_generic
                // Covered by tests/test_enum_untagged.rs
                //      newtype_enum::newtype
                Held::Value(_) | Held::Ref(_) => seed.grab(self),
                _ => Err(de::Error::invalid_type(
                    de::Unexpected::UnitVariant,
                    &"newtype variant",
                )),
            }
        }
        fn raw_tuple_variant<V: crate::de::Accept<'de, Self>>(&mut self, _: (), _: usize, visitor: V) -> Result<V::Value, E> {
            match self.take() {
                // Covered by tests/test_annotations.rs and tests/test_enum_untagged.rs
                Held::Value(Some(Content::Seq(v))) => visit_content_seq!(v, visitor),
                Held::Ref(Content::Seq(v)) => visit_content_seq_ref!(v, visitor),
                Held::Value(Some(other)) => Err(de::Error::invalid_type(content_unexpected(&other), &"tuple variant")),
                Held::Ref(other) => Err(de::Error::invalid_type(content_unexpected(other), &"tuple variant")),
                _ => Err(de::Error::invalid_type(de::Unexpected::UnitVariant, &"tuple variant")),
            }
        }
        fn raw_struct_variant<V: crate::de::Accept<'de, Self>>(&mut self, _: (), _: &'static [&'static str], visitor: V) -> Result<V::Value, E> {
            match self.take() {
                // Covered by tests/test_annotations.rs and tests/test_enum_untagged.rs
                Held::Value(Some(Content::Map(v))) => visit_content_map!(v, visitor),
                Held::Value(Some(Content::Seq(v))) => visit_content_seq!(v, visitor),
                Held::Ref(Content::Map(v)) => visit_content_map_ref!(v, visitor),
                Held::Ref(Content::Seq(v)) => visit_content_seq_ref!(v, visitor),
                Held::Value(Some(other)) => Err(de::Error::invalid_type(content_unexpected(&other), &"struct variant")),
                Held::Ref(other) => Err(de::Error::invalid_type(content_unexpected(other), &"struct variant")),
                _ => Err(de::Error::invalid_type(de::Unexpected::UnitVariant, &"struct variant")),
            }
        }
    }

    /// Not public API
    pub struct ContentDeserializer<'de, E> {
        content: Content<'de>,
        err: PhantomData<E>,
    }

    impl<'de, E> ContentDeserializer<'de, E>
    where
        E: de::Error,
    {
        #[cold]
        fn invalid_type(self, exp: &dyn Expected) -> E {
            de::Error::invalid_type(content_unexpected(&self.content), exp)
        }

        fn as_integer<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::U8(v) => visitor.take(crate::de::Take::U8(v)),
                Content::U16(v) => visitor.take(crate::de::Take::U16(v)),
                Content::U32(v) => visitor.take(crate::de::Take::U32(v)),
                Content::U64(v) => visitor.take(crate::de::Take::U64(v)),
                Content::I8(v) => visitor.take(crate::de::Take::I8(v)),
                Content::I16(v) => visitor.take(crate::de::Take::I16(v)),
                Content::I32(v) => visitor.take(crate::de::Take::I32(v)),
                Content::I64(v) => visitor.take(crate::de::Take::I64(v)),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn as_float<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::F32(v) => visitor.take(crate::de::Take::F32(v)),
                Content::F64(v) => visitor.take(crate::de::Take::F64(v)),
                Content::U8(v) => visitor.take(crate::de::Take::U8(v)),
                Content::U16(v) => visitor.take(crate::de::Take::U16(v)),
                Content::U32(v) => visitor.take(crate::de::Take::U32(v)),
                Content::U64(v) => visitor.take(crate::de::Take::U64(v)),
                Content::I8(v) => visitor.take(crate::de::Take::I8(v)),
                Content::I16(v) => visitor.take(crate::de::Take::I16(v)),
                Content::I32(v) => visitor.take(crate::de::Take::I32(v)),
                Content::I64(v) => visitor.take(crate::de::Take::I64(v)),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }
    }



    /// Used when deserializing an internally tagged enum because the content
    /// will be used exactly once.
    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de, E> Deserializer<'de> for ContentDeserializer<'de, E>
    where
        E: de::Error,
    {
        type Error = E;
        type Raw = Held<'de, 'de, E>;

        #[inline]
        fn deserialize_any<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_any(visitor)
        }

        #[inline]
        fn deserialize_bool<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_bool(visitor)
        }

        #[inline]
        fn deserialize_i8<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_i8(visitor)
        }

        #[inline]
        fn deserialize_i16<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_i16(visitor)
        }

        #[inline]
        fn deserialize_i32<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_i32(visitor)
        }

        #[inline]
        fn deserialize_i64<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_i64(visitor)
        }

        #[inline]
        fn deserialize_u8<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_u8(visitor)
        }

        #[inline]
        fn deserialize_u16<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_u16(visitor)
        }

        #[inline]
        fn deserialize_u32<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_u32(visitor)
        }

        #[inline]
        fn deserialize_u64<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_u64(visitor)
        }

        #[inline]
        fn deserialize_f32<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_f32(visitor)
        }

        #[inline]
        fn deserialize_f64<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_f64(visitor)
        }

        #[inline]
        fn deserialize_char<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_char(visitor)
        }

        #[inline]
        fn deserialize_str<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_str(visitor)
        }

        #[inline]
        fn deserialize_string<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_string(visitor)
        }

        #[inline]
        fn deserialize_bytes<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_bytes(visitor)
        }

        #[inline]
        fn deserialize_byte_buf<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_byte_buf(visitor)
        }

        #[inline]
        fn deserialize_option<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_option(visitor)
        }

        #[inline]
        fn deserialize_unit<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_unit(visitor)
        }

        #[inline]
        fn deserialize_unit_struct<V: crate::de::Accept<'de, Self::Raw>>(self, name: &'static str, visitor: V) -> Result<V::Value, E> {
            self.as_unit_struct(name, visitor)
        }

        #[inline]
        fn deserialize_newtype_struct<V: crate::de::Accept<'de, Self::Raw>>(self, name: &'static str, visitor: V) -> Result<V::Value, E> {
            self.as_newtype_struct(name, visitor)
        }

        #[inline]
        fn deserialize_seq<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_seq(visitor)
        }

        #[inline]
        fn deserialize_tuple<V: crate::de::Accept<'de, Self::Raw>>(self, len: usize, visitor: V) -> Result<V::Value, E> {
            self.as_tuple(len, visitor)
        }

        #[inline]
        fn deserialize_tuple_struct<V: crate::de::Accept<'de, Self::Raw>>(self, name: &'static str, len: usize, visitor: V) -> Result<V::Value, E> {
            self.as_tuple_struct(name, len, visitor)
        }

        #[inline]
        fn deserialize_map<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_map(visitor)
        }

        #[inline]
        fn deserialize_struct<V: crate::de::Accept<'de, Self::Raw>>(self, name: &'static str, fields: &'static [&'static str], visitor: V) -> Result<V::Value, E> {
            self.as_struct(name, fields, visitor)
        }

        #[inline]
        fn deserialize_enum<V: crate::de::Accept<'de, Self::Raw>>(self, name: &'static str, variants: &'static [&'static str], visitor: V) -> Result<V::Value, E> {
            self.as_enum(name, variants, visitor)
        }

        #[inline]
        fn deserialize_identifier<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_identifier(visitor)
        }

        #[inline]
        fn deserialize_ignored_any<V: crate::de::Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, E> {
            self.as_ignored_any(visitor)
        }

        fn __deserialize_content_v1<V: crate::de::Accept<'de, Self::Raw, Value = Content<'de>>>(self, _: V) -> Result<Content<'de>, E> {
            Ok(self.content)
        }
    }

    impl<'de, E> ContentDeserializer<'de, E>
    where
        E: de::Error,
    {
        

        fn as_any<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::Bool(v) => visitor.take(crate::de::Take::Bool(v)),
                Content::U8(v) => visitor.take(crate::de::Take::U8(v)),
                Content::U16(v) => visitor.take(crate::de::Take::U16(v)),
                Content::U32(v) => visitor.take(crate::de::Take::U32(v)),
                Content::U64(v) => visitor.take(crate::de::Take::U64(v)),
                Content::I8(v) => visitor.take(crate::de::Take::I8(v)),
                Content::I16(v) => visitor.take(crate::de::Take::I16(v)),
                Content::I32(v) => visitor.take(crate::de::Take::I32(v)),
                Content::I64(v) => visitor.take(crate::de::Take::I64(v)),
                Content::F32(v) => visitor.take(crate::de::Take::F32(v)),
                Content::F64(v) => visitor.take(crate::de::Take::F64(v)),
                Content::Char(v) => visitor.take(crate::de::Take::Char(v)),
                Content::String(v) => visitor.take(crate::de::Take::String(v)),
                Content::Str(v) => visitor.take(crate::de::Take::BorrowedStr(v)),
                Content::ByteBuf(v) => visitor.take(crate::de::Take::ByteBuf(v)),
                Content::Bytes(v) => visitor.take(crate::de::Take::BorrowedBytes(v)),
                Content::Unit => visitor.take(crate::de::Take::Unit),
                Content::None => visitor.take(crate::de::Take::None),
                Content::Some(v) => visitor.take_over(&mut Held::Value(Some(*v)), crate::de::Over::Some),
                Content::Newtype(v) => visitor.take_over(&mut Held::Value(Some(*v)), crate::de::Over::Newtype),
                Content::Seq(v) => visit_content_seq!(v, visitor),
                Content::Map(v) => visit_content_map!(v, visitor),
            }
        }

        fn as_bool<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::Bool(v) => visitor.take(crate::de::Take::Bool(v)),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn as_i8<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_integer(visitor)
        }

        fn as_i16<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_integer(visitor)
        }

        fn as_i32<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_integer(visitor)
        }

        fn as_i64<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_integer(visitor)
        }

        fn as_u8<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_integer(visitor)
        }

        fn as_u16<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_integer(visitor)
        }

        fn as_u32<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_integer(visitor)
        }

        fn as_u64<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_integer(visitor)
        }

        fn as_f32<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_float(visitor)
        }

        fn as_f64<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_float(visitor)
        }

        fn as_char<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::Char(v) => visitor.take(crate::de::Take::Char(v)),
                Content::String(v) => visitor.take(crate::de::Take::String(v)),
                Content::Str(v) => visitor.take(crate::de::Take::BorrowedStr(v)),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn as_str<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_string(visitor)
        }

        fn as_string<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::String(v) => visitor.take(crate::de::Take::String(v)),
                Content::Str(v) => visitor.take(crate::de::Take::BorrowedStr(v)),
                Content::ByteBuf(v) => visitor.take(crate::de::Take::ByteBuf(v)),
                Content::Bytes(v) => visitor.take(crate::de::Take::BorrowedBytes(v)),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn as_bytes<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_byte_buf(visitor)
        }

        fn as_byte_buf<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::String(v) => visitor.take(crate::de::Take::String(v)),
                Content::Str(v) => visitor.take(crate::de::Take::BorrowedStr(v)),
                Content::ByteBuf(v) => visitor.take(crate::de::Take::ByteBuf(v)),
                Content::Bytes(v) => visitor.take(crate::de::Take::BorrowedBytes(v)),
                Content::Seq(v) => visit_content_seq!(v, visitor),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn as_option<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::None => visitor.take(crate::de::Take::None),
                Content::Some(v) => visitor.take_over(&mut Held::Value(Some(*v)), crate::de::Over::Some),
                Content::Unit => visitor.take(crate::de::Take::Unit),
                _ => visitor.take_over(&mut Held::Value(Some(self.content)), crate::de::Over::Some),
            }
        }

        fn as_unit<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::Unit => visitor.take(crate::de::Take::Unit),

                // Allow deserializing newtype variant containing unit.
                //
                //     #[derive(Deserialize)]
                //     #[serde(tag = "result")]
                //     enum Response<T> {
                //         Success(T),
                //     }
                //
                // We want {"result":"Success"} to deserialize into Response<()>.
                Content::Map(ref v) if v.is_empty() => visitor.take(crate::de::Take::Unit),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn as_unit_struct<'a, V>(
            self,
            _name: &'static str,
            visitor: V,
        ) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                // As a special case, allow deserializing untagged newtype
                // variant containing unit struct.
                //
                //     #[derive(Deserialize)]
                //     struct Info;
                //
                //     #[derive(Deserialize)]
                //     #[serde(tag = "topic")]
                //     enum Message {
                //         Info(Info),
                //     }
                //
                // We want {"topic":"Info"} to deserialize even though
                // ordinarily unit structs do not deserialize from empty map/seq.
                Content::Map(ref v) if v.is_empty() => visitor.take(crate::de::Take::Unit),
                Content::Seq(ref v) if v.is_empty() => visitor.take(crate::de::Take::Unit),
                _ => self.as_any(visitor),
            }
        }

        fn as_newtype_struct<'a, V>(
            self,
            _name: &'static str,
            visitor: V,
        ) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::Newtype(v) => visitor.take_over(&mut Held::Value(Some(*v)), crate::de::Over::Newtype),
                _ => visitor.take_over(&mut Held::Value(Some(self.content)), crate::de::Over::Newtype),
            }
        }

        fn as_seq<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::Seq(v) => visit_content_seq!(v, visitor),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn as_tuple<'a, V>(self, _len: usize, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_seq(visitor)
        }

        fn as_tuple_struct<'a, V>(
            self,
            _name: &'static str,
            _len: usize,
            visitor: V,
        ) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            self.as_seq(visitor)
        }

        fn as_map<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::Map(v) => visit_content_map!(v, visitor),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn as_struct<'a, V>(
            self,
            _name: &'static str,
            _fields: &'static [&'static str],
            visitor: V,
        ) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::Seq(v) => visit_content_seq!(v, visitor),
                Content::Map(v) => visit_content_map!(v, visitor),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn as_enum<'a, V>(
            self,
            _name: &'static str,
            _variants: &'static [&'static str],
            visitor: V,
        ) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            let (variant, value) = match self.content {
                Content::Map(value) => {
                    let mut iter = value.into_iter();
                    let (variant, value) = match iter.next() {
                        Some(v) => v,
                        None => {
                            return Err(de::Error::invalid_value(
                                de::Unexpected::Map,
                                &"map with a single key",
                            ));
                        }
                    };
                    // enums are encoded in json as maps with a single key:value pair
                    if iter.next().is_some() {
                        return Err(de::Error::invalid_value(
                            de::Unexpected::Map,
                            &"map with a single key",
                        ));
                    }
                    (variant, Some(value))
                }
                s @ Content::String(_) | s @ Content::Str(_) => (s, None),
                other => {
                    return Err(de::Error::invalid_type(
                        content_unexpected(&other),
                        &"string or map",
                    ));
                }
            };

            visitor.take_whole(&mut Held::Enum(variant, value), (), crate::de::Whole::Enum)
        }

        fn as_identifier<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match self.content {
                Content::String(v) => visitor.take(crate::de::Take::String(v)),
                Content::Str(v) => visitor.take(crate::de::Take::BorrowedStr(v)),
                Content::ByteBuf(v) => visitor.take(crate::de::Take::ByteBuf(v)),
                Content::Bytes(v) => visitor.take(crate::de::Take::BorrowedBytes(v)),
                Content::U8(v) => visitor.take(crate::de::Take::U8(v)),
                Content::U64(v) => visitor.take(crate::de::Take::U64(v)),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn as_ignored_any<'a, V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            drop(self);
            visitor.take(crate::de::Take::Unit)
        }
    }

    impl<'de, E> ContentDeserializer<'de, E> {
        /// private API, don't use
        pub fn new(content: Content<'de>) -> Self {
            ContentDeserializer {
                content,
                err: PhantomData,
            }
        }
    }

    struct ExpectedInSeq(usize);

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl Expected for ExpectedInSeq {
        fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            if self.0 == 1 {
                formatter.write_str("1 element in sequence")
            } else {
                write!(formatter, "{} elements in sequence", self.0)
            }
        }
    }

    struct ExpectedInMap(usize);

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl Expected for ExpectedInMap {
        fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            if self.0 == 1 {
                formatter.write_str("1 element in map")
            } else {
                write!(formatter, "{} elements in map", self.0)
            }
        }
    }

    /// Not public API.
    pub struct ContentRefDeserializer<'a, 'de: 'a, E> {
        content: &'a Content<'de>,
        err: PhantomData<E>,
    }

    impl<'a, 'de, E> ContentRefDeserializer<'a, 'de, E>
    where
        E: de::Error,
    {
        #[cold]
        fn invalid_type(self, exp: &dyn Expected) -> E {
            de::Error::invalid_type(content_unexpected(self.content), exp)
        }

        fn deserialize_integer<V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match *self.content {
                Content::U8(v) => visitor.take(crate::de::Take::U8(v)),
                Content::U16(v) => visitor.take(crate::de::Take::U16(v)),
                Content::U32(v) => visitor.take(crate::de::Take::U32(v)),
                Content::U64(v) => visitor.take(crate::de::Take::U64(v)),
                Content::I8(v) => visitor.take(crate::de::Take::I8(v)),
                Content::I16(v) => visitor.take(crate::de::Take::I16(v)),
                Content::I32(v) => visitor.take(crate::de::Take::I32(v)),
                Content::I64(v) => visitor.take(crate::de::Take::I64(v)),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn deserialize_float<V>(self, visitor: V) -> Result<V::Value, E>
        where
            'de: 'a,
            V: crate::de::Accept<'de, Held<'a, 'de, E>>,
        {
            match *self.content {
                Content::F32(v) => visitor.take(crate::de::Take::F32(v)),
                Content::F64(v) => visitor.take(crate::de::Take::F64(v)),
                Content::U8(v) => visitor.take(crate::de::Take::U8(v)),
                Content::U16(v) => visitor.take(crate::de::Take::U16(v)),
                Content::U32(v) => visitor.take(crate::de::Take::U32(v)),
                Content::U64(v) => visitor.take(crate::de::Take::U64(v)),
                Content::I8(v) => visitor.take(crate::de::Take::I8(v)),
                Content::I16(v) => visitor.take(crate::de::Take::I16(v)),
                Content::I32(v) => visitor.take(crate::de::Take::I32(v)),
                Content::I64(v) => visitor.take(crate::de::Take::I64(v)),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }
    }



    /// Used when deserializing an untagged enum because the content may need
    /// to be used more than once.
    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de, 'a, E> Deserializer<'de> for ContentRefDeserializer<'a, 'de, E>
    where
        E: de::Error,
    {
        type Error = E;
        type Raw = Held<'a, 'de, E>;

        fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, E>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            match *self.content {
                Content::Bool(v) => visitor.take(crate::de::Take::Bool(v)),
                Content::U8(v) => visitor.take(crate::de::Take::U8(v)),
                Content::U16(v) => visitor.take(crate::de::Take::U16(v)),
                Content::U32(v) => visitor.take(crate::de::Take::U32(v)),
                Content::U64(v) => visitor.take(crate::de::Take::U64(v)),
                Content::I8(v) => visitor.take(crate::de::Take::I8(v)),
                Content::I16(v) => visitor.take(crate::de::Take::I16(v)),
                Content::I32(v) => visitor.take(crate::de::Take::I32(v)),
                Content::I64(v) => visitor.take(crate::de::Take::I64(v)),
                Content::F32(v) => visitor.take(crate::de::Take::F32(v)),
                Content::F64(v) => visitor.take(crate::de::Take::F64(v)),
                Content::Char(v) => visitor.take(crate::de::Take::Char(v)),
                Content::String(ref v) => visitor.take(crate::de::Take::Str(v)),
                Content::Str(v) => visitor.take(crate::de::Take::BorrowedStr(v)),
                Content::ByteBuf(ref v) => visitor.take(crate::de::Take::Bytes(v)),
                Content::Bytes(v) => visitor.take(crate::de::Take::BorrowedBytes(v)),
                Content::Unit => visitor.take(crate::de::Take::Unit),
                Content::None => visitor.take(crate::de::Take::None),
                Content::Some(ref v) => visitor.take_over(&mut Held::Ref(v), crate::de::Over::Some),
                Content::Newtype(ref v) => {
                    visitor.take_over(&mut Held::Ref(v), crate::de::Over::Newtype)
                }
                Content::Seq(ref v) => visit_content_seq_ref!(v, visitor),
                Content::Map(ref v) => visit_content_map_ref!(v, visitor),
            }
        }

        fn deserialize_bool<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            match *self.content {
                Content::Bool(v) => visitor.take(crate::de::Take::Bool(v)),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn deserialize_i8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_integer(visitor)
        }

        fn deserialize_i16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_integer(visitor)
        }

        fn deserialize_i32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_integer(visitor)
        }

        fn deserialize_i64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_integer(visitor)
        }

        fn deserialize_u8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_integer(visitor)
        }

        fn deserialize_u16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_integer(visitor)
        }

        fn deserialize_u32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_integer(visitor)
        }

        fn deserialize_u64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_integer(visitor)
        }

        fn deserialize_f32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_float(visitor)
        }

        fn deserialize_f64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_float(visitor)
        }

        fn deserialize_char<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            match *self.content {
                Content::Char(v) => visitor.take(crate::de::Take::Char(v)),
                Content::String(ref v) => visitor.take(crate::de::Take::Str(v)),
                Content::Str(v) => visitor.take(crate::de::Take::BorrowedStr(v)),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn deserialize_str<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            match *self.content {
                Content::String(ref v) => visitor.take(crate::de::Take::Str(v)),
                Content::Str(v) => visitor.take(crate::de::Take::BorrowedStr(v)),
                Content::ByteBuf(ref v) => visitor.take(crate::de::Take::Bytes(v)),
                Content::Bytes(v) => visitor.take(crate::de::Take::BorrowedBytes(v)),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn deserialize_string<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_str(visitor)
        }

        fn deserialize_bytes<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            match *self.content {
                Content::String(ref v) => visitor.take(crate::de::Take::Str(v)),
                Content::Str(v) => visitor.take(crate::de::Take::BorrowedStr(v)),
                Content::ByteBuf(ref v) => visitor.take(crate::de::Take::Bytes(v)),
                Content::Bytes(v) => visitor.take(crate::de::Take::BorrowedBytes(v)),
                Content::Seq(ref v) => visit_content_seq_ref!(v, visitor),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn deserialize_byte_buf<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_bytes(visitor)
        }

        fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, E>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            // Covered by tests/test_enum_untagged.rs
            //      with_optional_field::*
            match *self.content {
                Content::None => visitor.take(crate::de::Take::None),
                Content::Some(ref v) => visitor.take_over(&mut Held::Ref(v), crate::de::Over::Some),
                Content::Unit => visitor.take(crate::de::Take::Unit),
                // This case is to support data formats which do not encode an
                // indication whether a value is optional. An example of such a
                // format is JSON, and a counterexample is RON. When requesting
                // `deserialize_any` in JSON, the data format never performs
                // `Visitor::visit_some` but we still must be able to
                // deserialize the resulting Content into data structures with
                // optional fields.
                _ => visitor.take_over(&mut Held::Ref(self.content), crate::de::Over::Some),
            }
        }

        fn deserialize_unit<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            match *self.content {
                Content::Unit => visitor.take(crate::de::Take::Unit),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn deserialize_unit_struct<V>(
            self,
            _name: &'static str,
            visitor: V,
        ) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_unit(visitor)
        }

        fn deserialize_newtype_struct<V>(self, _name: &'static str, visitor: V) -> Result<V::Value, E>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            // Covered by tests/test_enum_untagged.rs
            //      newtype_struct
            match *self.content {
                Content::Newtype(ref v) => {
                    visitor.take_over(&mut Held::Ref(v), crate::de::Over::Newtype)
                }
                // This case is to support data formats that encode newtype
                // structs and their underlying data the same, with no
                // indication whether a newtype wrapper was present. For example
                // JSON does this, while RON does not. In RON a newtype's name
                // is included in the serialized representation and it knows to
                // call `Visitor::visit_newtype_struct` from `deserialize_any`.
                // JSON's `deserialize_any` never calls `visit_newtype_struct`
                // but in this code we still must be able to deserialize the
                // resulting Content into newtypes.
                _ => visitor.take_over(&mut Held::Ref(self.content), crate::de::Over::Newtype),
            }
        }

        fn deserialize_seq<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            match *self.content {
                Content::Seq(ref v) => visit_content_seq_ref!(v, visitor),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn deserialize_tuple<V>(self, _len: usize, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_seq(visitor)
        }

        fn deserialize_tuple_struct<V>(
            self,
            _name: &'static str,
            _len: usize,
            visitor: V,
        ) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            self.deserialize_seq(visitor)
        }

        fn deserialize_map<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            match *self.content {
                Content::Map(ref v) => visit_content_map_ref!(v, visitor),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn deserialize_struct<V>(
            self,
            _name: &'static str,
            _fields: &'static [&'static str],
            visitor: V,
        ) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            match *self.content {
                Content::Seq(ref v) => visit_content_seq_ref!(v, visitor),
                Content::Map(ref v) => visit_content_map_ref!(v, visitor),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn deserialize_enum<V>(
            self,
            _name: &'static str,
            _variants: &'static [&'static str],
            visitor: V,
        ) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            let (variant, value) = match *self.content {
                Content::Map(ref value) => {
                    let mut iter = value.iter();
                    let (variant, value) = match iter.next() {
                        Some(v) => v,
                        None => {
                            return Err(de::Error::invalid_value(
                                de::Unexpected::Map,
                                &"map with a single key",
                            ));
                        }
                    };
                    // enums are encoded in json as maps with a single key:value pair
                    if iter.next().is_some() {
                        return Err(de::Error::invalid_value(
                            de::Unexpected::Map,
                            &"map with a single key",
                        ));
                    }
                    (variant, Some(value))
                }
                ref s @ Content::String(_) | ref s @ Content::Str(_) => (s, None),
                ref other => {
                    return Err(de::Error::invalid_type(
                        content_unexpected(other),
                        &"string or map",
                    ));
                }
            };

            visitor.take_whole(&mut Held::EnumRef(variant, value), (), crate::de::Whole::Enum)
        }

        fn deserialize_identifier<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            match *self.content {
                Content::String(ref v) => visitor.take(crate::de::Take::Str(v)),
                Content::Str(v) => visitor.take(crate::de::Take::BorrowedStr(v)),
                Content::ByteBuf(ref v) => visitor.take(crate::de::Take::Bytes(v)),
                Content::Bytes(v) => visitor.take(crate::de::Take::BorrowedBytes(v)),
                Content::U8(v) => visitor.take(crate::de::Take::U8(v)),
                Content::U64(v) => visitor.take(crate::de::Take::U64(v)),
                _ => Err(self.invalid_type(&crate::de::Wanted::new(&visitor))),
            }
        }

        fn deserialize_ignored_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw>,
        {
            visitor.take(crate::de::Take::Unit)
        }

        fn __deserialize_content_v1<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: crate::de::Accept<'de, Self::Raw, Value = Content<'de>>,
        {
            let _ = visitor;
            Ok(content_clone(self.content))
        }
    }

    impl<'a, 'de, E> ContentRefDeserializer<'a, 'de, E> {
        /// private API, don't use
        pub fn new(content: &'a Content<'de>) -> Self {
            ContentRefDeserializer {
                content,
                err: PhantomData,
            }
        }
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'a, 'de: 'a, E> Copy for ContentRefDeserializer<'a, 'de, E> {}

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'a, 'de: 'a, E> Clone for ContentRefDeserializer<'a, 'de, E> {
        fn clone(&self) -> Self {
            *self
        }
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de, E> de::IntoDeserializer<'de, E> for ContentDeserializer<'de, E>
    where
        E: de::Error,
    {
        type Deserializer = Self;

        fn into_deserializer(self) -> Self {
            self
        }
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de, 'a, E> de::IntoDeserializer<'de, E> for ContentRefDeserializer<'a, 'de, E>
    where
        E: de::Error,
    {
        type Deserializer = Self;

        fn into_deserializer(self) -> Self {
            self
        }
    }

    /// Visitor for deserializing an internally tagged unit variant.
    ///
    /// Not public API.
    pub struct InternallyTaggedUnitVisitor<'a> {
        type_name: &'a str,
        variant_name: &'a str,
    }

    impl<'a> InternallyTaggedUnitVisitor<'a> {
        /// Not public API.
        pub fn new(type_name: &'a str, variant_name: &'a str) -> Self {
            InternallyTaggedUnitVisitor {
                type_name,
                variant_name,
            }
        }
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de, 'a> Visitor<'de> for InternallyTaggedUnitVisitor<'a> {
        type Value = ();

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            write!(
                formatter,
                "unit variant {}::{}",
                self.type_name, self.variant_name
            )
        }

        fn visit_seq<S>(self, _: S) -> Result<(), S::Error>
        where
            S: SeqAccess<'de>,
        {
            Ok(())
        }

        fn visit_map<M>(self, mut access: M) -> Result<(), M::Error>
        where
            M: MapAccess<'de>,
        {
            while tri!(access.next_entry::<IgnoredAny, IgnoredAny>()).is_some() {}
            Ok(())
        }
    }

    /// Visitor for deserializing an untagged unit variant.
    ///
    /// Not public API.
    pub struct UntaggedUnitVisitor<'a> {
        type_name: &'a str,
        variant_name: &'a str,
    }

    impl<'a> UntaggedUnitVisitor<'a> {
        /// Not public API.
        pub fn new(type_name: &'a str, variant_name: &'a str) -> Self {
            UntaggedUnitVisitor {
                type_name,
                variant_name,
            }
        }
    }

    #[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
    impl<'de, 'a> Visitor<'de> for UntaggedUnitVisitor<'a> {
        type Value = ();

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            write!(
                formatter,
                "unit variant {}::{}",
                self.type_name, self.variant_name
            )
        }

        fn visit_unit<E>(self) -> Result<(), E>
        where
            E: de::Error,
        {
            Ok(())
        }

        fn visit_none<E>(self) -> Result<(), E>
        where
            E: de::Error,
        {
            Ok(())
        }
    }
}

////////////////////////////////////////////////////////////////////////////////

// Like `IntoDeserializer` but also implemented for `&[u8]`. This is used for
// the newtype fallthrough case of `field_identifier`.
//
//    #[derive(Deserialize)]
//    #[serde(field_identifier)]
//    enum F {
//        A,
//        B,
//        Other(String), // deserialized using IdentifierDeserializer
//    }
pub trait IdentifierDeserializer<'de, E: Error> {
    type Deserializer: Deserializer<'de, Error = E>;

    fn from(self) -> Self::Deserializer;
}

pub struct Borrowed<T>(pub T);

#[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
impl<'de, E> IdentifierDeserializer<'de, E> for u64
where
    E: Error,
{
    type Deserializer = <u64 as IntoDeserializer<'de, E>>::Deserializer;

    fn from(self) -> Self::Deserializer {
        self.into_deserializer()
    }
}

pub struct StrDeserializer<'a, E> {
    value: &'a str,
    marker: PhantomData<E>,
}

#[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
impl<'de, 'a, E> Deserializer<'de> for StrDeserializer<'a, E>
where
    E: Error,
{
    type Error = E;    type Raw = crate::de::NoRaw<Self::Error>;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: crate::de::Accept<'de, Self::Raw>,
    { let visitor = crate::de::Host(visitor);
        visitor.visit_str(self.value)
    }

    serde_core::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

pub struct BorrowedStrDeserializer<'de, E> {
    value: &'de str,
    marker: PhantomData<E>,
}

#[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
impl<'de, E> Deserializer<'de> for BorrowedStrDeserializer<'de, E>
where
    E: Error,
{
    type Error = E;    type Raw = crate::de::NoRaw<Self::Error>;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: crate::de::Accept<'de, Self::Raw>,
    { let visitor = crate::de::Host(visitor);
        visitor.visit_borrowed_str(self.value)
    }

    serde_core::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

#[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
impl<'a, E> IdentifierDeserializer<'a, E> for &'a str
where
    E: Error,
{
    type Deserializer = StrDeserializer<'a, E>;

    fn from(self) -> Self::Deserializer {
        StrDeserializer {
            value: self,
            marker: PhantomData,
        }
    }
}

#[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
impl<'de, E> IdentifierDeserializer<'de, E> for Borrowed<&'de str>
where
    E: Error,
{
    type Deserializer = BorrowedStrDeserializer<'de, E>;

    fn from(self) -> Self::Deserializer {
        BorrowedStrDeserializer {
            value: self.0,
            marker: PhantomData,
        }
    }
}

#[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
impl<'a, E> IdentifierDeserializer<'a, E> for &'a [u8]
where
    E: Error,
{
    type Deserializer = BytesDeserializer<'a, E>;

    fn from(self) -> Self::Deserializer {
        BytesDeserializer::new(self)
    }
}

#[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
impl<'de, E> IdentifierDeserializer<'de, E> for Borrowed<&'de [u8]>
where
    E: Error,
{
    type Deserializer = BorrowedBytesDeserializer<'de, E>;

    fn from(self) -> Self::Deserializer {
        BorrowedBytesDeserializer::new(self.0)
    }
}

#[cfg(any(feature = "std", feature = "alloc"))]
pub struct FlatMapDeserializer<'a, 'de: 'a, E>(
    pub &'a mut Vec<Option<(Content<'de>, Content<'de>)>>,
    pub PhantomData<E>,
);

#[cfg(any(feature = "std", feature = "alloc"))]
impl<'a, 'de, E> FlatMapDeserializer<'a, 'de, E>
where
    E: Error,
{
    fn deserialize_other<V>() -> Result<V, E> {
        Err(Error::custom("can only flatten structs and maps"))
    }
}

#[cfg(any(feature = "std", feature = "alloc"))]
macro_rules! forward_to_deserialize_other {
    ($($func:ident ($($arg:ty),*))*) => {
        $(
            fn $func<V>(self, $(_: $arg,)* _visitor: V) -> Result<V::Value, Self::Error>
            where
                V: crate::de::Accept<'de, Self::Raw>,
            {
                Self::deserialize_other()
            }
        )*
    }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
impl<'a, 'de, E> Deserializer<'de> for FlatMapDeserializer<'a, 'de, E>
where
    E: Error,
{
    type Error = E;
    type Raw = Held<'a, 'de, E>;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: crate::de::Accept<'de, Self::Raw>,
    {
        self.deserialize_map(visitor)
    }

    fn deserialize_enum<V>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: crate::de::Accept<'de, Self::Raw>,
    {
        for entry in self.0 {
            if let Some((key, value)) = flat_map_take_entry(entry, variants) {
                return visitor.take_whole(&mut Held::Enum(key, Some(value)), (), crate::de::Whole::Enum);
            }
        }

        Err(Error::custom(format_args!("no variant of enum {name} found in flattened data")))
    }

    fn deserialize_map<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: crate::de::Accept<'de, Self::Raw>,
    {
        visitor.take_whole(&mut Held::FlatMap(self.0.iter(), None), (), crate::de::Whole::Map)
    }

    fn deserialize_struct<V>(
        self,
        _: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: crate::de::Accept<'de, Self::Raw>,
    {
        visitor.take_whole(&mut Held::FlatStruct(self.0.iter_mut(), None, fields), (), crate::de::Whole::Map)
    }

    fn deserialize_newtype_struct<V>(self, _name: &'static str, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: crate::de::Accept<'de, Self::Raw>,
    {
        visitor.take_over(&mut Held::Flat(Some(self.0)), crate::de::Over::Newtype)
    }

    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: crate::de::Accept<'de, Self::Raw>,
    {
        match crate::de::Host(visitor).__private_visit_untagged_option(self) {
            Ok(value) => Ok(value),
            Err(()) => Self::deserialize_other(),
        }
    }

    fn deserialize_unit<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: crate::de::Accept<'de, Self::Raw>,
    {
        visitor.take(crate::de::Take::Unit)
    }

    fn deserialize_unit_struct<V>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: crate::de::Accept<'de, Self::Raw>,
    {
        visitor.take(crate::de::Take::Unit)
    }

    fn deserialize_ignored_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: crate::de::Accept<'de, Self::Raw>,
    {
        visitor.take(crate::de::Take::Unit)
    }

    forward_to_deserialize_other! {
        deserialize_bool()
        deserialize_i8()
        deserialize_i16()
        deserialize_i32()
        deserialize_i64()
        deserialize_u8()
        deserialize_u16()
        deserialize_u32()
        deserialize_u64()
        deserialize_f32()
        deserialize_f64()
        deserialize_char()
        deserialize_str()
        deserialize_string()
        deserialize_bytes()
        deserialize_byte_buf()
        deserialize_seq()
        deserialize_tuple(usize)
        deserialize_tuple_struct(&'static str, usize)
        deserialize_identifier()
    }
}

/// Claims one key-value pair from a FlatMapDeserializer's field buffer if the
/// field name matches any of the recognized ones.
#[cfg(any(feature = "std", feature = "alloc"))]
fn flat_map_take_entry<'de>(
    entry: &mut Option<(Content<'de>, Content<'de>)>,
    recognized: &[&str],
) -> Option<(Content<'de>, Content<'de>)> {
    // Entries in the FlatMapDeserializer buffer are nulled out as they get
    // claimed for deserialization. We only use an entry if it is still present
    // and if the field is one recognized by the current data structure.
    let is_recognized = match entry {
        None => false,
        Some((k, _v)) => content_as_str(k).is_some_and(|name| recognized.contains(&name)),
    };

    if is_recognized {
        entry.take()
    } else {
        None
    }
}

pub struct AdjacentlyTaggedEnumVariantSeed<F> {
    pub enum_name: &'static str,
    pub variants: &'static [&'static str],
    pub fields_enum: PhantomData<F>,
}

pub struct AdjacentlyTaggedEnumVariantVisitor<F> {
    enum_name: &'static str,
    fields_enum: PhantomData<F>,
}

#[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
impl<'de, F> Visitor<'de> for AdjacentlyTaggedEnumVariantVisitor<F>
where
    F: Deserialize<'de>,
{
    type Value = F;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "variant of enum {}", self.enum_name)
    }

    fn visit_enum<A>(self, data: A) -> Result<Self::Value, A::Error>
    where
        A: EnumAccess<'de>,
    {
        let (variant, variant_access) = tri!(data.variant());
        tri!(variant_access.unit_variant());
        Ok(variant)
    }
}

#[cfg_attr(not(no_diagnostic_namespace), diagnostic::do_not_recommend)]
impl<'de, F> DeserializeSeed<'de> for AdjacentlyTaggedEnumVariantSeed<F>
where
    F: Deserialize<'de>,
{
    type Value = F;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_enum(
            self.enum_name,
            self.variants,
            AdjacentlyTaggedEnumVariantVisitor {
                enum_name: self.enum_name,
                fields_enum: PhantomData,
            },
        )
    }
}
