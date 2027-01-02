//! Combinators and utilities for working with `Future`s, `Stream`s, `Sink`s,
//! and the `AsyncRead` and `AsyncWrite` traits.

#![no_std]
#![doc(test(
    no_crate_inject,
    attr(
        deny(warnings, rust_2018_idioms, single_use_lifetimes),
        allow(dead_code, unused_assignments, unused_variables)
    )
))]
#![warn(missing_docs, unsafe_op_in_unsafe_fn)]
#![cfg_attr(docsrs, feature(doc_cfg))]

// rust2rattle: `final` Rust'ta ayrışmaz; yalnız Rattle'da açılır.
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
macro_rules! __r2r_final {
    ($(#[$a:meta])* fn $($t:tt)*) => { $(#[$a])* final fn $($t)* };
}

#[cfg(all(feature = "bilock", not(feature = "unstable")))]
compile_error!("The `bilock` feature requires the `unstable` feature as an explicit opt-in to unstable features");

#[cfg(feature = "alloc")]
extern crate alloc;
// rust2rattle: kilitler ve `OnceLock` için.
#[cfg(feature = "rattle")]
extern crate std as __r2r_std;
#[cfg(feature = "std")]
extern crate std;

// Macro re-exports
pub use futures_core::ready;

#[cfg(feature = "async-await")]
#[macro_use]
mod async_await;
#[cfg(feature = "async-await")]
#[doc(hidden)]
pub use self::async_await::*;

// Not public API.
#[doc(hidden)]
pub mod __private {
    pub use crate::*;
    pub use core::{
        option::Option::{self, None, Some},
        pin::Pin,
        result::Result::{Err, Ok},
    };

    #[cfg(feature = "async-await")]
    pub mod async_await {
        pub use crate::async_await::*;
    }
}

#[cfg(feature = "sink")]
macro_rules! delegate_sink {
    ($field:ident, $item:ty) => {
        fn poll_ready(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Result<(), Self::Error>> {
            self.project().$field.poll_ready(cx)
        }

        fn start_send(self: core::pin::Pin<&mut Self>, item: $item) -> Result<(), Self::Error> {
            self.project().$field.start_send(item)
        }

        fn poll_flush(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Result<(), Self::Error>> {
            self.project().$field.poll_flush(cx)
        }

        fn poll_close(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Result<(), Self::Error>> {
            self.project().$field.poll_close(cx)
        }
    };
}

macro_rules! delegate_future {
    ($field:ident) => {
        fn poll(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Self::Output> {
            self.project().$field.poll(cx)
        }
    };
}

macro_rules! delegate_stream {
    ($field:ident) => {
        fn poll_next(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Option<Self::Item>> {
            self.project().$field.poll_next(cx)
        }
        fn size_hint(&self) -> (usize, Option<usize>) {
            self.$field.size_hint()
        }
    };
}

#[cfg(feature = "io")]
#[cfg(feature = "std")]
macro_rules! delegate_async_write {
    ($field:ident) => {
        fn poll_write(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            buf: &[u8],
        ) -> core::task::Poll<std::io::Result<usize>> {
            self.project().$field.poll_write(cx, buf)
        }
        fn poll_write_vectored(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            bufs: &[std::io::IoSlice<'_>],
        ) -> core::task::Poll<std::io::Result<usize>> {
            self.project().$field.poll_write_vectored(cx, bufs)
        }
        fn poll_flush(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<std::io::Result<()>> {
            self.project().$field.poll_flush(cx)
        }
        fn poll_close(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<std::io::Result<()>> {
            self.project().$field.poll_close(cx)
        }
    };
}

#[cfg(feature = "io")]
#[cfg(feature = "std")]
macro_rules! delegate_async_read {
    ($field:ident) => {
        fn poll_read(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            buf: &mut [u8],
        ) -> core::task::Poll<std::io::Result<usize>> {
            self.project().$field.poll_read(cx, buf)
        }

        fn poll_read_vectored(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            bufs: &mut [std::io::IoSliceMut<'_>],
        ) -> core::task::Poll<std::io::Result<usize>> {
            self.project().$field.poll_read_vectored(cx, bufs)
        }
    };
}

#[cfg(feature = "io")]
#[cfg(feature = "std")]
macro_rules! delegate_async_buf_read {
    ($field:ident) => {
        fn poll_fill_buf(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<std::io::Result<&[u8]>> {
            self.project().$field.poll_fill_buf(cx)
        }

        fn consume(self: core::pin::Pin<&mut Self>, amt: usize) {
            self.project().$field.consume(amt)
        }
    };
}

macro_rules! delegate_access_inner {
    ($field:ident, $inner:ty, ($($ind:tt)*)) => {
        /// Acquires a reference to the underlying sink or stream that this combinator is
        /// pulling from.
        pub fn get_ref(&self) -> &$inner {
            (&self.$field) $($ind get_ref())*
        }

        /// Acquires a mutable reference to the underlying sink or stream that this
        /// combinator is pulling from.
        ///
        /// Note that care must be taken to avoid tampering with the state of the
        /// sink or stream which may otherwise confuse this combinator.
        pub fn get_mut(&mut self) -> &mut $inner {
            (&mut self.$field) $($ind get_mut())*
        }

        /// Acquires a pinned mutable reference to the underlying sink or stream that this
        /// combinator is pulling from.
        ///
        /// Note that care must be taken to avoid tampering with the state of the
        /// sink or stream which may otherwise confuse this combinator.
        pub fn get_pin_mut(self: core::pin::Pin<&mut Self>) -> core::pin::Pin<&mut $inner> {
            self.project().$field $($ind get_pin_mut())*
        }

        /// Consumes this combinator, returning the underlying sink or stream.
        ///
        /// Note that this may discard intermediate state of this combinator, so
        /// care should be taken to avoid losing resources when this is called.
        pub fn into_inner(self) -> $inner {
            self.$field $($ind into_inner())*
        }
    }
}

macro_rules! delegate_all {
    (@trait Future $name:ident < $($arg:ident),* > ($t:ty) $(where $($bound:tt)*)*) => {
        impl<$($arg),*> futures_core::future::Future for $name<$($arg),*> where $t: futures_core::future::Future $(, $($bound)*)* {
            type Output = <$t as futures_core::future::Future>::Output;

            delegate_future!(inner);
        }
    };
    (@trait FusedFuture $name:ident < $($arg:ident),* > ($t:ty) $(where $($bound:tt)*)*) => {
        impl<$($arg),*> futures_core::future::FusedFuture for $name<$($arg),*> where $t: futures_core::future::FusedFuture $(, $($bound)*)* {
            fn is_terminated(&self) -> bool {
                self.inner.is_terminated()
            }
        }
    };
    (@trait Stream $name:ident < $($arg:ident),* > ($t:ty) $(where $($bound:tt)*)*) => {
        impl<$($arg),*> futures_core::stream::Stream for $name<$($arg),*> where $t: futures_core::stream::Stream $(, $($bound)*)* {
            type Item = <$t as futures_core::stream::Stream>::Item;

            delegate_stream!(inner);
        }
    };
    (@trait FusedStream $name:ident < $($arg:ident),* > ($t:ty) $(where $($bound:tt)*)*) => {
        impl<$($arg),*> futures_core::stream::FusedStream for $name<$($arg),*> where $t: futures_core::stream::FusedStream $(, $($bound)*)* {
            fn is_terminated(&self) -> bool {
                self.inner.is_terminated()
            }
        }
    };
    (@trait Sink $name:ident < $($arg:ident),* > ($t:ty) $(where $($bound:tt)*)*) => {
        #[cfg(feature = "sink")]
        impl<_Item, $($arg),*> futures_sink::Sink<_Item> for $name<$($arg),*> where $t: futures_sink::Sink<_Item> $(, $($bound)*)* {
            type Error = <$t as futures_sink::Sink<_Item>>::Error;

            delegate_sink!(inner, _Item);
        }
    };
    (@trait Debug $name:ident < $($arg:ident),* > ($t:ty) $(where $($bound:tt)*)*) => {
        impl<$($arg),*> core::fmt::Debug for $name<$($arg),*> where $t: core::fmt::Debug $(, $($bound)*)* {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                core::fmt::Debug::fmt(&self.inner, f)
            }
        }
    };
    (@trait AccessInner[$inner:ty, ($($ind:tt)*)] $name:ident < $($arg:ident),* > ($t:ty) $(where $($bound:tt)*)*) => {
        impl<$($arg),*> $name<$($arg),*> $(where $($bound)*)* {
            delegate_access_inner!(inner, $inner, ($($ind)*));
        }
    };
    (@trait New[|$($param:ident: $paramt:ty),*| $cons:expr] $name:ident < $($arg:ident),* > ($t:ty) $(where $($bound:tt)*)*) => {
        impl<$($arg),*> $name<$($arg),*> $(where $($bound)*)* {
            pub(crate) fn new($($param: $paramt),*) -> Self {
                Self { inner: $cons }
            }
        }
    };
    ($(#[$attr:meta])* $name:ident<$($arg:ident),*>($t:ty) : $ftrait:ident $([$($targs:tt)*])* $({$($item:tt)*})* $(where $($bound:tt)*)*) => {
        pin_project_lite::pin_project! {
            #[must_use = "futures/streams/sinks do nothing unless you `.await` or poll them"]
            $(#[$attr])*
            pub struct $name< $($arg),* > $(where $($bound)*)* { #[pin] inner: $t }
        }

        impl<$($arg),*> $name< $($arg),* > $(where $($bound)*)* {
            $($($item)*)*
        }

        delegate_all!(@trait $ftrait $([$($targs)*])* $name<$($arg),*>($t) $(where $($bound)*)*);
    };
    ($(#[$attr:meta])* $name:ident<$($arg:ident),*>($t:ty) : $ftrait:ident $([$($ftargs:tt)*])* + $strait:ident $([$($stargs:tt)*])* $(+ $trait:ident $([$($targs:tt)*])*)* $({$($item:tt)*})* $(where $($bound:tt)*)*) => {
        delegate_all!($(#[$attr])* $name<$($arg),*>($t) : $strait $([$($stargs)*])* $(+ $trait $([$($targs)*])*)* $({$($item)*})* $(where $($bound)*)*);

        delegate_all!(@trait $ftrait $([$($ftargs)*])* $name<$($arg),*>($t) $(where $($bound)*)*);
    };
}

pub mod future;
#[doc(no_inline)]
pub use crate::future::{Future, FutureExt, TryFuture, TryFutureExt};

pub mod stream;
#[doc(no_inline)]
pub use crate::stream::{Stream, StreamExt, TryStream, TryStreamExt};

#[cfg(feature = "sink")]
#[cfg_attr(docsrs, doc(cfg(feature = "sink")))]
pub mod sink;
#[cfg(feature = "sink")]
#[doc(no_inline)]
pub use crate::sink::{Sink, SinkExt};

pub mod task;

pub mod never;

#[cfg(feature = "compat")]
#[cfg_attr(docsrs, doc(cfg(feature = "compat")))]
pub mod compat;

#[cfg(feature = "io")]
#[cfg_attr(docsrs, doc(cfg(feature = "io")))]
#[cfg(feature = "std")]
pub mod io;
#[cfg(feature = "io")]
#[cfg(feature = "std")]
#[doc(no_inline)]
pub use crate::io::{
    AsyncBufRead, AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncSeek, AsyncSeekExt, AsyncWrite,
    AsyncWriteExt,
};

#[cfg(feature = "alloc")]
pub mod lock;

#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
mod abortable;

mod fns;
mod macros;
mod unfold_state;

// rust2rattle: sabitlenmiş seçmeli alan. Rust'ta `Option`'ın kendisi, Rattle'da içi `pin` olan enum.
#[doc(hidden)]
#[allow(missing_docs, missing_debug_implementations, dead_code)]
pub mod __r2r_opt {
    #[cfg(not(feature = "rattle"))]
    pub type PinOption<T> = ::core::option::Option<T>;
    #[cfg(not(feature = "rattle"))]
    #[inline(always)]
    pub fn of<T>(x: ::core::option::Option<T>) -> PinOption<T> {
        x
    }

    #[cfg(feature = "rattle")]
    ::pin_project_lite::pin_project! {
        #[project = PinOptionProj]
        pub enum PinOption<T> {
            Full { #[pin] value: T },
            Empty,
        }
    }
    #[cfg(feature = "rattle")]
    #[inline]
    pub fn of<T>(x: ::core::option::Option<T>) -> PinOption<T> {
        match x {
            Some(value) => PinOption::Full { value },
            None => PinOption::Empty,
        }
    }
    #[cfg(feature = "rattle")]
    impl<T> PinOption<T> {
        #[inline]
        pub fn is_some(&self) -> bool {
            matches!(self, PinOption::Full { .. })
        }
        #[inline]
        pub fn is_none(&self) -> bool {
            matches!(self, PinOption::Empty)
        }
        #[inline]
        pub fn as_ref(&self) -> ::core::option::Option<&T> {
            match self {
                PinOption::Full { value } => Some(value),
                PinOption::Empty => None,
            }
        }
        #[inline]
        pub fn take(&mut self) -> ::core::option::Option<T> {
            match ::core::mem::replace(self, PinOption::Empty) {
                PinOption::Full { value } => Some(value),
                PinOption::Empty => None,
            }
        }
        #[inline]
        pub fn as_pin_mut(self: ::core::pin::Pin<&mut Self>) -> ::core::option::Option<::core::pin::Pin<&mut T>> {
            match self.project() {
                PinOptionProj::Full { value } => Some(value),
                PinOptionProj::Empty => None,
            }
        }
    }
    #[cfg(feature = "rattle")]
    impl<T: Clone> Clone for PinOption<T> {
        fn clone(&self) -> Self {
            of(self.as_ref().cloned())
        }
    }
    #[cfg(feature = "rattle")]
    impl<T: ::core::fmt::Debug> ::core::fmt::Debug for PinOption<T> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            self.as_ref().fmt(f)
        }
    }
}

// rust2rattle: sabitlenmiş bir enum'un içinden çıkarılacak değer. Rust'ta kendisi, Rattle'da `Option` içinde.
pub(crate) mod __r2r_held {
    #[cfg(not(feature = "rattle"))]
    pub(crate) type Held<T> = T;
    #[cfg(not(feature = "rattle"))]
    #[inline(always)]
    pub(crate) fn held<T>(x: T) -> Held<T> {
        x
    }
    #[cfg(feature = "rattle")]
    pub(crate) type Held<T> = Option<T>;
    #[cfg(feature = "rattle")]
    #[inline(always)]
    pub(crate) fn held<T>(x: T) -> Held<T> {
        Some(x)
    }
}

// rust2rattle: sabitlenmiş işler dizisi. Rust'ta `Pin<Box<[T]>>`, Rattle'da (boyutsuz `Pin` yok) ayrı ayrı kutular.
#[cfg(feature = "alloc")]
pub(crate) mod __r2r_row {
    use alloc::boxed::Box;
    use core::pin::Pin;

    #[cfg(not(feature = "rattle"))]
    pub(crate) type PinRow<T> = Pin<Box<[T]>>;
    #[cfg(not(feature = "rattle"))]
    pub(crate) fn row<T>(items: impl Iterator<Item = T>) -> PinRow<T> {
        items.collect::<Box<[_]>>().into()
    }
    #[cfg(not(feature = "rattle"))]
    pub(crate) fn empty<T>() -> PinRow<T> {
        Box::pin([])
    }
    #[cfg(not(feature = "rattle"))]
    pub(crate) fn each<T>(row: &mut PinRow<T>) -> impl Iterator<Item = Pin<&mut T>> {
        crate::future::join_all::iter_pin_mut(row.as_mut())
    }

    #[cfg(feature = "rattle")]
    pub(crate) type PinRow<T> = alloc::vec::Vec<Pin<Box<T>>>;
    #[cfg(feature = "rattle")]
    pub(crate) fn row<T, I: Iterator<Item = T>>(items: I) -> PinRow<T> {
        items.map(|x| Box::pin(x)).collect()
    }
    #[cfg(feature = "rattle")]
    pub(crate) fn empty<T>() -> PinRow<T> {
        alloc::vec::Vec::new()
    }
    #[cfg(feature = "rattle")]
    pub(crate) fn each<T>(row: &mut PinRow<T>) -> impl Iterator<Item = Pin<&mut T>> {
        row.iter_mut().map(|x| x.as_mut())
    }
}

// rust2rattle: Rattle ikizlerinin sınamaları. Crate'in kendi testleri `futures` paketinde durur, buradan koşulamaz.
#[cfg(all(test, feature = "rattle"))]
#[allow(warnings)]
mod __r2r_tests {
    use crate::future::{self, FutureExt, MaybeDone, TryFutureExt};
    use crate::stream::{self, FuturesOrdered, FuturesUnordered, StreamExt, TryStreamExt};
    use crate::task::{ArcWake, Context, Poll, Waker, noop_waker_ref, waker};
    use __r2r_std::prelude::v1::*;
    use __r2r_std::sync::atomic::{AtomicUsize, Ordering};
    use __r2r_std::sync::{Arc, Mutex};
    use core::future::Future;
    use core::pin::Pin;
    use futures_core::stream::Stream;

    /// Dışarıdan tamamlanan iş.
    #[derive(Clone, Default)]
    struct Gate(Arc<Mutex<(Option<u32>, Option<Waker>)>>);

    impl Gate {
        fn open(&self, x: u32) {
            let woken = {
                let mut g = self.0.lock().unwrap();
                g.0 = Some(x);
                g.1.take()
            };
            if let Some(w) = woken {
                w.wake();
            }
        }
    }

    impl Future for Gate {
        type Output = u32;

        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
            let mut g = self.0.lock().unwrap();
            match g.0 {
                Some(x) => Poll::Ready(x),
                None => {
                    g.1 = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        }
    }

    #[derive(Default)]
    struct Count(AtomicUsize);

    impl ArcWake for Count {
        fn wake_by_ref(this: &Arc<Self>) {
            this.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn once<F: Future>(f: Pin<&mut F>) -> Poll<F::Output> {
        f.poll(&mut Context::from_waker(noop_waker_ref()))
    }

    fn run<F: Future>(f: F) -> F::Output {
        let mut f = Box::pin(f);
        for _ in 0..1000 {
            if let Poll::Ready(x) = once(f.as_mut()) {
                return x;
            }
        }
        panic!("the future never finished");
    }

    fn next<S: Stream + Unpin>(s: &mut S) -> Poll<Option<S::Item>> {
        Pin::new(s).poll_next(&mut Context::from_waker(noop_waker_ref()))
    }

    #[test]
    fn unordered_finishes_in_wake_order() {
        let (a, b, c) = (Gate::default(), Gate::default(), Gate::default());
        let count = Arc::new(Count::default());
        let w = waker(count.clone());
        let mut cx = Context::from_waker(&w);
        let mut set = FuturesUnordered::new();
        set.push(a.clone());
        set.push(b.clone());
        set.push(c.clone());
        assert_eq!(set.len(), 3);
        assert!(Pin::new(&mut set).poll_next(&mut cx).is_pending());
        // Bir turda hepsine bakılınca küme kendini bir kez uyandırır.
        let before = count.0.load(Ordering::SeqCst);
        b.open(2);
        a.open(1);
        assert!(count.0.load(Ordering::SeqCst) > before);
        assert_eq!(Pin::new(&mut set).poll_next(&mut cx), Poll::Ready(Some(2)));
        assert_eq!(Pin::new(&mut set).poll_next(&mut cx), Poll::Ready(Some(1)));
        assert!(Pin::new(&mut set).poll_next(&mut cx).is_pending());
        c.open(3);
        assert_eq!(Pin::new(&mut set).poll_next(&mut cx), Poll::Ready(Some(3)));
        assert_eq!(Pin::new(&mut set).poll_next(&mut cx), Poll::Ready(None));
        assert!(set.is_empty());
    }

    #[test]
    fn unordered_grows_and_iterates() {
        let mut set: FuturesUnordered<future::Ready<u32>> = FuturesUnordered::new();
        for x in 0..40 {
            set.push(future::ready(x));
        }
        assert_eq!(set.iter().count(), 40);
        assert_eq!(set.iter_mut().len(), 40);
        for x in 40..50 {
            set.push(future::ready(x));
        }
        assert_eq!(set.iter().len(), 50);
        let mut sum = 0;
        for _ in 0..20 {
            match next(&mut set) {
                Poll::Ready(Some(x)) => sum += x,
                _ => panic!("ready futures are left"),
            }
        }
        for f in set {
            sum += f.into_inner();
        }
        assert_eq!(sum, 49 * 50 / 2);
    }

    #[test]
    fn stale_wakes_are_harmless() {
        let a = Gate::default();
        let mut set = FuturesUnordered::new();
        set.push(a.clone());
        assert!(next(&mut set).is_pending());
        let stale = a.0.lock().unwrap().1.clone().unwrap();
        a.open(1);
        assert_eq!(next(&mut set), Poll::Ready(Some(1)));
        let b = Gate::default();
        set.push(b.clone());
        stale.wake();
        assert!(next(&mut set).is_pending());
        b.open(2);
        assert_eq!(next(&mut set), Poll::Ready(Some(2)));
        drop(set);
        assert_eq!(Arc::strong_count(&b.0), 1);
    }

    #[test]
    fn ordered_keeps_order() {
        let (a, b) = (Gate::default(), Gate::default());
        let mut set = FuturesOrdered::new();
        set.push_back(a.clone());
        set.push_back(b.clone());
        b.open(2);
        assert!(next(&mut set).is_pending());
        a.open(1);
        assert_eq!(next(&mut set), Poll::Ready(Some(1)));
        assert_eq!(next(&mut set), Poll::Ready(Some(2)));
    }

    #[test]
    fn joins() {
        assert_eq!(run(future::join_all((0..5).map(future::ready))), [0, 1, 2, 3, 4]);
        assert_eq!(run(future::join_all((0..40).map(future::ready))).len(), 40);
        assert_eq!(run(future::try_join_all([future::ok::<u8, u8>(1), future::ok(2)])), Ok(vec![1, 2]));
        assert_eq!(run(future::try_join_all([future::ok::<u8, u8>(1), future::err(9)])), Err(9));
        assert_eq!(run(future::join(future::ready(1), future::ready('a'))), (1, 'a'));
    }

    #[test]
    fn maybe_done_gives_once() {
        let mut f = Box::pin(future::maybe_done(future::ready(7)));
        assert_eq!(f.as_mut().take_output(), None);
        assert!(once(f.as_mut()).is_ready());
        assert_eq!(f.as_mut().output_mut(), Some(&mut 7));
        assert_eq!(f.as_mut().take_output(), Some(7));
        assert_eq!(f.as_mut().take_output(), None);
    }

    #[test]
    fn combinators() {
        assert_eq!(run(future::ready(2).map(|x| x + 1).then(|x| future::ready(x * 2))), 6);
        assert_eq!(run(future::ok::<u8, u8>(2).and_then(|x| future::err::<u8, u8>(x + 1)).or_else(|e| future::ok::<u8, u8>(e * 3))), Ok(9));
        let s = stream::iter(0..10u32).filter(|x| future::ready(x % 2 == 0)).map(|x| x * x);
        assert_eq!(run(s.chain(stream::once(future::ready(1))).collect::<Vec<_>>()), [0, 4, 16, 36, 64, 1]);
        let u = stream::unfold(0u32, |x| future::ready(if x < 3 { Some((x, x + 1)) } else { None }));
        assert_eq!(run(u.fold(0, |a, x| future::ready(a + x))), 3);
        let b = stream::iter(0..20u32).map(future::ready).buffer_unordered(4);
        assert_eq!(run(b.fold(0, |a, x| future::ready(a + x))), 190);
        let t = stream::iter([Ok::<u8, u8>(1), Err(5), Ok(2)]);
        assert_eq!(run(t.try_collect::<Vec<_>>()), Err(5));
        let z = stream::iter([1, 2, 3]).zip(stream::iter(['a', 'b']));
        assert_eq!(run(z.collect::<Vec<_>>()), [(1, 'a'), (2, 'b')]);
        let n = stream::iter([1u8, 2]).map(|x| stream::iter([x, x * 10])).flatten_unordered(None);
        let mut all = run(n.collect::<Vec<_>>());
        all.sort();
        assert_eq!(all, [1, 2, 10, 20]);
    }

    #[test]
    fn shared_wakes_everyone() {
        let g = Gate::default();
        let first = g.clone().map(|x| x + 1).shared();
        let (mut a, mut b) = (first.clone(), first.clone());
        let (ca, cb) = (Arc::new(Count::default()), Arc::new(Count::default()));
        let (wa, wb) = (waker(ca.clone()), waker(cb.clone()));
        assert!(Pin::new(&mut a).poll(&mut Context::from_waker(&wa)).is_pending());
        assert!(Pin::new(&mut b).poll(&mut Context::from_waker(&wb)).is_pending());
        assert_eq!(first.peek(), None);
        g.open(4);
        assert!(ca.0.load(Ordering::SeqCst) > 0 && cb.0.load(Ordering::SeqCst) > 0);
        assert_eq!(run(a), 5);
        assert_eq!(first.peek(), Some(&5));
        assert_eq!(run(b), 5);
        assert_eq!(run(first), 5);
    }
}

// rust2rattle: `Pin`'in denetimsiz yöntemleri; Rattle'da `Pin<&mut T>` dilin `&pin mut T`'si, bunlar yok.
#[doc(hidden)]
#[allow(dead_code, missing_docs, clippy::missing_safety_doc)]
pub mod __r2r_pin {
    use ::core::pin::Pin;

    /// `Pin::new_unchecked`.
    pub trait Make: Sized {
        type Pinned;
        unsafe fn make(self) -> Self::Pinned;
    }

    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    mod with {
        use super::{Make, Pin};
        #[inline(always)]
        pub unsafe fn get_mut<T: ?Sized>(pinned: Pin<&mut T>) -> &mut T {
            unsafe { pinned.get_unchecked_mut() }
        }
        #[inline(always)]
        pub fn get_unpin<T: ?Sized + Unpin>(pinned: Pin<&mut T>) -> &mut T {
            pinned.get_mut()
        }
        #[inline(always)]
        pub fn get_ref<T: ?Sized>(pinned: Pin<&T>) -> &T {
            pinned.get_ref()
        }
        #[inline(always)]
        pub unsafe fn map_mut<'a, T: ?Sized, U: ?Sized, F: FnOnce(&mut T) -> &mut U>(pinned: Pin<&'a mut T>, part: F) -> Pin<&'a mut U> {
            unsafe { pinned.map_unchecked_mut(part) }
        }
        #[inline(always)]
        pub unsafe fn map<'a, T: ?Sized, U: ?Sized, F: FnOnce(&T) -> &U>(pinned: Pin<&'a T>, part: F) -> Pin<&'a U> {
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
        pub fn get_unpin<'a, T: Unpin>(mut pinned: Pin<&'a mut T>) -> &'a mut T {
            &mut *pinned
        }
        #[inline(always)]
        pub fn get_ref<'a, T>(pinned: Pin<&'a T>) -> &'a T {
            &*pinned
        }
    }

    #[cfg(all(feature = "rattle", not(feature = "r2r_kanit"), not(r2r_rustc)))]
    mod with {
        use super::{Make, Pin};
        #[inline(always)]
        pub unsafe fn get_mut<'a, T>(pinned: Pin<&'a mut T>) -> &'a mut T {
            unsafe { ::core::mem::transmute::<Pin<&'a mut T>, &'a mut T>(pinned) }
        }
        #[inline(always)]
        pub fn get_unpin<'a, T: Unpin>(pinned: Pin<&'a mut T>) -> &'a mut T {
            unsafe { ::core::mem::transmute::<Pin<&'a mut T>, &'a mut T>(pinned) }
        }
        #[inline(always)]
        pub fn get_ref<'a, T>(pinned: Pin<&'a T>) -> &'a T {
            unsafe { ::core::mem::transmute::<Pin<&'a T>, &'a T>(pinned) }
        }
        #[inline(always)]
        pub unsafe fn map_mut<'a, T, U, F: FnOnce(&mut T) -> &mut U>(pinned: Pin<&'a mut T>, part: F) -> Pin<&'a mut U> {
            unsafe { Make::make(part(get_mut(pinned))) }
        }
        #[inline(always)]
        pub unsafe fn map<'a, T, U, F: FnOnce(&T) -> &U>(pinned: Pin<&'a T>, part: F) -> Pin<&'a U> {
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
    pub use with::{get_mut, map, map_mut};
    #[allow(unused_imports)]
    pub use with::{get_ref, get_unpin};
}
