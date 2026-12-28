# sha2 (0.11.3) — Rattle sürümü

`rattle` özelliği açıkken:

- Yazılımsal (soft) arka ucun `compact` türü kullanılır; Rattle'da SIMD yok, `unroll` türü ise sabit-genel
  doğrulama ve `read_volatile` istiyor.
- Durum geri yüklemede `as_ref` (Rattle'da iki impl'e uyuyordu) yerine baytlar açıkça kopyalanır.
- Her SHA-2 türü (`Sha224`, `Sha256`, `Sha384`, `Sha512`, `Sha512_224`, `Sha512_256`) `CtOutWrapper` yerine
  somut, sabit çıktılı bir çekirdek kullanır (`block_api::Sha256Core` vb.). Davranış birebir aynı; Rust'ta
  bu adlar `CtOutWrapper<..>` takma adlarıdır.
- `rattle_testleri`: altı türün bilinen sonuçları, parça parça besleme, durum kaydedip sürdürme.

Rust'ta sha2'nin kendi 14 testi `rattle` özelliği açıkken de geçiyor. Rattle'da `rattle_testleri`'nin 4 testi geçiyor.

26 Aralık 2026: sayıların değeri sabitten değil işlevden alınır (`N::USIZE` → `N::to_usize()`, `rust2rattle kural tipsayi`); typenum artık tablosuz ve kanıtlı.

**Kanıtlandı** (28 Aralık 2026): `sha2.kanitli`, testleriyle ve altındaki zincirin tamamıyla birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Bu, özetin doğru hesaplandığının kanıtı değildir; doğruluğu testler sınar.
