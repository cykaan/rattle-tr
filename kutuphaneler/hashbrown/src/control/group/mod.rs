// TESTING NOTE:
//
// Because this module uses `cfg(..)` to select an implementation, it will not
// be linted without being run on targets that actually load each of these
// modules. Be sure to edit `ci/tools.sh` to add in the necessary cfgs if you
// change these, so that your implementation gets properly linted.

    // Use the SSE2 implementation if possible: it allows us to scan 16 buckets
    // at once instead of 8. We don't bother with AVX since it would require
    // runtime dispatch and wouldn't gain us much anyways: the probability of
    // finding a match drops off drastically after the first few buckets.
    //
    // I attempted an implementation on ARM using NEON instructions, but it
    // turns out that most NEON instructions have multi-cycle latency, which in
    // the end outweighs any gains over the generic implementation.
        #[cfg(all (all (target_feature = "sse2" , not (feature = "rattle")) , any (target_arch = "x86" , target_arch = "x86_64") ,))]
        mod sse2;
        #[cfg(all (all (target_feature = "sse2" , not (feature = "rattle")) , any (target_arch = "x86" , target_arch = "x86_64") ,))]
        use sse2 as imp;
        // NEON intrinsics are currently broken on big-endian targets.
        // See https://github.com/rust-lang/stdarch/issues/1484.
        #[cfg(all(all (target_arch = "aarch64" , all (target_feature = "neon" , not (feature = "rattle")) , target_endian = "little" ,), not(any(all (all (target_feature = "sse2" , not (feature = "rattle")) , any (target_arch = "x86" , target_arch = "x86_64") ,)))))]
        mod neon;
        #[cfg(all(all (target_arch = "aarch64" , all (target_feature = "neon" , not (feature = "rattle")) , target_endian = "little" ,), not(any(all (all (target_feature = "sse2" , not (feature = "rattle")) , any (target_arch = "x86" , target_arch = "x86_64") ,)))))]
        use neon as imp;
        #[cfg(all(all (feature = "nightly" , target_arch = "loongarch64" , all (target_feature = "lsx" , not (feature = "rattle")) , not (miri) ,), not(any(all (all (target_feature = "sse2" , not (feature = "rattle")) , any (target_arch = "x86" , target_arch = "x86_64") ,), all (target_arch = "aarch64" , all (target_feature = "neon" , not (feature = "rattle")) , target_endian = "little" ,)))))]
        mod lsx;
        #[cfg(all(all (feature = "nightly" , target_arch = "loongarch64" , all (target_feature = "lsx" , not (feature = "rattle")) , not (miri) ,), not(any(all (all (target_feature = "sse2" , not (feature = "rattle")) , any (target_arch = "x86" , target_arch = "x86_64") ,), all (target_arch = "aarch64" , all (target_feature = "neon" , not (feature = "rattle")) , target_endian = "little" ,)))))]
        use lsx as imp;
        #[cfg(not(any(all (all (target_feature = "sse2" , not (feature = "rattle")) , any (target_arch = "x86" , target_arch = "x86_64") ,), all (target_arch = "aarch64" , all (target_feature = "neon" , not (feature = "rattle")) , target_endian = "little" ,), all (feature = "nightly" , target_arch = "loongarch64" , all (target_feature = "lsx" , not (feature = "rattle")) , not (miri) ,))))]
        mod generic;
        #[cfg(not(any(all (all (target_feature = "sse2" , not (feature = "rattle")) , any (target_arch = "x86" , target_arch = "x86_64") ,), all (target_arch = "aarch64" , all (target_feature = "neon" , not (feature = "rattle")) , target_endian = "little" ,), all (feature = "nightly" , target_arch = "loongarch64" , all (target_feature = "lsx" , not (feature = "rattle")) , not (miri) ,))))]
        use generic as imp;
pub(crate) use self::imp::Group;
pub(super) use self::imp::{BITMASK_ITER_MASK, BITMASK_STRIDE, BitMaskWord, NonZeroBitMaskWord};
