#!/usr/bin/env python3
"""graphify, Rattle'ın AnTT dosyalarını (.antt) da okuyacak şekilde.

Kullanım (fork'un kökünde):  python3 araclar/graphify_rattle.py update .
Sorgular için düz `graphify def/callers/...` yeter; yalnız grafiği kuran ya da güncelleyen
komutlar bu sarmalayıcıdan geçmeli, yoksa .antt düğümleri düşer.
.rt dosyaları `.graphifyrc` ile Rust çözücüsüne gider; bunun için ek kod yok.

shortcut: .antt'yi satır desenleriyle okur (tanım = girintisi 4'ten az `ad :` satırı, gövde =
sonraki tanıma kadar). Bir ad aynı dosyada iki kez tanımlıysa ilki bağlanır; AnTT'ye bir
çözücü eklenirse ona geçilmeli.
"""
import json
import os
import re
import sys
from functools import lru_cache
from pathlib import Path

DEF = re.compile(
    r"^( {0,4})(?:(?:abbrev|unfoldable|pub|private|opaque)\s+)*(?:(?:data|record)\s+)?"
    r"([^\s:(){}\[\],;=→λ@\"]+)\s*:(?!=)")
FROM = re.compile(r"^(?:pub\s+)?from\s+([\w.]+)(?:\s*\{[^}]*\})?\s+use\b\s*(.*)")
TOKEN = re.compile(r"[^\s(){}\[\],;:=→λ×.\"@]+")
# Derleyicinin ve kütüphanenin kendi ispatları bağ sayısını 1,1 milyona çıkarıp 7 GB'lık makinede
# kurulumu düşürüyor; onlar için grep. (.graphifyignore'daki `**/*.antt` desenleri uygulanmıyor.)
KEPT = ("rattle/logic/", "notlar/")
NOT_NAMES = {"mod", "where", "from", "use", "let", "in", "elim", "as", "if", "then", "else",
             "do", "by", "Type", "_", "λ", "with", "record", "data", "pub", "abbrev",
             "unfoldable", "mutual", "absurd", "refl", "tt", "true", "false"}


def node_id(rel: str, name: str | None = None) -> str:
    base = re.sub(r"\W+", "_", rel.removesuffix(".antt")).strip("_").lower()
    if name is None:
        return base + "_antt"
    return base + "_" + re.sub(r"\W+", "_", name.encode("ascii", "backslashreplace")
                                .decode()).strip("_").lower()


@lru_cache(maxsize=None)
def root() -> Path:
    return Path(os.environ.get("GRAPHIFY_RATTLE_ROOT", os.getcwd())).resolve()


@lru_cache(maxsize=None)
def libraries() -> dict:
    """Kütüphane adı -> src klasörleri (`antt-project.json` içindeki `name`)."""
    found: dict[str, list[Path]] = {}
    for project in root().glob("rattle/**/antt-project.json"):
        try:
            name = json.loads(project.read_text(encoding="utf-8")).get("name")
        except (OSError, ValueError):
            continue
        if name:
            found.setdefault(name, []).append(project.parent / "src")
    return found


def module_file(module: str) -> Path | None:
    parts = module.split(".")
    for src in libraries().get(parts[0], []):
        candidate = src.joinpath(*parts[1:]).with_suffix(".antt") if parts[1:] else src / "Lib.antt"
        if candidate.is_file():
            return candidate
    return None


@lru_cache(maxsize=4096)
def definitions(path: Path) -> dict[str, int]:
    names: dict[str, int] = {}
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError:
        return names
    for i, line in enumerate(lines, 1):
        m = DEF.match(line)
        if m and m.group(2) not in NOT_NAMES and not line.lstrip().startswith("--"):
            names.setdefault(m.group(2), i)
    return names


def rel(path: Path) -> str:
    try:
        # Sembolik bağı çözmeden: rattle/logic'teki 37 dosya third_party/nola'ya bağlı.
        return Path(os.path.abspath(path)).relative_to(root()).as_posix()
    except ValueError:
        return path.as_posix()


def extract_antt(path: Path, *args, **kwargs) -> dict:
    path = Path(path)
    me = rel(path)
    if not me.startswith(KEPT):
        return {"nodes": [], "edges": []}
    file_id = node_id(me)
    nodes = [{"id": file_id, "label": path.name, "file_type": "code", "source_file": me,
              "source_location": "L1"}]
    edges = []
    local = definitions(path.resolve())
    for name, line in local.items():
        nodes.append({"id": node_id(me, name), "label": name, "file_type": "code",
                      "source_file": me, "source_location": f"L{line}"})
        edges.append({"source": file_id, "target": node_id(me, name), "relation": "contains",
                      "confidence": "EXTRACTED", "source_file": me,
                      "source_location": f"L{line}", "weight": 1.0})
    # İçe aktarılan ad -> onu tanımlayan dosyadaki düğüm.
    imported: dict[str, str] = {}
    current = None
    seen: set[tuple[str, str]] = set()
    lines = path.read_text(encoding="utf-8").splitlines()
    for i, line in enumerate(lines, 1):
        stripped = line.split("--", 1)[0]
        m = FROM.match(stripped.strip())
        if m:
            # `use` listesi alttaki girintili satırlara taşabilir.
            rest = [m.group(2)]
            indent = len(line) - len(line.lstrip())
            for more in lines[i:]:
                if len(more) - len(more.lstrip()) <= indent or FROM.match(more.strip()):
                    break
                rest.append(more.split("--", 1)[0])
            m = (m.group(1), " ".join(rest))
        if m:
            target = module_file(m[0])
            if target is not None:
                there = rel(target)
                edges.append({"source": file_id, "target": node_id(there),
                              "relation": "imports_from", "confidence": "EXTRACTED",
                              "source_file": me, "source_location": f"L{i}", "weight": 1.0})
                theirs = definitions(target.resolve())
                for word in TOKEN.findall(m[1]):
                    if word in theirs:
                        imported[word] = node_id(there, word)
            continue
        d = DEF.match(line)
        if d and d.group(2) in local and local[d.group(2)] == i:
            current = node_id(me, d.group(2))
        if current is None:
            continue
        for word in TOKEN.findall(stripped):
            target = node_id(me, word) if word in local else imported.get(word)
            if target and target != current and (current, target) not in seen:
                seen.add((current, target))
                edges.append({"source": current, "target": target, "relation": "calls",
                              "context": "call", "confidence": "EXTRACTED", "source_file": me,
                              "source_location": f"L{i}", "weight": 1.0})
    return {"nodes": nodes, "edges": edges}


def register() -> None:
    from graphify import detect, extract, watch
    detect.CODE_EXTENSIONS.add(".antt")
    # `update` bu kümeyi açılışta ayrıca kopyalar.
    watch._WATCHED_EXTENSIONS = watch._WATCHED_EXTENSIONS | {".antt"}
    extract._DISPATCH[".antt"] = extract_antt


if __name__ == "__main__":
    # graphify `update` sonucunu sabitlemek için kendini PYTHONHASHSEED=0 ile yeniden başlatır ve
    # bu kayıt orada kaybolur; değişkeni burada koyup kendimiz yeniden başlarız.
    if os.environ.get("PYTHONHASHSEED") is None:
        os.environ["PYTHONHASHSEED"] = "0"
        os.execv(sys.executable, [sys.executable, *sys.argv])
    register()
    from graphify.__main__ import main
    sys.exit(main())
