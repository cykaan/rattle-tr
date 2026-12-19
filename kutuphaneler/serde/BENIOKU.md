# serde (Rattle için kopya)

crates.io'daki serde 1.0.230 (serde_core'un üstündeki cephe; türetmelerin kullandığı `__private230`
modülü burada). serde_core'daki gibi derleme betiği yok, ürettiği modül `src/lib.rs`'te yazılı.

Rattle'da proc makro olmadığı için `derive` özelliği Rattle derlemesinde kapalı. Bunu kullanan crate'lerde
`rust2rattle expand` (ve `port`) `#[derive(Serialize, Deserialize)]`'ı derleyicinin kendi ürettiği
koda açar; açılan kod bu `serde`'nin `__private230` yolunu kullanır (serde_derive 1.0.230).

Rattle derlemesi `rattle` özelliğiyle yapılır (BUILD.bazel bunu açar):
- `private/de.rs`: `Borrowed<'de, str>` ve `Borrowed<'de, [u8]>` için kimlik okuyucuları yok (Rattle'da tür
  parametresi `str` ya da dilim olamıyor).
- `private/ser.rs`: etiketli enum'larda `str` anahtarları küçük `Ad` sarmalayıcısıyla yazılıyor (iki
  derlemede de). Çıktı aynı: `serialize_str`. Etiketli, bitişik etiketli ve `flatten` enum'larla
  serde_json çıktısı orijinal serde'yle karşılaştırıldı.
