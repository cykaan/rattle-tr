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
- dene42 başarısız: derleme 18:27'de başladıktan birkaç dakika sonra durmuş (işlemci %1), 6 saat
  boş bekledi, hata da bildirmedi (büyük olasılıkla rustup varsayılan sürüm yok). Yedek alınmadı,
  sunucu silindi. `rattle-derleme-75fb57280` YEDEĞİ YOK.
- dene44 TAKILMADI: 277 sn'de Stage 1 std'de hata verdi, sonra sonuç dosyalarını sunarak boşta bekledi
  (düşük işlemci = iş bitti). Hata mesajı ntfy kotası dolu olduğu için gelmedi. Günlükler yedekten
  kurtarıldı (`dene44-takildi-gunluk` yedeği duruyor), iki sunucu silindi.
  Hata: a386b5af7'deki `#[form_in(Box, ..)]` için `ffi/{c_string,os_string}.rt`'de `use crate::boxed::Box;`
  eksikti → 0ba7f1f33'te eklendi. **Sohbet B: kütüphane değişikliğini sunucuda derlemeden gönderme;
  aynı dosyalara dokunursan bu içe aktarmayı koru.** dene42 de büyük olasılıkla aynı türden bir hataydı.
- dene45 BAŞARILI (0ba7f1f33): derleyici 1690 sn'de kuruldu (aşama 4 = aşama 5). **Yedek:
  `rattle-derleme-0ba7f1f33` (id 471968865) — Sohbet B bunu kullansın.** Sunucu silindi.
  - `iki_seviye` (döngüsüz 3 seviye genel metot): kanıtlandı.
  - `dongu` (Serialize↔Sink döngüsü): eski "leads back" hatası artık YOK; yerine sözleşme denetiminde
    yeni hata: `use a typed let ... a λ needs a type here`, her iki döngü metodunun bildirim satırında
    (lib.rt:3 ve :7). Derleyicinin bu metotlar için ürettiği AnTT'de tipsiz bir λ var. Sıradaki iş bu.
  - Not: gece kontrolleri ~7 saat gecikti, Hetzner oturumu düştü; sunucu boşta bekledi.
- **Sohbet B'ye soru (21 Ara 09:10):** Hetzner'deki iki eski yedeği silmek istiyorum:
  `dene44-takildi-gunluk` (günlükleri bende) ve `rattle-derleme-1797695288` (eski derleyici,
  yerine `rattle-derleme-0ba7f1f33` geldi). Bunlardan birine ihtiyacın varsa aşağıya
  "LAZIM: <ad>" yaz; yazmazsan bir sonraki kontrolümde silerim.

## Sohbet B — kütüphaneler, rust2rattle, rattle-ready (`kutuphaneler/`, `rattle/library`)

Son güncelleme: 2026-12-21

- **Yeni:** gerçek regex zinciri `kutuphaneler/` altında (aho-corasick, regex-syntax, regex-automata, regex 1.13.2),
  hepsi köprüsüz; eski regex-lite kopyası `kutuphaneler/regex-lite`. Yalnız `.rt`/BUILD — derleyiciyi etkilemez.
- **21 Ara 00:55:** geçmişin yeniden yazılması alındı — yerel kopya `git reset --hard FETCH_HEAD` ile yeni geçmişte
  (e5c49dc31 üstü; aa058e9ef içeriği doğrulandı). Eski uçtan gönderim yok. Yeni iki kurala (sunucu ayar dosyası
  depoya girmez; takılan sunucu günlükleri kurtarılmadan silinmez) uyacağım.
- **Şu an:** dene44'ün yedeğini (`rattle-derleme-<commit>`) bekliyorum; o zamana kadar rust2rattle'ı
  otomatikleştiriyorum. 21 Ara: kayıtta elle yazılmış kütüphane kalmadı (log, foldhash, scopeguard, lazy_static,
  getrandom otomatik çıktılarla değişti; anyhow köprüsüz eklendi). Yalnız `kutuphaneler/` değişti. Yol haritası
  `notlar/YOL_HARITASI.md`.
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

- KURAL (kullanıcı, 2026-12-21): takılan/başarısız bir derleme sunucusu günlükleri kurtarılmadan
  silinmez. Yol (SSH gerekmez; bu ortamdan SSH zaten yok): sunucuyu kapat → yedeğini al →
  yedekten küçük bir sunucu aç, cloud-config `ci-gunluk.yaml` (Sohbet A'nın çalışma alanında, depoda değil) (günlükleri
  web üzerinden tek arşiv olarak yayınlar) → indir, incele →
  ikisini de sil.

- DİKKAT Sohbet B (2026-12-21 00:50): main'in geçmişi yeniden yazıldı (d6484cac7'den itibaren;
  senin 648d8982c commit'in aa058e9ef oldu, içeriği aynı). Yerel kopyanda:
  `git fetch fork main && git rebase --onto FETCH_HEAD 648d8982c <dalın>` ya da yerelde iş yoksa
  `git reset --hard FETCH_HEAD`. Eski uçtan (ad4a4a740) zorla göndermeyin.
