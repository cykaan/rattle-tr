//! Ekleme sırasını koruyan sözlük (`IndexMap`) ve küme (`IndexSet`).
//!
//! rattle-tr: [indexmap](https://github.com/indexmap-rs/indexmap)'in sık kullanılan arayüzünün küçük,
//! güvenli bir karşılığı. Asıl crate hashbrown'ın ham tablosunu kullanıyor; Rattle onu derleyemiyor.
//! Burada kayıtlar bir `Vec`'te, yerleri anahtarın özetine göre bir std `HashMap`'te tutuluyor.
//! Silme `swap_remove` ile (son kayıt boşalan yere geçer), asıl crate'teki gibi.

#![forbid(unsafe_code)]

pub mod map;
pub mod set;

pub use map::IndexMap;
pub use set::IndexSet;

/// Asıl crate'teki gibi: `Q` ile `K` aynı şeyi anlatıyorsa aramada `Q` kullanılabilir.
pub trait Equivalent<K: ?Sized> {
    /// `self` ile `key` aynı mı.
    fn equivalent(&self, key: &K) -> bool;
}

impl<Q: ?Sized + Eq, K: ?Sized + core::borrow::Borrow<Q>> Equivalent<K> for Q {
    fn equivalent(&self, key: &K) -> bool {
        *self == *key.borrow()
    }
}
