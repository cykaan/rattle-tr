//! Ham işaretçisiz arama (rattle-tr, Rattle derlemesi); belgeler asıl dosyada.
#![allow(missing_docs)]

// rattle-tr: `memchr.rs`'in (bu klasördeki) Rattle derlemesindeki karşılığı: `One`, `Two`, `Three` ve
// yineleyicileri aynı, ham işaretçisiz (`crate::guvenli`). `find_raw`/`rfind_raw`/`count_raw` burada
// yok; ham işaretçi isteyen kod Rattle'da kanıtlanamıyor. Belgeler asıl dosyada.

use crate::guvenli::{self, Iter};

/// Finds all occurrences of a single byte in a haystack.
#[derive(Clone, Copy, Debug)]
pub struct One {
    s1: u8,
}

impl One {
    #[inline]
    pub fn new(needle: u8) -> One {
        One { s1: needle }
    }

    #[inline]
    pub fn find(&self, haystack: &[u8]) -> Option<usize> {
        let n = self.s1;
        guvenli::fwd(haystack, 0, haystack.len(), |b| b == n)
    }

    #[inline]
    pub fn rfind(&self, haystack: &[u8]) -> Option<usize> {
        let n = self.s1;
        guvenli::rev(haystack, 0, haystack.len(), |b| b == n)
    }

    #[inline]
    pub fn count(&self, haystack: &[u8]) -> usize {
        let n = self.s1;
        guvenli::count(haystack, 0, haystack.len(), |b| b == n)
    }

    #[inline]
    pub fn iter<'a, 'h>(&'a self, haystack: &'h [u8]) -> OneIter<'a, 'h> {
        OneIter { searcher: self, it: Iter::new(haystack) }
    }
}

#[derive(Clone, Debug)]
pub struct OneIter<'a, 'h> {
    searcher: &'a One,
    it: Iter<'h>,
}

impl<'a, 'h> Iterator for OneIter<'a, 'h> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        let n = self.searcher.s1;
        self.it.next(|b| b == n)
    }

    // rattle-tr: `count` kısayolu yok: Rattle'da `Iterator::count`'un sözleşmesi var, varsayılanı
    // (`next` ile sayan) onu kendiliğinden karşılıyor.

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.it.size_hint()
    }
}

impl<'a, 'h> DoubleEndedIterator for OneIter<'a, 'h> {
    #[inline]
    fn next_back(&mut self) -> Option<usize> {
        let n = self.searcher.s1;
        self.it.next_back(|b| b == n)
    }
}

/// Finds all occurrences of two bytes in a haystack.
#[derive(Clone, Copy, Debug)]
pub struct Two {
    s1: u8,
    s2: u8,
}

impl Two {
    #[inline]
    pub fn new(needle1: u8, needle2: u8) -> Two {
        Two { s1: needle1, s2: needle2 }
    }

    #[inline]
    pub fn find(&self, haystack: &[u8]) -> Option<usize> {
        let (n1, n2) = (self.s1, self.s2);
        guvenli::fwd(haystack, 0, haystack.len(), |b| b == n1 || b == n2)
    }

    #[inline]
    pub fn rfind(&self, haystack: &[u8]) -> Option<usize> {
        let (n1, n2) = (self.s1, self.s2);
        guvenli::rev(haystack, 0, haystack.len(), |b| b == n1 || b == n2)
    }

    #[inline]
    pub fn iter<'a, 'h>(&'a self, haystack: &'h [u8]) -> TwoIter<'a, 'h> {
        TwoIter { searcher: self, it: Iter::new(haystack) }
    }
}

#[derive(Clone, Debug)]
pub struct TwoIter<'a, 'h> {
    searcher: &'a Two,
    it: Iter<'h>,
}

impl<'a, 'h> Iterator for TwoIter<'a, 'h> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        let (n1, n2) = (self.searcher.s1, self.searcher.s2);
        self.it.next(|b| b == n1 || b == n2)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.it.size_hint()
    }
}

impl<'a, 'h> DoubleEndedIterator for TwoIter<'a, 'h> {
    #[inline]
    fn next_back(&mut self) -> Option<usize> {
        let (n1, n2) = (self.searcher.s1, self.searcher.s2);
        self.it.next_back(|b| b == n1 || b == n2)
    }
}

/// Finds all occurrences of three bytes in a haystack.
#[derive(Clone, Copy, Debug)]
pub struct Three {
    s1: u8,
    s2: u8,
    s3: u8,
}

impl Three {
    #[inline]
    pub fn new(needle1: u8, needle2: u8, needle3: u8) -> Three {
        Three { s1: needle1, s2: needle2, s3: needle3 }
    }

    #[inline]
    pub fn find(&self, haystack: &[u8]) -> Option<usize> {
        let (n1, n2, n3) = (self.s1, self.s2, self.s3);
        guvenli::fwd(haystack, 0, haystack.len(), |b| {
            b == n1 || b == n2 || b == n3
        })
    }

    #[inline]
    pub fn rfind(&self, haystack: &[u8]) -> Option<usize> {
        let (n1, n2, n3) = (self.s1, self.s2, self.s3);
        guvenli::rev(haystack, 0, haystack.len(), |b| {
            b == n1 || b == n2 || b == n3
        })
    }

    #[inline]
    pub fn iter<'a, 'h>(&'a self, haystack: &'h [u8]) -> ThreeIter<'a, 'h> {
        ThreeIter { searcher: self, it: Iter::new(haystack) }
    }
}

#[derive(Clone, Debug)]
pub struct ThreeIter<'a, 'h> {
    searcher: &'a Three,
    it: Iter<'h>,
}

impl<'a, 'h> Iterator for ThreeIter<'a, 'h> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        let s = self.searcher;
        let (n1, n2, n3) = (s.s1, s.s2, s.s3);
        self.it.next(|b| b == n1 || b == n2 || b == n3)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.it.size_hint()
    }
}

impl<'a, 'h> DoubleEndedIterator for ThreeIter<'a, 'h> {
    #[inline]
    fn next_back(&mut self) -> Option<usize> {
        let s = self.searcher;
        let (n1, n2, n3) = (s.s1, s.s2, s.s3);
        self.it.next_back(|b| b == n1 || b == n2 || b == n3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    define_memchr_quickcheck!(super, try_new);

    #[test]
    fn forward_one() {
        crate::tests::memchr::Runner::new(1).forward_iter(
            |haystack, needles| {
                Some(One::new(needles[0]).iter(haystack).collect())
            },
        )
    }

    #[test]
    fn reverse_one() {
        crate::tests::memchr::Runner::new(1).reverse_iter(
            |haystack, needles| {
                Some(One::new(needles[0]).iter(haystack).rev().collect())
            },
        )
    }

    #[test]
    fn count_one() {
        crate::tests::memchr::Runner::new(1).count_iter(|haystack, needles| {
            Some(One::new(needles[0]).iter(haystack).count())
        })
    }

    #[test]
    fn forward_two() {
        crate::tests::memchr::Runner::new(2).forward_iter(
            |haystack, needles| {
                let n1 = needles.get(0).copied()?;
                let n2 = needles.get(1).copied()?;
                Some(Two::new(n1, n2).iter(haystack).collect())
            },
        )
    }

    #[test]
    fn reverse_two() {
        crate::tests::memchr::Runner::new(2).reverse_iter(
            |haystack, needles| {
                let n1 = needles.get(0).copied()?;
                let n2 = needles.get(1).copied()?;
                Some(Two::new(n1, n2).iter(haystack).rev().collect())
            },
        )
    }

    #[test]
    fn forward_three() {
        crate::tests::memchr::Runner::new(3).forward_iter(
            |haystack, needles| {
                let n1 = needles.get(0).copied()?;
                let n2 = needles.get(1).copied()?;
                let n3 = needles.get(2).copied()?;
                Some(Three::new(n1, n2, n3).iter(haystack).collect())
            },
        )
    }

    #[test]
    fn reverse_three() {
        crate::tests::memchr::Runner::new(3).reverse_iter(
            |haystack, needles| {
                let n1 = needles.get(0).copied()?;
                let n2 = needles.get(1).copied()?;
                let n3 = needles.get(2).copied()?;
                Some(Three::new(n1, n2, n3).iter(haystack).rev().collect())
            },
        )
    }

    // This was found by quickcheck in the course of refactoring this crate
    // after memchr 2.5.0.
    #[test]
    fn regression_double_ended_iterator() {
        let finder = One::new(b'a');
        let haystack = "a";
        let mut it = finder.iter(haystack.as_bytes());
        assert_eq!(Some(0), it.next());
        assert_eq!(None, it.next_back());
    }

    // This regression test was caught by ripgrep's test suite on i686 when
    // upgrading to memchr 2.6. Namely, something about the \x0B bytes here
    // screws with the SWAR counting approach I was using. This regression test
    // prompted me to remove the SWAR counting approach and just replace it
    // with a byte-at-a-time loop.
    #[test]
    fn regression_count_new_lines() {
        let haystack = "01234567\x0b\n\x0b\n\x0b\n\x0b\nx";
        let count = One::new(b'\n').count(haystack.as_bytes());
        assert_eq!(4, count);
    }

    // A test[1] that failed on some big endian targets after a perf
    // improvement was merged[2].
    //
    // At first it seemed like the test suite somehow missed the regression,
    // but in actuality, CI was not running tests with `cross` but instead with
    // `cargo` specifically. This is because those steps were using `cargo`
    // instead of `${{ env.CARGO }}`. So adding this regression test doesn't
    // really help catch that class of failure, but we add it anyway for good
    // measure.
    //
    // [1]: https://github.com/BurntSushi/memchr/issues/152
    // [2]: https://github.com/BurntSushi/memchr/pull/151
    #[test]
    fn regression_big_endian1() {
        assert_eq!(One::new(b':').find(b"1:23"), Some(1));
    }

    // Interestingly, I couldn't get `regression_big_endian1` to fail for me
    // on the `powerpc64-unknown-linux-gnu` target. But I found another case
    // through quickcheck that does.
    #[test]
    fn regression_big_endian2() {
        let data = [0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(One::new(b'\x00').find(&data), Some(0));
    }
}
