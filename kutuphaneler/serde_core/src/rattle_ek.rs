//! rattle-tr: Rattle derlemesinde kapalı kalan impl'lerin Rattle biçimleri.
//!
//! Rattle'da `Path`, `OsStr`, `CStr` tip değil; yalnız referansları var (`&Path` Rattle'ın `RefPath`'i).
//! `Cow<'_, T>` de Rattle'da `T`'nin biçimine göre ayrı bir tip (`CowStr`, `CowSlice`, `CowPath` …).
//! Asıl serde'deki `Path`, `OsStr`, `CStr` ve genel `Cow<'a, T: ?Sized + ToOwned>` impl'leri bu yüzden
//! kapalı; burada her biri referansa ya da `Cow`'un somut biçimine yazıldı. Çıktıları asıl impl'lerle
//! aynı (dosyanın sonundaki testler Rust'ta karşılaştırır). Yalnız `rattle` özelliğinde derlenir.

use crate::de::{Deserialize, Deserializer, Unexpected, Visitor};
use crate::ser::{Serialize, Serializer};
use core::fmt;

#[cfg(feature = "std")]
use std::borrow::Cow;
#[cfg(feature = "std")]
use std::boxed::Box;
#[cfg(feature = "std")]
use std::ffi::CStr;
#[cfg(all(feature = "std", unix))]
use std::ffi::{OsStr, OsString};
#[cfg(feature = "std")]
use std::path::{Path, PathBuf};
#[cfg(feature = "std")]
use std::string::String;
#[cfg(feature = "std")]
use std::vec::Vec;

// ---------------------------------------------------------------------------------------------
// Yazma

/// Asıl: `impl Serialize for Path`.
#[cfg(feature = "std")]
impl<'a> Serialize for &'a Path {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self.to_str() {
            Some(s) => serializer.serialize_str(s),
            None => Err(<S::Error as crate::ser::Error>::custom(
                "path contains invalid UTF-8 characters",
            )),
        }
    }
}

/// Asıl: `impl Serialize for CStr`.
#[cfg(feature = "std")]
impl<'a> Serialize for &'a CStr {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_bytes(self.to_bytes())
    }
}

/// Asıl: `impl Serialize for OsStr` (Rattle yalnız Linux'ta çalışır; Unix kolu).
#[cfg(all(feature = "std", unix))]
impl<'a> Serialize for &'a OsStr {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use std::os::unix::ffi::OsStrExt;
        let bytes: &[u8] = (*self).as_bytes();
        serializer.serialize_newtype_variant("OsString", 0, "Unix", bytes)
    }
}

/// Asıl: `impl Serialize for OsString` (`OsStr` impl'ine dayanır).
#[cfg(all(feature = "std", unix))]
impl Serialize for OsString {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_os_str().serialize(serializer)
    }
}

/// Asıl: genel `Cow` impl'i, `Cow<str>` biçimi.
#[cfg(feature = "std")]
impl<'a> Serialize for Cow<'a, str> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Cow::Borrowed(s) => serializer.serialize_str(*s),
            Cow::Owned(s) => serializer.serialize_str(s.as_str()),
        }
    }
}

/// Asıl: genel `Cow` impl'i, `Cow<[T]>` biçimi (`[T]` gibi dizi olarak).
#[cfg(feature = "std")]
impl<'a, T> Serialize for Cow<'a, [T]>
where
    T: Serialize + Clone,
{
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Cow::Borrowed(v) => serializer.collect_seq(v.iter()),
            Cow::Owned(v) => serializer.collect_seq(v.iter()),
        }
    }
}

/// Asıl: genel `Cow` impl'i, boyutlu `T` biçimi.
#[cfg(feature = "std")]
impl<'a, T> Serialize for Cow<'a, T>
where
    T: Serialize + Clone,
{
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Cow::Borrowed(v) => (**v).serialize(serializer),
            Cow::Owned(v) => v.serialize(serializer),
        }
    }
}

/// Asıl: genel `Cow` impl'i, `Cow<Path>` biçimi.
#[cfg(feature = "std")]
impl<'a> Serialize for Cow<'a, Path> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Cow::Borrowed(p) => p.serialize(serializer),
            Cow::Owned(p) => p.serialize(serializer),
        }
    }
}

/// Asıl: genel `Cow` impl'i, `Cow<OsStr>` biçimi.
#[cfg(all(feature = "std", unix))]
impl<'a> Serialize for Cow<'a, OsStr> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Cow::Borrowed(o) => o.serialize(serializer),
            Cow::Owned(o) => o.serialize(serializer),
        }
    }
}

/// Asıl: genel `Box<T>` impl'i, `Box<CStr>` biçimi (Rattle'da `BoxCStr`; genel impl metni kapsamaz).
#[cfg(feature = "std")]
impl Serialize for Box<CStr> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_bytes(self.to_bytes())
    }
}

/// Asıl: genel `Box<T>` impl'i, `Box<OsStr>` biçimi (Rattle'da `BoxOsStr`).
#[cfg(all(feature = "std", unix))]
impl Serialize for Box<OsStr> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let text: &OsStr = &**self;
        text.serialize(serializer)
    }
}

// ---------------------------------------------------------------------------------------------
// Okuma

/// Asıl: `PathVisitor` (`&'a Path` okur).
#[cfg(feature = "std")]
struct RattlePathVisitor;

#[cfg(feature = "std")]
impl<'a> Visitor<'a> for RattlePathVisitor {
    type Value = &'a Path;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a borrowed path")
    }

    fn visit_borrowed_str<E>(self, v: &'a str) -> Result<Self::Value, E>
    where
        E: crate::de::Error,
    {
        Ok(Path::new(v))
    }

    fn visit_borrowed_bytes<E>(self, v: &'a [u8]) -> Result<Self::Value, E>
    where
        E: crate::de::Error,
    {
        match core::str::from_utf8(v) {
            Ok(s) => Ok(Path::new(s)),
            Err(_) => Err(<E as crate::de::Error>::invalid_value(Unexpected::Bytes(v), &self)),
        }
    }
}

/// Asıl: `impl Deserialize for &'a Path`.
#[cfg(feature = "std")]
impl<'de: 'a, 'a> Deserialize<'de> for &'a Path {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_str(RattlePathVisitor)
    }
}

/// Asıl: genel `Cow` impl'i (`T::Owned` okunur, `Cow::Owned` döner), `Cow<str>` biçimi.
#[cfg(feature = "std")]
impl<'de, 'a> Deserialize<'de> for Cow<'a, str> {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        String::deserialize(deserializer).map(Cow::Owned)
    }
}

/// Asıl: genel `Cow` impl'i, `Cow<[T]>` biçimi.
#[cfg(feature = "std")]
impl<'de, 'a, T> Deserialize<'de> for Cow<'a, [T]>
where
    T: Deserialize<'de> + Clone,
{
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Vec::<T>::deserialize(deserializer).map(Cow::Owned)
    }
}

/// Asıl: genel `Cow` impl'i, boyutlu `T` biçimi.
#[cfg(feature = "std")]
impl<'de, 'a, T> Deserialize<'de> for Cow<'a, T>
where
    T: Deserialize<'de> + Clone,
{
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        T::deserialize(deserializer).map(Cow::Owned)
    }
}

/// Asıl: genel `Cow` impl'i, `Cow<Path>` biçimi.
#[cfg(feature = "std")]
impl<'de, 'a> Deserialize<'de> for Cow<'a, Path> {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        PathBuf::deserialize(deserializer).map(Cow::Owned)
    }
}

/// Asıl: genel `Cow` impl'i, `Cow<OsStr>` biçimi.
#[cfg(all(feature = "std", unix))]
impl<'de, 'a> Deserialize<'de> for Cow<'a, OsStr> {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        OsString::deserialize(deserializer).map(Cow::Owned)
    }
}
