# digest (0.11.3) — Rattle sürümü

Rust'ta derlenen kod değişmedi; değişiklikler yalnız `rattle` özelliği açıkken geçerli:

- `Buffer<S>` takma adı, blok boyunu `SmallBlockSizeUser::_BlockSize` üzerinden alır (Rattle üst trait
  eşitliğinden `BlockSize: BlockSizes` sonucunu çıkaramıyor).
- `EagerHash` kapalı.
- `CtOutWrapper` kapalı: Rattle, `type BlockSize = T::BlockSize` gibi tipleri üst trait sınırından gelen
  tiple eşleyemiyor. Sabit çıktılı türler somut çekirdeklerle yazılır (bkz. `sha2`).
- `Digest::new_with_prefix` ve `Digest::digest` içinde `update` çağrısı `Update::update(..)` diye açık yazıldı
  (Rattle'da iki trait'e de uyuyordu; Rust'ta anlam aynı).

26 Aralık 2026: sayıların değeri sabitten değil işlevden alınır (`N::USIZE` → `N::to_usize()`, `rust2rattle kural tipsayi`); typenum artık tablosuz ve kanıtlı.

**Kanıtlandı** (28 Aralık 2026): `digest.kanitli`, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir (iç testi yok).
