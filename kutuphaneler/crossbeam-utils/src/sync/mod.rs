//! Thread synchronization primitives.
//!
//! * [`Parker`], a thread parking primitive.
//! * [`ShardedLock`], a sharded reader-writer lock with fast concurrent reads.
//! * [`WaitGroup`], for synchronizing the beginning or end of some computation.

#[cfg(not(crossbeam_loom))]
mod once_lock;
mod parker;
#[cfg(not(feature = "r2r_kanit"))]
#[cfg(not(crossbeam_loom))]
mod sharded_lock;
#[cfg(not(crossbeam_loom))]
#[cfg(feature = "r2r_kanit")]
/// rust2rattle: kanıtlı hedefin `ShardedLock`'u, sekiz yerine tek kilit. Okuyanlar birbirini beklemez, yazan yalnızdır.
mod sharded_lock {
    use ::core::fmt;
    use ::core::ops::{Deref, DerefMut};
    use ::std::sync::{LockResult, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard, TryLockError, TryLockResult};

    /// A sharded reader-writer lock.
    pub struct ShardedLock<T: ?Sized> {
        value: RwLock<T>,
    }

    impl<T> ShardedLock<T> {
        /// Creates a new sharded reader-writer lock.
        pub fn new(value: T) -> ShardedLock<T> {
            ShardedLock { value: RwLock::new(value) }
        }

        /// Consumes this lock, returning the underlying data.
        pub fn into_inner(self) -> LockResult<T> {
            self.value.into_inner()
        }
    }

    impl<T: ?Sized> ShardedLock<T> {
        /// Returns `true` if the lock is poisoned.
        pub fn is_poisoned(&self) -> bool {
            self.value.is_poisoned()
        }

        /// Returns a mutable reference to the underlying data.
        pub fn get_mut(&mut self) -> LockResult<&mut T> {
            self.value.get_mut()
        }

        /// Attempts to acquire this lock with shared read access.
        pub fn try_read(&self) -> TryLockResult<ShardedLockReadGuard<'_, T>> {
            match self.value.try_read() {
                Ok(guard) => Ok(ShardedLockReadGuard { guard }),
                Err(TryLockError::Poisoned(e)) => Err(TryLockError::Poisoned(PoisonError::new(ShardedLockReadGuard { guard: e.into_inner() }))),
                Err(TryLockError::WouldBlock) => Err(TryLockError::WouldBlock),
            }
        }

        /// Locks with shared read access, blocking the current thread until it can be acquired.
        pub fn read(&self) -> LockResult<ShardedLockReadGuard<'_, T>> {
            match self.value.read() {
                Ok(guard) => Ok(ShardedLockReadGuard { guard }),
                Err(e) => Err(PoisonError::new(ShardedLockReadGuard { guard: e.into_inner() })),
            }
        }

        /// Attempts to acquire this lock with exclusive write access.
        pub fn try_write(&self) -> TryLockResult<ShardedLockWriteGuard<'_, T>> {
            match self.value.try_write() {
                Ok(guard) => Ok(ShardedLockWriteGuard { guard }),
                Err(TryLockError::Poisoned(e)) => Err(TryLockError::Poisoned(PoisonError::new(ShardedLockWriteGuard { guard: e.into_inner() }))),
                Err(TryLockError::WouldBlock) => Err(TryLockError::WouldBlock),
            }
        }

        /// Locks with exclusive write access, blocking the current thread until it can be acquired.
        pub fn write(&self) -> LockResult<ShardedLockWriteGuard<'_, T>> {
            match self.value.write() {
                Ok(guard) => Ok(ShardedLockWriteGuard { guard }),
                Err(e) => Err(PoisonError::new(ShardedLockWriteGuard { guard: e.into_inner() })),
            }
        }
    }

    impl<T: ?Sized + fmt::Debug> fmt::Debug for ShardedLock<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self.try_read() {
                Ok(guard) => f.debug_struct("ShardedLock").field("data", &&*guard).finish(),
                Err(TryLockError::Poisoned(err)) => f.debug_struct("ShardedLock").field("data", &&**err.get_ref()).finish(),
                Err(TryLockError::WouldBlock) => f.debug_struct("ShardedLock").field("data", &format_args!("<locked>")).finish(),
            }
        }
    }

    impl<T: Default> Default for ShardedLock<T> {
        fn default() -> ShardedLock<T> {
            ShardedLock::new(Default::default())
        }
    }

    impl<T> From<T> for ShardedLock<T> {
        fn from(t: T) -> Self {
            ShardedLock::new(t)
        }
    }

    /// A guard used to release the shared read access of a [`ShardedLock`] when dropped.
    pub struct ShardedLockReadGuard<'a, T: ?Sized> {
        guard: RwLockReadGuard<'a, T>,
    }

    impl<T: ?Sized> Deref for ShardedLockReadGuard<'_, T> {
        type Target = T;

        fn deref(&self) -> &T {
            &self.guard
        }
    }

    impl<T: ?Sized + fmt::Debug> fmt::Debug for ShardedLockReadGuard<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("ShardedLockReadGuard").field("data", &&**self).finish()
        }
    }

    impl<T: ?Sized + fmt::Display> fmt::Display for ShardedLockReadGuard<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            (**self).fmt(f)
        }
    }

    /// A guard used to release the exclusive write access of a [`ShardedLock`] when dropped.
    pub struct ShardedLockWriteGuard<'a, T: ?Sized> {
        guard: RwLockWriteGuard<'a, T>,
    }

    impl<T: ?Sized + fmt::Debug> fmt::Debug for ShardedLockWriteGuard<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("ShardedLockWriteGuard").field("data", &&**self).finish()
        }
    }

    impl<T: ?Sized + fmt::Display> fmt::Display for ShardedLockWriteGuard<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            (**self).fmt(f)
        }
    }

    impl<T: ?Sized> Deref for ShardedLockWriteGuard<'_, T> {
        type Target = T;

        fn deref(&self) -> &T {
            &self.guard
        }
    }

    impl<T: ?Sized> DerefMut for ShardedLockWriteGuard<'_, T> {
        fn deref_mut(&mut self) -> &mut T {
            &mut self.guard
        }
    }
}
mod wait_group;

pub use self::parker::{Parker, Unparker};
#[cfg(not(crossbeam_loom))]
pub use self::sharded_lock::{ShardedLock, ShardedLockReadGuard, ShardedLockWriteGuard};
pub use self::wait_group::WaitGroup;
