// Copyright Mozilla Foundation
//
// Licensed under the Apache License (Version 2.0), or the MIT license,
// (the "Licenses") at your option. You may not use this file except in
// compliance with one of the Licenses. You may obtain copies of the
// Licenses at:
//
//    https://www.apache.org/licenses/LICENSE-2.0
//    https://opensource.org/licenses/MIT
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the Licenses is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the Licenses for the specific language governing permissions and
// limitations under the Licenses.

#![no_std]
#![warn(missing_docs)]
#![deny(unsafe_code)] // overridden in `str.rs`

//! Provides iteration by `char` over `&[u8]` containing potentially-invalid
//! UTF-8 such that errors are handled according to the [WHATWG Encoding
//! Standard](https://encoding.spec.whatwg.org/#utf-8-decoder) (i.e. the same
//! way as in `String::from_utf8_lossy`).
//!
//! The trait `Utf8CharsEx` provides the convenience method `chars()` on
//! byte slices themselves instead of having to use the more verbose
//! `Utf8Chars::new(slice)`.
//!
//! ```rust
//! use utf8_iter::Utf8CharsEx;
//! let data = b"\xFF\xC2\xE2\xE2\x98\xF0\xF0\x9F\xF0\x9F\x92\xE2\x98\x83";
//! let from_iter: String = data.chars().collect();
//! let from_std = String::from_utf8_lossy(data);
//! assert_eq!(from_iter, from_std);
//! ```

mod basic;
mod handler;
mod indices;
mod macros;
mod report;
mod str;

pub use crate::basic::DefaultHandler;
pub use crate::basic::Utf8CharIndices;
pub use crate::basic::Utf8Chars;
pub use crate::basic::Utf8CharsEx;
pub use crate::handler::Utf8CharsWithHandler;
pub use crate::handler::Utf8Handler;
pub use crate::indices::CharIndicesWithHandler;
pub use crate::indices::Utf8CharIndicesWithHandler;
pub use crate::report::ErrorReportingUtf8CharIndices;
pub use crate::report::ErrorReportingUtf8Chars;
pub use crate::report::Utf8CharsError;
pub use crate::str::CharsWithHandler;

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
