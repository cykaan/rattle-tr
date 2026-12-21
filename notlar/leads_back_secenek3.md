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
4. Impl'in gövdesindeki çağrı (`sink.put`) put'un isteklerini bir alt yakıtta kanıtlar: `on_fuel` ile
   tümevarım; her yakıtta kanıt, bir alttakini kullanır. Bu, açıklamalardaki "impl proofs per fuel" adımı
   (proof-terms `callees/calls/methods.rt`, LEADS_BACK'in atıldığı yer).

## Ses sağlamlığı (kısa)

- Yakıt, açıklamayı sonlu tutar; hiçbir tanım kendini içermez (`by_fuel` yapısal özyineleme).
- Yakıt bitince istenen `unmet`: o düzeyde hiçbir şey kanıtlanamaz, yani sahte bir söz verilmez — yalnız
  derinliği TOP_FUEL'ı (32) aşan zincirler kanıtlanamaz kalır (eksiklik, yanlışlık değil).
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
