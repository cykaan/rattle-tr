//! A general purpose library of common HTTP types
//!
//! This crate is a general purpose library for common types found when working
//! with the HTTP protocol. You'll find [`Request`] and [`Response`] types for
//! working as either a client or a server as well as all of their components.
//! Notably you'll find `Uri` for what a [`Request`] is requesting, a [`Method`]
//! for how it's being requested, a [`StatusCode`] for what sort of response came
//! back, a [`Version`] for how this was communicated, and
//! [`HeaderName`]/[`HeaderValue`] definitions to get grouped in a [`HeaderMap`] to
//! work with request/response headers.
//!
//! You will notably *not* find an implementation of sending requests or
//! spinning up a server in this crate. It's intended that this crate is the
//! "standard library" for HTTP clients and servers without dictating any
//! particular implementation.
//!
//! ## Requests and Responses
//!
//! Perhaps the main two types in this crate are the [`Request`] and [`Response`]
//! types. A [`Request`] could either be constructed to get sent off as a client
//! or it can also be received to generate a [`Response`] for a server. Similarly
//! as a client a [`Response`] is what you get after sending a [`Request`], whereas
//! on a server you'll be manufacturing a [`Response`] to send back to the client.
//!
//! Each type has a number of accessors for the component fields. For as a
//! server you might want to inspect a requests URI to dispatch it:
//!
//! ```
//! use http::{Request, Response};
//!
//! fn response(req: Request<()>) -> http::Result<Response<()>> {
//!     match req.uri().path() {
//!         "/" => index(req),
//!         "/foo" => foo(req),
//!         "/bar" => bar(req),
//!         _ => not_found(req),
//!     }
//! }
//! # fn index(_req: Request<()>) -> http::Result<Response<()>> { panic!() }
//! # fn foo(_req: Request<()>) -> http::Result<Response<()>> { panic!() }
//! # fn bar(_req: Request<()>) -> http::Result<Response<()>> { panic!() }
//! # fn not_found(_req: Request<()>) -> http::Result<Response<()>> { panic!() }
//! ```
//!
//! On a [`Request`] you'll also find accessors like [`method`][Request::method] to return a
//! [`Method`] and [`headers`][Request::method] to inspect the various headers. A [`Response`]
//! has similar methods for headers, the status code, etc.
//!
//! In addition to getters, request/response types also have mutable accessors
//! to edit the request/response:
//!
//! ```
//! use http::{HeaderValue, Response, StatusCode};
//! use http::header::CONTENT_TYPE;
//!
//! fn add_server_headers<T>(response: &mut Response<T>) {
//!     response.headers_mut()
//!         .insert(CONTENT_TYPE, HeaderValue::from_static("text/html"));
//!     *response.status_mut() = StatusCode::OK;
//! }
//! ```
//!
//! And finally, one of the most important aspects of requests/responses, the
//! body! The [`Request`] and [`Response`] types in this crate are *generic* in
//! what their body is. This allows downstream libraries to use different
//! representations such as `Request<Vec<u8>>`, `Response<impl Read>`,
//! `Request<impl Stream<Item = Vec<u8>, Error = _>>`, or even
//! `Response<MyCustomType>` where the custom type was deserialized from JSON.
//!
//! The body representation is intentionally flexible to give downstream
//! libraries maximal flexibility in implementing the body as appropriate.
//!
//! ## HTTP Headers
//!
//! Another major piece of functionality in this library is HTTP header
//! interpretation and generation. The `HeaderName` type serves as a way to
//! define header *names*, or what's to the left of the colon. A `HeaderValue`
//! conversely is the header *value*, or what's to the right of a colon.
//!
//! For example, if you have an HTTP request that looks like:
//!
//! ```http
//! GET /foo HTTP/1.1
//! Accept: text/html
//! ```
//!
//! Then `"Accept"` is a [`HeaderName`] while `"text/html"` is a [`HeaderValue`].
//! Each of these is a dedicated type to allow for a number of interesting
//! optimizations and to also encode the static guarantees of each type. For
//! example a [`HeaderName`] is always a valid `&str`, but a [`HeaderValue`] may
//! not be valid UTF-8.
//!
//! The most common header names are already defined for you as constant values
//! in the [`header`] module of this crate. For example:
//!
//! ```
//! use http::header::{self, HeaderName};
//!
//! let name: HeaderName = header::ACCEPT;
//! assert_eq!(name.as_str(), "accept");
//! ```
//!
//! You can, however, also parse header names from strings:
//!
//! ```
//! use http::header::{self, HeaderName};
//!
//! let name = "Accept".parse::<HeaderName>().unwrap();
//! assert_eq!(name, header::ACCEPT);
//! ```
//!
//! Header values can be created from string literals through the [`from_static`][header::HeaderValue::from_static]
//! function:
//!
//! ```
//! use http::HeaderValue;
//!
//! let value = HeaderValue::from_static("text/html");
//! assert_eq!(value.as_bytes(), b"text/html");
//! ```
//!
//! And header values can also be parsed like names:
//!
//! ```
//! use http::HeaderValue;
//!
//! let value = "text/html";
//! let value = value.parse::<HeaderValue>().unwrap();
//! ```
//!
//! Most HTTP requests and responses tend to come with more than one header, so
//! it's not too useful to just work with names and values only! This crate also
//! provides a [`HeaderMap`] type which is a specialized hash map for keys as
//! [`HeaderName`] and generic values. This type, like header names, is optimized
//! for common usage but should continue to scale with your needs over time.
//!
//! # URIs
//!
//! Each HTTP [`Request`] has an associated URI with it. This may just be a path
//! like `/index.html` but it could also be an absolute URL such as
//! `https://www.rust-lang.org/index.html`. A [`URI`][uri::Uri] has a number of accessors to
//! interpret it:
//!
//! ```
//! use http::Uri;
//! use http::uri::Scheme;
//!
//! let uri = "https://www.rust-lang.org/index.html".parse::<Uri>().unwrap();
//!
//! assert_eq!(uri.scheme(), Some(&Scheme::HTTPS));
//! assert_eq!(uri.host(), Some("www.rust-lang.org"));
//! assert_eq!(uri.path(), "/index.html");
//! assert_eq!(uri.query(), None);
//! ```

#![cfg_attr(not(feature = "rattle"), deny(warnings, missing_docs, missing_debug_implementations))]

//#![cfg_attr(not(feature = "std"), no_std)]
#[cfg(not(feature = "std"))]
compile_error!("`std` feature currently required, support for `no_std` may be added later");

#[cfg(not(feature = "rattle"))]
#[cfg(test)]
#[macro_use]
extern crate doc_comment;

#[cfg(not(feature = "rattle"))]
#[cfg(test)]
doctest!("../README.md");

#[macro_use]
mod convert;

pub mod header;
pub mod method;
pub mod request;
pub mod response;
pub mod status;
pub mod uri;
pub mod version;

mod byte_str;
mod error;
mod extensions;

pub use crate::error::{Error, Result};
pub use crate::extensions::Extensions;
#[doc(no_inline)]
pub use crate::header::{HeaderMap, HeaderName, HeaderValue};
pub use crate::method::Method;
pub use crate::request::Request;
pub use crate::response::Response;
pub use crate::status::StatusCode;
pub use crate::uri::Uri;
pub use crate::version::Version;

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn request_satisfies_send_sync() {
        assert_send_sync::<Request<()>>();
    }

    #[test]
    fn response_satisfies_send_sync() {
        assert_send_sync::<Response<()>>();
    }
}

// rust2rattle: denetimsiz UTF-8 dönüşümleri. Rust'ta aynı çağrı; Rattle derlemesinde denetimli
// `from_utf8` (girdi geçerli UTF-8, sonuç aynı; denetimsiz yol Rattle'da elle kanıt istiyor).
#[doc(hidden)]
#[allow(dead_code, unused_unsafe, unsafe_code)]
pub(crate) mod __r2r_utf8 {
    #[cfg(not(feature = "rattle"))]
    #[inline]
    pub(crate) unsafe fn str_(bytes: &[u8]) -> &str {
        unsafe { core::str::from_utf8_unchecked(bytes) }
    }

    #[cfg(feature = "rattle")]
    #[inline]
    pub(crate) fn str_(bytes: &[u8]) -> &str {
        match core::str::from_utf8(bytes) {
            Ok(text) => text,
            Err(_) => unreachable!(),
        }
    }
}

// rust2rattle: `*mut [T]` ve `*const [T]`; Rattle'da boyutsuz tipe gösterici yok, orada gösterici + uzunluk.
#[doc(hidden)]
#[allow(dead_code, missing_docs, missing_debug_implementations)]
pub(crate) mod __r2r_dilim {
    #[cfg(not(feature = "rattle"))]
    pub(crate) type Mut<T> = *mut [T];
    #[cfg(not(feature = "rattle"))]
    pub(crate) type Const<T> = *const [T];

    #[cfg(feature = "rattle")]
    pub(crate) struct Mut<T> {
        first: *mut T,
        count: usize,
    }
    #[cfg(feature = "rattle")]
    pub(crate) struct Const<T> {
        first: *const T,
        count: usize,
    }
    #[cfg(feature = "rattle")]
    impl<T> Clone for Mut<T> {
        fn clone(&self) -> Self {
            *self
        }
    }
    #[cfg(feature = "rattle")]
    impl<T> Copy for Mut<T> {}
    #[cfg(feature = "rattle")]
    impl<T> Clone for Const<T> {
        fn clone(&self) -> Self {
            *self
        }
    }
    #[cfg(feature = "rattle")]
    impl<T> Copy for Const<T> {}
    #[cfg(feature = "rattle")]
    impl<T> ::core::fmt::Debug for Mut<T> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            ::core::fmt::Debug::fmt(&self.first, f)
        }
    }
    #[cfg(feature = "rattle")]
    impl<T> ::core::fmt::Debug for Const<T> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            ::core::fmt::Debug::fmt(&self.first, f)
        }
    }

    #[cfg(not(feature = "rattle"))]
    #[inline]
    pub(crate) fn of_mut<T>(slice: &mut [T]) -> Mut<T> {
        slice
    }
    #[cfg(feature = "rattle")]
    #[inline]
    pub(crate) fn of_mut<T>(slice: &mut [T]) -> Mut<T> {
        let count = slice.len();
        Mut { first: slice.as_mut_ptr(), count }
    }
    #[cfg(not(feature = "rattle"))]
    #[inline]
    pub(crate) fn of<T>(slice: &[T]) -> Const<T> {
        slice
    }
    #[cfg(feature = "rattle")]
    #[inline]
    pub(crate) fn of<T>(slice: &[T]) -> Const<T> {
        Const { first: slice.as_ptr(), count: slice.len() }
    }

    #[inline]
    pub(crate) fn len_mut<T>(slice: Mut<T>) -> usize {
        #[cfg(not(feature = "rattle"))]
        return slice.len();
        #[cfg(feature = "rattle")]
        return slice.count;
    }
    #[inline]
    pub(crate) fn len<T>(slice: Const<T>) -> usize {
        #[cfg(not(feature = "rattle"))]
        return slice.len();
        #[cfg(feature = "rattle")]
        return slice.count;
    }

    /// `&raw mut (*slice)[index]`; dilime ya da öğeye başvuru kurmaz.
    #[inline]
    #[cfg(not(feature = "r2r_kanit"))]
    pub(crate) unsafe fn at_mut<T>(slice: Mut<T>, index: usize) -> *mut T {
        assert!(index < len_mut(slice), "index out of bounds");
        #[cfg(not(feature = "rattle"))]
        let first = slice as *mut T;
        #[cfg(feature = "rattle")]
        let first = slice.first;
        unsafe { first.add(index) }
    }
    #[inline]
    pub(crate) unsafe fn at<T>(slice: Const<T>, index: usize) -> *const T {
        assert!(index < len(slice), "index out of bounds");
        #[cfg(not(feature = "rattle"))]
        let first = slice as *const T;
        #[cfg(feature = "rattle")]
        let first = slice.first;
        unsafe { first.add(index) }
    }
}

// rust2rattle: denetimsiz çağrılar. Rust'ta aynısı; Rattle derlemesinde denetimli karşılığı (elle kanıt gerekmez).
#[doc(hidden)]
#[allow(dead_code, unused_unsafe, unsafe_code)]
pub(crate) mod __r2r_denetim {
    #[cfg(not(feature = "rattle"))]
    mod with {
        #[inline(always)]
        pub(crate) const unsafe fn char_of(code: u32) -> char {
            unsafe { ::core::char::from_u32_unchecked(code) }
        }
        #[inline(always)]
        pub(crate) unsafe fn get<T>(items: &[T], at: usize) -> &T {
            unsafe { items.get_unchecked(at) }
        }
        #[inline(always)]
        pub(crate) unsafe fn get_mut<T>(items: &mut [T], at: usize) -> &mut T {
            unsafe { items.get_unchecked_mut(at) }
        }
        #[inline(always)]
        pub(crate) unsafe fn some<T>(it: Option<T>) -> T {
            unsafe { it.unwrap_unchecked() }
        }
        #[inline(always)]
        pub(crate) const unsafe fn nonzero_u16(it: u16) -> ::core::num::NonZeroU16 {
            unsafe { ::core::num::NonZeroU16::new_unchecked(it) }
        }
        #[inline(always)]
        pub(crate) unsafe fn never() -> ! {
            unsafe { ::core::hint::unreachable_unchecked() }
        }
    }
    #[cfg(feature = "rattle")]
    mod with {
        #[inline(always)]
        pub(crate) const fn char_of(code: u32) -> char {
            match char::from_u32(code) {
                Some(it) => it,
                None => unreachable!(),
            }
        }
        #[inline(always)]
        pub(crate) fn get<T>(items: &[T], at: usize) -> &T {
            &items[at]
        }
        #[inline(always)]
        pub(crate) fn get_mut<T>(items: &mut [T], at: usize) -> &mut T {
            &mut items[at]
        }
        #[inline(always)]
        pub(crate) fn some<T>(it: Option<T>) -> T {
            match it {
                Some(it) => it,
                None => unreachable!(),
            }
        }
        #[inline(always)]
        pub(crate) const fn nonzero_u16(it: u16) -> ::core::num::NonZeroU16 {
            match ::core::num::NonZeroU16::new(it) {
                Some(it) => it,
                None => unreachable!(),
            }
        }
        #[inline(always)]
        pub(crate) fn never() -> ! {
            unreachable!()
        }
    }
    #[allow(unused_imports)]
    pub(crate) use with::{char_of, get, get_mut, never, some, nonzero_u16};
}
