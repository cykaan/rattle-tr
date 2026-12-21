# leads_back seçenek 3: yakıtı ifadeler (statements) tarafına öğretmek

Durum (22 Ara): seçenek 2 (d50dbcb18) dongu'yu geçirmeli ama impl'in kendi sınırındaki döngü metodu, içteki geri
dönen metodu **sormuyor**. Serialize'ı uygulayan bir impl'in gövdesi `sink.put(...)` çağırınca put'un
istekleri kanıtlanacak, put'un istekleri de serialize'ı sorar → LEADS_BACK geri gelir. serde'nin asıl durumu bu.
Bu not, ifadelerin de açıklamalar gibi yakıtla saymasını tasarlıyor.

## Neden doğrudan olmuyor

- İfadeler bir genel metodu yerinde açar (`traits/generic_methods.rt` `generic_method` → `open_method` /
  `close_method`; iç genel metotları bir yığınla açıp `relax` ile kapatır). Geri dönen iç metodu
  `constraints_from` → `add_table` budar (picked boş değilse).
- Açıklamalar döngü metodunu `by_fuel CYCLE_BASE CYCLE_STEP n` ile anar (`claims.rt` `add_cycles`,
  `add_generic_method`).
- Sözleşmeler (ifadelerin kütüphanesi) açıklamalardan önce gelir; açıklamalar onları içe aktarır. İfadeler
  açıklamadaki tanımı anamaz (seçenek 1 kapandı).

## DÜZELTME (22 Ara, kanıtlandı): yakıt tek başına yetmez, söz de bütçeli olmalı

Bu notun ilk hâli "yakıt bitince `unmet`, impl kanıtı `on_fuel` ile" diyordu. Bu biçim serde'yi **hiçbir
yakıtta** kanıtlayamaz. Brief'teki "serde yakıt ölçümü" bölümü bunu zaten söylüyordu; ilk hâl onu atlamıştı.
Küçük modelde artık kanıtlı: `notlar/adim-model/src/Secenek3.antt` (45 tanım; kütüphane 141, `--no-cache`, 0 ret).

| Kanıt | Ne diyor |
|---|---|
| `plain_never` | Taban `unmet`, söz sınırsız: `again.serialize(good)` hiçbir yakıtta kanıtlanmaz |
| `cut_never` | Taban "sorulmaz" (seçenek 2'nin kesik hâli): o da hiçbir yakıtta kanıtlanmaz |
| `main_safe` | Söz bütçeli, yakıt bitince durulur: aynı program her derinlikte hatasız |
| `picky_not`, `fussy_not` | Bütçeli biçim hatalı impl'leri yakıt 1'den başlayarak her yakıtta reddeder |
| `opt_ok` | `Option<T>`: T'nin sınırı her yakıtta verilirse geçer |
| `fixed_top_not_enough` | O sınır tek yakıtta (TOP_FUEL, hangi sayı olursa olsun) verilirse yetmez |

Neden: söz sınırsızken yakıt 1'deki gövde, yakıt 0'daki metodun karşılanamaz sınırını karşılamak zorunda kalır.
Oradan iki yakıtta bir taşınır; çağrı iki komşu yakıtı birden istediği için hep biri bozuktur.

Model neyi göstermez: tek iş parçacığı, bellek yok, derleyicinin ürettiği terimler yok. Bütçeli sözün gerçek
mantıktaki sağlamlığı ayrı: `fueled_contract`, `invoking_method_fueled`, durma kolu (brief C.2, 54/54).

### Buna göre tasarımın değişen yerleri

- **Döngü metodunun sözleşmesi** düz satır değil `fueled_contract` olur (`Callable.fueled`).
- **Döngü çağrısı** `invoking_method_fueled` kalıbıyla kanıtlanır: `suc n`'de `n` satırıyla çağırır, 0'da durur.
  `unmet` tabanı kalabilir; yakıt 0'daki çağrı izinsiz durma koluyla geçer, sınırın karşılanması gerekmez.
- **Döngü dışındaki sınırlar** (impl başlığındaki `T: Serialize`) TOP_FUEL=32'de değil her yakıtta istenir.
- Aşağıdaki 1–3. adımlar (ortak aile sözleşmelerde) geçerli; 4. adım ve "Ses sağlamlığı" bu bölümle değişti.
- Seçenek 2 (dene52) yalnız dongu gibi, içteki metoda gerek duymayan gövdeleri geçirir. Serialize uygulayan bir
  impl LEADS_BACK ile reddedilir (yanlış kabul yok).

## Öneri: döngü ailesini ifadeler kursun, açıklamalar onu ansın

İçe aktarma yönü açıklamalar → sözleşmeler olduğu için, **ortak tanımı sözleşmelere koymak** iki tarafın aynı
terimi yazmasının tek yolu.

1. İfadeler, her döngü için (açıklamalardaki `of_a_cycle` ile aynı küme) sözleşmelere bir aile yazar:
   - `<crate>.contracts.CYCLE_OWN` : döngünün her metodu için bir alan (açılmış hâlinin tipi).
   - `<m>-own-spent` : m'yi `open_method` ile açar; içteki geri dönen döngü metodu yerine `unmet_method`.
   - `<m>-own-from` : `λ fuel-below lower.` m'yi açar; içteki geri dönen döngü metodu yerine `lower.<m'>`.
   - `<m>-own` : `λ fuel. (by_fuel BASE STEP fuel).<m>` — açıklamalarla aynı mantık yardımcısı.
   Bunu `generic_method`'un döngüsünde budamak yerine: `GenericMethod(inner, idx, m')` geri dönen bir döngü
   metoduysa `current.given`'a açmak yerine `variable("lower").<m'>` (ya da spent'te `unmet_method`) koymak.
2. `keeps_cycle` (impl'in kendi sınırı) döngü metodunu yerinde açmak yerine `<m>-own TOP_FUEL` anar.
3. Açıklamalar Top'ta (seçenek 2'deki `-picked-own` yerine) sözleşmelerdeki `<m>-own TOP_FUEL`'ı anar.
   Böylece `at_generics ≡ instance_of` adla tutar.
4. (Düzeltildi, yukarıya bak.) Impl'in gövdesindeki çağrı (`sink.put`) put'un isteklerini bir alt yakıtta
   kanıtlar, yakıt 0'da durur: `invoking_method_fueled`. Yalnız `on_fuel` ile tümevarım yetmez. Bu, açıklamalardaki "impl proofs per fuel" adımı
   (proof-terms `callees/calls/methods.rt`, LEADS_BACK'in atıldığı yer).

## Ses sağlamlığı (kısa)

- Yakıt, açıklamayı sonlu tutar; hiçbir tanım kendini içermez (`by_fuel` yapısal özyineleme).
- (Düzeltildi.) Sahte söz verilmez, ama yalnız `unmet` ile serde'nin hiçbir zinciri kanıtlanmaz; eksiklik 32'den
  derin zincirlerle sınırlı değil. Bütçeli sözde derinlik sınırı yok: yakıtı, k adımlık önek için uygunluk kanıtı seçer.
- Tanım sözleşmelere taşınınca güven sözleşme üreticisine geçer; ama sözleşme zaten ifadelerin ürettiği
  açılımdır (iki_seviye'de olduğu gibi). Açıklamanın bağımsız denetimi `-picked` (açıklamadaki aile) ile
  `<m>-own`'un yakıt yakıt eşit olduğunu `on_fuel` ile kanıtlayarak korunabilir; bu, Open Rattle'a giden PR'daki
  Soundness bölümünün çekirdeği olur.

## Sıra

1. dene52: seçenek 2 (dongu geçiyor mu, hangi denklemler tutuyor).
2. Bu notun 1–3. adımları (ifadelerde aile + Top'ta anma). Test: dongu + Serialize'ı uygulayan bir impl
   (`impl Serialize for u8 { fn serialize<S: Sink>(&self, s: &S) { s.put(self) } }` dongu'ya eklenir).
3. Adım 4 (impl kanıtı yakıtla) ve `-picked` ≡ `<m>-own` eşitlik kanıtı.
4. serde_core.
