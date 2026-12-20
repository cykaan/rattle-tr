#![no_std]
#![doc = include_str!("../README.md")]
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/RustCrypto/media/6ee8e381/logo.svg",
    html_favicon_url = "https://raw.githubusercontent.com/RustCrypto/media/6ee8e381/logo.svg"
)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs, unreachable_pub)]
#![cfg_attr(
    any(
        sha2_backend = "riscv-zknh",
        sha2_256_backend = "riscv-zknh",
        sha2_512_backend = "riscv-zknh",
    ),
    feature(riscv_ext_intrinsics)
)]
#![allow(clippy::needless_range_loop)]

pub use digest::{self, Digest};


/// Block-level types
pub mod block_api;

#[rustfmt::skip]
mod consts;
mod sha256;
mod sha512;

digest::buffer_fixed!(
    /// SHA-256 hasher.
    pub struct Sha256(block_api::Sha256Core);
    oid: "2.16.840.1.101.3.4.2.1";
    impl: FixedHashTraits;
);
digest::buffer_fixed!(
    /// SHA-384 hasher.
    pub struct Sha384(block_api::Sha384Core);
    oid: "2.16.840.1.101.3.4.2.2";
    impl: FixedHashTraits;
);
digest::buffer_fixed!(
    /// SHA-512 hasher.
    pub struct Sha512(block_api::Sha512Core);
    oid: "2.16.840.1.101.3.4.2.3";
    impl: FixedHashTraits;
);
digest::buffer_fixed!(
    /// SHA-224 hasher.
    pub struct Sha224(block_api::Sha224Core);
    oid: "2.16.840.1.101.3.4.2.4";
    impl: FixedHashTraits;
);
digest::buffer_fixed!(
    /// SHA-512/224 hasher.
    pub struct Sha512_224(block_api::Sha512_224Core);
    oid: "2.16.840.1.101.3.4.2.5";
    impl: FixedHashTraits;
);
digest::buffer_fixed!(
    /// SHA-512/256 hasher.
    pub struct Sha512_256(block_api::Sha512_256Core);
    oid: "2.16.840.1.101.3.4.2.6";
    impl: FixedHashTraits;
);

/// rattle-tr: bilinen sonuçlarla karşılaştıran testler; Rattle'da `rattle_test` bunları çalıştırır.
#[cfg(test)]
mod rattle_testleri {
    use super::{Digest, Sha224, Sha256, Sha384, Sha512, Sha512_224, Sha512_256};
    use digest::common::hazmat::SerializableState;

    fn onaltilik(b: &[u8]) -> [u8; 128] {
        let rakam = b"0123456789abcdef";
        let mut s = [b' '; 128];
        for i in 0..b.len() {
            s[2 * i] = rakam[(b[i] >> 4) as usize];
            s[2 * i + 1] = rakam[(b[i] & 15) as usize];
        }
        s
    }

    fn ayni(b: &[u8], beklenen: &str) {
        let s = onaltilik(b);
        assert_eq!(&s[..beklenen.len()], beklenen.as_bytes());
        assert_eq!(2 * b.len(), beklenen.len());
    }

    #[test]
    fn abc_tum_turler() {
        ayni(&Sha224::digest(b"abc"), "23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7");
        ayni(&Sha256::digest(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        ayni(&Sha384::digest(b"abc"), "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7");
        ayni(&Sha512::digest(b"abc"), "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f");
        ayni(&Sha512_224::digest(b"abc"), "4634270f707b6a54daae7530460842e20e37ed265ceee9a43e8924aa");
        ayni(&Sha512_256::digest(b"abc"), "53048e2681941ef99b2e29b76b4c7dabe4c2d0c634fc6d46e0e2f13107e7af23");
    }

    #[test]
    fn bos_girdi() {
        ayni(&Sha256::digest(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    #[test]
    fn parca_parca_bin_a() {
        let mut h = Sha256::new();
        for _ in 0..10 {
            Digest::update(&mut h, [b'a'; 100]);
        }
        ayni(&h.finalize(), "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3");
    }

    #[test]
    fn durum_kaydet_surdur() {
        let mut h = Sha512::new();
        Digest::update(&mut h, b"ab");
        let kayit = h.serialize();
        let mut g = Sha512::deserialize(&kayit).unwrap();
        Digest::update(&mut g, b"c");
        assert_eq!(g.finalize(), Sha512::digest(b"abc"));
    }
}
