// Copyright 2018 Developers of the Rand project.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// https://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or https://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! The ChaCha random number generators.
//!
//! These are native Rust implementations of RNGs derived from the
//! [ChaCha stream ciphers] by D J Bernstein.
//!
//! ## Generators
//!
//! This crate provides 8-, 12- and 20-round variants of generators via a "core"
//! implementation (of [`block::Generator`]), each with an associated "RNG" type
//! (implementing [`Rng`]).
//!
//! These generators are all deterministic and portable (see [Reproducibility]
//! in the book), with testing against reference vectors.
//!
//! ## Cryptographic (secure) usage
//!
//! Where secure unpredictable generators are required, it is suggested to use
//! [`ChaCha12Rng`] or [`ChaCha20Rng`] and to seed via
//! [`SysRng`].
//!
//! See also the [Security] chapter in the rand book. The crate is provided
//! "as is", without any form of guarantee, and without a security audit.
//!
//! ## Seeding (construction)
//!
//! Generators implement the [`SeedableRng`] trait. Any method may be used,
//! but note that `seed_from_u64` is not suitable for usage where security is
//! important. Some suggestions:
//!
//! 1.  With a fresh seed, **direct from the OS** (implies a syscall):
//!     ```
//!     # use {rand_core::SeedableRng, rand_chacha::ChaCha12Rng, getrandom::SysRng};
//!     let rng = ChaCha12Rng::try_from_rng(&mut SysRng).unwrap();
//!     # let _: ChaCha12Rng = rng;
//!     ```
//! 2.  **From a master generator.** This could be [`rand::rng`]
//!     (effectively a fresh seed without the need for a syscall on each usage)
//!     or a deterministic generator such as [`ChaCha20Rng`].
//!     Beware that should a weak master generator be used, correlations may be
//!     detectable between the outputs of its child generators.
//!     ```ignore
//!     let rng = ChaCha12Rng::from_rng(&mut rand::rng());
//!     ```
//!
//! See also [Seeding RNGs] in the book.
//!
//! ## Generation
//!
//! Generators implement [`Rng`], whose methods may be used directly to
//! generate unbounded integer or byte values.
//! ```
//! use rand_core::{SeedableRng, Rng};
//! use rand_chacha::ChaCha12Rng;
//!
//! let mut rng = ChaCha12Rng::from_seed(Default::default());
//! let x = rng.next_u64();
//! assert_eq!(x, 0x53f955076a9af49b);
//! ```
//!
//! It is often more convenient to use the [`rand::Rng`] trait, which provides
//! further functionality. See also the [Random Values] chapter in the book.
//!
//! [ChaCha stream ciphers]: https://cr.yp.to/chacha.html
//! [Reproducibility]: https://rust-random.github.io/book/crate-reprod.html
//! [Seeding RNGs]: https://rust-random.github.io/book/guide-seeding.html
//! [Security]: https://rust-random.github.io/book/guide-rngs.html#security
//! [Random Values]: https://rust-random.github.io/book/guide-values.html
//! [`block::Generator`]: rand_core::block::Generator
//! [`Rng`]: rand_core::Rng
//! [`SeedableRng`]: rand_core::SeedableRng
//! [`SysRng`]: https://docs.rs/rand/latest/rand/rngs/struct.SysRng.html
//! [`rand::rng`]: https://docs.rs/rand/latest/rand/fn.rng.html
//! [`rand::Rng`]: https://docs.rs/rand/latest/rand/trait.Rng.html

#![doc(
    html_logo_url = "https://www.rust-lang.org/logos/rust-logo-128x128-blk.png",
    html_favicon_url = "https://www.rust-lang.org/favicon.ico"
)]
#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![deny(missing_debug_implementations)]
#![doc(test(attr(allow(unused_variables), deny(warnings))))]
#![cfg_attr(not(feature = "std"), no_std)]

pub use rand_core;

mod chacha;
#[cfg(not(feature = "rattle"))]
mod guts;
/// rust2rattle: ChaCha çekirdeği düz `u32`'lerle; dört blok sırayla üretilir, sonuç vektörlü sürümle aynıdır.
#[cfg(feature = "rattle")]
mod guts {
    #[derive(Clone, PartialEq, Eq)]
    pub struct ChaCha {
        b: [u32; 4],
        c: [u32; 4],
        d: [u32; 4],
    }

    fn quarter(x: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
        x[a] = x[a].wrapping_add(x[b]);
        x[d] = (x[d] ^ x[a]).rotate_left(16);
        x[c] = x[c].wrapping_add(x[d]);
        x[b] = (x[b] ^ x[c]).rotate_left(12);
        x[a] = x[a].wrapping_add(x[b]);
        x[d] = (x[d] ^ x[a]).rotate_left(8);
        x[c] = x[c].wrapping_add(x[d]);
        x[b] = (x[b] ^ x[c]).rotate_left(7);
    }

    fn read_u32le(xs: &[u8]) -> u32 {
        assert_eq!(xs.len(), 4);
        u32::from(xs[0]) | (u32::from(xs[1]) << 8) | (u32::from(xs[2]) << 16) | (u32::from(xs[3]) << 24)
    }

    impl ChaCha {
        pub fn new(key: &[u8; 32], nonce: &[u8]) -> Self {
            let first = if nonce.len() == 12 { read_u32le(&nonce[0..4]) } else { 0 };
            let d = [0, first, read_u32le(&nonce[nonce.len() - 8..nonce.len() - 4]), read_u32le(&nonce[nonce.len() - 4..])];
            let word = |i: usize| read_u32le(&key[i * 4..i * 4 + 4]);
            ChaCha { b: [word(0), word(1), word(2), word(3)], c: [word(4), word(5), word(6), word(7)], d }
        }

        /// Produce 4 blocks of output, advancing the state
        pub fn refill4(&mut self, drounds: u32, out: &mut [u32; 64]) {
            let (b, c) = (self.b, self.c);
            for block in 0..4usize {
                let d = self.d;
                let start = [
                    0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574, b[0], b[1], b[2], b[3], c[0], c[1], c[2], c[3], d[0], d[1], d[2], d[3],
                ];
                let mut x: [u32; 16] = start;
                for _ in 0..drounds {
                    quarter(&mut x, 0, 4, 8, 12);
                    quarter(&mut x, 1, 5, 9, 13);
                    quarter(&mut x, 2, 6, 10, 14);
                    quarter(&mut x, 3, 7, 11, 15);
                    quarter(&mut x, 0, 5, 10, 15);
                    quarter(&mut x, 1, 6, 11, 12);
                    quarter(&mut x, 2, 7, 8, 13);
                    quarter(&mut x, 3, 4, 9, 14);
                }
                for i in 0..16usize {
                    out[block * 16 + i] = x[i].wrapping_add(start[i]);
                }
                let next = self.get_block_pos().wrapping_add(1);
                self.set_block_pos(next);
            }
        }

        pub fn set_block_pos(&mut self, value: u64) {
            self.d[1] = (value >> 32) as u32;
            self.d[0] = value as u32;
        }

        pub fn get_block_pos(&self) -> u64 {
            (u64::from(self.d[1]) << 32) | u64::from(self.d[0])
        }

        pub fn set_nonce(&mut self, value: u64) {
            self.d[3] = (value >> 32) as u32;
            self.d[2] = value as u32;
        }

        pub fn get_nonce(&self) -> u64 {
            (u64::from(self.d[3]) << 32) | u64::from(self.d[2])
        }

        pub fn get_seed(&self) -> [u8; 32] {
            let mut key = [0u8; 32];
            for i in 0..4usize {
                key[i * 4..i * 4 + 4].copy_from_slice(&self.b[i].to_le_bytes());
                key[16 + i * 4..16 + i * 4 + 4].copy_from_slice(&self.c[i].to_le_bytes());
            }
            key
        }
    }
}

pub use crate::chacha::{
    ChaCha8Core, ChaCha8Rng, ChaCha12Core, ChaCha12Rng, ChaCha20Core, ChaCha20Rng,
};

/// ChaCha with 20 rounds
pub type ChaChaRng = ChaCha20Rng;
/// ChaCha with 20 rounds, low-level interface
pub type ChaChaCore = ChaCha20Core;
