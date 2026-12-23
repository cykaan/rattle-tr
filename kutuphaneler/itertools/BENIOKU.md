# itertools (0.16.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. Kısmi taşıma (`port --kismi`): Rattle'da boyutsuz tipe ham işaretçi yok; `next_array`, `collect_array` ve `array_windows`'un yineleyicisi Rattle derlemesinde kapalı (kalan bütün API var). Kapanan öğeler:
  - src/next_array.rs:122 `slice_assume_init_mut`
  - src/next_array.rs:91 `impl AsMut for ArrayBuilder<T,N>`
  - src/next_array.rs:3 `ArrayBuilder (`Drop`'u kapanacağına tip kapandı)`
  - src/next_array.rs:153 `use …`
  - src/next_array.rs:139 `next_array`
  - src/next_array.rs:104 `impl Drop for ArrayBuilder<T,N>`
  - src/next_array.rs:17 `impl ArrayBuilder<T,N>`
  - src/lib.rs:2319 `Itertools::next_array`
  - src/next_array.rs:191 `tracked_drop`
  - src/next_array.rs:173 `push_4`
  - src/next_array.rs:166 `zero_len_push`
  - src/next_array.rs:159 `zero_len_take`
  - src/array_impl.rs:46 `impl Iterator for ArrayWindows<I,N>`
  - src/lib.rs:2340 `Itertools::collect_array`
  - src/array_impl.rs:96 `macro_rules!`
  - src/array_impl.rs:110 `impl_array_windows_exact_size!`
 Rust'ta testler iki yolda da geçiyor.

Gerçek Rattle'da ölçüldü (23 Aralık 2026, sekizinci ölçüm, derleyici 5398941b1): DERLENMİYOR: `merge_join_by` takma adının sınırları (dalda çalışılıyor).
