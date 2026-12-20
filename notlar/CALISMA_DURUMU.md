# Çalışma durumu (iki sohbet bu projede çalışıyor)

Her sohbet kendi bölümünü günceller, ötekinin bölümüne dokunmaz. Başlamadan önce `git pull`, bitirince commit + push.
Saatler İstanbul saati.

## Sohbet A — leads_back / yakıt (rattle-tr mantığı, `rattle/logic`)

Son güncelleme: 2026-12-21 00:50

- **Şu an:** yakıt mantık tarafı bitti ve gönderildi: tik kaynağı, sayılan çağrı adımı, son tarih ve durma kolu,
  önek teoremi (`safe_before`, gerçek koşulara `trace_allowed_before`, `contracts/Link` `linked_trace_before`).
  Bugünkü bütün teoremler son tarihsiz makine için aynen geçerli (`contracts` `none`). 54/54 temiz.
  **Not:** `contracts/src/Link.antt`'taki bağlanmış ayar artık bir `deadline` argümanı daha alıyor
  (`linked_setting`/`linked_facts`/`linked_proof`/`facts_on` … `placement none`).
  Sıradaki: derleyici tarafı (döngü metotlarına yakıt satırları), sonra sunucuda dongu/serde.
- **Dokunduğum dosyalar:** `rattle/logic/{triples,specs,sep,contracts}` (testler ve `universes` dahil),
  `notlar/adim-model/`. Mantığa dokunacaksan önce buraya yaz.
- **Sunucu:** Hetzner `dene42` (id 181908041, 2.29.208.182) benim derlemem; bitince ben silerim.
  `rattle-kanit` (2.29.60.66) öbür oturumun; ona dokunmuyorum.
- **Yedek (snapshot) sözü:** `dene42` derlemesi bitince sunucudan `rattle-derleme-75fb57280` adlı yedek alınacak,
  sonra sunucu silinecek. O derlemenin ağacı = `75fb57280` (leads_back adım B açıklamaları), **ama** Sohbet B'nin şu üç
  kütüphane commit'i içinde yok (yama ondan önce kesildi): `7837e14a2`, `079c0b792`, `6f58cd8c6`
  (`core/char/convert.rt`, `std/sync.rt`, `third_party/rust/std/slice/copies.rt`). Kütüphane `.rt` dosyaları;
  yedekten açılan sunucuda `git pull` ile gelirler, derleyiciyi yeniden kurmak gerekmez.
  C.1 yakıt değişikliği bu derlemede YOK (zaten geri alındı).
- **Bekleyen:** saat kaynağı → uygunluk kanıtında durma (`Goal`) → derleyici tarafı → dongu/serde sunucu denemesi.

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
