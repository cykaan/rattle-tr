#!/bin/bash
# Deneme sunucusunda çalışır: istek.txt'teki adımları sırayla koşar, dal değişince yenisini koşar.
#   kos.sh <hazır derleyicinin commit'i> <dal> <yayın dizini> [haber adresi]
# Her adımdan sonra tam günlük, hata dökümü ve özet yayın dizinine yazılır ve paketlenir: sunucu sonradan takılsa da
# o ana kadarki günlükler dışarıdadır. "derleyici" adımı derleyiciyi ayrı bir kopyada daldaki koddan yeniden kurar.
set -u
# Ayrı bir kapsamda koş: bellek dolunca çekirdek yalnız en büyük işlemi öldürür; servis (yayın sayfası) ve betik yaşar.
if [ -z "${KOS_KAPSAM:-}" ] && command -v systemd-run > /dev/null; then
  G=$(awk '/MemTotal/{print int($2/1048576)-3}' /proc/meminfo)
  export KOS_KAPSAM=1
  systemd-run --scope --quiet -p OOMPolicy=continue true 2> /dev/null && exec systemd-run --scope --quiet -p OOMPolicy=continue -p MemoryMax=${G}G "$0" "$@"
  exec systemd-run --scope --quiet -p MemoryMax=${G}G "$0" "$@"
fi
C=${1:?commit}; DAL=${2:?dal}; W=${3:?yayın dizini}; HABER=${4:-}
R=$(cd "$(dirname "$0")/.." && pwd); D=$R/deneme; A=$R-derleyici; ONB=${BAZEL_ONBELLEK:-/root/bazel-onbellek}
mkdir -p "$W"
say() { echo "$(date +%T) $*" >> "$W/durum.txt"; [ -z "$HABER" ] || curl -fsS -m 10 -d "$*" "$HABER" > /dev/null 2>&1 || true; }
paketle() { # tar'ın 1'i "okurken değişti" demek, paket yine sağlam
  local y; y=$(mktemp /tmp/paket.XXXXXX); tar -C "$W" -cJf "$y" --exclude='./gunluk.tar.xz' --exclude='./SHA256SUMS' . 2> /dev/null
  if [ $? -le 1 ]; then chmod 644 "$y"; mv "$y" "$W/gunluk.tar.xz"; (cd "$W" && sha256sum gunluk.tar.xz > SHA256SUMS); else rm -f "$y"; say "HATA paket yazilamadi"; fi
}

# Bir günlükten: hangi hata kaç kez, sonra ilk 60 hatanın yeri.
hatalar() {
  grep -aE '^error|^ERROR' "$1" | sed -E 's/`[^`]*`/`..`/g' | cut -c1-200 | sort | uniq -c | sort -rn | head -60
  echo; echo "leads back: $(grep -ac 'leads back to it' "$1")"; echo
  awk '/^error/ { if (++k > 60) exit; print substr($0,1,300); n=4; next } n>0 { print substr($0,1,300); n-- }' "$1"
}

kos() { # ad dakika hedefler...
  local ad=$1 dk=$2 s c r; shift 2
  local h=(); for x in "$@"; do h+=("${x/#@\/\//@rattle_kutuphaneler//}"); done
  # Büyük kanıtlar tek tek: başarısız kanıt en çok belleği yiyor (serde_core.kanitli ile .tests'i birlikte 30 GB'ı aştı).
  local es=(); case "$ad" in kanit_core|kanit_serde) es=(--jobs=1) ;; kanit_*) es=(--jobs=4) ;; esac
  local is=build; case "$*" in *_test*) is=test ;; esac
  s=$(date +%s); echo "$ad" > "$W/simdi.txt"
  # der_*: derleyicinin kendi testleri, rattle/ modülünün içinden
  local yer=$D; case "$ad" in der_*) yer=$R/rattle; case "$*" in *_test*|*:proved*|*...*) is=test ;; esac ;; esac
  (cd "$yer" && exec timeout -k 60 "${dk}m" bazel $is --disk_cache="$ONB" "${es[@]}" "${h[@]}") > "$T/$ad.txt" 2>&1; c=$?
  hatalar "$T/$ad.txt" > "$T/$ad.hatalar.txt"
  local ol; ol=$(cat "/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)/memory.events" 2> /dev/null | awk '$1=="oom_kill"{print $2}')
  if [ "${ol:-0}" -gt "${OLDU:-0}" ]; then OLDU=$ol; echo "BELLEK DOLDU, islem olduruldu (toplam $ol)" | tee -a "$T/$ad.txt" >> "$T/$ad.hatalar.txt"; say "BELLEK DOLDU: $ad"; fi
  if [ $c = 0 ]; then echo "$ad" >> "$T/gecen"; r=GECTI; elif [ -e "$W/kes" ]; then r=KESILDI; elif [ $c = 124 ] || [ $c = 137 ]; then r="SURE DOLDU"; else r="DUSTU($c)"; fi
  printf '%-14s | %-10s | %5s sn | %4s hata | %s leads back\n' "$ad" "$r" $(( $(date +%s)-s )) "$(grep -acE '^error' "$T/$ad.txt")" "$(grep -ac 'leads back to it' "$T/$ad.txt")" >> "$T/ozet.txt"
  say "$(tail -1 "$T/ozet.txt" | tr -s ' ')"; paketle
}

kaynak() { # derleyici C'deki gibi; kütüphaneler ve deneyler daldan
  cd "$R" && git checkout -q -f "$C" && rm -rf kutuphaneler && git checkout -q -f "$1" -- kutuphaneler deneme
}

derleyici() { # daldaki koddan derleyici; ayrı bir ağaçta, öteki adımların derleyicisi değişmesin
  local s c; s=$(date +%s)
  (cd "$D" && bazel shutdown) > /dev/null 2>&1
  rm -rf "${A:?}" && cp -a "$R" "$A" && cd "$A" && git checkout -q -f "$1" && cd rattle \
    && timeout -k 60 120m ./bootstrap.sh build/rattle > "$T/bootstrap.txt" 2>&1; c=$?
  say "bootstrap: cikis $c, $(( $(date +%s)-s )) sn"; hatalar "$T/bootstrap.txt" > "$T/bootstrap.hatalar.txt"; paketle
  return $c
}

# Nabız: saat başı haber; bir adım sürerken 20 dakika işlemci boşsa ayrıca uyarır. Dalda "kes" istenirse adımı durdurur.
( bos=0; n=0; while sleep 60; do
    n=$((n+1)); y=$(cut -d' ' -f1 /proc/loadavg); ad=$(cat "$W/simdi.txt" 2>/dev/null)
    f=$(ls -t "$W"/tur*/*.txt 2>/dev/null | head -1); { echo "$(date +%T) $ad, yuk $y, bellek $(free -g | awk '/Mem/{print $3"/"$2}') GB, takas $(free -g | awk '/Swap/{print $3}') GB"; [ -n "$f" ] && tail -c 3000 "$f"; } > "$W/son.txt"
    head -1 "$W/son.txt" >> "$W/bellek.txt"; ps -eo rss,args --sort=-rss | awk 'NR==2{printf "   en buyuk %d MB %s\n",$1/1024,substr($0,1,160)}' >> "$W/bellek.txt"
    if [ -n "$ad" ] && [ "$ad" != bekliyor ] && awk "BEGIN{exit !($y<0.3)}"; then bos=$((bos+1)); else bos=0; fi
    [ $bos = 20 ] && say "TAKILMIS OLABILIR: $ad, 20 dakikadir islemci bos"
    [ $((n%60)) = 0 ] && say "nabiz: $ad, yuk $y"
    if [ "$ad" != bekliyor ] && [ $((n%2)) = 0 ]; then
      u=$(git -C "$R" ls-remote origin "$DAL" 2>/dev/null | cut -f1)
      if [ -n "$u" ] && [ "$u" != "$(cat "$W/surum.txt" 2>/dev/null)" ] && git -C "$R" fetch -q origin "$u" 2>/dev/null \
        && [ "$(git -C "$R" show "$u:deneme/istek.txt" 2>/dev/null | head -1)" = kes ] && [ ! -e "$W/kes" ]; then
        touch "$W/kes"; say "yeni istek: $ad durduruluyor"; pkill -TERM -f '^timeout -k 60 '
      fi
    fi
  done ) &
NABIZ=$!; trap 'kill $NABIZ 2>/dev/null; say "betik bitti"; paketle' EXIT

tur=0; once=
while :; do
  u=$(git -C "$R" ls-remote origin "$DAL" 2>/dev/null | cut -f1)
  if [ -n "$u" ] && [ "$u" != "$once" ] && git -C "$R" fetch -q origin "$u"; then
    once=$u; tur=$((tur+1)); T=$W/tur$tur; mkdir -p "$T"; : > "$T/gecen"; : > "$T/ozet.txt"; echo "$u" > "$W/surum.txt"; rm -f "$W/kes"
    kaynak "$u" > "$T/kaynak.txt" 2>&1 || say "HATA kaynak alinamadi"
    git -C "$R" show "$u:deneme/istek.txt" > "$T/istek.txt"
    say "tur $tur: ${u:0:9}"
    while IFS='|' read -r ad dk once_gec hedef <&3; do
      ad=$(echo $ad); case "$ad" in ''|'#'*|kes) continue ;; esac
      [ -e "$W/kes" ] && { say "tur $tur kesildi"; break; }
      eksik=; for g in $once_gec; do [ "$g" = - ] || grep -qx "$g" "$T/gecen" || eksik="$eksik $g"; done
      if [ -n "$eksik" ]; then printf '%-14s | ATLANDI (gecmeyen:%s)\n' "$ad" "$eksik" >> "$T/ozet.txt"; continue; fi
      if [ "${ad#derleyici}" != "$ad" ]; then
        echo "$ad" > "$W/simdi.txt"
        derleyici "$u" && D=$A/deneme kos "$ad" $dk $hedef
      else kos "$ad" $dk $hedef; fi
    done 3< "$T/istek.txt"
    say "tur $tur bitti: $(grep -c GECTI "$T/ozet.txt") gecti, $(grep -c -E 'DUSTU|SURE' "$T/ozet.txt") dustu, $(grep -c ATLANDI "$T/ozet.txt") atlandi"; paketle
    echo bekliyor > "$W/simdi.txt"
  fi
  sleep 20
done
