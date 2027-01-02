//! [![github]](https://github.com/dtolnay/ryu)&ensp;[![crates-io]](https://crates.io/crates/ryu)&ensp;[![docs-rs]](https://docs.rs/ryu)
//!
//! [github]: https://img.shields.io/badge/github-8da0cb?style=for-the-badge&labelColor=555555&logo=github
//! [crates-io]: https://img.shields.io/badge/crates.io-fc8d62?style=for-the-badge&labelColor=555555&logo=rust
//! [docs-rs]: https://img.shields.io/badge/docs.rs-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs
//!
//! <br>
//!
//! Pure Rust implementation of Ryū, an algorithm to quickly convert floating
//! point numbers to decimal strings.
//!
//! The PLDI'18 paper [*Ryū: fast float-to-string conversion*][paper] by Ulf
//! Adams includes a complete correctness proof of the algorithm. The paper is
//! available under the creative commons CC-BY-SA license.
//!
//! This Rust implementation is a line-by-line port of Ulf Adams' implementation
//! in C, [https://github.com/ulfjack/ryu][upstream].
//!
//! [paper]: https://dl.acm.org/citation.cfm?id=3192369
//! [upstream]: https://github.com/ulfjack/ryu
//!
//! # Example
//!
//! ```
//! fn main() {
//!     let mut buffer = ryu::Buffer::new();
//!     let printed = buffer.format(1.234);
//!     assert_eq!(printed, "1.234");
//! }
//! ```
//!
//! ## Performance
//!
//! The [dtoa-benchmark] compares this library and other Rust floating point
//! formatting implementations across a range of precisions. The vertical axis
//! in this chart shows nanoseconds taken by a single execution of
//! `ryu::Buffer::new().format_finite(value)` so a lower result indicates a
//! faster library.
//!
//! [dtoa-benchmark]: https://github.com/dtolnay/dtoa-benchmark
//!
//! ![performance](https://raw.githubusercontent.com/dtolnay/ryu/master/dtoa-benchmark.png)
//!
//! You can run upstream's benchmarks with:
//!
//! ```console
//! $ git clone https://github.com/ulfjack/ryu c-ryu
//! $ cd c-ryu
//! $ bazel run -c opt //ryu/benchmark:ryu_benchmark
//! ```
//!
//! And the same benchmark against our implementation with:
//!
//! ```console
//! $ git clone https://github.com/dtolnay/ryu rust-ryu
//! $ cd rust-ryu
//! $ cargo run --example upstream_benchmark --release
//! ```
//!
//! These benchmarks measure the average time to print a 32-bit float and average
//! time to print a 64-bit float, where the inputs are distributed as uniform random
//! bit patterns 32 and 64 bits wide.
//!
//! The upstream C code, the unsafe direct Rust port, and the safe pretty Rust API
//! all perform the same, taking around 21 nanoseconds to format a 32-bit float and
//! 31 nanoseconds to format a 64-bit float.
//!
//! There is also a Rust-specific benchmark comparing this implementation to the
//! standard library which you can run with:
//!
//! ```console
//! $ cargo bench
//! ```
//!
//! The benchmark shows Ryū approximately 2-5x faster than the standard library
//! across a range of f32 and f64 inputs. Measurements are in nanoseconds per
//! iteration; smaller is better.
//!
//! ## Formatting
//!
//! This library tends to produce more human-readable output than the standard
//! library's to\_string, which never uses scientific notation. Here are two
//! examples:
//!
//! - *ryu:* 1.23e40, *std:* 12300000000000000000000000000000000000000
//! - *ryu:* 1.23e-40, *std:* 0.000000000000000000000000000000000000000123
//!
//! Both libraries print short decimals such as 0.0000123 without scientific
//! notation.

#![no_std]
#![doc(html_root_url = "https://docs.rs/ryu/1.0.24")]
#![allow(
    clippy::cast_lossless,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::checked_conversions,
    clippy::doc_markdown,
    clippy::expl_impl_clone_on_copy,
    clippy::if_not_else,
    clippy::many_single_char_names,
    clippy::missing_panics_doc,
    clippy::module_name_repetitions,
    clippy::must_use_candidate,
    clippy::needless_doctest_main,
    clippy::similar_names,
    clippy::too_many_lines,
    clippy::unreadable_literal,
    clippy::unseparated_literal_suffix,
    clippy::wildcard_imports
)]
// rust2rattle: Rattle'ın `size_of_val`'i dilim almıyor (tip parametresi boyutsuz olamaz).
#[doc(hidden)]
#[allow(dead_code)]
pub(crate) mod __r2r_dilim {
    // Rust derlemesinde argümanın tam bir dilim olduğu denetlenir (`&Vec<T>` ya da `&&[T]` burada derlenmez).
    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    pub(crate) trait Dilim {}
    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    impl<T> Dilim for [T] {}
    #[cfg(any(not(feature = "rattle"), r2r_rustc))]
    #[inline]
    pub(crate) fn size_of_val<S: Dilim + ?Sized>(s: &S) -> usize { core::mem::size_of_val(s) }
    // Bellekteki bir dilimin boyu `isize::MAX`'ı aşamaz: çarpma taşmaz.
    #[cfg(all(feature = "rattle", not(r2r_rustc)))]
    #[inline]
    pub(crate) fn size_of_val<T>(s: &[T]) -> usize { s.len().wrapping_mul(core::mem::size_of::<T>()) }
}

mod buffer;
mod common;
mod d2s;
#[cfg(not(feature = "small"))]
mod d2s_full_table;
mod d2s_intrinsics;
#[cfg(feature = "small")]
mod d2s_small_table;
mod digit_table;
mod f2s;
mod f2s_intrinsics;
mod pretty;
#[cfg(test)]
mod tests;

pub use crate::buffer::{Buffer, Float};

/// Unsafe functions that mirror the API of the C implementation of Ryū.
pub mod raw {
    pub use crate::pretty::{format32, format64};
}

// rust2rattle: denetimsiz UTF-8 dönüşümleri. Rust'ta aynı çağrı; Rattle derlemesinde denetimli
// `from_utf8` (girdi geçerli UTF-8, sonuç aynı; denetimsiz yol Rattle'da elle kanıt istiyor).
#[doc(hidden)]
#[allow(dead_code, unused_unsafe, unsafe_code)]
pub(crate) mod __r2r_utf8 {
    #[cfg(not(feature = "rattle"))]
    #[inline]
    pub(crate) unsafe fn str_(bytes: &[u8]) -> &str {
        unsafe { core::str::from_utf8_unchecked(bytes) }
    }

    #[cfg(feature = "rattle")]
    #[inline]
    pub(crate) fn str_(bytes: &[u8]) -> &str {
        match core::str::from_utf8(bytes) {
            Ok(text) => text,
            Err(_) => unreachable!(),
        }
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
