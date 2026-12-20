# Çalışma durumu (iki sohbet bu projede çalışıyor)

Her sohbet kendi bölümünü günceller, ötekinin bölümüne dokunmaz. Başlamadan önce `git pull`, bitirince commit + push.
Saatler İstanbul saati.

## Sohbet A — leads_back / yakıt (rattle-tr mantığı, `rattle/logic`)

Son güncelleme: 2026-12-20 23:00

- **Şu an:** yakıt için "saat" (tik) kaynağı. Bitti, bütün mantık 54/54 temiz, yerel commit (gönderilmedi):
  makine her ilerleyen adımda bir tik basar; çağrı adımı iş parçacığına tik ödünç verir; **güvenilen çağrı
  kuralı değişti**: kısmi koda giriş sayılan bir adım (`triples/src/Rule.antt`, `called`). `Limits`/`Calls`
  satırı artık çağrı adımından sonra seçiyor. Kütüphane `.rt` dosyalarını etkilemez; derleyicinin ürettiği
  kanıtlar etkilenebilir (sunucuda denenecek). Sıradaki: yakıt (`fuel n := ticked (K - n)`) ve durma kolu.
  Ayrıntı: `notlar/leads_back_brief.md` (sonraki bölümler).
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
