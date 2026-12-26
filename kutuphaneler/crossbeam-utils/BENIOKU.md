# crossbeam-utils (0.8.23) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok. Kanıtlı hedef (`crossbeam_utils.kanitli`) ve testlerinin teoremi Rattle'da geçti.

Kanıtlı hedefin farkları:

- `AtomicCell` bir `Mutex`'tir: sonuçlar aynıdır ama kilitsiz değildir. `is_lock_free` `false` der, `as_ptr` yoktur, `into_inner` `const` değildir.
- `ShardedLock` sekiz yerine tek `RwLock`'tur.
- `thread` modülü yoktur (std'nin `thread::scope`'u kullanılır); `Parker` ve `Unparker`'ın ham gösterici çevirileri yoktur.
