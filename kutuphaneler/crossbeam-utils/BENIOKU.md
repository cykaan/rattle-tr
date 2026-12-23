# crossbeam-utils (0.8.23) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. Kısmi taşıma (`port --kismi`): Rattle'da `union` yok; onu `const fn` içinde kullanan `AtomicCell::into_inner` Rattle derlemesinde kapalı (yerine `load`/`swap` kullanılabilir). Kapanan öğeler:
  - src/atomic/atomic_cell.rs:69 `AtomicCell<T>::into_inner`


Rattle'da derleme yeni mantıkla derlenmiş derleyiciyi bekliyor.
