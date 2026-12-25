use super::{Either, Left, Right};
use core::iter;

macro_rules! wrap_either {
    ($value:expr => $( $tail:tt )*) => {
        match $value {
            Left(inner) => inner.map(Left) $($tail)*,
            Right(inner) => inner.map(Right) $($tail)*,
        }
    };
}

/// Iterator that maps left or right iterators to corresponding `Either`-wrapped items.
///
/// This struct is created by the [`Either::factor_into_iter`],
/// [`factor_iter`][Either::factor_iter],
/// and [`factor_iter_mut`][Either::factor_iter_mut] methods.
#[derive(Clone, Debug)]
pub struct IterEither<L, R> {
    inner: Either<L, R>,
}

impl<L, R> IterEither<L, R> {
    pub(crate) fn new(inner: Either<L, R>) -> Self {
        IterEither { inner }
    }
}

impl<L, R, A> Extend<A> for Either<L, R>
where
    L: Extend<A>,
    R: Extend<A>,
{
    fn extend<T>(&mut self, iter: T)
    where
        T: IntoIterator<Item = A>,
    {
        for_both!(self, inner => inner.extend(iter))
    }
}

impl<A, B, L, R> Extend<Either<L, R>> for (A, B)
where
    A: Extend<L>,
    B: Extend<R>,
{
    fn extend<T>(&mut self, iter: T)
    where
        T: IntoIterator<Item = Either<L, R>>,
    {
        iter.into_iter().for_each(move |item| match item {
            // TODO: use `Extend::extend_one` <https://github.com/rust-lang/rust/issues/72631>
            Left(item) => self.0.extend(iter::once(item)),
            Right(item) => self.1.extend(iter::once(item)),
        });
    }
}

/// Collects `Left` and `Right` items into separate collections
///
/// ```
/// use either::Either::*;
/// let (threes, other): (Vec<i32>, Vec<i32>) = (1..10)
///     .map(|i| if i % 3 == 0 { Left(i) } else { Right(i) })
///     .collect();
/// assert_eq!(threes, [3, 6, 9]);
/// assert_eq!(other, [1, 2, 4, 5, 7, 8]);
/// ```
impl<A, B, L, R> FromIterator<Either<L, R>> for (A, B)
where
    A: Default + Extend<L>,
    B: Default + Extend<R>,
{
    fn from_iter<T>(iter: T) -> Self
    where
        T: IntoIterator<Item = Either<L, R>>,
    {
        let mut pair = (A::default(), B::default());
        pair.extend(iter);
        pair
    }
}

/// `Either<L, R>` is an iterator if both `L` and `R` are iterators.
impl<L, R> Iterator for Either<L, R>
where
    L: Iterator,
    R: Iterator<Item = L::Item>,
{
    type Item = L::Item;

    fn next(&mut self) -> Option<Self::Item> {
        for_both!(self, inner => inner.next())
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        for_both!(self, inner => inner.size_hint())
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::fold` final; trait'inki aynı sonucu verir
    #[inline]
    fn fold<Acc, G>(self, init: Acc, f: G) -> Acc
    where
        G: FnMut(Acc, Self::Item) -> Acc,
    {
        for_both!(self, inner => inner.fold(init, f))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::for_each` final; trait'inki aynı sonucu verir
    fn for_each<F>(self, f: F)
    where
        F: FnMut(Self::Item),
    {
        for_both!(self, inner => inner.for_each(f))
    }

    #[cfg(not(feature = "r2r_kanit"))]
    fn count(self) -> usize {
        for_both!(self, inner => inner.count())
    }

    #[cfg(not(feature = "r2r_kanit"))]
    fn last(self) -> Option<Self::Item> {
        for_both!(self, inner => inner.last())
    }

    #[cfg(not(feature = "r2r_kanit"))]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        for_both!(self, inner => inner.nth(n))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::collect` final; trait'inki aynı sonucu verir
    fn collect<B>(self) -> B
    where
        B: iter::FromIterator<Self::Item>,
    {
        for_both!(self, inner => inner.collect())
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::partition` final; trait'inki aynı sonucu verir
    fn partition<B, F>(self, f: F) -> (B, B)
    where
        B: Default + Extend<Self::Item>,
        F: FnMut(&Self::Item) -> bool,
    {
        for_both!(self, inner => inner.partition(f))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::all` final; trait'inki aynı sonucu verir
    fn all<F>(&mut self, f: F) -> bool
    where
        F: FnMut(Self::Item) -> bool,
    {
        for_both!(self, inner => inner.all(f))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::any` final; trait'inki aynı sonucu verir
    fn any<F>(&mut self, f: F) -> bool
    where
        F: FnMut(Self::Item) -> bool,
    {
        for_both!(self, inner => inner.any(f))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::find` final; trait'inki aynı sonucu verir
    fn find<P>(&mut self, predicate: P) -> Option<Self::Item>
    where
        P: FnMut(&Self::Item) -> bool,
    {
        for_both!(self, inner => inner.find(predicate))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::find_map` final; trait'inki aynı sonucu verir
    fn find_map<B, F>(&mut self, f: F) -> Option<B>
    where
        F: FnMut(Self::Item) -> Option<B>,
    {
        for_both!(self, inner => inner.find_map(f))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::position` final; trait'inki aynı sonucu verir
    fn position<P>(&mut self, predicate: P) -> Option<usize>
    where
        P: FnMut(Self::Item) -> bool,
    {
        for_both!(self, inner => inner.position(predicate))
    }
}

impl<L, R> DoubleEndedIterator for Either<L, R>
where
    L: DoubleEndedIterator,
    R: DoubleEndedIterator<Item = L::Item>,
{
    fn next_back(&mut self) -> Option<Self::Item> {
        for_both!(self, inner => inner.next_back())
    }

    #[cfg(not(feature = "r2r_kanit"))]
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        for_both!(self, inner => inner.nth_back(n))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `DoubleEndedIterator::rfold` final; trait'inki aynı sonucu verir
    #[inline]
    fn rfold<Acc, G>(self, init: Acc, f: G) -> Acc
    where
        G: FnMut(Acc, Self::Item) -> Acc,
    {
        for_both!(self, inner => inner.rfold(init, f))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `DoubleEndedIterator::rfind` final; trait'inki aynı sonucu verir
    fn rfind<P>(&mut self, predicate: P) -> Option<Self::Item>
    where
        P: FnMut(&Self::Item) -> bool,
    {
        for_both!(self, inner => inner.rfind(predicate))
    }
}

impl<L, R> ExactSizeIterator for Either<L, R>
where
    L: ExactSizeIterator,
    R: ExactSizeIterator<Item = L::Item>,
{
    fn len(&self) -> usize {
        for_both!(self, inner => inner.len())
    }
}

impl<L, R> iter::FusedIterator for Either<L, R>
where
    L: iter::FusedIterator,
    R: iter::FusedIterator<Item = L::Item>,
{
}

impl<L, R> Iterator for IterEither<L, R>
where
    L: Iterator,
    R: Iterator,
{
    type Item = Either<L::Item, R::Item>;

    fn next(&mut self) -> Option<Self::Item> {
        Some(map_both!(self.inner, ref mut inner => inner.next()?))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        for_both!(self.inner, ref inner => inner.size_hint())
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::fold` final; trait'inki aynı sonucu verir
    #[inline]
    fn fold<Acc, G>(self, init: Acc, f: G) -> Acc
    where
        G: FnMut(Acc, Self::Item) -> Acc,
    {
        wrap_either!(self.inner => .fold(init, f))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::for_each` final; trait'inki aynı sonucu verir
    fn for_each<F>(self, f: F)
    where
        F: FnMut(Self::Item),
    {
        wrap_either!(self.inner => .for_each(f))
    }

    #[cfg(not(feature = "r2r_kanit"))]
    fn count(self) -> usize {
        for_both!(self.inner, inner => inner.count())
    }

    #[cfg(not(feature = "r2r_kanit"))]
    fn last(self) -> Option<Self::Item> {
        Some(map_both!(self.inner, inner => inner.last()?))
    }

    #[cfg(not(feature = "r2r_kanit"))]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        Some(map_both!(self.inner, ref mut inner => inner.nth(n)?))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::collect` final; trait'inki aynı sonucu verir
    fn collect<B>(self) -> B
    where
        B: iter::FromIterator<Self::Item>,
    {
        wrap_either!(self.inner => .collect())
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::partition` final; trait'inki aynı sonucu verir
    fn partition<B, F>(self, f: F) -> (B, B)
    where
        B: Default + Extend<Self::Item>,
        F: FnMut(&Self::Item) -> bool,
    {
        wrap_either!(self.inner => .partition(f))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::all` final; trait'inki aynı sonucu verir
    fn all<F>(&mut self, f: F) -> bool
    where
        F: FnMut(Self::Item) -> bool,
    {
        wrap_either!(&mut self.inner => .all(f))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::any` final; trait'inki aynı sonucu verir
    fn any<F>(&mut self, f: F) -> bool
    where
        F: FnMut(Self::Item) -> bool,
    {
        wrap_either!(&mut self.inner => .any(f))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::find` final; trait'inki aynı sonucu verir
    fn find<P>(&mut self, predicate: P) -> Option<Self::Item>
    where
        P: FnMut(&Self::Item) -> bool,
    {
        wrap_either!(&mut self.inner => .find(predicate))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::find_map` final; trait'inki aynı sonucu verir
    fn find_map<B, F>(&mut self, f: F) -> Option<B>
    where
        F: FnMut(Self::Item) -> Option<B>,
    {
        wrap_either!(&mut self.inner => .find_map(f))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `Iterator::position` final; trait'inki aynı sonucu verir
    fn position<P>(&mut self, predicate: P) -> Option<usize>
    where
        P: FnMut(Self::Item) -> bool,
    {
        wrap_either!(&mut self.inner => .position(predicate))
    }
}

impl<L, R> DoubleEndedIterator for IterEither<L, R>
where
    L: DoubleEndedIterator,
    R: DoubleEndedIterator,
{
    fn next_back(&mut self) -> Option<Self::Item> {
        Some(map_both!(self.inner, ref mut inner => inner.next_back()?))
    }

    #[cfg(not(feature = "r2r_kanit"))]
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        Some(map_both!(self.inner, ref mut inner => inner.nth_back(n)?))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `DoubleEndedIterator::rfold` final; trait'inki aynı sonucu verir
    #[inline]
    fn rfold<Acc, G>(self, init: Acc, f: G) -> Acc
    where
        G: FnMut(Acc, Self::Item) -> Acc,
    {
        wrap_either!(self.inner => .rfold(init, f))
    }

    #[cfg(not(feature = "rattle"))] // rattle-tr: Rattle'da `DoubleEndedIterator::rfind` final; trait'inki aynı sonucu verir
    fn rfind<P>(&mut self, predicate: P) -> Option<Self::Item>
    where
        P: FnMut(&Self::Item) -> bool,
    {
        wrap_either!(&mut self.inner => .rfind(predicate))
    }
}

impl<L, R> ExactSizeIterator for IterEither<L, R>
where
    L: ExactSizeIterator,
    R: ExactSizeIterator,
{
    fn len(&self) -> usize {
        for_both!(self.inner, ref inner => inner.len())
    }
}

impl<L, R> iter::FusedIterator for IterEither<L, R>
where
    L: iter::FusedIterator,
    R: iter::FusedIterator,
{
}
