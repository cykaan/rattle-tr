// rattle-tr: Rattle derlemesi için ham işaretçisiz arama. Asıl kod `*const u8` ile yürüyor; Rattle onun
// güvenliğini elle kanıt (proofs/) olmadan kanıtlayamıyor. Bu dosya aynı işi dilim indeksiyle yapıyor:
// `memchr`, `arch::all::memchr` ve `memmem` Rattle derlemesinde bunu kullanıyor.

/// `haystack[start..end]` içinde `hit` tutan ilk bayt.
pub(crate) fn fwd(
    haystack: &[u8],
    start: usize,
    end: usize,
    hit: impl Fn(u8) -> bool,
) -> Option<usize> {
    let mut i = start;
    while i < end {
        if hit(haystack[i]) {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// `haystack[start..end]` içinde `hit` tutan son bayt.
pub(crate) fn rev(
    haystack: &[u8],
    start: usize,
    end: usize,
    hit: impl Fn(u8) -> bool,
) -> Option<usize> {
    let mut i = end;
    while i > start {
        i -= 1;
        if hit(haystack[i]) {
            return Some(i);
        }
    }
    None
}

/// `haystack[start..end]` içinde `hit` tutan baytların sayısı.
pub(crate) fn count(
    haystack: &[u8],
    start: usize,
    end: usize,
    hit: impl Fn(u8) -> bool,
) -> usize {
    let mut n = 0;
    let mut i = start;
    while i < end {
        if hit(haystack[i]) {
            n += 1;
        }
        i += 1;
    }
    n
}

/// İki uçtan yürünen arama: `[start, end)` henüz bakılmamış kısım.
#[derive(Clone, Debug)]
pub(crate) struct Iter<'h> {
    haystack: &'h [u8],
    start: usize,
    end: usize,
}

impl<'h> Iter<'h> {
    pub(crate) fn new(haystack: &'h [u8]) -> Iter<'h> {
        Iter { haystack, start: 0, end: haystack.len() }
    }

    pub(crate) fn next(&mut self, hit: impl Fn(u8) -> bool) -> Option<usize> {
        let i = fwd(self.haystack, self.start, self.end, hit)?;
        self.start = i + 1;
        Some(i)
    }

    pub(crate) fn next_back(
        &mut self,
        hit: impl Fn(u8) -> bool,
    ) -> Option<usize> {
        let i = rev(self.haystack, self.start, self.end, hit)?;
        self.end = i;
        Some(i)
    }

    pub(crate) fn count(self, hit: impl Fn(u8) -> bool) -> usize {
        count(self.haystack, self.start, self.end, hit)
    }

    pub(crate) fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.end - self.start))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iki_uctan() {
        let h = b"a.b.c";
        let mut it = Iter::new(h);
        assert_eq!(it.next(|b| b == b'.'), Some(1));
        assert_eq!(it.next_back(|b| b == b'.'), Some(3));
        assert_eq!(it.clone().count(|b| b == b'.'), 0);
        assert_eq!(it.next(|b| b == b'.'), None);
        assert_eq!(rev(h, 0, 5, |b| b == b'a'), Some(0));
        assert_eq!(count(h, 0, 5, |b| b != b'.'), 3);
    }
}
