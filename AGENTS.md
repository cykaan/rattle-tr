# Working with this repository

Rattle is a Rust-like language whose contracts and proofs are written in AnTT, a proof assistant. Neither is Rust, Lean or Agda, so read the matching skill before you write any.

| To write | Read |
|---|---|
| Rattle code, contracts or proofs (`.rt` files, `specs/`, `proofs/`) | [skills/rattle/SKILL.md](skills/rattle/SKILL.md), then the one below |
| AnTT definitions or proofs (`.antt` files) | [skills/antt/SKILL.md](skills/antt/SKILL.md) |

The compiler has to be [built from source](rattle/README.md#building-from-source) first, which takes hours. Check for `rattle/build/rattle` before you start that.

## graphify (code graph of this fork)

`graphify-out/` is not committed (graph.json is ~300 MB). Build it once per machine, from the
fork's root: `python3 araclar/graphify_rattle.py update .` (about 6 minutes). The wrapper adds
AnTT (`.antt`, only `rattle/logic` and `notlar`); `.rt` goes to graphify's Rust parser through
`.graphifyrc`. Use the wrapper, not plain `graphify update`, for any command that builds or
updates the graph, or the `.antt` nodes drop.

- Before grepping a code question, try `graphify def NAME`, `graphify callers NAME`,
  `graphify callees NAME`, `graphify importers FILE`, `graphify outline FILE`. Many AnTT names
  repeat across files: write `FILE:NAME`, e.g.
  `graphify callers rattle/logic/ownership/src/Stored/Setting.antt:by_cycle`.
- `callers` cross-checks with rg and lists what the graph missed; don't grep again to confirm.
- AnTT is read by line patterns: a definition is a `name :` line indented less than 5, and a call
  is any defined or imported name in its body. It can link a local variable that shares a name
  with a definition in the same file. The compiler's and library's own `.antt` proofs are left
  out (they push the graph past this machine's 7 GB); grep those.
- 37 files under `rattle/logic` are symlinks into `rattle/third_party/nola/logic`. `git add` on
  the `rattle/logic` path stages the link, not your edit: add the `third_party/nola` path.
