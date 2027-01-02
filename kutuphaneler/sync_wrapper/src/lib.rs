/*
 * Copyright 2020 Actyx AG
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */
//! A mutual exclusion primitive that relies on static type information only
//!
//! This library is inspired by [this discussion](https://internals.rust-lang.org/t/what-shall-sync-mean-across-an-await/12020/2).
#![doc(html_logo_url = "https://developer.actyx.com/img/logo.svg")]
#![doc(html_favicon_url = "https://developer.actyx.com/img/favicon.ico")]
#![no_std]

#[cfg(not(feature = "rattle"))]
use core::{
    fmt::{self, Debug, Formatter},
    pin::Pin,
    future::Future,
    task::{Context, Poll},
};

#[cfg(not(feature = "rattle"))]
/// A mutual exclusion primitive that relies on static type information only
///
/// In some cases synchronization can be proven statically: whenever you hold an exclusive `&mut`
/// reference, the Rust type system ensures that no other part of the program can hold another
/// reference to the data. Therefore it is safe to access it even if the current thread obtained
/// this reference via a channel. Whenever this is the case, the overhead of allocating and locking
/// a [`Mutex`] can be avoided by using this static version.
///
/// One example where this is often applicable is [`Future`], which requires an exclusive reference
/// for its [`poll`] method: While a given `Future` implementation may not be safe to access by
/// multiple threads concurrently, the executor can only run the `Future` on one thread at any
/// given time, making it [`Sync`] in practice as long as the implementation is `Send`. You can
/// therefore use the static mutex to prove that your data structure is `Sync` even though it
/// contains such a `Future`.
///
/// # Example
///
/// ```
/// use sync_wrapper::SyncWrapper;
/// use std::future::Future;
///
/// struct MyThing {
///     future: SyncWrapper<Box<dyn Future<Output = String> + Send>>,
/// }
///
/// impl MyThing {
///     // all accesses to `self.future` now require an exclusive reference or ownership
/// }
///
/// fn assert_sync<T: Sync>() {}
///
/// assert_sync::<MyThing>();
/// ```
///
/// [`Mutex`]: https://doc.rust-lang.org/std/sync/struct.Mutex.html
/// [`Future`]: https://doc.rust-lang.org/std/future/trait.Future.html
/// [`poll`]: https://doc.rust-lang.org/std/future/trait.Future.html#method.poll
/// [`Sync`]: https://doc.rust-lang.org/std/marker/trait.Sync.html
#[repr(transparent)]
pub struct SyncWrapper<T>(T);

#[cfg(not(feature = "rattle"))]
impl<T> SyncWrapper<T> {
    /// Creates a new static mutex containing the given value.
    ///
    /// # Examples
    ///
    /// ```
    /// use sync_wrapper::SyncWrapper;
    ///
    /// let mutex = SyncWrapper::new(42);
    /// ```
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    /// Acquires a reference to the protected value.
    ///
    /// This is safe because it requires an exclusive reference to the mutex. Therefore this method
    /// neither panics nor does it return an error. This is in contrast to [`Mutex::get_mut`] which
    /// returns an error if another thread panicked while holding the lock. It is not recommended
    /// to send an exclusive reference to a potentially damaged value to another thread for further
    /// processing.
    ///
    /// [`Mutex::get_mut`]: https://doc.rust-lang.org/std/sync/struct.Mutex.html#method.get_mut
    ///
    /// # Examples
    ///
    /// ```
    /// use sync_wrapper::SyncWrapper;
    ///
    /// let mut mutex = SyncWrapper::new(42);
    /// let value = mutex.get_mut();
    /// *value = 0;
    /// assert_eq!(*mutex.get_mut(), 0);
    /// ```
    pub fn get_mut(&mut self) -> &mut T {
        &mut self.0
    }

    /// Acquires a pinned reference to the protected value.
    ///
    /// See [`Self::get_mut`] for why this method is safe.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::future::Future;
    /// use std::pin::Pin;
    /// use std::task::{Context, Poll};
    ///
    /// use pin_project_lite::pin_project;
    /// use sync_wrapper::SyncWrapper;
    ///
    /// pin_project! {
    ///     struct FutureWrapper<F> {
    ///         #[pin]
    ///         inner: SyncWrapper<F>,
    ///     }
    /// }
    ///
    /// impl<F: Future> Future for FutureWrapper<F> {
    ///     type Output = F::Output;
    ///
    ///     fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
    ///         self.project().inner.get_pin_mut().poll(cx)
    ///     }
    /// }
    /// ```
    pub fn get_pin_mut(self: Pin<&mut Self>) -> Pin<&mut T> {
        unsafe { crate::__r2r_pin::map_mut(self, |this| &mut this.0) }
    }

    /// Consumes this mutex, returning the underlying data.
    ///
    /// This is safe because it requires ownership of the mutex, therefore this method will neither
    /// panic nor does it return an error. This is in contrast to [`Mutex::into_inner`] which
    /// returns an error if another thread panicked while holding the lock. It is not recommended
    /// to send an exclusive reference to a potentially damaged value to another thread for further
    /// processing.
    ///
    /// [`Mutex::into_inner`]: https://doc.rust-lang.org/std/sync/struct.Mutex.html#method.into_inner
    ///
    /// # Examples
    ///
    /// ```
    /// use sync_wrapper::SyncWrapper;
    ///
    /// let mut mutex = SyncWrapper::new(42);
    /// assert_eq!(mutex.into_inner(), 42);
    /// ```
    pub fn into_inner(self) -> T {
        self.0
    }
}

// this is safe because the only operations permitted on this data structure require exclusive
// access or ownership
#[cfg(not(feature = "r2r_kanit"))]
#[cfg(not(feature = "rattle"))]
unsafe impl<T> Sync for SyncWrapper<T> {}

#[cfg(not(feature = "rattle"))]
impl<T> Debug for SyncWrapper<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.pad("SyncWrapper")
    }
}

#[cfg(not(feature = "rattle"))]
impl<T: Default> Default for SyncWrapper<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

#[cfg(not(feature = "rattle"))]
impl<T> From<T> for SyncWrapper<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

#[cfg(not(feature = "rattle"))]
/// `Future` which is `Sync`.
///
/// # Examples
///
/// ```
/// use sync_wrapper::{SyncWrapper, SyncFuture};
///
/// let fut = async { 1 };
/// let fut = SyncFuture::new(fut);
/// ```
#[must_use = "futures do nothing unless you `.await` or poll them"]
pub struct SyncFuture<F> {
    inner: SyncWrapper<F>
}
#[cfg(not(feature = "rattle"))]
impl <F: Future> SyncFuture<F> {
    pub fn new(inner: F) -> Self {
        Self { inner: SyncWrapper::new(inner) }
    }
    pub fn into_inner(self) -> F {
        self.inner.into_inner()
    }
}
#[cfg(not(feature = "rattle"))]
impl <F: Future> Future for SyncFuture<F> {
    type Output = F::Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let inner = unsafe { crate::__r2r_pin::map_mut(self, |x| x.inner.get_mut()) };
        inner.poll(cx)
    }
}
#[cfg(not(feature = "rattle"))]
impl<T> Debug for SyncFuture<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.pad("SyncFuture")
    }
}

#[cfg(not(feature = "rattle"))]
/// `Stream` which is `Sync`.
///
/// # Examples
///
/// ```
/// use sync_wrapper::SyncStream;
/// use futures::stream;
///
/// let st = stream::iter(vec![1]);
/// let st = SyncStream::new(st);
/// ```
#[cfg(feature = "futures")]
#[must_use = "streams do nothing unless polled"]
pub struct SyncStream<S> {
    inner: SyncWrapper<S>
}
#[cfg(not(feature = "rattle"))]
#[cfg(feature = "futures")]
impl <S: futures_core::Stream> SyncStream<S> {
    pub fn new(inner: S) -> Self {
        Self { inner: SyncWrapper::new(inner) }
    }
    pub fn into_inner(self) -> S {
        self.inner.into_inner()
    }
}
#[cfg(not(feature = "rattle"))]
#[cfg(feature = "futures")]
impl <S: futures_core::Stream> futures_core::Stream for SyncStream<S> {
    type Item = S::Item;
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let inner = unsafe { crate::__r2r_pin::map_mut(self, |x| x.inner.get_mut()) };
        inner.poll_next(cx)
    }
}
#[cfg(not(feature = "rattle"))]
#[cfg(feature = "futures")]
impl<T> Debug for SyncStream<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.pad("SyncStream")
    }
}

// rust2rattle: `unsafe impl Sync` yerine değer bir `Mutex`'te durur; kilit hiç alınmaz, `&mut` ile doğrudan açılır.
#[cfg(feature = "rattle")]
extern crate std as __r2r_std;

#[cfg(feature = "rattle")]
#[allow(missing_docs)]
mod __r2r_sync {
    use __r2r_std::boxed::Box;
    use __r2r_std::sync::{Mutex, PoisonError};
    use core::fmt::{self, Debug, Formatter};
    use core::future::Future;
    use core::pin::Pin;
    use core::task::{Context, Poll};

    /// A mutual exclusion primitive that relies on static type information only
    pub struct SyncWrapper<T>(Mutex<T>);

    impl<T> SyncWrapper<T> {
        /// Creates a new SyncWrapper containing the given value.
        pub const fn new(value: T) -> Self {
            Self(Mutex::new(value))
        }

        /// Acquires a reference to the protected value.
        pub fn get_mut(&mut self) -> &mut T {
            self.0.get_mut().unwrap_or_else(PoisonError::into_inner)
        }

        /// Acquires a pinned reference to the protected value.
        pub fn get_pin_mut(self: Pin<&mut Self>) -> Pin<&mut T>
        where
            T: Unpin,
        {
            Pin::new(crate::__r2r_pin::get_unpin(self).get_mut())
        }

        /// Consumes this wrapper, returning the underlying data.
        pub fn into_inner(self) -> T {
            self.0.into_inner().unwrap_or_else(PoisonError::into_inner)
        }
    }

    impl<T> Debug for SyncWrapper<T> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            f.pad("SyncWrapper")
        }
    }

    impl<T: Default> Default for SyncWrapper<T> {
        fn default() -> Self {
            Self::new(T::default())
        }
    }

    impl<T> From<T> for SyncWrapper<T> {
        fn from(value: T) -> Self {
            Self::new(value)
        }
    }

    /// `Future` which is `Sync`.
    #[must_use = "futures do nothing unless you `.await` or poll them"]
    pub struct SyncFuture<F> {
        inner: SyncWrapper<Pin<Box<F>>>,
    }

    impl<F: Future> SyncFuture<F> {
        pub fn new(inner: F) -> Self {
            Self { inner: SyncWrapper::new(Box::pin(inner)) }
        }
    }

    impl<F: Future> Future for SyncFuture<F> {
        type Output = F::Output;

        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            self.inner.get_mut().as_mut().poll(cx)
        }
    }

    impl<T> Debug for SyncFuture<T> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            f.pad("SyncFuture")
        }
    }

    /// `Stream` which is `Sync`.
    #[cfg(feature = "futures")]
    #[must_use = "streams do nothing unless polled"]
    pub struct SyncStream<S> {
        inner: SyncWrapper<Pin<Box<S>>>,
    }

    #[cfg(feature = "futures")]
    impl<S: futures_core::Stream> SyncStream<S> {
        pub fn new(inner: S) -> Self {
            Self { inner: SyncWrapper::new(Box::pin(inner)) }
        }
    }

    #[cfg(feature = "futures")]
    impl<S: futures_core::Stream> futures_core::Stream for SyncStream<S> {
        type Item = S::Item;

        fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
            self.inner.get_mut().as_mut().poll_next(cx)
        }
    }

    #[cfg(feature = "futures")]
    impl<T> Debug for SyncStream<T> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            f.pad("SyncStream")
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use __r2r_std::cell::Cell;

        fn shared<T: Sync>(_: &T) {}

        #[test]
        fn shares_what_only_moves() {
            let mut w = SyncWrapper::new(Cell::new(1));
            shared(&w);
            w.get_mut().set(2);
            assert_eq!(w.into_inner().get(), 2);
        }

        #[test]
        fn polls() {
            let mut f = SyncFuture::new(core::future::ready(7));
            shared(&f);
            let mut cx = Context::from_waker(core::task::Waker::noop());
            assert_eq!(Pin::new(&mut f).poll(&mut cx), Poll::Ready(7));
        }
    }
}
#[cfg(feature = "rattle")]
pub use __r2r_sync::{SyncFuture, SyncWrapper};
#[cfg(all(feature = "rattle", feature = "futures"))]
pub use __r2r_sync::SyncStream;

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
