#![cfg(any(feature = "cipher", feature = "rng"))]

use cfg_if::cfg_if;

        #[cfg(any (chacha20_backend = "soft" , feature = "rattle"))]
        pub(crate) mod soft;
                #[cfg(all(all (any (target_arch = "x86" , target_arch = "x86_64") , not (any (any (chacha20_backend = "soft" , feature = "rattle")))), all (chacha20_avx512 , chacha20_backend = "avx512")))]
                pub(crate) mod avx512;
                // AVX-2 backend needed for RNG if enabled
                #[cfg(all(all (any (target_arch = "x86" , target_arch = "x86_64") , not (any (any (chacha20_backend = "soft" , feature = "rattle")))), all (chacha20_avx512 , chacha20_backend = "avx512")))]
                #[cfg(feature = "rng")]
                pub(crate) mod avx2;
                #[cfg(all(all (any (target_arch = "x86" , target_arch = "x86_64") , not (any (any (chacha20_backend = "soft" , feature = "rattle")))), all(chacha20_backend = "avx2", not(any(all (chacha20_avx512 , chacha20_backend = "avx512"))))))]
                pub(crate) mod avx2;
                #[cfg(all(all (any (target_arch = "x86" , target_arch = "x86_64") , not (any (any (chacha20_backend = "soft" , feature = "rattle")))), all(chacha20_backend = "sse2", not(any(all (chacha20_avx512 , chacha20_backend = "avx512"), chacha20_backend = "avx2")))))]
                pub(crate) mod sse2;
                #[cfg(all(all (any (target_arch = "x86" , target_arch = "x86_64") , not (any (any (chacha20_backend = "soft" , feature = "rattle")))), not(any(all (chacha20_avx512 , chacha20_backend = "avx512"), chacha20_backend = "avx2", chacha20_backend = "sse2"))))]
                pub(crate) mod soft;
                #[cfg(all(all (any (target_arch = "x86" , target_arch = "x86_64") , not (any (any (chacha20_backend = "soft" , feature = "rattle")))), not(any(all (chacha20_avx512 , chacha20_backend = "avx512"), chacha20_backend = "avx2", chacha20_backend = "sse2"))))]
                #[cfg(chacha20_avx512)]
                pub(crate) mod avx512;
                #[cfg(all(all (any (target_arch = "x86" , target_arch = "x86_64") , not (any (any (chacha20_backend = "soft" , feature = "rattle")))), not(any(all (chacha20_avx512 , chacha20_backend = "avx512"), chacha20_backend = "avx2", chacha20_backend = "sse2"))))]
                pub(crate) mod avx2;
                #[cfg(all(all (any (target_arch = "x86" , target_arch = "x86_64") , not (any (any (chacha20_backend = "soft" , feature = "rattle")))), not(any(all (chacha20_avx512 , chacha20_backend = "avx512"), chacha20_backend = "avx2", chacha20_backend = "sse2"))))]
                pub(crate) mod sse2;
        #[cfg(all(all (target_arch = "aarch64" , target_feature = "neon"), not(any(any (chacha20_backend = "soft" , feature = "rattle"), any (target_arch = "x86" , target_arch = "x86_64")))))]
        pub(crate) mod neon;
        #[cfg(not(any(any (chacha20_backend = "soft" , feature = "rattle"), any (target_arch = "x86" , target_arch = "x86_64"), all (target_arch = "aarch64" , target_feature = "neon"))))]
        pub(crate) mod soft;
