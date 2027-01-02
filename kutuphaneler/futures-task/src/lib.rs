//! Tools for working with tasks.

#![no_std]
#![doc(test(
    no_crate_inject,
    attr(
        deny(warnings, rust_2018_idioms, single_use_lifetimes),
        allow(dead_code, unused_assignments, unused_variables)
    )
))]
#![warn(missing_docs, unsafe_op_in_unsafe_fn)]
// rust2rattle: kilitli küreseller için std (Rattle derlemesi; crate'in kendi `std` adıyla çakışmasın diye ayrı ad).
#[cfg(feature = "rattle")]
extern crate std as __r2r_std;

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

mod spawn;
pub use crate::spawn::{LocalSpawn, Spawn, SpawnError};

#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
mod arc_wake;
#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
pub use crate::arc_wake::ArcWake;

#[cfg(not(feature = "rattle"))]
#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
mod waker;
#[cfg(not(feature = "rattle"))]
#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
pub use crate::waker::waker;

#[cfg(not(feature = "rattle"))]
#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
mod waker_ref;
#[cfg(not(feature = "rattle"))]
#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
pub use crate::waker_ref::{waker_ref, WakerRef};

#[cfg(not(feature = "rattle"))]
mod future_obj;
#[cfg(not(feature = "rattle"))]
pub use crate::future_obj::{FutureObj, LocalFutureObj, UnsafeFutureObj};

#[cfg(not(feature = "rattle"))]
mod noop_waker;
#[cfg(not(feature = "rattle"))]
pub use crate::noop_waker::noop_waker;
#[cfg(not(feature = "rattle"))]
pub use crate::noop_waker::noop_waker_ref;

#[doc(no_inline)]
pub use core::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

#[cfg(all(feature = "alloc", target_has_atomic = "ptr"))]
#[doc(no_inline)]
pub use alloc::task::Wake;

// rust2rattle: uyandırıcılar ve `FutureObj`, ham adres ve işlev tablosu yerine `std`'nin güvenli yollarıyla.
#[cfg(feature = "rattle")]
#[allow(missing_docs)]
mod __r2r_task {
    use crate::arc_wake::ArcWake;
    use alloc::boxed::Box;
    use alloc::sync::Arc;
    use core::fmt;
    use core::future::Future;
    use core::marker::PhantomData;
    use core::mem::ManuallyDrop;
    use core::ops::Deref;
    use core::pin::Pin;
    use core::task::{Context, Poll, Waker};

    /// Rattle'ın `Waker`'ı `Arc`'ın kendisini taşır: fazladan ayırma yok, sayaç ve `will_wake` özgünündeki gibi.
    #[cfg(not(r2r_rustc))]
    struct Shared<W>(Option<Arc<W>>);

    #[cfg(not(r2r_rustc))]
    impl<W: ArcWake + 'static> core::task::Task for Shared<W> {
        fn wake_by_ref(&self) {
            if let Some(task) = &self.0 {
                W::wake_by_ref(task);
            }
        }

        fn waker(&self) -> Waker {
            Waker::new(Shared(self.0.clone()))
        }

        fn wake(&mut self) {
            if let Some(task) = self.0.take() {
                W::wake(task);
            }
        }

        fn id(&self) -> usize {
            match &self.0 {
                Some(task) => Arc::as_ptr(task).addr().wrapping_sub(1),
                None => 0,
            }
        }
    }

    /// Aynı modülün Rust'ta sınanması için.
    #[cfg(r2r_rustc)]
    struct ByArc<W>(Arc<W>);

    #[cfg(r2r_rustc)]
    impl<W: ArcWake + 'static> alloc::task::Wake for ByArc<W> {
        fn wake(self: Arc<Self>) {
            W::wake(self.0.clone());
        }

        fn wake_by_ref(self: &Arc<Self>) {
            W::wake_by_ref(&self.0);
        }
    }

    /// Creates a [`Waker`] from an `Arc<impl ArcWake>`.
    pub fn waker<W>(wake: Arc<W>) -> Waker
    where
        W: ArcWake + 'static,
    {
        #[cfg(not(r2r_rustc))]
        return Waker::new(Shared(Some(wake)));
        #[cfg(r2r_rustc)]
        Waker::from(Arc::new(ByArc(wake)))
    }

    #[derive(Debug)]
    enum Held<'a> {
        Borrowed(&'a Waker),
        Owned(Waker),
        /// Sayacı artmamış olabilir: hiç bırakılmaz.
        Unowned(ManuallyDrop<Waker>),
    }

    /// A [`Waker`] that is only valid for a given lifetime.
    #[derive(Debug)]
    pub struct WakerRef<'a> {
        waker: Held<'a>,
        _marker: PhantomData<&'a ()>,
    }

    impl<'a> WakerRef<'a> {
        /// Create a new [`WakerRef`] from a [`Waker`] reference.
        #[inline]
        pub fn new(waker: &'a Waker) -> Self {
            Self { waker: Held::Borrowed(waker), _marker: PhantomData }
        }

        /// Create a new [`WakerRef`] from a [`Waker`] that must not be dropped.
        #[inline]
        pub fn new_unowned(waker: ManuallyDrop<Waker>) -> Self {
            Self { waker: Held::Unowned(waker), _marker: PhantomData }
        }
    }

    impl Deref for WakerRef<'_> {
        type Target = Waker;

        #[inline]
        fn deref(&self) -> &Waker {
            match &self.waker {
                Held::Borrowed(w) => w,
                Held::Owned(w) => w,
                Held::Unowned(w) => w,
            }
        }
    }

    /// Creates a reference to a [`Waker`] from a reference to `Arc<impl ArcWake>`.
    #[inline]
    pub fn waker_ref<W>(wake: &Arc<W>) -> WakerRef<'_>
    where
        W: ArcWake + 'static,
    {
        WakerRef { waker: Held::Owned(waker(wake.clone())), _marker: PhantomData }
    }

    /// Create a new [`Waker`] which does nothing when `wake()` is called on it.
    #[inline]
    pub fn noop_waker() -> Waker {
        Waker::noop().clone()
    }

    /// Get a static reference to a [`Waker`] which does nothing when `wake()` is called on it.
    #[inline]
    pub fn noop_waker_ref() -> &'static Waker {
        Waker::noop()
    }

    /// A custom trait object for polling futures, roughly akin to `Box<dyn Future<Output = T> + 'a>`.
    pub struct LocalFutureObj<'a, T> {
        future: Pin<Box<dyn Future<Output = T> + 'a>>,
    }

    impl<T> Unpin for LocalFutureObj<'_, T> {}

    impl<'a, T> LocalFutureObj<'a, T> {
        /// Create a `LocalFutureObj` from a custom trait object representation.
        #[inline]
        pub fn new<F: UnsafeFutureObj<'a, T> + 'a>(f: F) -> Self {
            Self { future: f.r2r_boxed() }
        }
    }

    impl<T> fmt::Debug for LocalFutureObj<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("LocalFutureObj").finish()
        }
    }

    impl<'a, T: 'a> From<FutureObj<'a, T>> for LocalFutureObj<'a, T> {
        #[inline]
        fn from(f: FutureObj<'a, T>) -> Self {
            Self { future: Box::pin(f) }
        }
    }

    impl<T> Future for LocalFutureObj<'_, T> {
        type Output = T;

        #[inline]
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
            self.future.as_mut().poll(cx)
        }
    }

    /// A custom trait object for polling futures, roughly akin to `Box<dyn Future<Output = T> + Send + 'a>`.
    pub struct FutureObj<'a, T> {
        future: Pin<Box<dyn Future<Output = T> + Send + 'a>>,
    }

    impl<T> Unpin for FutureObj<'_, T> {}

    impl<'a, T> FutureObj<'a, T> {
        /// Create a `FutureObj` from a custom trait object representation.
        #[inline]
        pub fn new<F: SendFutureObj<'a, T>>(f: F) -> Self {
            Self { future: f.r2r_boxed_send() }
        }
    }

    impl<T> fmt::Debug for FutureObj<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("FutureObj").finish()
        }
    }

    impl<T> Future for FutureObj<'_, T> {
        type Output = T;

        #[inline]
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
            self.future.as_mut().poll(cx)
        }
    }

    /// A custom implementation of a future trait object for `FutureObj`. Güvenli ikizinde ham adres yok.
    pub trait UnsafeFutureObj<'a, T>: 'a {
        #[doc(hidden)]
        fn r2r_boxed(self) -> Pin<Box<dyn Future<Output = T> + 'a>>;
    }

    /// `FutureObj`'nin istediği: iş parçacıkları arasında taşınabilen geleceğin kutusu.
    #[doc(hidden)]
    pub trait SendFutureObj<'a, T>: 'a {
        fn r2r_boxed_send(self) -> Pin<Box<dyn Future<Output = T> + Send + 'a>>;
    }

    // Sabitlenmemiş `dyn` (`Box<dyn Future>`, `&mut dyn Future`) yok: Rattle'da onu sonradan sabitleyen yol yok.
    macro_rules! boxed {
        ($(($($g:tt)*) $ty:ty, [$($send:tt)*], $f:ident => $e:expr, ($($w:tt)*);)*) => {$(
            impl<'a, T: 'a $($g)*> UnsafeFutureObj<'a, T> for $ty where $($w)* {
                fn r2r_boxed(self) -> Pin<Box<dyn Future<Output = T> + 'a>> {
                    let $f = self;
                    $e
                }
            }
            boxed!(@send [$($send)*] ($($g)*) $ty, $f => $e, ($($w)*));
        )*};
        (@send [] $($t:tt)*) => {};
        (@send [$($b:tt)+] ($($g:tt)*) $ty:ty, $f:ident => $e:expr, ($($w:tt)*)) => {
            impl<'a, T: 'a $($g)*> SendFutureObj<'a, T> for $ty where $($w)* $($b)+ {
                fn r2r_boxed_send(self) -> Pin<Box<dyn Future<Output = T> + Send + 'a>> {
                    let $f = self;
                    $e
                }
            }
        };
    }

    boxed! {
        (, F) &'a mut F, [+ Send], f => Box::pin(f), (F: Future<Output = T> + Unpin + 'a);
        (, F) Pin<&'a mut F>, [+ Send], f => Box::pin(f), (F: Future<Output = T> + 'a);
        () Pin<&'a mut (dyn Future<Output = T> + 'a)>, [], f => Box::pin(f), ();
        (, F) Box<F>, [+ Send], f => Box::into_pin(f), (F: Future<Output = T> + 'a);
        (, F) Pin<Box<F>>, [+ Send], f => f, (F: Future<Output = T> + 'a);
        () Pin<Box<dyn Future<Output = T> + 'a>>, [], f => f, ();
        () Pin<Box<dyn Future<Output = T> + Send + 'a>>, [T: 'a], f => f, ();
    }

    macro_rules! from_box {
        ($(($($g:tt)*) $ty:ty => $to:ident;)*) => {$(
            impl<'a $($g)*> From<$ty> for $to<'a, ()> {
                fn from(boxed: $ty) -> Self {
                    Self::new(boxed)
                }
            }
        )*};
    }

    from_box! {
        (, F: Future<Output = ()> + Send + 'a) Box<F> => FutureObj;
        (, F: Future<Output = ()> + Send + 'a) Pin<Box<F>> => FutureObj;
        () Pin<Box<dyn Future<Output = ()> + Send + 'a>> => FutureObj;
        (, F: Future<Output = ()> + 'a) Box<F> => LocalFutureObj;
        (, F: Future<Output = ()> + 'a) Pin<Box<F>> => LocalFutureObj;
        () Pin<Box<dyn Future<Output = ()> + 'a>> => LocalFutureObj;
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use core::sync::atomic::{AtomicUsize, Ordering};

        #[derive(Default)]
        struct Count(AtomicUsize);

        impl ArcWake for Count {
            fn wake_by_ref(this: &Arc<Self>) {
                this.0.fetch_add(1, Ordering::SeqCst);
            }
        }

        #[test]
        #[cfg(feature = "std")]
        fn issue_2091_cross_thread_segfault() {
            let waker = std::thread::spawn(super::noop_waker_ref).join().unwrap();
            waker.wake_by_ref();
        }

        #[test]
        fn wakers_count() {
            let task = Arc::new(Count::default());
            let w = waker(task.clone());
            assert_eq!(Arc::strong_count(&task), 2);
            let other = w.clone();
            assert!(w.will_wake(&other));
            #[cfg(not(r2r_rustc))]
            assert!(Arc::strong_count(&task) == 3 && w.will_wake(&waker_ref(&task)));
            w.wake_by_ref();
            w.wake();
            other.wake();
            let r = waker_ref(&task);
            r.wake_by_ref();
            WakerRef::new(&r).wake_by_ref();
            drop(r);
            assert_eq!(task.0.load(Ordering::SeqCst), 5);
            assert_eq!(Arc::strong_count(&task), 1);
        }

        struct Twice(bool);

        impl Future for Twice {
            type Output = ();
            fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
                if self.0 { Poll::Ready(()) } else { self.0 = true; Poll::Pending }
            }
        }

        #[test]
        fn objects_poll() {
            let mut cx = Context::from_waker(noop_waker_ref());
            let mut a = FutureObj::from(Box::new(Twice(false)));
            assert!(Pin::new(&mut a).poll(&mut cx).is_pending());
            let mut b = LocalFutureObj::from(a);
            assert!(Pin::new(&mut b).poll(&mut cx).is_ready());
            let mut own = Twice(false);
            let mut c = LocalFutureObj::new(&mut own);
            assert!(Pin::new(&mut c).poll(&mut cx).is_pending());
            drop(c);
            assert!(own.0);
        }
    }
}
#[cfg(feature = "rattle")]
pub use crate::__r2r_task::{FutureObj, LocalFutureObj, UnsafeFutureObj, WakerRef, noop_waker, noop_waker_ref, waker, waker_ref};
