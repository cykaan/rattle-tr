//! `IndexMap`: ekleme sırasını koruyan sözlük.

use core::fmt;
use core::hash::{BuildHasher, Hash};
use core::ops::{Index, IndexMut};
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use core::iter::Zip;
use core::marker::PhantomData;
use core::slice;
use std::vec::{self, Vec};

use crate::Equivalent;

/// Ekleme sırasını koruyan sözlük. Kayıtlara sıra numarasıyla da ulaşılır.
#[derive(Clone)]
pub struct IndexMap<K, V, S = RandomState> {
    /// Kayıtlar üç yan yana listede (aynı sıra numarası = aynı kayıt): `IndexSet::as_slice`
    /// anahtarları düz bir dilim olarak verebilsin.
    hashes: Vec<u64>,
    keys: Vec<K>,
    values: Vec<V>,
    /// Özet → o özete sahip kayıtların sıra numaraları.
    places: HashMap<u64, Vec<usize>>,
    hash_builder: S,
}

impl<K, V> IndexMap<K, V> {
    /// Boş sözlük.
    pub fn new() -> Self {
        Self::with_hasher(RandomState::new())
    }

    /// En az `n` kayıtlık yer ayrılmış boş sözlük.
    pub fn with_capacity(n: usize) -> Self {
        Self::with_capacity_and_hasher(n, RandomState::new())
    }
}

impl<K, V, S> IndexMap<K, V, S> {
    /// Verilen özetleyiciyle boş sözlük.
    pub fn with_hasher(hash_builder: S) -> Self {
        IndexMap { hashes: Vec::new(), keys: Vec::new(), values: Vec::new(), places: HashMap::new(), hash_builder }
    }

    /// Yer ayrılmış, verilen özetleyiciyle boş sözlük.
    pub fn with_capacity_and_hasher(n: usize, hash_builder: S) -> Self {
        IndexMap {
            hashes: Vec::with_capacity(n),
            keys: Vec::with_capacity(n),
            values: Vec::with_capacity(n),
            places: HashMap::with_capacity(n),
            hash_builder,
        }
    }

    /// Kayıt sayısı.
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// Hiç kayıt yok mu.
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Bütün kayıtları siler.
    pub fn clear(&mut self) {
        self.hashes.clear();
        self.keys.clear();
        self.values.clear();
        self.places.clear();
    }

    /// En az `n` kayıtlık daha yer ayırır.
    pub fn reserve(&mut self, n: usize) {
        self.hashes.reserve(n);
        self.keys.reserve(n);
        self.values.reserve(n);
    }

    /// Anahtarlar, düz dilim olarak (sırayla).
    pub fn keys_slice(&self) -> &[K] {
        &self.keys
    }

    /// Özetleyici.
    pub fn hasher(&self) -> &S {
        &self.hash_builder
    }

    /// `i`. kayıt.
    pub fn get_index(&self, i: usize) -> Option<(&K, &V)> {
        Some((self.keys.get(i)?, &self.values[i]))
    }

    /// `i`. kayıt, değeri değiştirilebilir.
    pub fn get_index_mut(&mut self, i: usize) -> Option<(&K, &mut V)> {
        Some((self.keys.get(i)?, self.values.get_mut(i)?))
    }

    /// İlk kayıt.
    pub fn first(&self) -> Option<(&K, &V)> {
        self.get_index(0)
    }

    /// Son kayıt.
    pub fn last(&self) -> Option<(&K, &V)> {
        Some((self.keys.last()?, self.values.last()?))
    }

    /// Kayıtlar, ekleme sırasıyla.
    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter(self.keys.iter().zip(self.values.iter()))
    }

    /// Kayıtlar, değerleri değiştirilebilir.
    pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        IterMut(self.keys.iter().zip(self.values.iter_mut()))
    }

    /// Anahtarlar, ekleme sırasıyla.
    pub fn keys(&self) -> Keys<'_, K, V> {
        Keys(self.keys.iter(), PhantomData)
    }

    /// Değerler, ekleme sırasıyla.
    pub fn values(&self) -> Values<'_, K, V> {
        Values(self.values.iter(), PhantomData)
    }

    /// Değerler, değiştirilebilir.
    pub fn values_mut(&mut self) -> ValuesMut<'_, K, V> {
        ValuesMut(self.values.iter_mut(), PhantomData)
    }

    /// Anahtarlar, sözlüğü tüketerek.
    pub fn into_keys(self) -> IntoKeys<K, V> {
        IntoKeys(self.keys.into_iter(), PhantomData)
    }

    /// Değerler, sözlüğü tüketerek.
    pub fn into_values(self) -> IntoValues<K, V> {
        IntoValues(self.values.into_iter(), PhantomData)
    }

    /// `i`. kaydın yerini `places`'ten siler.
    fn forget(&mut self, hash: u64, i: usize) {
        let empty = match self.places.get_mut(&hash) {
            Some(v) => {
                v.retain(|&j| j != i);
                v.is_empty()
            }
            None => false,
        };
        if empty {
            self.places.remove(&hash);
        }
    }

    /// `from`. kaydın `places`'teki numarasını `to` yapar.
    fn moved(&mut self, hash: u64, from: usize, to: usize) {
        if let Some(v) = self.places.get_mut(&hash) {
            for j in v.iter_mut() {
                if *j == from {
                    *j = to;
                }
            }
        }
    }

    /// Son kaydı çıkarır.
    pub fn pop(&mut self) -> Option<(K, V)> {
        let hash = self.hashes.pop()?;
        let (key, value) = (self.keys.pop()?, self.values.pop()?);
        let i = self.keys.len();
        self.forget(hash, i);
        Some((key, value))
    }

    /// `i`. kaydı çıkarır; yerine son kayıt geçer.
    pub fn swap_remove_index(&mut self, i: usize) -> Option<(K, V)> {
        if i >= self.keys.len() {
            return None;
        }
        let last = self.keys.len() - 1;
        let hash = self.hashes[i];
        self.forget(hash, i);
        if i != last {
            let moved_hash = self.hashes[last];
            self.moved(moved_hash, last, i);
        }
        self.hashes.swap_remove(i);
        Some((self.keys.swap_remove(i), self.values.swap_remove(i)))
    }

    /// İlk `n` kayıt kalır.
    pub fn truncate(&mut self, n: usize) {
        while self.keys.len() > n {
            self.pop();
        }
    }

    /// `i`. ve `j`. kayıtların yerini değiştirir.
    pub fn swap_indices(&mut self, i: usize, j: usize) {
        if i == j {
            return;
        }
        let (hi, hj) = (self.hashes[i], self.hashes[j]);
        self.moved(hi, i, usize::MAX);
        self.moved(hj, j, i);
        self.moved(hi, usize::MAX, j);
        self.hashes.swap(i, j);
        self.keys.swap(i, j);
        self.values.swap(i, j);
    }

    /// Koşulu tutmayan kayıtları siler, sırayı koruyarak.
    pub fn retain<F: FnMut(&K, &mut V) -> bool>(&mut self, mut keep: F) {
        let hashes = core::mem::take(&mut self.hashes);
        let keys = core::mem::take(&mut self.keys);
        let values = core::mem::take(&mut self.values);
        self.places.clear();
        for ((hash, key), mut value) in hashes.into_iter().zip(keys).zip(values) {
            if keep(&key, &mut value) {
                let i = self.keys.len();
                self.places.entry(hash).or_default().push(i);
                self.hashes.push(hash);
                self.keys.push(key);
                self.values.push(value);
            }
        }
    }
}

impl<K: Hash + Eq, V, S: BuildHasher> IndexMap<K, V, S> {
    fn hash<Q: ?Sized + Hash>(&self, key: &Q) -> u64 {
        self.hash_builder.hash_one(key)
    }

    fn find<Q: ?Sized + Hash + Equivalent<K>>(&self, hash: u64, key: &Q) -> Option<usize> {
        let v = self.places.get(&hash)?;
        for &i in v {
            if key.equivalent(&self.keys[i]) {
                return Some(i);
            }
        }
        None
    }

    fn push(&mut self, hash: u64, key: K, value: V) -> usize {
        let i = self.keys.len();
        self.places.entry(hash).or_default().push(i);
        self.hashes.push(hash);
        self.keys.push(key);
        self.values.push(value);
        i
    }

    /// Ekler; anahtar varsa değeri değiştirip eskisini verir (sıra değişmez).
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.insert_full(key, value).1
    }

    /// `insert` gibi, ayrıca kaydın sıra numarasını verir.
    pub fn insert_full(&mut self, key: K, value: V) -> (usize, Option<V>) {
        let hash = self.hash(&key);
        match self.find(hash, &key) {
            Some(i) => (i, Some(core::mem::replace(&mut self.values[i], value))),
            None => (self.push(hash, key, value), None),
        }
    }

    /// Anahtarın kaydı (varsa) ya da boş yeri.
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V, S> {
        let hash = self.hash(&key);
        match self.find(hash, &key) {
            Some(index) => Entry::Occupied(OccupiedEntry { map: self, index }),
            None => Entry::Vacant(VacantEntry { map: self, hash, key }),
        }
    }

    /// Anahtarın değeri.
    pub fn get<Q: ?Sized + Hash + Equivalent<K>>(&self, key: &Q) -> Option<&V> {
        let i = self.get_index_of(key)?;
        Some(&self.values[i])
    }

    /// Anahtarın değeri, değiştirilebilir.
    pub fn get_mut<Q: ?Sized + Hash + Equivalent<K>>(&mut self, key: &Q) -> Option<&mut V> {
        let i = self.get_index_of(key)?;
        Some(&mut self.values[i])
    }

    /// Sıra numarası, anahtar ve değer.
    pub fn get_full<Q: ?Sized + Hash + Equivalent<K>>(
        &self,
        key: &Q,
    ) -> Option<(usize, &K, &V)> {
        let i = self.get_index_of(key)?;
        Some((i, &self.keys[i], &self.values[i]))
    }

    /// Saklanan anahtar ve değer.
    pub fn get_key_value<Q: ?Sized + Hash + Equivalent<K>>(&self, key: &Q) -> Option<(&K, &V)> {
        let i = self.get_index_of(key)?;
        Some((&self.keys[i], &self.values[i]))
    }

    /// Anahtarın sıra numarası.
    pub fn get_index_of<Q: ?Sized + Hash + Equivalent<K>>(&self, key: &Q) -> Option<usize> {
        if self.keys.is_empty() {
            return None;
        }
        self.find(self.hash(key), key)
    }

    /// Anahtar var mı.
    pub fn contains_key<Q: ?Sized + Hash + Equivalent<K>>(&self, key: &Q) -> bool {
        self.get_index_of(key).is_some()
    }

    /// Anahtarı çıkarır; yerine son kayıt geçer.
    pub fn swap_remove<Q: ?Sized + Hash + Equivalent<K>>(&mut self, key: &Q) -> Option<V> {
        self.swap_remove_full(key).map(|(_, _, v)| v)
    }

    /// `swap_remove` gibi, sıra numarası ve anahtarla.
    pub fn swap_remove_full<Q: ?Sized + Hash + Equivalent<K>>(
        &mut self,
        key: &Q,
    ) -> Option<(usize, K, V)> {
        let i = self.get_index_of(key)?;
        let (k, v) = self.swap_remove_index(i)?;
        Some((i, k, v))
    }

    /// Asıl crate'te eskimiş ad: `swap_remove`.
    pub fn remove<Q: ?Sized + Hash + Equivalent<K>>(&mut self, key: &Q) -> Option<V> {
        self.swap_remove(key)
    }

    /// Anahtarı çıkarır; sonraki kayıtlar bir öne kayar (sıra korunur).
    pub fn shift_remove<Q: ?Sized + Hash + Equivalent<K>>(&mut self, key: &Q) -> Option<V> {
        let i = self.get_index_of(key)?;
        self.shift_remove_index(i).map(|(_, v)| v)
    }

    /// `i`. kaydı çıkarır; sonrakiler bir öne kayar.
    pub fn shift_remove_index(&mut self, i: usize) -> Option<(K, V)> {
        if i >= self.keys.len() {
            return None;
        }
        self.hashes.remove(i);
        let kv = (self.keys.remove(i), self.values.remove(i));
        self.places.clear();
        for j in 0..self.hashes.len() {
            let h = self.hashes[j];
            self.places.entry(h).or_default().push(j);
        }
        Some(kv)
    }
}

impl<K, V, S: Default> Default for IndexMap<K, V, S> {
    fn default() -> Self {
        Self::with_hasher(S::default())
    }
}

impl<K: fmt::Debug, V: fmt::Debug, S> fmt::Debug for IndexMap<K, V, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<K: PartialEq, V: PartialEq, S> PartialEq for IndexMap<K, V, S> {
    /// Asıl crate gibi sıraya bakmaz: aynı anahtarlar aynı değerlerle.
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len()
            && self.iter().all(|(k, v)| other.iter().any(|(k2, v2)| k == k2 && v == v2))
    }
}

impl<K: Eq, V: Eq, S> Eq for IndexMap<K, V, S> {}

impl<K: Hash + Eq, V, S: BuildHasher> Extend<(K, V)> for IndexMap<K, V, S> {
    fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, it: I) {
        for (k, v) in it {
            self.insert(k, v);
        }
    }
}

impl<K: Hash + Eq, V, S: BuildHasher + Default> FromIterator<(K, V)> for IndexMap<K, V, S> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(it: I) -> Self {
        let mut m = Self::default();
        m.extend(it);
        m
    }
}

impl<K: Hash + Eq, V, const N: usize> From<[(K, V); N]> for IndexMap<K, V> {
    fn from(a: [(K, V); N]) -> Self {
        a.into_iter().collect()
    }
}

impl<K, V, S> Index<usize> for IndexMap<K, V, S> {
    type Output = V;
    fn index(&self, i: usize) -> &V {
        &self.values[i]
    }
}

impl<K, V, S> IndexMut<usize> for IndexMap<K, V, S> {
    fn index_mut(&mut self, i: usize) -> &mut V {
        &mut self.values[i]
    }
}

impl<K: Hash + Eq, V, S: BuildHasher, Q: ?Sized + Hash + Equivalent<K>> Index<&Q>
    for IndexMap<K, V, S>
{
    type Output = V;
    fn index(&self, key: &Q) -> &V {
        self.get(key).expect("IndexMap: key not found")
    }
}

/// Bir anahtarın kaydı ya da boş yeri.
pub enum Entry<'a, K, V, S> {
    /// Anahtar var.
    Occupied(OccupiedEntry<'a, K, V, S>),
    /// Anahtar yok.
    Vacant(VacantEntry<'a, K, V, S>),
}

impl<'a, K: Hash + Eq, V, S: BuildHasher> Entry<'a, K, V, S> {
    /// Anahtar.
    pub fn key(&self) -> &K {
        match self {
            Entry::Occupied(e) => e.key(),
            Entry::Vacant(e) => e.key(),
        }
    }

    /// Kaydın sıra numarası (boşsa eklenince alacağı).
    pub fn index(&self) -> usize {
        match self {
            Entry::Occupied(e) => e.index(),
            Entry::Vacant(e) => e.index(),
        }
    }

    /// Yoksa `value` ile ekler; değeri verir.
    pub fn or_insert(self, value: V) -> &'a mut V {
        match self {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => e.insert(value),
        }
    }

    /// Yoksa `f()` ile ekler.
    pub fn or_insert_with<F: FnOnce() -> V>(self, f: F) -> &'a mut V {
        match self {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => e.insert(f()),
        }
    }

    /// Yoksa varsayılan değerle ekler.
    pub fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        self.or_insert_with(V::default)
    }

    /// Varsa değeri `f` ile değiştirir.
    pub fn and_modify<F: FnOnce(&mut V)>(mut self, f: F) -> Self {
        if let Entry::Occupied(e) = &mut self {
            f(e.get_mut());
        }
        self
    }
}

/// Var olan kayıt.
pub struct OccupiedEntry<'a, K, V, S> {
    map: &'a mut IndexMap<K, V, S>,
    index: usize,
}

impl<'a, K: Hash + Eq, V, S: BuildHasher> OccupiedEntry<'a, K, V, S> {
    /// Anahtar.
    pub fn key(&self) -> &K {
        &self.map.keys[self.index]
    }
    /// Sıra numarası.
    pub fn index(&self) -> usize {
        self.index
    }
    /// Değer.
    pub fn get(&self) -> &V {
        &self.map.values[self.index]
    }
    /// Değer, değiştirilebilir.
    pub fn get_mut(&mut self) -> &mut V {
        &mut self.map.values[self.index]
    }
    /// Değer, sözlüğün ömrüyle.
    pub fn into_mut(self) -> &'a mut V {
        &mut self.map.values[self.index]
    }
    /// Değeri değiştirir, eskisini verir.
    pub fn insert(&mut self, value: V) -> V {
        core::mem::replace(self.get_mut(), value)
    }
    /// Kaydı çıkarır; yerine son kayıt geçer.
    pub fn swap_remove(self) -> V {
        self.swap_remove_entry().1
    }
    /// Asıl crate'te eskimiş ad: `swap_remove`.
    pub fn remove(self) -> V {
        self.swap_remove()
    }
    /// Kaydı anahtarıyla çıkarır.
    pub fn swap_remove_entry(self) -> (K, V) {
        self.map.swap_remove_index(self.index).expect("IndexMap: entry index")
    }
}

/// Boş yer.
pub struct VacantEntry<'a, K, V, S> {
    map: &'a mut IndexMap<K, V, S>,
    hash: u64,
    key: K,
}

impl<'a, K: Hash + Eq, V, S: BuildHasher> VacantEntry<'a, K, V, S> {
    /// Anahtar.
    pub fn key(&self) -> &K {
        &self.key
    }
    /// Anahtarı geri verir.
    pub fn into_key(self) -> K {
        self.key
    }
    /// Eklenince alacağı sıra numarası.
    pub fn index(&self) -> usize {
        self.map.len()
    }
    /// Ekler; değeri verir.
    pub fn insert(self, value: V) -> &'a mut V {
        let i = self.map.push(self.hash, self.key, value);
        &mut self.map.values[i]
    }
}

/// `iter()`.
pub struct Iter<'a, K, V>(Zip<slice::Iter<'a, K>, slice::Iter<'a, V>>);
/// `iter_mut()`.
pub struct IterMut<'a, K, V>(Zip<slice::Iter<'a, K>, slice::IterMut<'a, V>>);
/// `keys()`.
pub struct Keys<'a, K, V>(slice::Iter<'a, K>, PhantomData<V>);
/// `values()`.
pub struct Values<'a, K, V>(slice::Iter<'a, V>, PhantomData<K>);
/// `values_mut()`.
pub struct ValuesMut<'a, K, V>(slice::IterMut<'a, V>, PhantomData<K>);
/// `into_iter()`.
pub struct IntoIter<K, V>(Zip<vec::IntoIter<K>, vec::IntoIter<V>>);
/// `into_keys()`.
pub struct IntoKeys<K, V>(vec::IntoIter<K>, PhantomData<V>);
/// `into_values()`.
pub struct IntoValues<K, V>(vec::IntoIter<V>, PhantomData<K>);

impl<K, V> Clone for Iter<'_, K, V> {
    fn clone(&self) -> Self {
        Iter(self.0.clone())
    }
}

macro_rules! iterator {
    ($t:ident<$($l:lifetime,)? K, V> => $item:ty) => {
        impl<$($l,)? K, V> Iterator for $t<$($l,)? K, V> {
            type Item = $item;
            fn next(&mut self) -> Option<Self::Item> {
                self.0.next()
            }
            fn size_hint(&self) -> (usize, Option<usize>) {
                self.0.size_hint()
            }
        }
        impl<$($l,)? K, V> DoubleEndedIterator for $t<$($l,)? K, V> {
            fn next_back(&mut self) -> Option<Self::Item> {
                self.0.next_back()
            }
        }
        impl<$($l,)? K, V> ExactSizeIterator for $t<$($l,)? K, V> {}
        impl<$($l,)? K, V> core::iter::FusedIterator for $t<$($l,)? K, V> {}
    };
}

iterator!(Iter<'a, K, V> => (&'a K, &'a V));
iterator!(IterMut<'a, K, V> => (&'a K, &'a mut V));
iterator!(Keys<'a, K, V> => &'a K);
iterator!(Values<'a, K, V> => &'a V);
iterator!(ValuesMut<'a, K, V> => &'a mut V);
iterator!(IntoIter<K, V> => (K, V));
iterator!(IntoKeys<K, V> => K);
iterator!(IntoValues<K, V> => V);

impl<'a, K, V, S> IntoIterator for &'a IndexMap<K, V, S> {
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V>;
    fn into_iter(self) -> Iter<'a, K, V> {
        self.iter()
    }
}

impl<'a, K, V, S> IntoIterator for &'a mut IndexMap<K, V, S> {
    type Item = (&'a K, &'a mut V);
    type IntoIter = IterMut<'a, K, V>;
    fn into_iter(self) -> IterMut<'a, K, V> {
        self.iter_mut()
    }
}

impl<K, V, S> IntoIterator for IndexMap<K, V, S> {
    type Item = (K, V);
    type IntoIter = IntoIter<K, V>;
    fn into_iter(self) -> IntoIter<K, V> {
        IntoIter(self.keys.into_iter().zip(self.values))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sira_ve_silme() {
        let mut m = IndexMap::new();
        for (i, c) in "abcde".chars().enumerate() {
            assert_eq!(m.insert(c, i), None);
        }
        assert_eq!(m.insert('c', 20), Some(2));
        assert_eq!(m.get_index_of(&'c'), Some(2));
        assert_eq!(m.swap_remove(&'b'), Some(1));
        // 'e' boşalan yere geçti.
        assert_eq!(m.keys().copied().collect::<Vec<_>>(), ['a', 'e', 'c', 'd']);
        assert_eq!(m.get_index_of(&'e'), Some(1));
        assert_eq!(m.get(&'d'), Some(&3));
        assert_eq!(m.pop(), Some(('d', 3)));
        assert_eq!(m.get(&'d'), None);
        match m.entry('a') {
            Entry::Occupied(mut e) => *e.get_mut() += 100,
            Entry::Vacant(_) => unreachable!(),
        }
        assert_eq!(m[&'a'], 100);
        *m.entry('z').or_insert(0) += 1;
        assert_eq!(m.get_full(&'z'), Some((3, &'z', &1)));
        m.swap_indices(0, 3);
        assert_eq!(m.get_index_of(&'z'), Some(0));
        assert_eq!(m.get_index_of(&'a'), Some(3));
        m.retain(|k, _| *k != 'e');
        assert_eq!(m.keys().copied().collect::<Vec<_>>(), ['z', 'c', 'a']);
        assert_eq!(m.get_index_of(&'a'), Some(2));
    }
}
