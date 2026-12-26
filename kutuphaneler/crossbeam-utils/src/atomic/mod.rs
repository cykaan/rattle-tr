//! Atomic types.
//!
//! * [`AtomicCell`], a thread-safe mutable memory location.
//! * [`AtomicConsume`], for reading from primitive atomic types with "consume" ordering.

#[cfg(target_has_atomic = "ptr")]
#[cfg(not(crossbeam_loom))]
// Use "wide" sequence lock if the pointer width <= 32 for preventing its counter against wrap
// around.
//
// In narrow architectures (pointer width <= 16), the counter is still <= 32-bit and may be
// vulnerable to wrap around. But it's mostly okay, since in such a primitive hardware, the
// counter will not be increased that fast.
// Note that Rust (and C99) pointers must be at least 16-bit (i.e., 8-bit targets are impossible): https://github.com/rust-lang/rust/pull/49305
#[cfg_attr(
    any(target_pointer_width = "16", target_pointer_width = "32"),
    path = "seq_lock_wide.rs"
)]
mod seq_lock;

#[cfg(not(feature = "r2r_kanit"))]
#[cfg(target_has_atomic = "ptr")]
// We cannot provide AtomicCell under cfg(crossbeam_loom) because loom's atomic
// types have a different in-memory representation than the underlying type.
// TODO: The latest loom supports fences, so fallback using seqlock may be available.
#[cfg(not(crossbeam_loom))]
mod atomic_cell;
#[cfg(target_has_atomic = "ptr")]
// We cannot provide AtomicCell under cfg(crossbeam_loom) because loom's atomic
// types have a different in-memory representation than the underlying type.
// TODO: The latest loom supports fences, so fallback using seqlock may be available.
#[cfg(not(crossbeam_loom))]
#[cfg(feature = "r2r_kanit")]
/// rust2rattle: kanıtlı hedefin `AtomicCell`'i, değeri kilit altında tutar.
mod atomic_cell {
    use ::core::fmt;
    use ::std::sync::{Mutex, MutexGuard};

    /// A thread-safe mutable memory location.
    pub struct AtomicCell<T> {
        value: Mutex<T>,
    }

    impl<T> AtomicCell<T> {
        /// Creates a new atomic cell initialized with `val`.
        pub const fn new(val: T) -> AtomicCell<T> {
            AtomicCell { value: Mutex::new(val) }
        }

        fn open(&self) -> MutexGuard<'_, T> {
            match self.value.lock() {
                Ok(v) => v,
                Err(e) => e.into_inner(),
            }
        }

        /// Consumes the atomic and returns the contained value.
        pub fn into_inner(self) -> T {
            match self.value.into_inner() {
                Ok(v) => v,
                Err(e) => e.into_inner(),
            }
        }

        /// Returns `true` if operations on values of this type are lock-free.
        pub const fn is_lock_free() -> bool {
            false
        }

        /// Stores `val` into the atomic cell.
        pub fn store(&self, val: T) {
            // Eski değer kilit bırakıldıktan sonra düşer.
            drop(self.swap(val));
        }

        /// Stores `val` into the atomic cell and returns the previous value.
        pub fn swap(&self, val: T) -> T {
            let mut now = self.open();
            ::core::mem::replace(&mut *now, val)
        }
    }

    impl<T: Default> AtomicCell<T> {
        /// Takes the value of the atomic cell, leaving `Default::default()` in its place.
        pub fn take(&self) -> T {
            self.swap(Default::default())
        }
    }

    impl<T: Copy> AtomicCell<T> {
        /// Loads a value from the atomic cell.
        pub fn load(&self) -> T {
            *self.open()
        }
    }

    impl<T: Copy + Eq> AtomicCell<T> {
        /// If the current value equals `current`, stores `new` into the atomic cell.
        #[deprecated(note = "Use `compare_exchange` instead")]
        pub fn compare_and_swap(&self, current: T, new: T) -> T {
            match self.compare_exchange(current, new) {
                Ok(v) => v,
                Err(v) => v,
            }
        }

        /// If the current value equals `current`, stores `new` into the atomic cell.
        pub fn compare_exchange(&self, current: T, new: T) -> Result<T, T> {
            let mut now = self.open();
            let old = *now;
            if old == current {
                *now = new;
                Ok(old)
            } else {
                Err(old)
            }
        }

        /// Fetches the value, and applies a function to it that returns an optional new value.
        pub fn fetch_update<F>(&self, mut f: F) -> Result<T, T>
        where
            F: FnMut(T) -> Option<T>,
        {
            let mut prev = self.load();
            while let Some(next) = f(prev) {
                match self.compare_exchange(prev, next) {
                    Ok(x) => return Ok(x),
                    Err(next_prev) => prev = next_prev,
                }
            }
            Err(prev)
        }
    }

    macro_rules! numbers {
        ($($t:ty)*) => {$(
            impl AtomicCell<$t> {
                /// Increments the current value by `val` and returns the previous value.
                pub fn fetch_add(&self, val: $t) -> $t {
                    let mut now = self.open();
                    let old = *now;
                    *now = old.wrapping_add(val);
                    old
                }

                /// Decrements the current value by `val` and returns the previous value.
                pub fn fetch_sub(&self, val: $t) -> $t {
                    let mut now = self.open();
                    let old = *now;
                    *now = old.wrapping_sub(val);
                    old
                }

                /// Applies the maximum of the current value and `val`, and returns the previous value.
                pub fn fetch_max(&self, val: $t) -> $t {
                    let mut now = self.open();
                    let old = *now;
                    *now = if old > val { old } else { val };
                    old
                }

                /// Applies the minimum of the current value and `val`, and returns the previous value.
                pub fn fetch_min(&self, val: $t) -> $t {
                    let mut now = self.open();
                    let old = *now;
                    *now = if old < val { old } else { val };
                    old
                }
            }
        )*};
    }

    macro_rules! bits {
        ($($t:ty)*) => {$(
            impl AtomicCell<$t> {
                /// Applies bitwise "and" to the current value and returns the previous value.
                pub fn fetch_and(&self, val: $t) -> $t {
                    let mut now = self.open();
                    let old = *now;
                    *now = old & val;
                    old
                }

                /// Applies bitwise "nand" to the current value and returns the previous value.
                pub fn fetch_nand(&self, val: $t) -> $t {
                    let mut now = self.open();
                    let old = *now;
                    *now = !(old & val);
                    old
                }

                /// Applies bitwise "or" to the current value and returns the previous value.
                pub fn fetch_or(&self, val: $t) -> $t {
                    let mut now = self.open();
                    let old = *now;
                    *now = old | val;
                    old
                }

                /// Applies bitwise "xor" to the current value and returns the previous value.
                pub fn fetch_xor(&self, val: $t) -> $t {
                    let mut now = self.open();
                    let old = *now;
                    *now = old ^ val;
                    old
                }
            }
        )*};
    }

    numbers! { u8 i8 u16 i16 u32 i32 u64 i64 u128 i128 usize isize }
    bits! { u8 i8 u16 i16 u32 i32 u64 i64 u128 i128 usize isize bool }

    impl<T: Default> Default for AtomicCell<T> {
        fn default() -> AtomicCell<T> {
            AtomicCell::new(T::default())
        }
    }

    impl<T> From<T> for AtomicCell<T> {
        fn from(val: T) -> AtomicCell<T> {
            AtomicCell::new(val)
        }
    }

    impl<T: Copy + fmt::Debug> fmt::Debug for AtomicCell<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("AtomicCell").field("value", &self.load()).finish()
        }
    }
}
#[cfg(target_has_atomic = "ptr")]
#[cfg(not(crossbeam_loom))]
pub use atomic_cell::AtomicCell;

mod consume;
pub use consume::AtomicConsume;
