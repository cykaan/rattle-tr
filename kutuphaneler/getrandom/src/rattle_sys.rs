//! rattle-tr: Rattle std'nin Linux `getrandom(2)` sarmalayıcısı (`library/std/src/os/linux.rt`). Dönen değer
//! okunan bayt sayısı ya da eksi hata kodu.

#[inline]
pub(crate) fn getrandom(buffer: &mut [u8]) -> isize {
    super::std::os::linux::getrandom(buffer, 0)
}
