#![cfg_attr(not(test), no_std)]
#![allow(clippy::unreadable_literal)]
#![allow(clippy::cast_lossless)]
#![allow(clippy::many_single_char_names)]

mod common;
pub mod sip;
pub mod sip128;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests128;

#[cfg(any(feature = "serde", feature = "serde_std", feature = "serde_no_std"))]
pub mod reexports {
    pub use serde;
    #[cfg(feature = "serde_json")]
    pub use serde_json;
}

pub mod prelude {
    pub use core::hash::Hasher as _;

    pub use sip128::Hasher128 as _;

    pub use crate::{sip, sip128};
}

// rust2rattle: Rattle'da `read_volatile` yok, aynı değer düz okunur (derleyici okumayı orada kaldırabilir).
#[doc(hidden)]
#[allow(dead_code)]
pub(crate) mod __r2r_ucucu {
    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    #[inline(always)]
    pub(crate) fn read_volatile<T: Copy>(at: &T) -> T {
        // SAFETY: geçerli bir ödünçten okunur.
        unsafe { ::core::ptr::read_volatile(at) }
    }
    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    #[inline(always)]
    pub(crate) fn read_volatile<T: Copy>(at: &T) -> T {
        *at
    }
    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    #[inline(always)]
    pub(crate) fn write_volatile<T: Copy>(at: &mut T, value: T) {
        // SAFETY: geçerli bir `&mut`'a yazılır.
        unsafe { ::core::ptr::write_volatile(at, value) }
    }
    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    #[inline(always)]
    pub(crate) fn write_volatile<T: Copy>(at: &mut T, value: T) {
        *at = value;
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
        pub(crate) fn never() -> ! {
            unreachable!()
        }
    }
    #[allow(unused_imports)]
    pub(crate) use with::{char_of, get, get_mut, never, some};
}
