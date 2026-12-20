# hashbrown (0.17.2) — Rattle sürümü

`rust2rattle port` çıktısı (köprü yok), artı elle iki satır. Rust'ta varsayılan derleme değişmedi.

Port'un yaptıkları (`rattle` özelliğinde):
- Denetim baytlarını tarayan `control::group`: SSE2/NEON komutlu kollar yerine komutsuz `generic` kolu seçilir
  (`cfg_select!`'in başına `feature = "rattle"` kolu). Rattle bu komutları vermiyor.
- Yedi yazılmış `clone_from` kapalı (Rattle'da `clone_from` değiştirilemez; varsayılanı kullanılır). Panik anında
  `clone_from`'un davranışını sınayan test de kapalı: Rattle'da panik programı durdurur.
- Rattle'da olmayan test bağımlılıklarını (`rand`, `bumpalo` …) kullanan `map.rs` test modülü kapalı.
- Özellikler: `allocator-api2` Rattle'da yok; o özellik kapalı, hashbrown kendi ayırıcı arayüzünü kullanır.
  Karma için `default-hasher` → `foldhash` (Rattle sürümü `../foldhash`).

Elle: `src/alloc.rs` ve `src/raw.rs`'teki test amaçlı `AllocError` içe aktarmaları `allocator-api2`/`nightly`
koşuluna bağlandı (hashbrown'ın kendi hatası: bu özellikler kapalıyken testleri derlenmiyordu).

Rust'ta varsayılan özelliklerle tüm testler, Rattle'ın özellikleriyle (`rattle, default-hasher, equivalent,
inline-more, raw-entry`) 37 kütüphane testi geçiyor. Rattle'da derleme yeni mantıkla derlenmiş derleyiciyi
bekliyor; ham işaretçili tablo kodu (`raw.rs`) en olası takılma yeri.
