//! Serde is a framework for ***ser***ializing and ***de***serializing Rust data
//! structures efficiently and generically.
//!
//! The `serde_core` crate contains Serde's trait definitions with **no support
//! for #\[derive()\]**.
//!
//! In crates that derive an implementation of `Serialize` or `Deserialize`, you
//! must depend on the [`serde`] crate, not `serde_core`.
//!
//! [`serde`]: https://crates.io/crates/serde
//!
//! In crates that handwrite implementations of Serde traits, or only use them
//! as trait bounds, depending on `serde_core` is permitted. But `serde`
//! re-exports all of these traits and can be used for this use case too. If in
//! doubt, disregard `serde_core` and always use `serde`.
//!
//! Crates that depend on `serde_core` instead of `serde` are able to compile in
//! parallel with `serde_derive` even when `serde`'s "derive" feature is turned on,
//! as shown in the following build timings.
//!
//! <br>
//!
//! <table>
//! <tr><td align="center">When <code>serde_json</code> depends on <code>serde</code></td></tr>
//! <tr><td><img src="https://github.com/user-attachments/assets/78dc179c-6ab1-4059-928c-1474b0d9d0bb"></td></tr>
//! </table>
//!
//! <br>
//!
//! <table>
//! <tr><td align="center">When <code>serde_json</code> depends on <code>serde_core</code></td></tr>
//! <tr><td><img src="https://github.com/user-attachments/assets/6b6cff5e-3e45-4ac7-9db1-d99ee8b9f5f7"></td></tr>
//! </table>

////////////////////////////////////////////////////////////////////////////////

// Serde types in rustdoc of other crates get linked to here.
#![doc(html_root_url = "https://docs.rs/serde_core/1.0.230")]
// Support using Serde without the standard library!
#![cfg_attr(not(feature = "std"), no_std)]
// Show which crate feature enables conditionally compiled APIs in documentation.
#![cfg_attr(docsrs, feature(doc_cfg, rustdoc_internals))]
#![cfg_attr(docsrs, allow(internal_features))]
#![allow(unknown_lints, bare_trait_objects, deprecated)]
// Ignored clippy and clippy_pedantic lints
#![allow(
    // clippy bug: https://github.com/rust-lang/rust-clippy/issues/5704
    clippy::unnested_or_patterns,
    // clippy bug: https://github.com/rust-lang/rust-clippy/issues/7768
    clippy::semicolon_if_nothing_returned,
    // not available in our oldest supported compiler
    clippy::empty_enums,
    clippy::type_repetition_in_bounds, // https://github.com/rust-lang/rust-clippy/issues/8772
    // integer and float ser/de requires these sorts of casts
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    // things are often more readable this way
    clippy::cast_lossless,
    clippy::module_name_repetitions,
    clippy::single_match_else,
    clippy::type_complexity,
    clippy::use_self,
    clippy::zero_prefixed_literal,
    // correctly used
    clippy::derive_partial_eq_without_eq,
    clippy::enum_glob_use,
    clippy::explicit_auto_deref,
    clippy::incompatible_msrv,
    clippy::let_underscore_untyped,
    clippy::map_err_ignore,
    clippy::new_without_default,
    clippy::result_unit_err,
    clippy::wildcard_imports,
    // not practical
    clippy::needless_pass_by_value,
    clippy::similar_names,
    clippy::too_many_lines,
    // preference
    clippy::doc_markdown,
    clippy::elidable_lifetime_names,
    clippy::needless_lifetimes,
    clippy::unseparated_literal_suffix,
    // false positive
    clippy::needless_doctest_main,
    // noisy
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
)]
// Restrictions
#![deny(clippy::question_mark_used)]
// Rustc lints.
#![deny(missing_docs, unused_imports)]

////////////////////////////////////////////////////////////////////////////////

#[cfg(feature = "alloc")]
extern crate alloc;

#[macro_use]
mod crate_root;
#[macro_use]
mod macros;

// rust2rattle: `crate_root!` çağrısı açıldı (Rattle makronun tanımladığı modülleri okumuyor).
# [doc = " A facade around all the types we need from the `std`, `core`, and `alloc`"] # [doc = " crates. This avoids elaborate import wrangling having to happen in every"] # [doc = " module."] mod lib { mod core { # [cfg (not (feature = "std"))] pub use core :: * ; # [cfg (feature = "std")] pub use std :: * ; } pub use self :: core :: { f32 , f64 } ; pub use self :: core :: { ptr , str } ; # [cfg (any (feature = "std" , feature = "alloc"))] pub use self :: core :: slice ; pub use self :: core :: clone ; pub use self :: core :: convert ; pub use self :: core :: default ; pub use self :: core :: fmt :: { self , Debug , Display , Write as FmtWrite } ; pub use self :: core :: marker :: { self , PhantomData } ; pub use self :: core :: option ; pub use self :: core :: result ; # [cfg (all (feature = "alloc" , not (feature = "std")))] pub use alloc :: borrow :: { Cow , ToOwned } ; # [cfg (feature = "std")] pub use std :: borrow :: { Cow , ToOwned } ; # [cfg (all (feature = "alloc" , not (feature = "std")))] pub use alloc :: string :: { String , ToString } ; # [cfg (feature = "std")] pub use std :: string :: { String , ToString } ; # [cfg (all (feature = "alloc" , not (feature = "std")))] pub use alloc :: vec :: Vec ; # [cfg (feature = "std")] pub use std :: vec :: Vec ; # [cfg (all (feature = "alloc" , not (feature = "std")))] pub use alloc :: boxed :: Box ; # [cfg (feature = "std")] pub use std :: boxed :: Box ; }
macro_rules ! tri { ($ expr : expr) => { match $ expr { Ok (val) => val , Err (err) => return Err (err) , } } ; }
pub use serde_core :: { de , forward_to_deserialize_any , raw_deserializer , raw_serializer , raw_values , ser , Deserialize , Deserializer , Serialize , Serializer , } ;
# [doc (hidden)] mod private ;
# [doc (hidden)] pub mod __private230 { # [doc (hidden)] pub use crate :: private :: * ; }
use serde_core :: __private230 as serde_core_private ;

#[macro_export]
#[doc(hidden)]
macro_rules! __require_serde_not_serde_core {
    () => {
        ::core::compile_error!(
            "Serde derive requires a dependency on the serde crate, not serde_core"
        );
    };
}
