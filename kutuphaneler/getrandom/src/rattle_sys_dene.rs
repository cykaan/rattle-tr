//! rattle-tr: yalnız Rust'ta sınama (`--features rattle-dene`): Rattle std'nin çağrısı yerine `/dev/urandom`.
//! Dönüş biçimi aynı: okunan bayt sayısı ya da eksi hata kodu.

pub(crate) fn getrandom(buffer: &mut [u8]) -> isize {
    use super::std::io::Read;
    match super::std::fs::File::open("/dev/urandom").and_then(|mut f| f.read(buffer)) {
        Ok(n) => n as isize,
        Err(e) => -(e.raw_os_error().unwrap_or(5) as isize),
    }
}
