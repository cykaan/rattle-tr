//! Ham işaretçisiz arama (rattle-tr, Rattle derlemesi); belgeler asıl dosyada.
#![allow(missing_docs)]

// rattle-tr: `memchr.rs`'in Rattle derlemesindeki karşılığı: aynı fonksiyonlar ve yineleyiciler, ham
// işaretçisiz (`crate::guvenli`). Belgeler ve örnekler `memchr.rs`'te.

use core::iter::Rev;

use crate::guvenli::{self, Iter};

#[inline]
pub fn memchr(needle: u8, haystack: &[u8]) -> Option<usize> {
    guvenli::fwd(haystack, 0, haystack.len(), |b| b == needle)
}

#[inline]
pub fn memrchr(needle: u8, haystack: &[u8]) -> Option<usize> {
    guvenli::rev(haystack, 0, haystack.len(), |b| b == needle)
}

#[inline]
pub fn memchr2(needle1: u8, needle2: u8, haystack: &[u8]) -> Option<usize> {
    guvenli::fwd(haystack, 0, haystack.len(), |b| b == needle1 || b == needle2)
}

#[inline]
pub fn memrchr2(needle1: u8, needle2: u8, haystack: &[u8]) -> Option<usize> {
    guvenli::rev(haystack, 0, haystack.len(), |b| b == needle1 || b == needle2)
}

#[inline]
pub fn memchr3(
    needle1: u8,
    needle2: u8,
    needle3: u8,
    haystack: &[u8],
) -> Option<usize> {
    guvenli::fwd(haystack, 0, haystack.len(), |b| {
        b == needle1 || b == needle2 || b == needle3
    })
}

#[inline]
pub fn memrchr3(
    needle1: u8,
    needle2: u8,
    needle3: u8,
    haystack: &[u8],
) -> Option<usize> {
    guvenli::rev(haystack, 0, haystack.len(), |b| {
        b == needle1 || b == needle2 || b == needle3
    })
}

#[inline]
pub fn memchr_iter<'h>(needle: u8, haystack: &'h [u8]) -> Memchr<'h> {
    Memchr::new(needle, haystack)
}

#[inline]
pub fn memrchr_iter(needle: u8, haystack: &[u8]) -> Rev<Memchr<'_>> {
    Memchr::new(needle, haystack).rev()
}

#[inline]
pub fn memchr2_iter<'h>(
    needle1: u8,
    needle2: u8,
    haystack: &'h [u8],
) -> Memchr2<'h> {
    Memchr2::new(needle1, needle2, haystack)
}

#[inline]
pub fn memrchr2_iter(
    needle1: u8,
    needle2: u8,
    haystack: &[u8],
) -> Rev<Memchr2<'_>> {
    Memchr2::new(needle1, needle2, haystack).rev()
}

#[inline]
pub fn memchr3_iter<'h>(
    needle1: u8,
    needle2: u8,
    needle3: u8,
    haystack: &'h [u8],
) -> Memchr3<'h> {
    Memchr3::new(needle1, needle2, needle3, haystack)
}

#[inline]
pub fn memrchr3_iter(
    needle1: u8,
    needle2: u8,
    needle3: u8,
    haystack: &[u8],
) -> Rev<Memchr3<'_>> {
    Memchr3::new(needle1, needle2, needle3, haystack).rev()
}

#[derive(Clone, Debug)]
pub struct Memchr<'h> {
    needle1: u8,
    it: Iter<'h>,
}

impl<'h> Memchr<'h> {
    #[inline]
    pub fn new(needle1: u8, haystack: &'h [u8]) -> Memchr<'h> {
        Memchr { needle1, it: Iter::new(haystack) }
    }
}

impl<'h> Iterator for Memchr<'h> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        let n = self.needle1;
        self.it.next(|b| b == n)
    }

    // rattle-tr: `count` kısayolu yok: Rattle'da `Iterator::count`'un sözleşmesi var, varsayılanı
    // (`next` ile sayan) onu kendiliğinden karşılıyor.

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.it.size_hint()
    }
}

impl<'h> DoubleEndedIterator for Memchr<'h> {
    #[inline]
    fn next_back(&mut self) -> Option<usize> {
        let n = self.needle1;
        self.it.next_back(|b| b == n)
    }
}

impl<'h> core::iter::FusedIterator for Memchr<'h> {}

#[derive(Clone, Debug)]
pub struct Memchr2<'h> {
    needle1: u8,
    needle2: u8,
    it: Iter<'h>,
}

impl<'h> Memchr2<'h> {
    #[inline]
    pub fn new(needle1: u8, needle2: u8, haystack: &'h [u8]) -> Memchr2<'h> {
        Memchr2 { needle1, needle2, it: Iter::new(haystack) }
    }
}

impl<'h> Iterator for Memchr2<'h> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        let (n1, n2) = (self.needle1, self.needle2);
        self.it.next(|b| b == n1 || b == n2)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.it.size_hint()
    }
}

impl<'h> DoubleEndedIterator for Memchr2<'h> {
    #[inline]
    fn next_back(&mut self) -> Option<usize> {
        let (n1, n2) = (self.needle1, self.needle2);
        self.it.next_back(|b| b == n1 || b == n2)
    }
}

impl<'h> core::iter::FusedIterator for Memchr2<'h> {}

#[derive(Clone, Debug)]
pub struct Memchr3<'h> {
    needle1: u8,
    needle2: u8,
    needle3: u8,
    it: Iter<'h>,
}

impl<'h> Memchr3<'h> {
    #[inline]
    pub fn new(
        needle1: u8,
        needle2: u8,
        needle3: u8,
        haystack: &'h [u8],
    ) -> Memchr3<'h> {
        Memchr3 { needle1, needle2, needle3, it: Iter::new(haystack) }
    }
}

impl<'h> Iterator for Memchr3<'h> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        let (n1, n2, n3) = (self.needle1, self.needle2, self.needle3);
        self.it.next(|b| b == n1 || b == n2 || b == n3)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.it.size_hint()
    }
}

impl<'h> DoubleEndedIterator for Memchr3<'h> {
    #[inline]
    fn next_back(&mut self) -> Option<usize> {
        let (n1, n2, n3) = (self.needle1, self.needle2, self.needle3);
        self.it.next_back(|b| b == n1 || b == n2 || b == n3)
    }
}

impl<'h> core::iter::FusedIterator for Memchr3<'h> {}
