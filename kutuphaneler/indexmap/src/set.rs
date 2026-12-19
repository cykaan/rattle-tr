//! `IndexSet`: ekleme sırasını koruyan küme (değeri `()` olan `IndexMap`).

use core::fmt;
use core::hash::{BuildHasher, Hash};
use core::ops::Index;
use std::collections::hash_map::RandomState;

use crate::map::{self, IndexMap};
use crate::Equivalent;

/// Ekleme sırasını koruyan küme.
#[derive(Clone)]
pub struct IndexSet<T, S = RandomState> {
    map: IndexMap<T, (), S>,
}

impl<T> IndexSet<T> {
    /// Boş küme.
    pub fn new() -> Self {
        IndexSet { map: IndexMap::new() }
    }

    /// Yer ayrılmış boş küme.
    pub fn with_capacity(n: usize) -> Self {
        IndexSet { map: IndexMap::with_capacity(n) }
    }
}

impl<T, S> IndexSet<T, S> {
    /// Verilen özetleyiciyle boş küme.
    pub fn with_hasher(hash_builder: S) -> Self {
        IndexSet { map: IndexMap::with_hasher(hash_builder) }
    }
    /// Yer ayrılmış, verilen özetleyiciyle boş küme.
    pub fn with_capacity_and_hasher(n: usize, hash_builder: S) -> Self {
        IndexSet { map: IndexMap::with_capacity_and_hasher(n, hash_builder) }
    }
    /// Eleman sayısı.
    pub fn len(&self) -> usize {
        self.map.len()
    }
    /// Boş mu.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    /// Hepsini siler.
    pub fn clear(&mut self) {
        self.map.clear()
    }
    /// Yer ayırır.
    pub fn reserve(&mut self, n: usize) {
        self.map.reserve(n)
    }
    /// `i`. eleman.
    pub fn get_index(&self, i: usize) -> Option<&T> {
        self.map.get_index(i).map(|(k, _)| k)
    }
    /// İlk eleman.
    pub fn first(&self) -> Option<&T> {
        self.map.first().map(|(k, _)| k)
    }
    /// Son eleman.
    pub fn last(&self) -> Option<&T> {
        self.map.last().map(|(k, _)| k)
    }
    /// Son elemanı çıkarır.
    pub fn pop(&mut self) -> Option<T> {
        self.map.pop().map(|(k, _)| k)
    }
    /// `i`. elemanı çıkarır; yerine son eleman geçer.
    pub fn swap_remove_index(&mut self, i: usize) -> Option<T> {
        self.map.swap_remove_index(i).map(|(k, _)| k)
    }
    /// Elemanlar, düz dilim olarak (sırayla).
    pub fn as_slice(&self) -> &[T] {
        self.map.keys_slice()
    }
    /// Elemanlar, ekleme sırasıyla.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter(self.map.keys())
    }
    /// İlk `n` eleman kalır.
    pub fn truncate(&mut self, n: usize) {
        self.map.truncate(n)
    }
    /// `i`. ve `j`. elemanın yerini değiştirir.
    pub fn swap_indices(&mut self, i: usize, j: usize) {
        self.map.swap_indices(i, j)
    }
    /// Koşulu tutmayanları siler.
    pub fn retain<F: FnMut(&T) -> bool>(&mut self, mut keep: F) {
        self.map.retain(|k, _| keep(k))
    }
}

impl<T: Hash + Eq, S: BuildHasher> IndexSet<T, S> {
    /// Ekler; yeni eklendiyse `true`.
    pub fn insert(&mut self, value: T) -> bool {
        self.insert_full(value).1
    }
    /// Ekler; sıra numarası ve yeni eklenip eklenmediği.
    pub fn insert_full(&mut self, value: T) -> (usize, bool) {
        match self.map.entry(value) {
            map::Entry::Occupied(e) => (e.index(), false),
            map::Entry::Vacant(e) => {
                let i = e.index();
                e.insert(());
                (i, true)
            }
        }
    }
    /// Var mı.
    pub fn contains<Q: ?Sized + Hash + Equivalent<T>>(&self, value: &Q) -> bool {
        self.map.contains_key(value)
    }
    /// Saklanan eleman.
    pub fn get<Q: ?Sized + Hash + Equivalent<T>>(&self, value: &Q) -> Option<&T> {
        self.map.get_key_value(value).map(|(k, _)| k)
    }
    /// Sıra numarası ve eleman.
    pub fn get_full<Q: ?Sized + Hash + Equivalent<T>>(&self, value: &Q) -> Option<(usize, &T)> {
        self.map.get_full(value).map(|(i, k, _)| (i, k))
    }
    /// Sıra numarası.
    pub fn get_index_of<Q: ?Sized + Hash + Equivalent<T>>(&self, value: &Q) -> Option<usize> {
        self.map.get_index_of(value)
    }
    /// Ortak elemanları yok mu.
    pub fn is_disjoint<S2: BuildHasher>(&self, other: &IndexSet<T, S2>) -> bool {
        self.iter().all(|v| !other.contains(v))
    }
    /// `other`'ın bütün elemanları bunda var mı.
    pub fn is_superset<S2: BuildHasher>(&self, other: &IndexSet<T, S2>) -> bool {
        other.iter().all(|v| self.contains(v))
    }
    /// Bütün elemanları `other`'da var mı.
    pub fn is_subset<S2: BuildHasher>(&self, other: &IndexSet<T, S2>) -> bool {
        self.iter().all(|v| other.contains(v))
    }
    /// Çıkarır; yerine son eleman geçer. Varsa `true`.
    pub fn swap_remove<Q: ?Sized + Hash + Equivalent<T>>(&mut self, value: &Q) -> bool {
        self.map.swap_remove(value).is_some()
    }
    /// Asıl crate'te eskimiş ad: `swap_remove`.
    pub fn remove<Q: ?Sized + Hash + Equivalent<T>>(&mut self, value: &Q) -> bool {
        self.swap_remove(value)
    }
    /// Çıkarır; sonrakiler bir öne kayar.
    pub fn shift_remove<Q: ?Sized + Hash + Equivalent<T>>(&mut self, value: &Q) -> bool {
        self.map.shift_remove(value).is_some()
    }
}

impl<T, S: Default> Default for IndexSet<T, S> {
    fn default() -> Self {
        IndexSet { map: IndexMap::default() }
    }
}

impl<T: fmt::Debug, S> fmt::Debug for IndexSet<T, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

impl<T: PartialEq, S> PartialEq for IndexSet<T, S> {
    fn eq(&self, other: &Self) -> bool {
        self.map == other.map
    }
}

impl<T: Eq, S> Eq for IndexSet<T, S> {}

impl<T: Hash + Eq, S: BuildHasher> Extend<T> for IndexSet<T, S> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, it: I) {
        for v in it {
            self.insert(v);
        }
    }
}

impl<T: Hash + Eq, S: BuildHasher + Default> FromIterator<T> for IndexSet<T, S> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        let mut s = Self::default();
        s.extend(it);
        s
    }
}

impl<T: Hash + Eq, const N: usize> From<[T; N]> for IndexSet<T> {
    fn from(a: [T; N]) -> Self {
        a.into_iter().collect()
    }
}

impl<T, S> Index<usize> for IndexSet<T, S> {
    type Output = T;
    fn index(&self, i: usize) -> &T {
        self.get_index(i).expect("IndexSet: index out of bounds")
    }
}

/// `iter()`.
pub struct Iter<'a, T>(map::Keys<'a, T, ()>);
/// `into_iter()`.
pub struct IntoIter<T>(map::IntoKeys<T, ()>);

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        self.0.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}
impl<T> DoubleEndedIterator for Iter<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.0.next_back()
    }
}
impl<T> ExactSizeIterator for Iter<'_, T> {}

impl<T> Iterator for IntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.0.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}
impl<T> DoubleEndedIterator for IntoIter<T> {
    fn next_back(&mut self) -> Option<T> {
        self.0.next_back()
    }
}
impl<T> ExactSizeIterator for IntoIter<T> {}

impl<'a, T, S> IntoIterator for &'a IndexSet<T, S> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;
    fn into_iter(self) -> Iter<'a, T> {
        self.iter()
    }
}

impl<T, S> IntoIterator for IndexSet<T, S> {
    type Item = T;
    type IntoIter = IntoIter<T>;
    fn into_iter(self) -> IntoIter<T> {
        IntoIter(self.map.into_keys())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kume() {
        let mut s: IndexSet<u32> = [5, 3, 9].into();
        assert!(!s.insert(3));
        assert_eq!(s.insert_full(7), (3, true));
        assert!(s.swap_remove(&5));
        assert_eq!(s.iter().copied().collect::<Vec<_>>(), [7, 3, 9]);
        assert_eq!(s[0], 7);
        assert_eq!(s.pop(), Some(9));
        assert!(!s.contains(&9));
    }
}
