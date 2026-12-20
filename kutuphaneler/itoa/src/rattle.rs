//! rattle-tr: itoa'nın Rattle kökü. Asıl `lib.rs` başlatılmamış bellek (`MaybeUninit`), ham işaretçi ve
//! tip parametresine dayanan dizi boyu kullanıyor; Rattle bunları kabul etmiyor. Aynı genel API burada
//! güvenli kodla yazıldı: `Buffer::new`, `Buffer::format`, mühürlü `Integer` ve `Integer::MAX_STR_LEN`.

#![no_std]

/// Biçimlenen sayının yazıldığı yer (en uzun sayı `i128::MIN`, 40 karakter).
pub struct Buffer {
    bytes: [u8; 40],
}

impl Default for Buffer {
    #[inline]
    fn default() -> Buffer {
        Buffer::new()
    }
}

impl Copy for Buffer {}

impl Clone for Buffer {
    #[inline]
    fn clone(&self) -> Self {
        Buffer::new()
    }
}

impl Buffer {
    #[inline]
    pub fn new() -> Buffer {
        Buffer { bytes: [b'0'; 40] }
    }

    /// Sayıyı yazar ve yazılan metni döndürür.
    pub fn format<I: Integer>(&mut self, i: I) -> &str {
        let start = i.write(&mut self.bytes);
        match core::str::from_utf8(&self.bytes[start..]) {
            Ok(text) => text,
            Err(_) => "",
        }
    }
}

/// [`Buffer`]'a yazılabilen tamsayı.
pub trait Integer: private::Sealed {
    /// Bu türün en uzun yazımı.
    const MAX_STR_LEN: usize;
}

mod private {
    pub trait Sealed: Copy {
        /// Rakamları dizinin sonuna yazar, başladığı yeri döndürür.
        fn write(self, buf: &mut [u8; 40]) -> usize;
    }
}

fn write_u128(mut value: u128, buf: &mut [u8; 40]) -> usize {
    let mut pos = 40;
    loop {
        pos -= 1;
        buf[pos] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            return pos;
        }
    }
}

fn write_u64(mut value: u64, buf: &mut [u8; 40]) -> usize {
    let mut pos = 40;
    loop {
        pos -= 1;
        buf[pos] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            return pos;
        }
    }
}

macro_rules! unsigned {
    ($($t:ident $len:literal $via:ident $wide:ident;)*) => {$(
        impl Integer for $t {
            const MAX_STR_LEN: usize = $len;
        }
        impl private::Sealed for $t {
            #[inline]
            fn write(self, buf: &mut [u8; 40]) -> usize {
                $via(self as $wide, buf)
            }
        }
    )*};
}

macro_rules! signed {
    ($($t:ident $len:literal $via:ident $wide:ident;)*) => {$(
        impl Integer for $t {
            const MAX_STR_LEN: usize = $len;
        }
        impl private::Sealed for $t {
            #[inline]
            fn write(self, buf: &mut [u8; 40]) -> usize {
                let pos = $via(self.unsigned_abs() as $wide, buf);
                if self < 0 {
                    buf[pos - 1] = b'-';
                    pos - 1
                } else {
                    pos
                }
            }
        }
    )*};
}

unsigned! {
    u8 3 write_u64 u64;
    u16 5 write_u64 u64;
    u32 10 write_u64 u64;
    u64 20 write_u64 u64;
    usize 20 write_u64 u64;
    u128 39 write_u128 u128;
}

signed! {
    i8 4 write_u64 u64;
    i16 6 write_u64 u64;
    i32 11 write_u64 u64;
    i64 20 write_u64 u64;
    isize 20 write_u64 u64;
    i128 40 write_u128 u128;
}

#[cfg(test)]
mod tests {
    use super::{Buffer, Integer};

    fn yaz<I: Integer>(i: I) -> [u8; 40] {
        let mut b = Buffer::new();
        let s = b.format(i);
        let mut out = [b' '; 40];
        out[..s.len()].copy_from_slice(s.as_bytes());
        out
    }

    fn ayni(a: [u8; 40], b: &str) {
        assert_eq!(&a[..b.len()], b.as_bytes());
        if b.len() < 40 {
            assert_eq!(a[b.len()], b' ');
        }
    }

    #[test]
    fn sayilar() {
        ayni(yaz(0u8), "0");
        ayni(yaz(255u8), "255");
        ayni(yaz(-128i8), "-128");
        ayni(yaz(1234u32), "1234");
        ayni(yaz(-1i32), "-1");
        ayni(yaz(u64::MAX), "18446744073709551615");
        ayni(yaz(i64::MIN), "-9223372036854775808");
        ayni(yaz(u128::MAX), "340282366920938463463374607431768211455");
        ayni(yaz(i128::MIN), "-170141183460469231731687303715884105728");
    }

    #[test]
    fn en_uzun() {
        assert_eq!(<u8 as Integer>::MAX_STR_LEN, 3);
        assert_eq!(<i128 as Integer>::MAX_STR_LEN, 40);
    }
}
