# foldhash (0.2.0) — Rattle sürümü

hashbrown'ın varsayılan karma (hash) fonksiyonu. Rust'ta kod değişmedi; değişiklikler yalnız `rattle` özelliğinde
(özellik `std`'yi de açar):

- Küresel tohum: asıl sürüm onu bellek adreslerinden ve saatten üretip `UnsafeCell`'de elle kilitleyerek tutuyor;
  Rattle'da adres sayıya çevrilemiyor. Rattle sürümünde tohum std'nin `RandomState`'inden (Linux'un rastgeleliği)
  ve saatten üretilip `OnceLock`'ta tutulur. Arayüz aynı.
- Karmacı başına tohum: yığın adresi yerine yalnız iş parçacığının sayacı (küresel tohum zaten rastgele).
- `load`: ham işaretçiyle 8 bayt okuma yerine aynı baytların denetimli okuması.

Sabit tohumlu karmaların çıktısı iki derlemede birebir aynı (2000 farklı girdide `fast` ve `quality` karmacıları
karşılaştırıldı). Rust'ta testler iki yolda da geçiyor; `rust2rattle check`: 0 engel.
