# hashbrown (0.17.2) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

**Kanıt özgün tablo için değildir.** hashbrown'ın elemanları tutan alt katmanı (`raw.rs`) ham bellekte çalışır ve kanıtlanamıyor.
Rattle'da onun yerine güvenli kodla yazılmış bir tablo kullanılır (`rust2rattle kural karma`): elemanlar `Vec<Option<T>>` içinde
durur, arama ardışık kovalara bakar. Üstteki `HashMap`, `HashSet`, `HashTable` ve `raw_entry` hashbrown'ın kendi kodudur; yalnız
tabloya dokundukları satırların Rattle ikizi vardır. Rust'ta hashbrown olduğu gibi durur.

Doğrulama:

- Kütüphane ve Rattle'da açık olan testleri kanıtlı (sözleşmesiz: tanımsız davranış yok). Rattle'da 31 test geçiyor.
- hashbrown'ın kendi iç testleri güvenli tablonun üstünde Rust'ta koştu: 98'i geçti. Kalan 3'ü panikten geri dönmeyi ve özel bellek
  ayırıcıyı sınar; Rattle'da ikisi de olmadığı için orada kapalıdır.
- Özgün hashbrown ile yan yana 840.000 rastgele işlem (çok çakışan özetler, çok silme dahil): fark yok.

Bilinen farklar:

- **Hız (Rust'ta ölçüldü, 1 milyon eleman):** aramada 1,2-1,7 kat, eklemede 1,1-1,7 kat, bir tabloyu gezip başkasına
  doldurmada 2-3 kat yavaş. Boşluğu belli olmayan tiplerde bellek de artar (`Option<T>`).
- Gezme sırası özgünden başkadır (hashbrown zaten sıra sözü vermez). `allocation_size` başka sayı verir.
- `get_disjoint_unchecked_mut` aynı anahtar iki kez verilirse panikler (özgünde tanımsız davranış).
- Arama türü `str` olamaz (`map["x"]` yerine `map[&"x"]`).
