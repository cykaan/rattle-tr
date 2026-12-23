#[cfg(all(feature = "x86", any(all(target_arch = "x86", not(feature = "rattle")), all(target_arch = "x86_64", not(feature = "rattle")))))]
pub use crate::unsafe_utils_avx2::*;
#[cfg(all(feature = "neon", all(target_arch = "aarch64", not(feature = "rattle"))))]
pub use crate::unsafe_utils_neon::*;
