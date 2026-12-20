#![no_std]

// Design:
// - safety: safe creation of any machine type is done only by instance methods of a
//   Machine (which is a ZST + Copy type), which can only by created unsafely or safely
//   through feature detection (e.g. fn AVX2::try_get() -> Option<Machine>).

mod soft;
mod types;
pub use self::types::*;

// Rattle karşılığı: x86_64 SIMD arka ucu (zerocopy ve `union` kullanır) çıkarıldı; her yerde taşınabilir
// `generic` arka uç kullanılır, asıl sürümün `no_simd` özelliğindeki gibi.
pub mod generic;
use self::generic as arch;

pub use self::arch::{vec128_storage, vec256_storage, vec512_storage};
