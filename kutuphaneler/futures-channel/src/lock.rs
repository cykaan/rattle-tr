//! A "mutex" which only supports `try_lock`
//!
//! As a futures library the eventual call to an event loop should be the only
//! thing that ever blocks, so this is assisted with a fast user-space
//! implementation of a lock that can only have a `try_lock` operation.

use core::cell::UnsafeCell;
use core::ops::{Deref, DerefMut};
use core::sync::atomic::AtomicBool;
use core::sync::atomic::Ordering::SeqCst;

#[cfg(not(feature = "r2r_kanit"))]
/// A "mutex" around a value, similar to `std::sync::Mutex<T>`.
///
/// This lock only supports the `try_lock` operation, however, and does not
/// implement poisoning.
#[derive(Debug)]
pub(crate) struct Lock<T> {
    locked: AtomicBool,
    data: UnsafeCell<T>,
}

#[cfg(not(feature = "r2r_kanit"))]
/// Sentinel representing an acquired lock through which the data can be
/// accessed.
pub(crate) struct TryLock<'a, T> {
    __ptr: &'a Lock<T>,
}

// The `Lock` structure is basically just a `Mutex<T>`, and these two impls are
// intended to mirror the standard library's corresponding impls for `Mutex<T>`.
//
// If a `T` is sendable across threads, so is the lock, and `T` must be sendable
// across threads to be `Sync` because it allows mutable access from multiple
// threads.
#[cfg(not(feature = "r2r_kanit"))]
unsafe impl<T: Send> Send for Lock<T> {}
#[cfg(not(feature = "r2r_kanit"))]
unsafe impl<T: Send> Sync for Lock<T> {}

#[cfg(not(feature = "r2r_kanit"))]
impl<T> Lock<T> {
    /// Creates a new lock around the given value.
    pub(crate) fn new(t: T) -> Self {
        Self { locked: AtomicBool::new(false), data: UnsafeCell::new(t) }
    }

    /// Attempts to acquire this lock, returning whether the lock was acquired or
    /// not.
    ///
    /// If `Some` is returned then the data this lock protects can be accessed
    /// through the sentinel. This sentinel allows both mutable and immutable
    /// access.
    ///
    /// If `None` is returned then the lock is already locked, either elsewhere
    /// on this thread or on another thread.
    pub(crate) fn try_lock(&self) -> Option<TryLock<'_, T>> {
        if !self.locked.swap(true, SeqCst) {
            Some(TryLock { __ptr: self })
        } else {
            None
        }
    }
}

#[cfg(not(feature = "r2r_kanit"))]
impl<T> Deref for TryLock<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // The existence of `TryLock` represents that we own the lock, so we
        // can safely access the data here.
        unsafe { &*self.__ptr.data.get() }
    }
}

#[cfg(not(feature = "r2r_kanit"))]
impl<T> DerefMut for TryLock<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // The existence of `TryLock` represents that we own the lock, so we
        // can safely access the data here.
        //
        // Additionally, we're the *only* `TryLock` in existence so mutable
        // access should be ok.
        unsafe { &mut *self.__ptr.data.get() }
    }
}

#[cfg(not(feature = "r2r_kanit"))]
impl<T> Drop for TryLock<'_, T> {
    fn drop(&mut self) {
        self.__ptr.locked.store(false, SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::Lock;

    #[test]
    fn smoke() {
        let a = Lock::new(1);
        let mut a1 = a.try_lock().unwrap();
        assert!(a.try_lock().is_none());
        assert_eq!(*a1, 1);
        *a1 = 2;
        drop(a1);
        assert_eq!(*a.try_lock().unwrap(), 2);
        assert_eq!(*a.try_lock().unwrap(), 2);
    }
}


// rust2rattle: kanıtlı hedefte kilit, değeri içinden alınan bir `Mutex<Option<T>>`; boşsa başkasındadır.
#[cfg(feature = "r2r_kanit")]
#[derive(Debug)]
pub(crate) struct Lock<T> {
    data: crate::__r2r_kilit_std::sync::Mutex<Option<T>>,
}

#[cfg(feature = "r2r_kanit")]
pub(crate) struct TryLock<'a, T> {
    lock: &'a Lock<T>,
    value: Option<T>,
}

#[cfg(feature = "r2r_kanit")]
impl<T> Lock<T> {
    pub(crate) fn new(t: T) -> Self {
        Self { data: crate::__r2r_kilit_std::sync::Mutex::new(Some(t)) }
    }

    pub(crate) fn try_lock(&self) -> Option<TryLock<'_, T>> {
        let value = match self.data.lock() {
            Ok(mut data) => data.take(),
            Err(e) => e.into_inner().take(),
        };
        value.map(|value| TryLock { lock: self, value: Some(value) })
    }
}

#[cfg(feature = "r2r_kanit")]
impl<T> Deref for TryLock<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        match &self.value {
            Some(value) => value,
            None => unreachable!(),
        }
    }
}

#[cfg(feature = "r2r_kanit")]
impl<T> DerefMut for TryLock<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        match &mut self.value {
            Some(value) => value,
            None => unreachable!(),
        }
    }
}

#[cfg(feature = "r2r_kanit")]
impl<T> Drop for TryLock<'_, T> {
    fn drop(&mut self) {
        let value = self.value.take();
        match self.lock.data.lock() {
            Ok(mut data) => *data = value,
            Err(e) => *e.into_inner() = value,
        }
    }
}
