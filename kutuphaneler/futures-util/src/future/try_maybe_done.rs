//! Definition of the TryMaybeDone combinator

use super::assert_future;
use core::mem;
use core::pin::Pin;
use futures_core::future::{FusedFuture, Future, TryFuture};
use futures_core::ready;
use futures_core::task::{Context, Poll};

/// A future that may have completed with an error.
///
/// This is created by the [`try_maybe_done()`] function.
#[cfg(any(not(feature = "rattle"), r2r_rustc))]
#[derive(Debug)]
pub enum TryMaybeDone<Fut: TryFuture> {
    /// A not-yet-completed future
    Future(/* #[pin] */ Fut),
    /// The output of the completed future
    Done(Fut::Ok),
    /// The empty variant after the result of a [`TryMaybeDone`] has been
    /// taken using the [`take_output`](TryMaybeDone::take_output) method,
    /// or if the future returned an error.
    Gone,
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<Fut: TryFuture + Unpin> Unpin for TryMaybeDone<Fut> {}

/// Wraps a future into a `TryMaybeDone`
pub fn try_maybe_done<Fut: TryFuture>(future: Fut) -> TryMaybeDone<Fut> {
    assert_future::<Result<(), Fut::Error>, _>(TryMaybeDone::Future(future))
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<Fut: TryFuture> TryMaybeDone<Fut> {
    /// Returns an [`Option`] containing a mutable reference to the output of the future.
    /// The output of this method will be [`Some`] if and only if the inner
    /// future has completed successfully and [`take_output`](TryMaybeDone::take_output)
    /// has not yet been called.
    #[inline]
    pub fn output_mut(self: Pin<&mut Self>) -> Option<&mut Fut::Ok> {
        unsafe {
            match crate::__r2r_pin::get_mut(self) {
                Self::Done(res) => Some(res),
                _ => None,
            }
        }
    }

    /// Attempt to take the output of a `TryMaybeDone` without driving it
    /// towards completion.
    #[inline]
    pub fn take_output(self: Pin<&mut Self>) -> Option<Fut::Ok> {
        match &*self {
            Self::Done(_) => {}
            Self::Future(_) | Self::Gone => return None,
        }
        unsafe {
            match mem::replace(crate::__r2r_pin::get_mut(self), Self::Gone) {
                Self::Done(output) => Some(output),
                _ => unreachable!(),
            }
        }
    }
}

impl<Fut: TryFuture> FusedFuture for TryMaybeDone<Fut> {
    fn is_terminated(&self) -> bool {
        match self {
            Self::Future(_) => false,
            Self::Done(_) | Self::Gone => true,
        }
    }
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<Fut: TryFuture> Future for TryMaybeDone<Fut> {
    type Output = Result<(), Fut::Error>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        unsafe {
            match crate::__r2r_pin::get_mut(self.as_mut()) {
                Self::Future(f) => match ready!(crate::__r2r_pin::Make::make(f).try_poll(cx)) {
                    Ok(res) => self.set(Self::Done(res)),
                    Err(e) => {
                        self.set(Self::Gone);
                        return Poll::Ready(Err(e));
                    }
                },
                Self::Done(_) => {}
                Self::Gone => panic!("TryMaybeDone polled after value taken"),
            }
        }
        Poll::Ready(Ok(()))
    }
}

// rust2rattle: Rattle'da gelecek `pin` alanda durur; sonuç, sabitlenmiş değerin içinden alınabilsin diye `Option` içinde.
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
macro_rules! __r2r_maybe {
    ($($t:tt)*) => { $($t)* };
}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
__r2r_maybe! {
    /// A future that may have completed.
    #[derive(Debug)]
    pub enum TryMaybeDone<Fut: TryFuture> {
        /// A not-yet-completed future
        Future(pin Fut),
        /// The output of the completed future
        Done(Option<Fut::Ok>),
        /// The empty variant after the result has been taken
        Gone,
    }

    impl<Fut: TryFuture> TryMaybeDone<Fut> {
        /// The output of the completed future, if it is there.
        #[inline]
        pub fn output_mut(self: Pin<&mut Self>) -> Option<&mut Fut::Ok> {
            match self {
                Self::Done(res) => res.as_mut(),
                _ => None,
            }
        }

        /// Attempt to take the output without driving it towards completion.
        #[inline]
        pub fn take_output(mut self: Pin<&mut Self>) -> Option<Fut::Ok> {
            let output = match self.as_mut() {
                Self::Done(res) => res.take(),
                _ => return None,
            };
            self.set(Self::Gone);
            output
        }
    }

    impl<Fut: TryFuture> Future for TryMaybeDone<Fut> {
        type Output = Result<(), Fut::Error>;

        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            match self.as_mut() {
                Self::Future(f) => match ready!(f.try_poll(cx)) {
                    Ok(res) => self.set(Self::Done(Some(res))),
                    Err(e) => {
                        self.set(Self::Gone);
                        return Poll::Ready(Err(e));
                    }
                },
                Self::Done(_) => {}
                Self::Gone => panic!("TryMaybeDone polled after value taken"),
            }
            Poll::Ready(Ok(()))
        }
    }
}
