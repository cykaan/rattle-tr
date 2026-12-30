#![deny(missing_debug_implementations, missing_docs, unreachable_pub)]
#![cfg_attr(all(test, not(feature = "rattle")), deny(warnings))]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! Utilities for [`http_body::Body`].
//!
//! [`BodyExt`] adds extensions to the common trait.
//!
//! [`Empty`] and [`Full`] provide simple implementations.

// rust2rattle: `final` Rust'ta ayrışmaz; yalnız Rattle'da açılır.
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
macro_rules! __r2r_final {
    ($(#[$a:meta])* fn $($t:tt)*) => { $(#[$a])* final fn $($t)* };
}

mod collected;
pub mod combinators;
mod either;
mod empty;
mod full;
mod limited;
mod stream;

#[cfg(feature = "channel")]
pub mod channel;

mod util;

use self::combinators::{BoxBody, MapErr, MapFrame, UnsyncBoxBody};

pub use self::collected::Collected;
pub use self::either::Either;
pub use self::empty::Empty;
pub use self::full::Full;
pub use self::limited::{LengthLimitError, Limited};
pub use self::stream::{BodyDataStream, BodyStream, StreamBody};

#[cfg(feature = "channel")]
pub use self::channel::Channel;

/// An extension trait for [`http_body::Body`] adding various combinators and adapters
pub trait BodyExt: http_body::Body {
    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    /// Returns a future that resolves to the next [`Frame`], if any.
    ///
    /// [`Frame`]: combinators::Frame
    fn frame(&mut self) -> combinators::Frame<'_, Self>
    where
        Self: Unpin,
    {
        combinators::Frame(self)
    }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    /// Returns a future that resolves to the next [`Frame`], if any.
    ///
    /// [`Frame`]: combinators::Frame
    fn frame(&mut self) -> combinators::Frame<'_, Self>
    where
        Self: Unpin,
    {
        combinators::Frame(self)
    }
    }

    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    /// Maps this body's frame to a different kind.
    fn map_frame<F, B>(self, f: F) -> MapFrame<Self, F>
    where
        Self: Sized,
        F: FnMut(http_body::Frame<Self::Data>) -> http_body::Frame<B>,
        B: bytes::Buf,
    {
        MapFrame::new(self, f)
    }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    /// Maps this body's frame to a different kind.
    fn map_frame<F, B>(self, f: F) -> MapFrame<Self, F>
    where
        Self: Sized,
        F: FnMut(http_body::Frame<Self::Data>) -> http_body::Frame<B>,
        B: bytes::Buf,
    {
        MapFrame::new(self, f)
    }
    }

    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    /// A body that calls a function with a reference to each frame before yielding it.
    fn inspect_frame<F>(self, f: F) -> combinators::InspectFrame<Self, F>
    where
        Self: Sized,
        F: FnMut(&http_body::Frame<Self::Data>),
    {
        combinators::InspectFrame::new(self, f)
    }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    /// A body that calls a function with a reference to each frame before yielding it.
    fn inspect_frame<F>(self, f: F) -> combinators::InspectFrame<Self, F>
    where
        Self: Sized,
        F: FnMut(&http_body::Frame<Self::Data>),
    {
        combinators::InspectFrame::new(self, f)
    }
    }

    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    /// Maps this body's error value to a different value.
    fn map_err<F, E>(self, f: F) -> MapErr<Self, F>
    where
        Self: Sized,
        F: FnMut(Self::Error) -> E,
    {
        MapErr::new(self, f)
    }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    /// Maps this body's error value to a different value.
    fn map_err<F, E>(self, f: F) -> MapErr<Self, F>
    where
        Self: Sized,
        F: FnMut(Self::Error) -> E,
    {
        MapErr::new(self, f)
    }
    }

    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    /// A body that calls a function with a reference to an error before yielding it.
    fn inspect_err<F>(self, f: F) -> combinators::InspectErr<Self, F>
    where
        Self: Sized,
        F: FnMut(&Self::Error),
    {
        combinators::InspectErr::new(self, f)
    }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    /// A body that calls a function with a reference to an error before yielding it.
    fn inspect_err<F>(self, f: F) -> combinators::InspectErr<Self, F>
    where
        Self: Sized,
        F: FnMut(&Self::Error),
    {
        combinators::InspectErr::new(self, f)
    }
    }

    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    /// Turn this body into a boxed trait object.
    fn boxed(self) -> BoxBody<Self::Data, Self::Error>
    where
        Self: Sized + Send + Sync + 'static,
    {
        BoxBody::new(self)
    }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    /// Turn this body into a boxed trait object.
    fn boxed(self) -> BoxBody<Self::Data, Self::Error>
    where
        Self: Sized + Send + Sync + 'static,
    {
        BoxBody::new(self)
    }
    }

    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    /// Turn this body into a boxed trait object that is !Sync.
    fn boxed_unsync(self) -> UnsyncBoxBody<Self::Data, Self::Error>
    where
        Self: Sized + Send + 'static,
    {
        UnsyncBoxBody::new(self)
    }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    /// Turn this body into a boxed trait object that is !Sync.
    fn boxed_unsync(self) -> UnsyncBoxBody<Self::Data, Self::Error>
    where
        Self: Sized + Send + 'static,
    {
        UnsyncBoxBody::new(self)
    }
    }

    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    /// Turn this body into [`Collected`] body which will collect all the DATA frames
    /// and trailers.
    fn collect(self) -> combinators::Collect<Self>
    where
        Self: Sized,
    {
        combinators::Collect {
            body: self,
            collected: Some(crate::Collected::default()),
        }
    }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    /// Turn this body into [`Collected`] body which will collect all the DATA frames
    /// and trailers.
    fn collect(self) -> combinators::Collect<Self>
    where
        Self: Sized,
    {
        combinators::Collect {
            body: self,
            collected: Some(crate::Collected::default()),
        }
    }
    }

    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    /// Add trailers to the body.
    ///
    /// The trailers will be sent when all previous frames have been sent and the `trailers` future
    /// resolves.
    ///
    /// # Example
    ///
    /// ```
    /// use http::HeaderMap;
    /// use http_body_util::{Full, BodyExt};
    /// use bytes::Bytes;
    ///
    /// # #[tokio::main]
    /// async fn main() {
    /// let (tx, rx) = tokio::sync::oneshot::channel::<HeaderMap>();
    ///
    /// let body = Full::<Bytes>::from("Hello, World!")
    ///     // add trailers via a future
    ///     .with_trailers(async move {
    ///         match rx.await {
    ///             Ok(trailers) => Some(Ok(trailers)),
    ///             Err(_err) => None,
    ///         }
    ///     });
    ///
    /// // compute the trailers in the background
    /// tokio::spawn(async move {
    ///     let _ = tx.send(compute_trailers().await);
    /// });
    ///
    /// async fn compute_trailers() -> HeaderMap {
    ///     // ...
    ///     # unimplemented!()
    /// }
    /// # }
    /// ```
    fn with_trailers<F>(self, trailers: F) -> combinators::WithTrailers<Self, F>
    where
        Self: Sized,
        F: std::future::Future<Output = Option<Result<http::HeaderMap, Self::Error>>>,
    {
        combinators::WithTrailers::new(self, trailers)
    }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    /// Add trailers to the body.
    ///
    /// The trailers will be sent when all previous frames have been sent and the `trailers` future
    /// resolves.
    ///
    /// # Example
    ///
    /// ```
    /// use http::HeaderMap;
    /// use http_body_util::{Full, BodyExt};
    /// use bytes::Bytes;
    ///
    /// # #[tokio::main]
    /// async fn main() {
    /// let (tx, rx) = tokio::sync::oneshot::channel::<HeaderMap>();
    ///
    /// let body = Full::<Bytes>::from("Hello, World!")
    ///     // add trailers via a future
    ///     .with_trailers(async move {
    ///         match rx.await {
    ///             Ok(trailers) => Some(Ok(trailers)),
    ///             Err(_err) => None,
    ///         }
    ///     });
    ///
    /// // compute the trailers in the background
    /// tokio::spawn(async move {
    ///     let _ = tx.send(compute_trailers().await);
    /// });
    ///
    /// async fn compute_trailers() -> HeaderMap {
    ///     // ...
    ///     # unimplemented!()
    /// }
    /// # }
    /// ```
    fn with_trailers<F>(self, trailers: F) -> combinators::WithTrailers<Self, F>
    where
        Self: Sized,
        F: std::future::Future<Output = Option<Result<http::HeaderMap, Self::Error>>>,
    {
        combinators::WithTrailers::new(self, trailers)
    }
    }

    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    /// Turn this body into [`BodyStream`].
    fn into_stream(self) -> BodyStream<Self>
    where
        Self: Sized,
    {
        BodyStream::new(self)
    }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    /// Turn this body into [`BodyStream`].
    fn into_stream(self) -> BodyStream<Self>
    where
        Self: Sized,
    {
        BodyStream::new(self)
    }
    }

    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    /// Turn this body into [`BodyDataStream`].
    fn into_data_stream(self) -> BodyDataStream<Self>
    where
        Self: Sized,
    {
        BodyDataStream::new(self)
    }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    /// Turn this body into [`BodyDataStream`].
    fn into_data_stream(self) -> BodyDataStream<Self>
    where
        Self: Sized,
    {
        BodyDataStream::new(self)
    }
    }

    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    /// Creates a "fused" body.
    ///
    /// This [`Body`][http_body::Body] yields `Poll::Ready(None)` forever after the underlying
    /// body yields `Poll::Ready(None)`, or an error `Poll::Ready(Some(Err(_)))`, once.
    ///
    /// See [`Fuse<B>`][combinators::Fuse] for more information.
    fn fuse(self) -> combinators::Fuse<Self>
    where
        Self: Sized,
    {
        combinators::Fuse::new(self)
    }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    /// Creates a "fused" body.
    ///
    /// This [`Body`][http_body::Body] yields `Poll::Ready(None)` forever after the underlying
    /// body yields `Poll::Ready(None)`, or an error `Poll::Ready(Some(Err(_)))`, once.
    ///
    /// See [`Fuse<B>`][combinators::Fuse] for more information.
    fn fuse(self) -> combinators::Fuse<Self>
    where
        Self: Sized,
    {
        combinators::Fuse::new(self)
    }
    }
}

impl<T: ?Sized> BodyExt for T where T: http_body::Body {}

// rust2rattle: eş zamansız testlerin Rattle'daki yardımcıları (tokio ve futures-util yok).
#[cfg(test)]
#[allow(dead_code, unused_imports, missing_docs, unreachable_pub)]
pub(crate) mod __r2r_async {
    #[cfg(feature = "rattle")]
    use ::core::{future::Future, pin::Pin, task::{Context, Poll, Waker}};

    /// Future'ı bitene kadar yoklar.
    #[cfg(feature = "rattle")]
    pub(crate) fn run<F: Future>(future: F) -> F::Output {
        let mut future = ::core::pin::pin!(future);
        let mut cx = Context::from_waker(Waker::noop());
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
                return value;
            }
        }
    }

    #[cfg(feature = "rattle")]
    pub(crate) struct YieldNow(bool);
    #[cfg(feature = "rattle")]
    impl Future for YieldNow {
        type Output = ();
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
            if self.0 {
                return Poll::Ready(());
            }
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
    #[cfg(feature = "rattle")]
    pub(crate) fn yield_now() -> YieldNow {
        YieldNow(false)
    }
    #[cfg(not(feature = "rattle"))]
    pub(crate) use ::tokio::task::yield_now;

    #[cfg(not(feature = "rattle"))]
    pub(crate) use ::futures_util as fut;
    #[cfg(feature = "rattle")]
    pub(crate) mod fut {
        #[allow(unused_macros)]
        macro_rules! pin_mut {
            ($($x:ident),* $(,)?) => { $(let mut $x = ::core::pin::pin!($x);)* };
        }
        pub(crate) use pin_mut;

        pub(crate) mod task {
            pub(crate) fn noop_waker() -> ::core::task::Waker {
                ::core::task::Waker::noop().clone()
            }
        }

        pub(crate) use stream::StreamExt;

        pub(crate) mod stream {
            use ::core::{future::Future, pin::Pin, task::{Context, Poll}};
            use ::futures_core::Stream;
            use ::std::{boxed::Box, vec};

            pub(crate) struct Iter<I>(I);
            impl<I> Unpin for Iter<I> {}
            impl<I: Iterator> Stream for Iter<I> {
                type Item = I::Item;
                fn poll_next(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Option<I::Item>> {
                    Poll::Ready(self.0.next())
                }
            }
            pub(crate) fn iter<I: IntoIterator>(items: I) -> Iter<I::IntoIter> {
                Iter(items.into_iter())
            }

            pub(crate) struct Once<F>(Option<Pin<Box<F>>>);
            impl<F: Future> Stream for Once<F> {
                type Item = F::Output;
                fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<F::Output>> {
                    let Some(future) = self.0.as_mut() else {
                        return Poll::Ready(None);
                    };
                    match future.as_mut().poll(cx) {
                        Poll::Ready(value) => {
                            self.0 = None;
                            Poll::Ready(Some(value))
                        }
                        Poll::Pending => Poll::Pending,
                    }
                }
            }
            pub(crate) fn once<F: Future>(future: F) -> Once<F> {
                Once(Some(Box::pin(future)))
            }

            pub(crate) struct Chain<A, B>(Option<Pin<Box<A>>>, Pin<Box<B>>);
            impl<A: Stream, B: Stream<Item = A::Item>> Stream for Chain<A, B> {
                type Item = A::Item;
                fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<A::Item>> {
                    if let Some(first) = self.0.as_mut() {
                        match first.as_mut().poll_next(cx) {
                            Poll::Ready(None) => {}
                            other => return other,
                        }
                    }
                    self.0 = None;
                    self.1.as_mut().poll_next(cx)
                }
            }

            pub(crate) struct Next<'a, S>(&'a mut S);
            impl<S: Stream + Unpin> Future for Next<'_, S> {
                type Output = Option<S::Item>;
                fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<S::Item>> {
                    Pin::new(&mut *self.0).poll_next(cx)
                }
            }

            pub(crate) trait StreamExt: Stream + Sized {
                #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    fn next(&mut self) -> Next<'_, Self>
                where
                    Self: Unpin,
                {
                    Next(self)
                }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    fn next(&mut self) -> Next<'_, Self>
                where
                    Self: Unpin,
                {
                    Next(self)
                }
    }
                #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    fn chain<B: Stream<Item = Self::Item>>(self, other: B) -> Chain<Self, B> {
                    Chain(Some(Box::pin(self)), Box::pin(other))
                }

    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    __r2r_final! {
    fn chain<B: Stream<Item = Self::Item>>(self, other: B) -> Chain<Self, B> {
                    Chain(Some(Box::pin(self)), Box::pin(other))
                }
    }
            }
            impl<S: Stream> StreamExt for S {}
        }
    }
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
    #[cfg(any(not(feature = "r2r_kanit"), r2r_rustc))]
    pub(crate) use with::{get_mut, map, map_mut};
    #[allow(unused_imports)]
    pub(crate) use with::{get_ref, get_unpin};
}
