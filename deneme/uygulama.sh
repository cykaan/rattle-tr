#!/bin/bash
# Deneme dalında: beş uygulamanın gerçek teoremi (C'nin listesi). bootstrap.sh "derleyici_uygulama" adımında başlatır.
#   uygulama.sh <derleyicisi kurulu rattle-tr kopyası> <yayın dizini>
# Önce yalnız brug; hepsi kanıtlanırsa kalanlar. Kaynak kodu yayınlanmaz, yalnız metin sonuçları.
set -u
export HOME=/root; . /root/.cargo/env
A=$1; W=$2; R=/root/uyg-rattle; I=/root/uyg; Y=$W/uyg; K=ecc631b
mkdir -p "$I" "$Y"
say() { echo "$(date +%T) uygulama: $*" >> "$W/durum.txt"; }
aktar() { # yalnız metin sonuçları
  for t in brug kalan; do [ -d "$I/$t" ] || continue; mkdir -p "$Y/$t"
    find "$I/$t" -maxdepth 1 -type f -size -80M -exec cp -pu {} "$Y/$t/" \; ; done 2> /dev/null
}
paketle() { aktar; tar -C "$Y" -cJf /root/uyg.tmp --exclude='./uyg.tar.xz' --exclude='./SHA256SUMS' . ; mv /root/uyg.tmp "$Y/uyg.tar.xz"; chmod 644 "$Y/uyg.tar.xz"; (cd "$Y" && sha256sum uyg.tar.xz > SHA256SUMS); }
trap 'paketle; say "betik bitti"' EXIT
trap 'say "süre doldu ya da durduruldu"; exit 1' TERM

# Öteki işler bitsin, bazel sunucuları belleği bıraksın.
while [ "$(cat "$W/simdi.txt")" != bekliyor ]; do sleep 5; done
for d in "$A/deneme" "$A/rattle" /root/rattle-tr/deneme; do (cd "$d" && timeout 60 bazel shutdown) > /dev/null 2>&1; done
rm -rf /root/uyg-rattle && cp -a "$A" "$R" || { say "HATA kopya"; exit 1; }
rm -rf /root/rust2rattle; for i in 1 2 3; do git clone -q https://github.com/cykaan/rust2rattle /root/rust2rattle && break; rm -rf /root/rust2rattle; sleep 10; done
cd /root/rust2rattle && git checkout -q "$K" || { say "HATA rust2rattle"; exit 1; }
( while sleep 30; do aktar; { date +%T; free -m | awk '/Mem/{print "bellek "$3"/"$2} /Swap/{print "takas "$3}'; ps -eo rss,args --sort=-rss | awk 'NR==2{printf "en buyuk %d MB %s\n",$1/1024,substr($0,1,200)}'; } | tr '\n' ' ' >> "$Y/bellek.txt"; echo >> "$Y/bellek.txt"; done ) &
L=scripts/uygulama-kanit-listesi.txt
grep '/brug ' $L > /root/uyg/brug.liste; grep '^kanit:' $L | grep -v '/brug ' > /root/uyg/kalan.liste
export BAZEL_ONBELLEK=/root/bazel-onbellek KANIT_IS=2 KANIT_SURE=10800

say "brug başladı"
bash scripts/kayit-dene.sh "$R" /root/uyg/brug.liste "$I/brug"; paketle
say "brug: $(tr '\n' ';' < "$I/brug/kanit.txt" 2>/dev/null | cut -c1-400)"
if ! grep -q KANITLANDI "$I/brug/kanit.txt" || grep -vq KANITLANDI "$I/brug/kanit.txt"; then say "brug DÜŞTÜ, kalanlar koşmadı"; exit 1; fi
say "kalanlar başladı"
RUST2RATTLE=/root/rust2rattle/target/release/rust2rattle bash scripts/kayit-dene.sh "$R" /root/uyg/kalan.liste "$I/kalan"
say "kalanlar bitti: $(grep -c KANITLANDI "$I/kalan/kanit.txt") kanıtlandı, $(grep -vc KANITLANDI "$I/kalan/kanit.txt") düştü"
