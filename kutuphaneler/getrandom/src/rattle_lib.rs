//! rattle-tr: getrandom'ın Rattle sürümü (Bazel'de `root`). Asıl crate Linux'ta rastgele baytları kendi yazdığı
//! ham sistem çağrısıyla (`asm!`) ve başlatılmamış bellek dilimleriyle alıyor; Rattle'da ikisi de yok. Burada aynı
//! arayüz Rattle std'nin `std::os::linux::getrandom` sarmalayıcısı üstüne kurulu: Linux'un `getrandom(2)`
//! çağrısı, bayraksız (gerekirse havuz dolana kadar bekler), kısa okuma ve `EINTR` döngüyle tamamlanır.
//! Yarı-rastgele yedek yok: çağrı başarısızsa hata döner.
//!
//! Eksik: `fill_uninit` (başlatılmamış dilimden `&mut [u8]` yapmak boyutsuz ham işaretçi ister).
//! Rust'ta sınamak için: `--features rattle-dene` bu dosyayı `rattle_dene` alt modülü olarak derler; orada
//! sistem çağrısı `/dev/urandom`'dan okur (`rattle_sys_dene.rs`).

// `std`'yi kök modüle bağlar; alt modüller onu `super::std` diye anar (Rust'taki `rattle_dene` alt modülünde de).
extern crate std;

mod error;

pub use self::error::{Error, RawOsError};

#[cfg(feature = "sys_rng")]
pub use rand_core;

#[cfg_attr(feature = "rattle-dene", path = "rattle_sys_dene.rs")]
#[cfg_attr(not(feature = "rattle-dene"), path = "rattle_sys.rs")]
mod sys;

/// Linux'un "sistem çağrısı kesildi" hatası.
const EINTR: i32 = 4;

/// `dest`'i işletim sisteminin rastgele baytlarıyla doldurur.
#[inline]
pub fn fill(dest: &mut [u8]) -> Result<(), Error> {
    let mut start = 0;
    while start < dest.len() {
        let got = sys::getrandom(&mut dest[start..]);
        if got < 0 {
            let errno = got.unsigned_abs() as i32;
            if errno == EINTR {
                continue;
            }
            return Err(Error::from_errno(errno));
        }
        if got == 0 {
            // Boş olmayan bir istek için 0 bayt: Linux'ta olmaz; sonsuz döngü yerine hata.
            return Err(Error::UNEXPECTED);
        }
        start += got as usize;
    }
    Ok(())
}

/// Rastgele bir `u32`.
#[inline]
pub fn u32() -> Result<u32, Error> {
    let mut bytes = [0u8; 4];
    fill(&mut bytes)?;
    Ok(u32::from_ne_bytes(bytes))
}

/// Rastgele bir `u64`.
#[inline]
pub fn u64() -> Result<u64, Error> {
    let mut bytes = [0u8; 8];
    fill(&mut bytes)?;
    Ok(u64::from_ne_bytes(bytes))
}

/// Asıl: `error_std_impls.rs`.
#[cfg(feature = "std")]
impl From<Error> for std::io::Error {
    fn from(err: Error) -> Self {
        match err.raw_os_error() {
            Some(errno) => std::io::Error::from_raw_os_error(errno),
            None => std::io::Error::other(err),
        }
    }
}

/// Asıl: `sys_rng.rs`. İşletim sisteminin rastgele sayı üreteci.
#[cfg(feature = "sys_rng")]
#[derive(Clone, Copy, Debug, Default)]
pub struct SysRng;

#[cfg(feature = "sys_rng")]
impl rand_core::TryRng for SysRng {
    type Error = Error;

    #[inline]
    fn try_next_u32(&mut self) -> Result<u32, Error> {
        u32()
    }

    #[inline]
    fn try_next_u64(&mut self) -> Result<u64, Error> {
        u64()
    }

    #[inline]
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Error> {
        fill(dest)
    }
}

#[cfg(feature = "sys_rng")]
impl rand_core::TryCryptoRng for SysRng {}

#[cfg(test)]
mod rattle_testleri {
    #[test]
    fn doldurur_ve_tekrarlamaz() {
        let (mut a, mut b) = ([0u8; 64], [0u8; 64]);
        super::fill(&mut a).unwrap();
        super::fill(&mut b).unwrap();
        assert_ne!(a, b);
        assert_ne!(a, [0u8; 64]);
    }

    #[test]
    fn bos_dilim() {
        super::fill(&mut []).unwrap();
    }

    #[test]
    fn buyuk_dilim_tamamen_dolar() {
        // Linux tek çağrıda en çok ~32 MiB verir; döngü kalanını ister. Son 4 KiB'ın sıfır kalmaması dolduğunu gösterir.
        let mut big = super::std::vec![0u8; 1 << 20];
        super::fill(&mut big).unwrap();
        assert!(big[big.len() - 4096..].iter().any(|&x| x != 0));
    }

    #[test]
    fn sayilar() {
        let xs: super::std::vec::Vec<u64> = (0..8).map(|_| super::u64().unwrap()).collect();
        assert!(xs.windows(2).any(|w| w[0] != w[1]));
        let _ = super::u32().unwrap();
    }

    #[test]
    fn hata_kodu_korunur() {
        let e = super::Error::from_errno(22);
        assert_eq!(e.raw_os_error(), Some(22));
    }
}
