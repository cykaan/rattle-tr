/*!
A module with low-level architecture dependent routines.

These routines are useful as primitives for tasks not covered by the higher
level crate API.
*/

pub mod all;
pub(crate) mod generic;

#[cfg(any())]
pub mod aarch64;
#[cfg(all(any(), target_feature = "simd128"))]
pub mod wasm32;
#[cfg(any())]
pub mod x86_64;
