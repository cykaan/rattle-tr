//! Untagged serialization/deserialization support for `Option<Either<L, R>>`.
//!
//! `Either` uses default, externally-tagged representation.
//! However, sometimes it is useful to support several alternative types.
//! For example, we may have a field which is generally a `HashMap<String, i32>`
//! but in typical cases `Vec<String>` would suffice, too.
//!
//! ```rust
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use either::Either;
//! use std::collections::HashMap;
//!
//! #[derive(serde::Serialize, serde::Deserialize, Debug)]
//! #[serde(transparent)]
//! struct IntOrString {
//!     #[serde(with = "either::serde_untagged_optional")]
//!     inner: Option<Either<Vec<String>, HashMap<String, i32>>>
//! };
//!
//! // serialization
//! let data = IntOrString {
//!     inner: Some(Either::Left(vec!["Hello".to_string()]))
//! };
//! // notice: no tags are emitted.
//! assert_eq!(serde_json::to_string(&data)?, r#"["Hello"]"#);
//!
//! // deserialization
//! let data: IntOrString = serde_json::from_str(
//!     r#"{"a": 0, "b": 14}"#
//! )?;
//! println!("found {:?}", data);
//! # Ok(())
//! # }
//! ```

use serde::{Deserialize, Deserializer, Serialize, Serializer};

enum Either<L, R> {
    Left(L),
    Right(R),
}

// rust2rattle: serde türetmesi açıldı (Rattle'da proc makro yok).
#[doc(hidden)]
#[allow(non_upper_case_globals, unused_attributes, unused_qualifications,
clippy :: absolute_paths,)]
const _: () =
    {
        #[allow(unused_extern_crates, clippy :: useless_attribute)]
        use ::serde as _serde;
        #[automatically_derived]
        impl<L, R> _serde::Serialize for Either<L, R> where
            L: _serde::Serialize, R: _serde::Serialize {
            fn serialize<__S>(&self, __serializer: __S)
                -> _serde::__private228::Result<__S::Ok, __S::Error> where
                __S: _serde::Serializer {
                match *self {
                    Either::Left(ref __field0) =>
                        _serde::Serialize::serialize(__field0, __serializer),
                    Either::Right(ref __field0) =>
                        _serde::Serialize::serialize(__field0, __serializer),
                }
            }
        }
    };

#[doc(hidden)]
#[allow(non_upper_case_globals, unused_attributes, unused_qualifications,
clippy :: absolute_paths,)]
const _: () =
    {
        #[allow(unused_extern_crates, clippy :: useless_attribute)]
        use ::serde as _serde;
        #[automatically_derived]
        impl<'de, L, R> _serde::Deserialize<'de> for Either<L, R> where
            L: _serde::Deserialize<'de>, R: _serde::Deserialize<'de> {
            fn deserialize<__D>(__deserializer: __D)
                -> _serde::__private228::Result<Self, __D::Error> where
                __D: _serde::Deserializer<'de> {
                let __content =
                    _serde::de::DeserializeSeed::deserialize(_serde::__private228::de::ContentVisitor::new(),
                            __deserializer)?;
                let __deserializer =
                    _serde::__private228::de::ContentRefDeserializer::<__D::Error>::new(&__content);
                if let _serde::__private228::Ok(__ok) =
                        _serde::__private228::Result::map(<L as
                                    _serde::Deserialize>::deserialize(__deserializer),
                            Either::Left) {
                    return _serde::__private228::Ok(__ok);
                }
                if let _serde::__private228::Ok(__ok) =
                        _serde::__private228::Result::map(<R as
                                    _serde::Deserialize>::deserialize(__deserializer),
                            Either::Right) {
                    return _serde::__private228::Ok(__ok);
                }
                _serde::__private228::Err(_serde::de::Error::custom("data did not match any variant of untagged enum Either"))
            }
        }
    };

pub fn serialize<L, R, S>(
    this: &Option<super::Either<L, R>>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    L: Serialize,
    R: Serialize,
{
    let untagged = match this {
        Some(super::Either::Left(left)) => Some(Either::Left(left)),
        Some(super::Either::Right(right)) => Some(Either::Right(right)),
        None => None,
    };
    untagged.serialize(serializer)
}

pub fn deserialize<'de, L, R, D>(deserializer: D) -> Result<Option<super::Either<L, R>>, D::Error>
where
    D: Deserializer<'de>,
    L: Deserialize<'de>,
    R: Deserialize<'de>,
{
    match Option::deserialize(deserializer) {
        Ok(Some(Either::Left(left))) => Ok(Some(super::Either::Left(left))),
        Ok(Some(Either::Right(right))) => Ok(Some(super::Either::Right(right))),
        Ok(None) => Ok(None),
        Err(error) => Err(error),
    }
}
