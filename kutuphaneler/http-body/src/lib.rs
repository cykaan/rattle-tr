#![deny(
    missing_debug_implementations,
    missing_docs,
    unreachable_pub,
    clippy::missing_safety_doc,
    clippy::undocumented_unsafe_blocks
)]
#![cfg_attr(all(test, not(feature = "rattle")), deny(warnings))]

//! Asynchronous HTTP request or response body.
//!
//! See [`Body`] for more details.
//!
//! [`Body`]: trait.Body.html
// rust2rattle: kilitli küreseller için std (Rattle derlemesi; crate'in kendi `std` adıyla çakışmasın diye ayrı ad).
#[cfg(feature = "rattle")]
extern crate std as __r2r_std;

mod frame;
mod size_hint;

pub use self::frame::Frame;
pub use self::size_hint::SizeHint;

use bytes::{Buf, Bytes};
use std::convert::Infallible;
use std::ops;
use std::pin::Pin;
use std::task::{Context, Poll};

/// Trait representing a streaming body of a Request or Response.
///
/// Individual frames are streamed via the `poll_frame` function, which asynchronously yields
/// instances of [`Frame<Data>`].
///
/// Frames can contain a data buffer of type `Self::Data`. Frames can also contain an optional
/// set of trailers used to finalize the request/response exchange. This is mostly used when using
/// the HTTP/2.0 protocol.
///
/// The `size_hint` function provides insight into the total number of bytes that will be streamed.
pub trait Body {
    /// Values yielded by the `Body`.
    type Data: Buf;

    /// The error type this `Body` might generate.
    type Error;

    #[allow(clippy::type_complexity)]
    /// Attempt to pull out the next frame of this stream.
    ///
    /// # Return value
    ///
    /// This function returns:
    ///
    /// - `Poll::Pending` if the next frame is not ready yet.
    /// - `Poll::Ready(Some(Ok(frame)))` when the next frame is available.
    /// - `Poll::Ready(Some(Err(error)))` when an error has been reached.
    /// - `Poll::Ready(None)` means that all of the frames in this stream have been returned, and
    ///   that the end of the stream has been reached.
    ///
    /// If `Poll::Ready(Some(Err(error)))` is returned, this body should be discarded.
    ///
    /// Once the end of the stream is reached, implementations should continue to return
    /// `Poll::Ready(None)`.
    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>>;

    /// A hint that may return `true` when the end of stream has been reached.
    ///
    /// An end of stream means that `poll_frame` will return `None`.
    ///
    /// A return value of `false` **does not** guarantee that a value will be
    /// returned from `poll_frame`. Combinators or other implementations may
    /// not be able to know the end of stream has been reached for this hint.
    ///
    /// Returning `true` allows consumers of this body to optimize, such as not
    /// calling `poll_frame` again.
    fn is_end_stream(&self) -> bool {
        false
    }

    /// A hint that returns the bounds on the remaining length of the stream.
    ///
    /// When the **exact** remaining length of the stream is known, the upper bound will be set and
    /// will equal the lower bound.
    fn size_hint(&self) -> SizeHint {
        SizeHint::default()
    }
}

impl<T: Body + Unpin + ?Sized> Body for &mut T {
    type Data = T::Data;
    type Error = T::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        Pin::new(&mut **self).poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        Pin::new(&**self).is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        Pin::new(&**self).size_hint()
    }
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))] // rattle-tr: göstericiye genel impl Rattle'da tek tek yazılır (rust2rattle)
impl<P> Body for Pin<P>
where
    P: Unpin + ops::DerefMut,
    P::Target: Body,
{
    type Data = <<P as ops::Deref>::Target as Body>::Data;
    type Error = <<P as ops::Deref>::Target as Body>::Error;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        crate::__r2r_pin::get_unpin(self).as_mut().poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        self.as_ref().is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.as_ref().size_hint()
    }
}

#[cfg(all(feature = "rattle", not(r2r_rustc)))]

impl<'r2r, R2rT: ?Sized + Body> Body for ::core::pin::Pin<&'r2r mut R2rT> {
    type Data = <R2rT as Body>::Data;
    type Error = <R2rT as Body>::Error;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        crate::__r2r_pin::get_unpin(self).as_mut().poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        (**self).is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        (**self).size_hint()
    }
}

#[cfg(all(feature = "rattle", not(r2r_rustc)))]

impl<R2rT: ?Sized + Body> Body for ::core::pin::Pin<::__r2r_std::boxed::Box<R2rT>> {
    type Data = <R2rT as Body>::Data;
    type Error = <R2rT as Body>::Error;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        crate::__r2r_pin::get_unpin(self).as_mut().poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        (**self).is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        (**self).size_hint()
    }
}


impl<T: Body + Unpin + ?Sized> Body for Box<T> {
    type Data = T::Data;
    type Error = T::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        Pin::new(&mut **self).poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        self.as_ref().is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.as_ref().size_hint()
    }
}

#[cfg(not(feature = "r2r_kanit"))]
impl<B: Body> Body for http::Request<B> {
    type Data = B::Data;
    type Error = B::Error;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        // SAFETY:
        // A pin projection.
        unsafe {
            crate::__r2r_pin::map_mut(self, http::Request::body_mut)
                .poll_frame(cx)
        }
    }

    fn is_end_stream(&self) -> bool {
        self.body().is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.body().size_hint()
    }
}

#[cfg(feature = "r2r_kanit")]
impl<B: Body + Unpin> Body for http::Request<B> {
    type Data = B::Data;
    type Error = B::Error;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        // SAFETY:
        // A pin projection.
        unsafe {
            ::core::pin::Pin::new(http::Request::body_mut(crate::__r2r_pin::get_unpin(self)))
                .poll_frame(cx)
        }
    }

    fn is_end_stream(&self) -> bool {
        self.body().is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.body().size_hint()
    }
}

#[cfg(not(feature = "r2r_kanit"))]
impl<B: Body> Body for http::Response<B> {
    type Data = B::Data;
    type Error = B::Error;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        // SAFETY:
        // A pin projection.
        unsafe {
            crate::__r2r_pin::map_mut(self, http::Response::body_mut)
                .poll_frame(cx)
        }
    }

    fn is_end_stream(&self) -> bool {
        self.body().is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.body().size_hint()
    }
}

#[cfg(feature = "r2r_kanit")]
impl<B: Body + Unpin> Body for http::Response<B> {
    type Data = B::Data;
    type Error = B::Error;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        // SAFETY:
        // A pin projection.
        unsafe {
            ::core::pin::Pin::new(http::Response::body_mut(crate::__r2r_pin::get_unpin(self)))
                .poll_frame(cx)
        }
    }

    fn is_end_stream(&self) -> bool {
        self.body().is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.body().size_hint()
    }
}

impl Body for String {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        if !self.is_empty() {
            let s = std::mem::take(&mut *self);
            Poll::Ready(Some(Ok(Frame::data(s.into_bytes().into()))))
        } else {
            Poll::Ready(None)
        }
    }

    fn is_end_stream(&self) -> bool {
        self.is_empty()
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::with_exact(self.len() as u64)
    }
}

#[cfg(test)]
fn _assert_bounds() {
    fn can_be_trait_object(_: &dyn Body<Data = std::io::Cursor<Vec<u8>>, Error = std::io::Error>) {}
}

// rust2rattle: `Pin`'in denetimsiz yöntemleri; Rattle'da `Pin<&mut T>` dilin `&pin mut T`'si, bunlar yok.
#[doc(hidden)]
#[allow(dead_code, missing_docs, clippy::missing_safety_doc)]
pub(crate) mod __r2r_pin {
    use ::core::pin::Pin;

    /// `Pin::new_unchecked`.
    pub(crate) trait Make: Sized {
        type Pinned;
        unsafe fn make(self) -> Self::Pinned;
    }

    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    mod with {
        use super::{Make, Pin};
        #[inline(always)]
        pub(crate) unsafe fn get_mut<T: ?Sized>(pinned: Pin<&mut T>) -> &mut T {
            unsafe { pinned.get_unchecked_mut() }
        }
        #[inline(always)]
        pub(crate) fn get_unpin<T: ?Sized + Unpin>(pinned: Pin<&mut T>) -> &mut T {
            pinned.get_mut()
        }
        #[inline(always)]
        pub(crate) fn get_ref<T: ?Sized>(pinned: Pin<&T>) -> &T {
            pinned.get_ref()
        }
        #[inline(always)]
        pub(crate) unsafe fn map_mut<'a, T: ?Sized, U: ?Sized, F: FnOnce(&mut T) -> &mut U>(pinned: Pin<&'a mut T>, part: F) -> Pin<&'a mut U> {
            unsafe { pinned.map_unchecked_mut(part) }
        }
        #[inline(always)]
        pub(crate) unsafe fn map<'a, T: ?Sized, U: ?Sized, F: FnOnce(&T) -> &U>(pinned: Pin<&'a T>, part: F) -> Pin<&'a U> {
            unsafe { pinned.map_unchecked(part) }
        }
        impl<P: ::core::ops::Deref> Make for P {
            type Pinned = Pin<P>;
            #[inline(always)]
            unsafe fn make(self) -> Pin<P> {
                unsafe { Pin::new_unchecked(self) }
            }
        }
    }

    // `&pin mut T` ile `&mut T` aynı baytlar.
    // Kanıtlı hedef: dilin kendi yolu.
    #[cfg(all(feature = "rattle", feature = "r2r_kanit", not(r2r_rustc)))]
    mod with {
        use super::Pin;
        #[inline(always)]
        pub(crate) fn get_unpin<'a, T: Unpin>(mut pinned: Pin<&'a mut T>) -> &'a mut T {
            &mut *pinned
        }
        #[inline(always)]
        pub(crate) fn get_ref<'a, T>(pinned: Pin<&'a T>) -> &'a T {
            &*pinned
        }
    }

    #[cfg(all(feature = "rattle", not(feature = "r2r_kanit"), not(r2r_rustc)))]
    mod with {
        use super::{Make, Pin};
        #[inline(always)]
        pub(crate) unsafe fn get_mut<'a, T>(pinned: Pin<&'a mut T>) -> &'a mut T {
            unsafe { ::core::mem::transmute::<Pin<&'a mut T>, &'a mut T>(pinned) }
        }
        #[inline(always)]
        pub(crate) fn get_unpin<'a, T: Unpin>(pinned: Pin<&'a mut T>) -> &'a mut T {
            unsafe { ::core::mem::transmute::<Pin<&'a mut T>, &'a mut T>(pinned) }
        }
        #[inline(always)]
        pub(crate) fn get_ref<'a, T>(pinned: Pin<&'a T>) -> &'a T {
            unsafe { ::core::mem::transmute::<Pin<&'a T>, &'a T>(pinned) }
        }
        #[inline(always)]
        pub(crate) unsafe fn map_mut<'a, T, U, F: FnOnce(&mut T) -> &mut U>(pinned: Pin<&'a mut T>, part: F) -> Pin<&'a mut U> {
            unsafe { Make::make(part(get_mut(pinned))) }
        }
        #[inline(always)]
        pub(crate) unsafe fn map<'a, T, U, F: FnOnce(&T) -> &U>(pinned: Pin<&'a T>, part: F) -> Pin<&'a U> {
            unsafe { Make::make(part(get_ref(pinned))) }
        }
        impl<'a, T> Make for &'a mut T {
            type Pinned = Pin<&'a mut T>;
            #[inline(always)]
            unsafe fn make(self) -> Pin<&'a mut T> {
                unsafe { ::core::mem::transmute::<&'a mut T, Pin<&'a mut T>>(self) }
            }
        }
        impl<'a, T> Make for &'a T {
            type Pinned = Pin<&'a T>;
            #[inline(always)]
            unsafe fn make(self) -> Pin<&'a T> {
                unsafe { ::core::mem::transmute::<&'a T, Pin<&'a T>>(self) }
            }
        }
    }
    #[allow(unused_imports)]
    #[cfg(not(feature = "r2r_kanit"))]
    pub(crate) use with::{get_mut, map, map_mut};
    #[allow(unused_imports)]
    pub(crate) use with::{get_ref, get_unpin};
}
