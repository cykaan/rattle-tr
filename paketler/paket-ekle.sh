#!/bin/bash
# Bir Rattle paketini depoya ekler: ./paket-ekle.sh <arşiv-adresi> [arşivin içindeki klasör]
# Arşivde (klasörün kökünde) module(name = ..., version = ...) içeren bir MODULE.bazel olmalı.
set -euo pipefail
url=$1 prefix=${2:-}
cd "$(dirname "$0")"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
curl -fsSL "$url" -o "$tmp/arsiv"
integrity="sha256-$(openssl dgst -sha256 -binary "$tmp/arsiv" | base64 -w0)"
mkdir "$tmp/ac" && tar -xf "$tmp/arsiv" -C "$tmp/ac"
module="$tmp/ac/${prefix:+$prefix/}MODULE.bazel"
[ -f "$module" ] || { echo "HATA: arşivde ${prefix:+$prefix/}MODULE.bazel yok" >&2; exit 1; }
# module(...) çağrısının içinden ad ve sürüm.
call=$(tr '\n' ' ' < "$module" | grep -oE 'module\([^)]*\)' | head -1)
name=$(grep -oE 'name *= *"[^"]+"' <<< "$call" | cut -d'"' -f2)
version=$(grep -oE 'version *= *"[^"]+"' <<< "$call" | cut -d'"' -f2)
[ -n "$name" ] && [ -n "$version" ] || { echo "HATA: MODULE.bazel içinde module(name = ..., version = ...) yok" >&2; exit 1; }
dir="modules/$name/$version"
[ -e "$dir" ] && { echo "HATA: $name $version zaten var; yeni sürüm numarası verin" >&2; exit 1; }
mkdir -p "$dir"
cp "$module" "$dir/MODULE.bazel"
printf '{\n  "url": "%s",\n  "integrity": "%s",\n  "strip_prefix": "%s"\n}\n' "$url" "$integrity" "$prefix" > "$dir/source.json"
meta="modules/$name/metadata.json"
python3 - "$meta" "$version" "$url" <<'PY'
import json, os, sys
path, version, url = sys.argv[1:]
m = json.load(open(path)) if os.path.exists(path) else {"homepage": url, "maintainers": [], "versions": [], "yanked_versions": {}}
m["versions"] = sorted(set(m["versions"]) | {version}, key=lambda v: [int(p) if p.isdigit() else p for p in v.replace("-", ".").split(".")])
json.dump(m, open(path, "w"), indent=2, ensure_ascii=False)
open(path, "a").write("\n")
PY
echo "Eklendi: $name $version → $dir"
