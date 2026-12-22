// The SIMD backends are the only modules allowed to use `unsafe`.
        #[cfg(all (any () , any (target_arch = "x86" , target_arch = "x86_64")))]
        #[allow(unsafe_code)]
        mod pclmulqdq;
        #[cfg(all (any () , any (target_arch = "x86" , target_arch = "x86_64")))]
        pub use self::pclmulqdq::State;
        #[cfg(all(all (any (stable_arm_crc32_intrinsics , feature = "rattle") , target_arch = "aarch64"), not(any(all (any () , any (target_arch = "x86" , target_arch = "x86_64"))))))]
        #[allow(unsafe_code)]
        mod aarch64;
        #[cfg(all(all (any (stable_arm_crc32_intrinsics , feature = "rattle") , target_arch = "aarch64"), not(any(all (any () , any (target_arch = "x86" , target_arch = "x86_64"))))))]
        pub use self::aarch64::State;
        #[cfg(not(any(all (any () , any (target_arch = "x86" , target_arch = "x86_64")), all (any (stable_arm_crc32_intrinsics , feature = "rattle") , target_arch = "aarch64"))))]
        #[derive(Clone)]
        pub enum State {}
        #[cfg(not(any(all (any () , any (target_arch = "x86" , target_arch = "x86_64")), all (any (stable_arm_crc32_intrinsics , feature = "rattle") , target_arch = "aarch64"))))]
        impl State {
            pub fn new() -> Option<Self> {
                None
            }

            pub fn update(&self, _state: u32, _buf: &[u8]) -> u32 {
                match *self {}
            }
        }
