# ppv-lite86 (Rattle için karşılık)

crates.io'daki [ppv-lite86 0.2.21](https://github.com/cryptocorrosion/cryptocorrosion)'in kopyası; lisansı
değişmedi (MIT ya da Apache-2.0). Kayıttaki rand_chacha artık buna bağlanmıyor; dışarıdan kullananlar için duruyor.

Asıl sürüm iki şeye dayanıyor ve ikisi de Rattle'da yok: `union` ve zerocopy kütüphanesi. Bu kopyada:

- **x86_64 SIMD arka ucu çıkarıldı.** Her yerde taşınabilir `generic` arka uç kullanılır; asıl sürümün
  `no_simd` özelliğiyle aynı yol. Hız düşer, sonuç değişmez.
- **`vec128_storage` artık `union` değil.** Aynı 16 baytın `[u32; 4]` görünümünü tutar; `[u64; 2]` görünümü
  aynı baytlardan, platformun bayt sırasıyla hesaplanır (union okumasıyla aynı sonuç).
- **zerocopy yok.** `read_from_bytes`/`write_to` yerine aynı işi yapan küçük fonksiyonlar var; asıl sürüm gibi
  uzunluk 16 değilse paniğe düşer.

- **Kendine dönen sınır açıldı** (`rust2rattle kural dongu`). `trait u32x4x2<M: Machine>` ile
  `type u32x4x2: u32x4x2<Self>` birbirini gösteriyordu ve kanıtlayıcı bunu kullanamıyordu. Rattle'da bu trait'ler
  `Machine`'in kendisini değil, ondan aldıkları tek tipi alır: `type u32x4x2: u32x4x2<Self::u32x4>`. Aynı tipler aynı
  işlemleri sağlar; Rust'taki yazım olduğu gibi durur.
- **`Machine`'in dört hazır yöntemi** (`unpack`, `vec`, `read_le`, `read_be`) Rattle'da `types::R2rMachine` üst
  trait'indedir. `M: Machine` üzerinden aynen çağrılırlar; somut `GenericMachine` üzerinden çağıran dosya
  `R2rMachine`'i de içe aktarır.

Doğrulama: kütüphane ve kendi 2 testi Rattle'da kanıtlı (sözleşmesiz: tanımsız davranış yok), testler geçiyor.
`dispatch!` makroları gövdeyi somut tiplere bağlar (`machine_types` modülü), çünkü Rattle aynı ilişkili tipe iki üst
trait yoluyla ulaşmayı henüz desteklemiyor.
