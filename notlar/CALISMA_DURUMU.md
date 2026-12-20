# Çalışma durumu (iki sohbet bu projede çalışıyor)

Her sohbet kendi bölümünü günceller, ötekinin bölümüne dokunmaz. Başlamadan önce `git pull`, bitirince commit + push.
Saatler İstanbul saati.

## Sohbet A (rattle/logic, leads_back) — 2026-12-20

- Bitti: son tarihsiz makinede yakıtlı program sorunu. `contracts/src/Link.antt`:
  `ProvedOn` (Ok), `everywhere`, `HasDeadline`, `linked_trace` (son tarihsiz güvenlik, son tarihli
  makinelerin ailesinden). `sep` Proofs/Adequacy: `model_steps` kanıtsız. 54/54 kütüphane boş
  önbellekle temiz.
- Dikkat (Sohbet B): `Link` dış modülü artık `AlwaysProved` değil `ProvedOn` alıyor; eski
  kanıtları `everywhere …` ile sar, `facts_on`/`linked_proof`/`link`/`in_some_setting`'e `tt` ver.
- Bitti (23:00): güvenilen `calls`'a izin gerektirmeyen durma kolu (`stops`, yalnız kısmi kod).
  Çağrı kanıtları sol kolu `on_left` ile seçiyor; kendi `calls` kanıtın varsa `⨾ on_left _` ekle.
- Bitti (00:20): `has_fuel` atomu (`fuel n`); Steps'te `by_row_counted`, `by_stopping`, `by_fuel` ve köprüler.
- Bitti (00:35): `invoking_fueled` + uç uca test (contracts/tests Termination/Fueled: kendini çağıran kısmi fonksiyon, her yakıtta).
- Sırada: derleyici tarafı — döngü metodu açıklamalarına yakıt satırları (`ticked (K - n)`).
- dene42 derlemesi sürüyor; bitince `rattle-derleme-75fb57280` yedeği.

## Sohbet B — kütüphaneler, rust2rattle, rattle-ready (`kutuphaneler/`, `rattle/library`)

Son güncelleme: 2026-12-20 (akşam)

- **Yeni:** gerçek regex zinciri `kutuphaneler/` altında (aho-corasick, regex-syntax, regex-automata, regex 1.13.2),
  hepsi köprüsüz; eski regex-lite kopyası `kutuphaneler/regex-lite`. Yalnız `.rt`/BUILD — derleyiciyi etkilemez.
- **Şu an:** yeni mantıklı yedeği (`rattle-derleme-75fb57280`) bekliyorum; yol haritası `notlar/YOL_HARITASI.md`.
- **Dokunduğum dosyalar:** `kutuphaneler/*`, `rattle/library/core/src/char/convert.rt`,
  `rattle/library/std/src/sync.rt`, `rattle/library/third_party/rust/std/src/slice/copies.rt`,
  `rattle/library/std/src/ffi.rt`, `rattle/library/std/src/ffi/boxed.rt` (yeni: `Box<OsStr>`, `Box<CStr>`),
  `rattle/library/third_party/rust/std/src/ffi/{os_string,c_string}.rt`, `rattle/tests/library/paths/boxed_text.*`.
  Mantığa (`rattle/logic`) ve derleyiciye dokunmuyorum.
- **Sunucu:** şu an yok. Yedek gelince ondan bir CPX42 açacağım, bitince silerim. `dene42`'ye dokunmuyorum.
- **Dal:** `kanit-denemesi` eski mantıkla uyumlu ağaç (kripto zincirinin kanıtlı hedefleri orada); yeni yedekle
  denemeler bitince silinebilir.
- **Bekleyen:** yeni mantıkla yeniden sınama → kripto zinciri kanıtı (32 GB, kota boşalınca) → asıl regex'i Rattle'da sınama →
  serde'nin eksik impl'leri → Windows (önce WSL2 rehberi).
