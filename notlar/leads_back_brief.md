# Research brief: "leads back" generic methods in the Rattle prover

> **23 Ara 2026: derleyici tarafı geri alındı.** Yakıtlı seçim (c2a30ce42 … d50dbcb18) `dongu`'yu kanıtlatamadı: impl'in kendi metodunun
> sözleşmesine, özelliğin seçiminin vermediği bir kısıt ekliyordu. Derleyicinin kendi örneklerinden ikisini de bozuyordu
> (`proof-terms/tests/examples/generic_defaults`, `generic_defaults/static_self`). Mantıktaki `by_fuel`/`at_fuel` duruyor, kullanan yok.
> Yeni bir deneme, o örnekleri ve `tests/unsupported`'ı da koşmalı.

Repository: this checkout (rattle-tr, a fork of Anthropic's Rattle). Read `AGENTS.md`, then
`skills/rattle/SKILL.md` and `skills/antt/SKILL.md` before reading `.rt` or `.antt` files:
Rattle is a Rust-like language and AnTT is its proof assistant; neither is Rust, Lean or Agda.

## The limit

The prover (`rattle/compiler/proving/proof-terms`) refuses, with
`LEADS_BACK` ("a generic method that needs one of its own bound's generic methods, which leads
back to it"), raised in `src/callees/generic.rt` `show_by_impl` when `self.is_assumed(witness)`.
Minimal example (`tests/unsupported/bounds/src/lib.rt`, module `leads_back`):

```rust
pub trait Serialize { fn serialize<S: Sink>(&self, sink: &S); }
pub trait Sink { fn put<T: Serialize>(&self, it: &T); }
impl Sink for u8 {
    fn put<T: Serialize>(&self, it: &T) { it.serialize(self) }
}
```

serde has exactly this shape (`Deserialize::deserialize<D: Deserializer>` and
`Deserializer::deserialize_any<V: Visitor>`, `Visitor::visit_map<A: MapAccess>`, `MapAccess::next_value<T: Deserialize>` ...),
so proving the serde port fails with 263 of these errors.

## What we need from you

We want to support this soundly, or learn precisely why it can't be done cheaply. Soundness is
the only hard requirement: the logic (`rattle/logic`, AnTT) is the trusted base, and a wrong rule
would let Rattle call wrong programs proved.

1. Explain, citing files and lines, why the proof term for the example can't be built today:
   what the witness for `u8: Sink` must contain (`logic/checker/src/Generics/GenericImpls.antt`
   `HasTriplesIfMet`, `Serves`, `logic/specs/src/Bounds.antt`), and where the circularity is.
2. Look at how the logic already justifies recursion: partial functions (`calls_partially`,
   `triples_if_partial`), total recursion by size (`callee_in_cycle`,
   `proof-terms/src/callees/recursion.rt`), `Floor.generic`/`depth`/`rank`
   (`logic/descriptions/src/Calls.antt`). Is the leads-back case an instance of one of these
   that the prover just doesn't build (a prover-only change, with no new logic rule), or does it
   need a new rule?
3. If a new rule is needed, propose its exact statement and an informal soundness argument
   (e.g. step-indexing/fuel, or the same fixpoint the logic uses for declared functions), and
   say which existing lemmas it would reuse.
4. List the counterexamples a wrong version would admit (programs that must still be refused),
   so we can add them as negative tests.

Write your answer to `notlar/leads_back_codex.md`. Do not change any other file.

## Our own findings so far (to check, not to trust)

- `Constraint.generic_method_is` (`logic/descriptions/src/Function.antt`) takes the generic method's
  own bounds as `given : … → ℕ → Constraint`, an inductive value. For `Sink::put<T: Serialize>`
  the given bound on `T` would contain `Serialize::serialize<S: Sink>`, whose given bound on `S`
  contains `put` again: an infinite term. So the prover leaves that constraint out
  (`unassumed_of`), and later needs it for a type parameter (`is_assumed`) → `LEADS_BACK`.
- `OneCall.is_allowed` (`logic/descriptions/src/Generics/GenericMethod.antt`) asks
  `AreFirstOrder` only of total calls: semantically, a partial call may already take bounds with
  generic methods. The first-order limit is about total code's measure, not about meaning.
- So for partial code the missing piece looks like a recursive bound: a `Bound` defined as a
  fixpoint over the trait graph (e.g. step-indexed, `∀ n. Bound_n`), in `descriptions`/`specs`,
  plus the lemmas in `checker` that build it. Whether the triple's partial semantics supports
  such an index is the key question.
- Trust: `logic/README.md` says AnTT checks the logic with no axiom, and `checker` is outside the
  stated logic. A wrong lemma there is rejected by AnTT, not believed. A change to `descriptions`
  changes what a crate's theorem means, so it must keep the program theorem (`guarantees`) and
  adequacy proofs checking.

## Experiment (dene37, 2026-12-20), crates in `notlar/deney/`

| Crate | Shape | Result |
|---|---|---|
| dongu | Serialize⇄Sink cycle | LEADS_BACK |
| ic_ice / ic_ice_total | generic bound whose method takes a first-order bound | proved |
| iki_seviye | three levels, generic bound inside generic bound, no cycle, partial | proved |
| iki_seviye_total | same, `#![total]` | refused: "a call that has to end or not panic, of a generic method that is given another" |

So nesting is fine for partial code, the first-order limit is a total-code limit, and only the
cycle is refused.

## A direction to check first: by reference, not by nesting

The logic has no later/step-index modality in `triples` or `specs`; partial recursion between
functions works because a call's meaning is `Declared (callee_at f S.declarations g) row`, i.e. a
lookup in the crate's declarations, not a nested term. Question: can a generic method's bound on
its own generic arguments cite the trait's *declared* generic method in `Declarations` by
(trait, index), the way `method_is` cites a callable, instead of inlining its `given` constraints
as an inductive `Constraint`? Then the Serialize⇄Sink cycle is a cycle in the declarations graph,
which the logic already accepts for functions, and no infinite term is needed. If this works it
needs no new semantic principle, only a new `Constraint` form whose `bound_at` is a `Declared`
fact. Check: (a) what fixpoint justifies `Declared` for mutually recursive functions; (b) whether
`Declarations` holds enough of a trait's generic method (its own bounds) to state the fact;
(c) total code: the measure (`Floor.generic`) must still decrease, so keep this partial-only.

## Finding: the limit is a stated design choice

`logic/ownership/src/Stored/Setting.antt`, `Declared` (the table of rows): "A generic function has
its row once its bounds hold. This is inductive, so no impl can get a bound from itself."
Functions recurse through `by_interface` (rows the crate declares); generic rows only come
`by_bound`, inductively. A Serialize⇄Sink cycle needs a bound whose rows mention, through
`under_bound`, a bound of the same shape: an infinite `Bound`, or a `Declared` that is
coinductive/step-indexed. The `triples`/`specs` layers have no later modality, so either way the
change reaches the stated logic (`ownership`, `descriptions`) and the adequacy proofs, which is
what Anthropic deliberately ruled out. The "by reference" idea above does not escape this: the
reference must still be resolved into a `Bound` whose spec rows contain the cycle.

## Why the two routes reduce to one (2026-12-20)

- `under_bound b s` (`ownership/src/Formula/Forms.antt:44`) puts the bound into the row's
  precondition. A cyclic bound therefore occurs negatively in its own meaning
  (Serialize's rows require Sink's bound, whose rows require Serialize's bound). A greatest or
  least fixpoint (an M-type from `std.M`, "an infinite structure") has no meaning there without a
  contraction: the standard fix is a step-indexed model with a later modality (as in Iris).
- So "infinite structure" needs "step-indexing", and that needs the triple's semantics
  (`triples`, `assertions`) to count steps and every adequacy lemma above it to carry the index.
- Sizes of the layers that sit on the triple (lines of .antt, tests excluded): triples 2.0k,
  specs 4.8k, ownership 3.5k, contracts 14.1k, sep 47.8k, statements 17.4k, typing 29.5k,
  checker 60.7k, descriptions 6.8k, generated 6.9k, guarantees 2.3k.
- Tooling: AnTT builds and checks these libraries locally (checker: 26 s), so logic work can be
  iterated here; only compiler/prover changes need a build server.

## Step 1 done: `notlar/adim-model` (2026-12-20)

A toy language with fuel bounded by call depth; the cyclic Serialize⇄Sink bound means
`Ok n` by structural recursion on depth; the impls are proved from the assumed bound alone,
at every depth; main is safe at every depth; a UB impl can't get the bound. Checked with
`antt check --no-cache`, no axiom.

## Step 2 lead: partial calls already resolve proofs lazily

`triples/src/Leading.antt`: `System.Jump`/`from`/`to` — "Only adequacy has these, for partial
calls: proofs that are looked up when they are reached", used by `Leads.by_jumping` under
`MayRepeat` (partial code only). So adequacy already justifies partial recursion by looking a
callee's proof up when the call is reached, not by an inductive derivation. If a cyclic bound's
methods were called through such a jump (partial code only), the bound would not need to be an
inductive value in the precondition. Next: read how adequacy builds `Jump` for partial calls
(`contracts/src/Steps.antt`, `Limits.antt`) and whether a bound's witness can be looked up the
same way. If yes, the step index of the model is what adequacy's lookup already provides.

## Step 2 reading (2026-12-20): adequacy already has guarded recursion

- `sep/src/Adequate/Thread.antt`: "A callee with a measure has its proof put in place of the
  call. Any other is a jump." `Jump = Entry` (callee, a row of `L`, the continuation);
  `solution j = in_body j …` gives each entry's proof from the bodies' table
  (`B.meets me j.callee j.row`).
- `sep/src/Adequate/Plans.antt`: `Game.solution : (j : Jump) → Leads … (from j) (to j)` and
  `IsGuarded`: "A jump lands before a step" (`Soon … (stand (and_then _ _ (G.solution j) rest))`).
  So proofs of partial callees are unfolded lazily, one guarded step per call: this is the step
  index of the toy model, already proved sound in adequacy (`sep/src/Adequate`, 6.2k lines).
- Rows reach that table through `Declared` → `meets_declared`
  (`contracts/src/Proofs/Declared.antt`), by induction on `Declared` down to interface rows.

Revised scope (estimate, not counted line by line): the 200k-line figure was wrong. The pieces
that a cyclic bound touches are the `Bound`/`Declared` definitions (`ownership`), the constraint
description (`descriptions/src/Function.antt`, `Generics/GenericMethod.antt`), `meets_declared`,
the checker lemmas the prover cites (`checker/src/Generics/GenericImpls.antt`), and possibly
`sep/src/Adequate` if the cyclic bound's depth index must be tied to the jump count. Open
question: the cyclic bound is still a value inside a row's precondition; it must be defined
with a depth index (as in the toy), and `meets_declared` must take "for every depth" to a row
of the jump table. Next: write that definition against the real `Bound`/`Row` types, check with
AnTT, then extend `meets_declared`.

## Step 2a done: the limit lemma (2026-12-20)

`notlar/adim-model/src/Machine.antt`: a small-step machine with a call stack, like the thread
of `sep/src/Adequate/Thread.antt`. Invariant: the running code is safe at budget b and the
frame i below it at b+i+1; each step spends at most one unit (a call pushes, a return pops and
regains). So "safe at every depth bound" implies "never crashes" (`never_crashes`), and the
serde-shaped program never crashes on the machine. Depth cut-off was changed to keep checking
the continuation (`then out r = r`), which makes `Safe` monotone in the budget (`down`).

What this means for Rattle: the depth budget must be a property of a partial claim, tied to
the length of the thread's `callers` list in adequacy. Next: design that field (`Fold` has 9
literal constructions in the logic) and the cyclic bound by recursion on it, against the real
`Bound`/`Row`, and see what `antt check` of the whole logic says.

## Step 3 design (2026-12-20): the budget counts jumps, and exhausting it stops following

- Baseline: 36 of 37 logic libraries check locally in 41 s (`linux/table` is generated by a
  repository rule and can't be checked here).
- A new constraint form for a cyclic bound would add clauses in 6 files
  (`descriptions/src/Function.antt` 2, `checker/src/Generics/GenericRules.antt` 6,
  `GenericImpls.antt` 2, `Erasing.antt` 1, `Generic.antt` 1, `statements/src/Proofs/Calls.antt` 2);
  the prover's Rattle code never names it.
- The toy's "skip the call and go on" cut-off is unsound with state: a callee past the budget may
  have changed memory. In Rattle the cut-off must instead stop following the thread:
  `Bodies.Goal` ("Where adequacy stops following a thread") already exists.
- So the budget is a count of jumps (each partial call is a jump, and `IsGuarded` says a jump
  lands before a step), not a depth. A partial row "at budget n" promises: no fault within the
  thread's next n jumps; after that the thread is not followed. A cyclic bound is defined by
  recursion on n; a caller at budget n+1 calls through the bound at n.
- The adequacy lemma to add: a thread that meets its rows at every budget never faults (safety
  is closed under finite prefixes: any fault happens after finitely many jumps). Only safety is
  claimed for such code; it must be partial (`MayRepeat`) and owe nothing, so `guarantees`'
  liveness statements don't depend on it.

Next check before touching Rattle: toy v3 with a heap cell, contracts with pre/post on it, a
step-counted budget whose exhaustion stops the run (`then out _ = out`), the cyclic bound by
recursion on the budget, and the machine lemma "good at every budget ⇒ never crashes".

## Step 3a done: heap model with "stop following" (2026-12-20)

`notlar/adim-model/src/Heap.antt`: one memory cell; contracts "cell is 0 before and after"; the
sink checks the cell after the call (trusts the serializer's post); the budget cuts a run off
(`bind out _ = out`), i.e. the thread is no longer followed. Proved: the cyclic impls at every
budget from the assumed bound only; the serde-shaped main is good at every budget; impl 2
(breaks the post) can't get the bound, and a sink calling it really crashes on the machine;
and the machine theorem `never_crashes`: good at every budget ⇒ no crash at any step. The key
facts: a result can only firm up from `out` as the budget grows (`run_le`), and each machine
step spends at most one unit of the invariant's budget (`preserved`). Whole model: 75
declarations, `antt check --no-cache`, no axiom, no hole.

## Open items after step 3a (2026-12-20)

- The heap model has one thread. Rattle's adequacy proof is multi-threaded and also carries
  liveness promises (locks, wake-ups). Plan: allow the cyclic bound only for partial code that
  owes nothing to anyone. Whether that is enough in the real proof is to be seen in step 3.
- No real Rattle logic file has been changed yet; everything so far is notes and the model.

## Step 3b (2026-12-20): `Declared.by_cycle` checks, but the bound's data is still infinite

- Added `Declared.by_cycle` (commit cb79ba4e6): a finite member set, each member's row derived
  under its own bound, each witness a member or declared apart. Only `meets_declared` and the two
  `declared_suits` match on `Declared`; all recurse on the member's own derivation only. All 48
  logic projects check with `--no-cache`; the only errors are the generated Linux call table, as
  before. No axioms in the logic.
- But `generic_bound` (`descriptions/src/Generics/GenericMethod.antt:82`) nests the inner bound in
  the spec: `spec i = under_bound (all_bounds (given …)) (row_at …)`, and `Constraint` is
  inductive. So the Serialize⇄Sink bound is still an infinite *term*; `by_cycle` only makes the
  derivation finite. On its own it does not let the prover build the proof.

## A route with no change to the logic: fuel as a ghost of the bound

- `GenericMethod.Ghosts` ("the ghost members of its own bounds") and
  `given : picked → it.Ghosts picked → ℕ → Constraint` already let a method's inner bound depend
  on a ghost. Put a fuel `n : ℕ` in `Ghosts` that the callable ignores, and define the two
  constraints by recursion on fuel: `ser_c 0 = sink_c 0 = other_bound` with a false `Fact`;
  `ser_c (suc n)` = Serialize's method whose bound at ghost `k` is `sink_c (min k n)`, and the
  same for `sink_c`. Every term is finite; at fuel 0 the precondition is false, so the body
  proof there is vacuous; an impl like `u8: Sink` has one row per fuel, and a caller of the
  bound at fuel `m` uses its row at `min k (m-1)`, which is the same row because the callable
  ignores the fuel.
- Concrete calls have finite type depth, so `main` can pick the fuel; generic code passes it down.
- If this works, `by_cycle` is not needed and the trusted logic stays as Anthropic shipped it;
  the change is all in the prover (descriptions it emits, the constraints, `show_by_impl`).
- Not checked yet: that the prover builds a trait method's `Ghosts` in a way that can take the
  extra fuel, and that `count`/`given` with `min` pass `checker`'s rules. Next: a hand-written
  AnTT proof of the `dongu` crate's shape with this encoding, against the real `checker`.

## Fuel route, where it must go (2026-12-20, user: "try both", keep `by_cycle` for now)

- The prover's AnTT describes a bound with `generated/src/Source/GenericMethods.antt`:
  `generic_method witness trait index binds at`, with `at picked : PickedMethod` holding
  `Ghosts : Type 0`, `given : Ghosts → List Requirement` and `meeting asked witness members`
  for an inner trait bound. In the cycle, Serialize's `Asked` and Sink's `Asked` cite each other,
  so the fuel goes on the `Asked` definitions (`ser_asked : ℕ → …`, `sink_asked : ℕ → …`) and
  as a ghost of the impl method that has the bound (so `u8::put` has a row per fuel).
- Precedent in the logic's own tests: `contracts/tests/src/Types/Traits/Library.antt`, `Show`
  with a `depth` ghost and `show<W: Sink>` recurring at `Indent<W>` with the depth falling
  (`show_dyn_declared` at `suc depth`). Same idea, but its inner bound is first-order.
- To write the hand proof against the real `checker`, a real generated file is needed: build
  `notlar/deney/iki_seviye` (nested, proved) on a CPX42 and keep its generated `.antt` and proof,
  then edit them locally into the `dongu` cycle with fuel and check with local AnTT.

## Checking the fuel route's open points (2026-12-20)

- Extra ghost for the fuel: feasible and local. The prover builds a picked method's `Ghosts` in
  `compiler/proving/descriptions/src/generics/picked.rt` `type_of_ghosts` (line ~305) as a
  telescope "a field for each bound, and one more" (`is-small : ⊤`); a `fuel : ℕ` field fits
  (`Ghosts : Type 0`).
- Fuel-indexed constraints and the checker: a problem. `bound_at` (`descriptions/src/Function.antt:144`)
  is defined by matching on the `Constraint` constructor. With the fuel a variable (the impl's
  own ghost, or `min k n`), `ser_c k` does not reduce, so the checker's generic rules get stuck.
  The proof has to split on the fuel (`0` → the false precondition, `suc j` → unfold), and using
  an impl's row at fuel `m-1` for a bound asked at ghost `k` needs a new `checker` lemma. Both are
  allowed (`checker` is checked by AnTT, not trusted), but the fuel route is a prover change plus
  checker lemmas, not only a change in what the prover writes.
- Not done: the fuel route itself is still unshown; the next step is unchanged (get a real
  generated `.antt` from a CPX42 run of `notlar/deney/iki_seviye`, edit it into the cycle by hand).
- Found while building the graph: 37 files under `rattle/logic` are symlinks into
  `rattle/third_party/nola/logic`, `ownership/src/Stored/Setting.antt` among them. Commit
  cb79ba4e6 staged the link, not the `by_cycle` constructor; fixed in the next commit.

## dene39/dene40 (2026-12-20): what the prover really emits

- CPX42 runs (both servers deleted after use). `iki_seviye` proved in ~310 s; `dongu` stops in
  3 s at the theorem with LEADS_BACK at `it.serialize(self)` (`dongu/src/lib.rt:12`).
  dene39's files could not be fetched (this sandbox reaches only standard ports: serve on 80).
- The prover keeps no AnTT source: it hands kernel terms to antt through `compiler/antt-facade`
  and stores checked artifacts (`*.oantt` inside its own `rattle <hash>` archives). `antt print
  FILE.oantt` turns one into kernel-term text. Saved: `notlar/deney/uretilen/` (descriptions of
  both crates, and dongu's error). So "edit the generated file by hand" is not possible.
- In `iki_seviye` the chain is visible: `Serialize-serialize-picked`'s `given` holds
  `generic_method … (Sink-put-picked …)`, whose `given` holds `generic_method … (Inner-go-picked …)`;
  each `*-picked` has `Ghosts = (of-bound-0 : …) × (is-small : ⊤)` and `given : Ghosts → List
  Requirement`.
- In `dongu`, `Sink-put-picked`'s `given` has only `meeting` (T: Serialize, plain); the prover left
  the inner `generic_method` out. So the description is finite; the cycle bites in the proof of
  `put`'s body, which has to call `T::serialize::<u8>` and so needs `u8: Sink` with `put`'s own
  generic method. The fuel has to go into the `*-picked` definitions (a fuel field in `Ghosts`,
  and `given` citing the other `*-picked` at a lower fuel), plus the proof's case split on fuel.
- Next, a local loop instead of servers: a hand-written AnTT crate in the style of the logic's own
  tests (`contracts/tests`, `checker/tests`) with the Serialize⇄Sink cycle and fuel, against the
  real `checker` rules, checked with local antt.

## Correction (2026-12-20): what "no source" means, checked against the code and antt's docs

- Still true: the prover writes no AnTT source file. `compiler/antt-facade` (Rust) takes the crate as
  DATA: `Term` trees of surface forms (global, variable, λ, Π, let, projection, tactic) with
  `snippet` leaves of surface text (`term.rs:105`), which antt's own elaborator reads in memory.
  The facade has no printer for them (no Display/render); the driver keeps only checked `.oantt`.
- Was wrong: "nothing can be edited". Two ways exist:
  1. `antt check X.core.antt` checks CORE TEXT (`docs/core-checker.md`, "Inputs"), the format that
     `antt print FILE.antt` writes. `antt print FILE.oantt` writes a LISTING instead (s-expressions,
     `docs/listing.md`), which antt does not read back (tried: `Parse: expected '{' after record`);
     the only reader of listings is a reference checker that is not published. A converter
     listing → core text (or .oantt → core text through `antt_text::binary::read_back` and the
     core-text printer) would make the real generated modules editable and checkable locally.
  2. A printer for facade `Term`s (surface text) inside `antt-facade`, which needs a compiler
     rebuild on a server.
- The open point "a hand-written example may not match what the prover makes" is real, and the
  converter narrows it: the experiment can import the REAL generated descriptions/specs of
  `iki_seviye`/`dongu`, and only the new pieces (fuel, put's proof) are hand-written. It cannot
  close it: the deliverable is the prover emitting those pieces, so a final server build stays.
- Server and local antt read the same format (98): `antt print` of the server's files works here.

## The converter would not reach far enough (2026-12-20)

- Core text files are checked by a front end of their own, standalone (`antt print --standalone`
  writes everything a file rests on; `antt-core` takes inputs in order). A surface module cannot
  `use` a `.core.antt` module (antt-cli: `is_surface` picks the front end by extension; core files
  have no import lines). So converted generated modules could be re-checked with small edits, but
  `put`'s new proof would have to be written as explicit kernel terms (the generated theorem module
  of `iki_seviye` is 2.8 MB): not something to write by hand.
- So the converter is dropped. What is left: (1) the checker side in AnTT surface syntax, checked
  locally (new lemmas in `logic/checker` for fuel-indexed bounds), then (2) the prover change in
  `compiler/proving` (`.rt`), tested by a server build. A first server step: measure how long an
  incremental compiler rebuild takes after touching `proving/descriptions`.

## Where the prover cuts the cycle, and what the fuel change touches (2026-12-20)

- The cut: `compiler/proving/descriptions/src/generics/picked.rt`, `generic_methods`:
  `!matches!(bounded, Some(outer) if it.leads_to(outer))`. `types/src/handles/members.rt`
  `leads_to` says why: "The own bounds of `target` leave out each such method, or else a bound
  would have to contain itself." So `Sink::put`'s `T: Serialize` has no `serialize` in it.
- The failure follows: in `put`'s body `show_generic_method` (`proof-terms/src/callees/generic.rt`)
  first looks for `GenericMethod(T, serialize)` among `put`'s own constraints (`own_constraint`),
  finds none, falls to `show_by_impl` with an assumed witness, and refuses (LEADS_BACK).
- With fuel, `put`'s bound at fuel `suc j` would hold `serialize` at fuel `j`, so `own_constraint`
  finds it and no new path is needed there. The change touches:
  1. descriptions: the `*-picked` of the methods in a cycle take a fuel; `given` cites the other
     method's `*-picked` at the fuel below, and at fuel 0 a requirement that can't be met. Mutual
     recursion between generated definitions: one `elim ℕ` that builds all of a cycle's families
     at once, or a fixed unrolling depth D (no recursion, deeper programs refused).
  2. every function whose signature has a bound on a trait in a cycle gets the fuel as a ghost
     (the caller picks it; `main` and concrete calls pick their type depth), and its proof splits
     on the fuel (0: the precondition is false).
  3. proof terms: the ghost choice at each call (fuel − 1) and the split; `checker` probably needs
     no new rule beyond what the split asks (to be seen).
- Size: descriptions + statements + proof-terms, several server rounds. The compiler can't be built
  on this 2-core, 7 GB machine, so each round is a CPX42 build. First: measure an incremental
  rebuild after touching `picked.rt`.
- No local checker test exercises generic-method rules (`checker/tests` has none), so a "checker
  first" experiment would mean building a whole crate's setting by hand; the prover route is shorter.

## Fuel design, narrowed (2026-12-20)

- Rebuild cost from `rattle/README.md`: `./bootstrap.sh build/rattle` "in about 45 minutes" on
  12 cores / 32 GiB after editing the compiler or the logic. So no separate timing run: the first
  real change's build measures it (CPX62 ≈ README's machine).
- Recursion is expressible: facade `Term::Cases(Path, Fields)` is "a function by cases … may call
  itself on" the constructor's arguments, constructors of the crate's own module. So a module-local
  `Fuel` data type and one self-recursive definition returning a record of all of a cycle's
  `*-picked` families carries the mutual recursion.
- A `*-picked` is named in one place only: `picked.rt` `generic_methods` (defined in
  `claims.rt:456`). So the fuel need not spread to every function:
  - a bound written in a signature (`fn f<T: Serialize>`, an impl's bound) asks the cycle at a fixed
    top fuel D (say 32);
  - inside the cycle a generic method's pick carries the fuel as a ghost (`PickedMethod.Ghosts`
    gets a `fuel` field), and its `given` cites the other method at the fuel below; at 0 the
    requirement can't be met;
  - so only the trait methods in a cycle and their impls are proved for every fuel (split: 0 is
    vacuous). A program whose concrete type nesting through the cycle passes D is refused, never
    accepted wrongly.
- Check: a caller at fuel k−1 gets `u8: Sink` from `u8::put`'s rows at every fuel, which the impl
  has by the ghost; a top-level caller with T at D passes D to whatever needs D. To verify on the
  first build.

## Review for easier paths (2026-12-20, before touching the compiler)

- `proof-terms/README.md`, "What is unsupported": "Two traits whose generic methods call each other
  through their bounds. An example is `serialize<S: Sink>` and `put<T: Serialize>`." Unlike most
  lines there, it gives no workaround. Nothing in `skills/rattle` or `statements/README.md` either.
- The cut is only for a trait's generic method (`picked.rt` `as_generic_method` → `bounded`); bounds
  in function signatures and impl headers are unrolled to a finite depth. Fits "fixed top fuel".
- Rattle's std avoids the shape: `Hash::hash<H: Hasher>` with a `Hasher` that has no generic method,
  `Debug::fmt` with a concrete `Formatter`. So the easy path Rattle itself takes is API shape.
- Paths weighed:
  1. API shape (erase the cycle with concrete or `dyn` types, as erased-serde does): no compiler
     change, but rewrites serde's Serializer/Deserializer/Visitor/…Access (dozens of methods, with
     associated types that `dyn` limits in the README hit), and erased-serde itself sits on serde's
     generic traits, so it doesn't escape. Not easier for proving serde as it is.
  2. The bridge: done; it keeps serde unproved.
  3. Monomorphic proofs: proves only through a program, against Rattle's per-crate proving.
  4. Fuel in the prover: the path kept.
- Fuel and recursive data (e.g. a `Tree` with `Box<Tree>`): fuel is spent only when an ASSUMED
  witness's bound is passed into a nested bound; a concrete impl has rows at every fuel. So the depth
  needed is the nesting of generic parameters through the cycle, not the data's depth: D = 32 is
  ample by this argument (to confirm on serde).
- The four places the change touches: `descriptions/src/generics/picked.rt` (the `*-picked` and
  `given`), `statements/src/scope/picked.rt` (`type_of_picked_ghosts` and `picked_by_call`, which
  must know the current fuel), and proof-terms (the split on fuel in a cyclic method's impl).

## Step A done: the generated library's two helpers (2026-12-20)

`logic/generated/src/Source/GenericMethods.antt`: `unmet : Requirement` (a bound with a false fact,
asked once a cycle's fuel is spent) and `by_fuel : X → (X → X) → ℕ → X` (base at no fuel, one more
step per unit). So the prover never writes a recursive definition: for each cycle it writes one
non-recursive `step` from the record of the cycle's `*-picked` families at fuel n to those at n+1.
`by_fuel b s (suc n)` unfolds to `s (by_fuel b s n)` with `n` a variable, which is what a proof at
fuel `suc j` needs. Checked: generated, glue, guarantees, statements, checker.

Next (B): `descriptions` writes, per cycle (same crate by necessity), the record type of its
families, `base` (each family's `given` with `unmet` for the methods that lead back), `step`, and
`M-picked = λ fuel …. (by_fuel base step fuel).M`; `generic_methods` cites the other method at the
fuel below instead of leaving it out. Open: where a bound outside the cycle gets its fuel (fixed
top fuel D), and how an impl of a cycle's method is proved for every fuel (statements / proof-terms).

## How an impl of a cycle's method gets a row at every fuel (2026-12-20)

`checker/src/Generics/GenericImpls.antt`, `HasTriplesIfMet G f`: for EVERY `g : f.Generics`, a
`Declared (callee_at f … g) (provided (bounds_at … (instance_at f g).constraints) (row_at …))`.
So if the fuel is one of the function's generics (a ghost), "a row per fuel" is already the shape;
nothing in the checker's structure changes. The body proof (`Calls G (calls_partially f)`) is one
term over all `g`: at fuel 0 the givens hold `unmet` (a false fact), so the proof must be "from a
false given, anything"; at `suc j` the givens unfold one `step` and the usual proof goes through.
That vacuous case is the one checker lemma that may be new (look for an existing one first).

## Step A2 done, and step B's concrete design (2026-12-20)

- `checker/src/Generics/Meets.antt` `unmet_is_never : Shown G α [other_bound (fact_bound ⊥)] → ⊥`
  (`shown.met.0.satisfied.fact.lower`): a body proof at spent fuel ends with it. Checked.
- The cut happens in TWO places of `descriptions/src/generics/picked.rt`: `generic_methods` (a
  pick's `given`, `bounded` = the method being picked) and `ask_generic_methods` (a function's own
  bounds when `is_own`: so `u8::put`'s own `T: Serialize`, which `own_constraint` searches).
- Design, with no recursive definition and no fuel number inside a cycle:
  - per method M of a cycle, `M-picked-from : Families → (M-picked's current type)`, written like
    today's `M-picked`, except that a method N that leads back is cited as `lower.N …` (the family a
    unit below) instead of being left out;
  - per cycle, `Families` = record of the cycle's `*-picked` types; `Cycle-base` = each method's
    today's (cut) pick with `unmet` added in place of the left-out methods; `Cycle-step = λ lower.
    record { M = M-picked-from lower; … }`;
  - `M-picked fuel = (by_fuel Cycle-base Cycle-step fuel).M`;
  - outside a cycle (signatures, impl headers) `generic_methods` cites `M-picked D` (D = 32);
  - a cycle method's declaration and its impls take a fuel ghost f; their own bounds are described
    from `(by_fuel … f)`. The impl's rows at f then match a bound asked at fuel k−1 definitionally
    (same term with f := k−1), which `HasTriplesIfMet`'s "a row per g" needs.
- Statements / proof-terms: the fuel ghost in a cycle method's contract; at a call in the body the
  callee's pick gets `f − 1` (we are under the split `f = suc j`, so it is `j`); at `zero`, end with
  `unmet_is_never`.

## The design's key equations, checked (2026-12-20)

`notlar/adim-model/src/Fuel.antt`: the skeleton (a cycle's `Families`, `base`, `step`, `by_fuel`)
with a requirement reduced to `unmet | plain | at m r`. By `refl`, with the fuel a VARIABLE `j`:
the row a bound at `suc j` asks of `put` is the very term of the impl's row at ghost `j`
(`rows_match`); `put`'s own bound at `suc j` holds `serialize` (`own_bound_has_serialize`); at 0
it is `unmet` (`spent`). A wrong equation (impl at `suc j`) is refused. So the match needs no
equality lemma, as long as the prover writes the bound's lower family as `by_fuel … j` itself.
The real terms are larger (families of functions over generics), but they reduce the same way:
a projection of `by_fuel b s (suc j)` is one `step`.

## Adım B, açıklama tarafı (derlenmedi)

- `values.rt`: `Cycle { Top, Spent, Below }`, `Values.cycle`.
- `generics/picked.rt`: `TOP_FUEL = 32`, `is_in_a_cycle`, `CYCLE_*` adları; `describe_picked_method` bir `Cycle` alır.
  Spent'te döngü metodu `λ_ λ_. unmet` olur (tipi `Implied → List Also → Requirement`, `generic_method`'un kısmi uygulamasıyla aynı).
- `claims.rt`: döngü metodu için `-picked-spent`, `-picked-from` (λ lower : cycle-families), `-picked` = λ fuel. (by_fuel cycle-base cycle-step fuel).M;
  `add_cycles` crate başına `cycle-families : Type (𝓁 + 1)`, `cycle-base`, `cycle-step` tanımlar.
- Biçim yerelde gerçek türlerle denendi (`notlar/yakit-sekil`, 5 tanım geçti). Öğrenilen:
  `Type _` bu kayıt türünde seviyeyi bulamıyor, açık seviye yazıldı; derleyicinin `define`'ı her yerde açılır (abbrev gibi), deneme de öyle.
- Kalan: ifadeler/ispat tarafında yakıt hayaleti (döngü metotlarının bildirimi ve impl'leri), 0'da `unmet_is_never`, sunucu derlemesi.

## Adım B, bildirim (derlenmedi)

- Bulgu: `-as-declared` adımdan okunursa döngü olur (adım → picked-from → as-declared → adım). Çözüm: bildirim de üç parça:
  `-as-declared-spent`, `-as-declared-from fuel-below lower`, `-as-declared = λ fuel. at_fuel base step fuel spent from`.
  Adım ve picked-from yalnız `-from`/`lower` okur.
- Mantık: `by_fuel`'in adımı yakıtı da alır; `at_fuel` (yakıta göre spent/from) ve `on_fuel` (yakıtta bölen ispat) eklendi.
- Tek ölçüt `generics::picked::of_a_cycle` (gelecek tanımlayan metot dışarıda).
- Yerel deneme (`notlar/yakit-sekil`, 10 tanım): adım açılımı, bildirimin seçimle aynı terim olması, bölmeli ispat kalıbı geçti.
- Kalan (adım C): impl metotlarına ve trait metodunun kendi gövdesine yakıt hayaleti (`Binder::Any(ℕ)`), kendi sınırlarında `at_fuel`;
  ifadeler/ispat tarafında gövde ispatı `on_fuel` ile (0'da `unmet_is_never`), çağıranın yakıt seçmesi. Şimdilik impl'ler bildirime 32'de bakar.

## Denetim (2026-12-20 akşam) ve adım C'nin haritası

- Seviye riski kapandı: gerçek bildirim türü (Ty, Witness, B.Members, Region → Method) `at_fuel`'e sığıyor (yakit-sekil, 12 tanım);
  TyFamily ve AnyTable da Type (𝓁 + 1). Yalnız Bound Type (𝓁 + 2), ama bağlayıcı alanı olarak kullanılmıyor.
- Yakıt hayaleti mantıkta hazır bir yer buluyor: `Header.for_value (A : Type 0)`; `Choice` çağırana bir ℕ seçtirir,
  `choose` onu atlar. Açıklamada `Binder::Small(word("ℕ"))` bunu üretir. Yeni mantık gerekmez.
- Asıl iş üç crate'te eş zamanlı:
  1. descriptions: impl metodunun ve trait metodunun kendi `Generics`'ine (yalnız `Generics::new` yolu; `generics_of` yolu almaz,
     `picked_arguments` Small'ı kabul etmez) miras parametrelerden sonra `fuel` bağlayıcısı; kendi sınırlarında döngü metotları `at_fuel`,
     `generic_method_at` Top'ta `fuel` değişkeni.
  2. statements: `scope.rt`'deki slot listesi bağlayıcılarla birebir; yeni bir `Sort::Fuel` slotu aynı yere.
  3. proof-terms: çağrıda yakıt seçimi. Bir sınır üzerinden çağrıda impl'in yakıtı, bildirimin yakıtıyla aynı terim olmalı
     (TOP_FUEL ya da alttakinden `suc fuel-below`); gövde ispatı `on_fuel` ile.
- Bu üçü yerelde derlenemez; her deneme bir sunucu derlemesi (~45 dk).

## serde yakıt ölçümü (2026-12-20 akşam): tasarım B'de iki açık

serde_core 1.0.230'da döngüler: ser tarafı `Serialize::serialize<S: Serializer>` ⇄ Serializer/SerializeSeq/… içinde
`T: Serialize` alan 14 metot (döngü uzunluğu 2). de tarafı `Deserialize::deserialize` → `Deserializer::deserialize_*<V: Visitor>`
(29 metot) → `Visitor::visit_seq<A: SeqAccess>` / `visit_map` / `visit_enum` / `visit_some` → `SeqAccess::next_element<T: Deserialize>` …
(döngü uzunluğu 4). "32 yeter mi" sorusu yanlış soru çıktı; asıl iki açık:

1. **Başlık sınırları sabit yakıtta.** `impl<T: Serialize> Serialize for Option<T>`: `T: Serialize` döngü dışında, `serialize`'ı
   yakıt 32'de verir. Ama `Option::serialize` gövdesi her f için kanıtlanmalı ve `s.serialize_some(v)` çağrısı T'nin `serialize`'ını
   f'ye bağlı bir yakıtta ister. 32 ≠ f-2 → kanıt hiçbir sabit yakıtla tutmaz. Gerek: döngü dışındaki sınırlar her yakıtı vermeli
   (yakıt, çağıranın seçtiği gizli bir sabit genel parametre gibi `Picked`'in içinde olmalı).
2. **Yakıt 1'de gövde kanıtlanamaz.** Yakıt 0'da seçim `unmet` içerir (çağrılamaz). Gövde f=1'de kendi sınırından yakıt 0'daki
   metodu çağırır → `unmet`'i göstermek gerekir → olmaz. Gövde yalnız f=0'da boş (vacuous). Yani "0'da karşılanamaz" tabanı,
   iç içe çağıran her gövdeyi 1'de kanıtsız bırakır. Taban "kesik hal" (bugünkü) olursa bu kez gövde 0'da LEADS_BACK verir.
   Bu, adım saymanın bilinen sorunu; çözümü genelde "later" (▷) ve Löb tümevarımı — yani `by_cycle` yolu.

## Uygunluk kanıtı okundu (2026-12-20 akşam): "izlenmez" kesmesi çok iş parçacığında

- Kesme yeri zaten var: `Bodies.Goal` ("adequacy'nin bir iş parçacığını izlemeyi bıraktığı yer"), `Calls.antt` `aiming`/`retarget`
  bir iş parçacığının planını hedefe "vardı" (`arrived`) diye bitirtiyor. Ama güvenlik teoremi `still_safe`/`always_safe`
  `aimless` ister: hiçbir iş parçacığı hedefe varmamalı. İzlenmeyen bir iş parçacığı gerçek makinede çalışmaya devam eder ve
  sahip olmadığı belleğe dokunabilir; bu yüzden "izlenmez" tek başına çok iş parçacığında güvenli değil.
- Doğru biçim sonlu önek: her k adımı için, k'ye kadar her iş parçacığının yaptığı atlama sayısından büyük bir yakıt seçilirse
  k'ye kadar hiçbir iş parçacığı kesilmez, `always_safe` olduğu gibi işler. k'ye kadar iş parçacığı sayısı sonlu, yani böyle bir
  yakıt hep var. Tek iş parçacıklı oyuncaktaki argüman böylece çok iş parçacığına taşınır.
- Ama bunun şartı: yakıtı **uygunluk kanıtı** (k'ye göre) seçmeli, programın kanıtı değil. Oysa tasarım B'de yakıt derlemede
  sabit (32) ya da çağıranın kanıtında seçilen bir sayı. serde'de çalışma anı özyinelemesi (iç içe JSON değeri) jenerik yoldan
  geçtikçe yakıt harcar (her seviye ~2 birim), derinlik çalışma anına bağlı; sabit bir yakıt yetmez.
- Sonuç: yakıt her iş parçacığının iddiasının (claim/`Fold`) bir alanı olmalı ve `main` dahil yakıt-genel kanıtlanmalı; adequacy
  her k için yeterli yakıtı seçer. Bu, mantığa adım sayısı (step-index) eklemek demek: `Fold`'un 9 yerde kurulduğu, triples ve
  `meets_declared`'e dokunan bir değişiklik. Adım 2a notundaki "bütçe kısmi bir iddianın özelliği olmalı" bulgusuyla aynı yer.

## İki iş parçacıklı oyuncak kanıtlandı (2026-12-20 akşam)

`notlar/adim-model/src/Heap2.antt`: iki iş parçacığı, her birinin kendi yığını ve hücresi (sahiplik), keyfi zamanlayıcı
(`sched : ℕ → Bool`). Kanıtlandı: iki kod da "her bütçede hata yok" ise, hiçbir zamanlayıcıda hiçbir adımda ikisi de çökmez
(`never_crash2`); serde biçimli iki ana program yan yana (`two_mains`). Bütçeyi teorem seçer: r adımlık önek için r. Bir adımda
yalnız bir iş parçacığı ilerler ve en çok bir birim harcar (`preserved`); öbürü yalnız bütçe düşüşüne katlanır (`down`, çünkü
bütçe büyüdükçe sonuç yalnız `out`tan kesinleşir). Model toplam 96 tanım, `--no-cache`, aksiyom ve boşluk yok.
Modellenmeyen: paylaşılan bellek protokolü (değişmez) — ayrılmış sahiplikle yetinildi; Rattle'da bu, adım başına korunan
genel değişmezle (`Books`/`Safe`) zaten taşınıyor. Kalan asıl iş: bütçeyi gerçek iddianın (claim) alanı yapmak.

## Adım C planı (2026-12-20 akşam): yakıt `Fold`'un alanı (onay bekliyor; güvenilen çekirdek)

Neden `Claim` değil `Fold`: `Claim` 135 dosyada, 102 elle kurulum. `Fold` zaten her çağrının "izin" bilgisi; çağrı kuralı
`CanCall caller callee = Includes × CanFall` her çağrıda denetleniyor ve toplam kodun azalan ölçüsü (`measure`, `FallsTo`) tam
bu kalıpta. Tam `Fold` literali yalnız 5 (gerisi `record partial_fold { … }`); yeni alan `partial_fold`'da varsayılan `none`.

1. `triples/src/Fold.antt`: `budget : Option ℕ`. `CanCall`'a: çağıranın yakıtı `some (suc n)` ise yakıtlı çağrılan `some m`,
   `m ≤ n`; yakıtsız çağrılan serbest; çağıranın yakıtı `some 0` ise yakıtlı çağrı yok (orada durulur). `none` = bugünkü davranış.
2. `sep/src/Adequate`: `Goal` = "iş parçacığı yakıtı 0 olan bir yakıtlı çağrının önünde". Bu çağrının çözümü kanıt yerine
   `arrived` (izlenmez). `always_safe`'in `aimless` şartı yerine: "main'in yakıtı ≥ k ise k adım içinde `Goal` yok" (her atlama
   yakıtı en az 1 düşürür, atlama ≤ adım). Ana teorem: her k için main'i yakıt k ile başlat → k'ye kadar güvenli
   (`Heap2.never_crash2`'nin gerçek hali). Yalnız kısmi (`MayRepeat`), kimseye borcu olmayan kod; toplam kod `budget = none`
   zorunlu, böylece `guarantees`'in canlılık sözleri etkilenmez.
3. `ownership`/`contracts`: `Declared.by_cycle` korunur; `meets_declared` yakıta dokunmaz (satırlar yakıt-genel).
4. Derleyici (açıklamalar): döngü metotlarının ve onlara giden yoldaki fonksiyonların hayaletine yakıt (çağırandan bir eksik);
   döngü dışındaki sınırlar her yakıtı ister (sabit 32 kalkar); yakıt 0 tabanı `unmet` değil "çağrılamaz/durulur".
   Bu oturumda yazılan aile/adım/`by_fuel` tesisatı korunur.
5. Sıra: (1) ve (2)'yi yerelde AnTT ile (mantık kütüphaneleri yerelde denetlenebiliyor), sonra (4) ve sunucu.

Risk: (2) `Plans`/`Books`/`Runs` içinde `aimless`'a dayanan her lemmaya dokunur (`Calls`, `Fair`, `Limits`, `Runs`, `Books`);
canlılık teoremleri (`Fair`, `Endless`) `aimless`'ı olduğu gibi kullanmaya devam etmeli (yakıtsız kod için).

## Adım C.1 bitti (2026-12-20 akşam): yakıt `Fold`'da, bütün mantık önbelleksiz temiz

- `triples/src/Fold.antt`: `budget : Option ℕ` ve `spends : Bool` (varsayılan `none`/`false`). `CanJump b` = kısmi ya da
  `runs_on`. `WithBudget a b X` = çağrılanın yakıtı yoksa ya da atlayamıyorsa yalnız `X`, yoksa `X × BudgetFalls a b`.
  `Falls` iki dalda da `WithBudget`; `CanFall`'un ölçüsüz yan kapısı da. `BudgetFallsTo`: harcayan çağrılana kesin `<`,
  ötekine `≤`; yakıtsız çağıran yakıtlıyı çağıramaz. Yakıt yalnız atlamaları sayar: sonlanan toplam kod atlamaz (`total_stays`).
- Bu biçim eski türleri değiştirmiyor: yakıtsız ya da atlamayan çağrılanda tür tam eskisi. Bu yüzden ~100 test kanıtı aynen geçti.
- Yeni/değişen lemmalar (`sep/src/Proofs/Fold.antt`): `guard_parts/guard_budget/guard_make`, `budget_trans`, `budget_of`,
  `jumps_back`, `can_fall_budget`, `total_stays`, `not_total_jumps`; `falls_by`, `can_jump` yakıt kanıtı alır.
- Çağrılanın yakıtını bir fazla alan sarmalayıcılar: `Cost.costing`, `Main.one_above` (programın girişi), testte `unmeasured`
  (`lifted`, `lifted_falls`, `lifted_within`). `Opaque.lowered` bir iddia, harcamaz olarak işaretli.
- Anlamlı test değişiklikleri: `Specs/Totality` "kısmi kod her kısmi satırı çağırabilir" artık satırların yakıtsız olduğunu
  varsayıyor (`unbudgeted`) — yeni kuralın gerçek sonucu.
- Denetim: 54/54 kütüphane `0 not`, önbelleksiz (`linux/table` önceden de denetlenemiyor). Derleyici `Fold`'u elle kurmuyor.
- Henüz yok (C.2): uygunluk kanıtında `Goal` = "yakıtı 0 olan harcayan satıra atlama" ve "main yakıt k ⇒ k adım güvenli".

## Adım C.2 başlangıcı: C.1 kuralında sağlamlık açığı (2026-12-20 gece)

- Durma (`Goal`) yakıtı 0 olan harcayan çağrıda olacaktı. Ama çağrılanın satırını (`∃ z`) **çağıran seçiyor**: C.1'deki
  "yakıt düşer (`<`/`≤`)" kuralıyla yakıtı 10 olan kod, çağrılanı yakıt 0'la seçip iş parçacığını hemen durdurabilir.
  Sonlu önek savı ("main yakıt k ⇒ k adım güvenli") çöker.
- Doğru anlam: yakıt = "durmadan önce bütün çalışmanın daha atabileceği adım sayısına bir alt sınır". Uygunluk kanıtı
  küresel bir saat c tutar (her adımda bir düşer), her çerçeve için `c ≤ yakıt` değişmezi. Kural ters yönde olmalı:
  harcayan çağrıda `n ≤ suc m`, ötekinde `n ≤ m` (yakıt adım başına en çok bir düşer; artması serbest).
  Spawn da aynı kuralı ister (`starts` şu an yalnız `Includes`). Durma: `budget ≡ some 0` ⇒ c = 0 ⇒ ≥ k adım geçmiş.
- Bu kural geçişli değil: `falls_trans`/`callee_claims_more` iki harcayan çağrıyı tek adıma katlıyor (bir çağrılanın
  gövdesini çağıranın çerçevesinde çalıştırma). Saat anlamında bu gerçekten sağlam değil (bir fiziksel adım kayboluyor).
  Denendi: yalnız `budget_trans` reddedildi; zincir `Cost.may_call_trans` (Opaque.covers_trans, Phoenix testi) ve
  `claims_less_than_callee` (typing Inherited, statements Refinement, sep Closing, Trees testi) üzerinden yayılır.
- Çözüm seçenekleri: (1) katlamaya "aradaki çağrılan yakıtı düşürmedi" koşulu eklemek; derleyicinin ürettiği kanıtlara
  kadar yayılabilir. (2) Katlamada (`ClaimsLess`) bir yakıt payı taşımak. (3) yakıtı Fold'dan çıkarıp kalıcı bir
  hayalet saat kaynağı (`saat ≤ n`) yapmak: çağrı adımında `saat ≤ suc n ⊢ saat ≤ n`, durma `saat ≤ 0` ister; katlama
  kaynağı adım olmadan düşüremez, Fold kuralları eski haline döner. Deneme değişikliği `git stash`te.

## C.2 saat: yapılanlar ve kalan tasarım (2026-12-20 20:20)

Yapıldı (hepsi temiz): `Machine.ticks` tablosu; `Books.ticks` + `own_part news horizon ticks` (tik arzı defterde);
her ilerleyen adım bir tik adı harcar (`Books.tick`, `booked`); `ticked n` (triples/Milestones: n-1 veya sonrası bir tik
adının payı); `ticked_within : ticked n ∗ supply M.ticks tt t ⊢ n ≤ t` (kod atılandan fazla adım bilemez).

Kalan tasarım (güvenilen kurallar, `triples/src/Rule.antt`):
1. Bir çağrı adımında adımı atan iş parçacığı yeni basılan tikin bir payını alır: `calls` içinde
   `ticked s -∗ ticked (suc s) -∗ …` biçiminde (uygunluk kanıtı `booked`'da harcadığı adı atmak yerine verir).
2. Yakıt: `fuel n := ticked (K - n)`, K = `Machine`'in yeni alanı (uygunluk kanıtı önek uzunluğuna göre seçer).
   main `fuel K = emp` ile başlar. Çağrıda yakıt adım başına en çok bir düşer (1'den gelir); katlama adım kaybetmez,
   çünkü yakıt bir kaynak, satır alanı değil. Spawn: `ticked` paylaşılabilir (yarıya bölünür), çocuğa verilir.
3. Durma: `calls`'a ikinci kol: `fuel 0` (= `ticked K`) ile iş parçacığı durabilir (`Goal`). `ticked_within` ⇒
   durma ancak ≥ K ilerleyen adımdan sonra. Uygunluk: "her K için ilk K adım güvenli" (aimless yerine).
4. Derleyici: döngü metotlarının satırlarına yakıt hayaleti, 0'da durma kolu.

## C.2 çağrı kuralı: deneme ölçümü (2026-12-20 20:45)

Denetim: 54/54 temiz; `triples`/`sep` ayrıca `--no-cache` (bütün bağımlılıklar yeniden) temiz.
Deneme (geri alındı): `meets_row` = `(stepped -∗ L.pre …) ∗ …`, `stepped = ∀s. ticked s -∗ ticked s ∗ ticked (suc s)`
(çağrı bir adımdır; çağrılanın ön koşulu o adımın tikini kullanabilir). Kırılan kök yerler: sep 5 (Thread.node_step,
begins, steps_in; Operations/Requests.call_rule), contracts 4 (Steps.by_row, RunsMain.main_called,
Spawning.runs_on/runs_owing), universes 1, contracts/tests 11. Geri kalan yüzlerce red bunlara bağlı zincirleme.
Kurucu tarafın onarımı mekanik: `L.pre ∗ … ⊢ meets_row` (hediyeyi at) lemması.
Asıl iş tüketici tarafta: hediyeyi (`stepped`) adımı atan iş parçacığına uygunluk kanıtı vermeli. Tik arzı
`own_part`'ta (Books), iş parçacığı oyunu ise hayalet; fiziksel adım `Pool.step_by` içinde ve `X` (own_part) üzerinde
genel. Plan: `step_by`'a "adımda X'ten iş parçacığına bir hediye" kancası (`X ⊢ X' ∗ G`), `booked`'daki tik
basımını oraya taşımak (adı atmak yerine payını vermek).

## C.2 hediye: neden "tek lemma" yetmiyor, kesin tasarım (2026-12-20 21:00)

- `stepped = ∀s. ticked s -∗ ticked (suc s)` bir **kaynak** olarak verilemez: büyüsü (wand) sonra kullanılınca
  `s ≤ t`yi denetleyecek tik arzı onun elinde değil (arz deftere ait). Hediye, arz ve iş parçacığının bildiği tik
  **aynı anda** elde iken, adımın içinde uygulanmalı.
- Bu yüzden kural biçimi: `meets_row = ∃s. ticked s ∗ (ticked (suc s) -∗ L.pre …) ∗ …` (çağıran bildiğini verir;
  eski kurucular s = 0 seçer: `ticked 0 = emp`; tek yardımcı lemma).
- Tüketici: `Thread.thread_rule` çağrı kolu `∀t. tikpart t -∗ tikgeri t ∗ O (çağrılanın kökü)`; `tikpart t` =
  t adının tam payı ∗ `supply (suc t)`. `node_step` içinde: iş parçacığının `ticked s`'i ile tam pay + arz ⇒ s ≤ t
  (`given_out`, tam payın dışlayıcılığı); yarım pay ⇒ `ticked (suc s)`; büyü uygulanır; s = 0 ile yeniden sarılır.
- `Pool`: `X` sabit; adım öncesi ve sonrası ayrı olmalı (`Xb`, `Xa`): çağrı adımında `Xb ⊢ tikpart t ∗ (tikgeri t -∗ Xa)`,
  ötekilerde `Xb ⊢ Xa`. `Books.take_step` her adım için `Xb = own_part (suc t) ∗ t adı tam`, `Xa = … ∗ ∃q. t adı q`
  kurar; `booked` artığı atar. `Pool.step_by`'ın ~15 kolu `Xa`'ya çevrilir (mekanik ama büyük).

## C.2 hediye: tesisat bitti, kural değişikliği bir çatışmaya takıldı (2026-12-20 22:00)

Bitti, temiz (54/54): `Pool`'da adım sonrası defter `Xa` ve `lend : X ⊢ ∃t. lent t ∗ (handed_back t -∗ Xa)`;
çağrı adımı (`calls_function`) iş parçacığına t adının tam payını ve arzı ödünç verir, bir payını geri alır
(`settle_call`); `thread_rule`'un çağrı kolu `on_tick`. `Books.lends` (defter ödünç verir, sayaç bir artar).
`Thread.with_loan : ticked s ∗ lent t ⊢ ticked (suc s) ∗ handed_back t` kanıtlı (dışlayıcılık + arz sınırı).
`given_out`, `ticked_within` Thread'e taşındı. Hediye henüz kimse tarafından kullanılmıyor (`untouched`).

Denenip geri alınan: `meets_row = ∃s. ticked s ∗ (ticked (suc s) -∗ L.pre …) ∗ …` + `opened_row`/`row_now`/`cash`.
`sep`'te yalnız iki kök kaldı ve ikisi aynı çatışma: `Limits.call_is_within` (AlwaysWithin) ve `Calls.call_returns`
(AlwaysTotal) iş parçacığını **çağrı düğümünde, adımdan önce** başka bir satıra oturtuyor; bunun için `L.pre`'yi
açıyorlar. Kilitli ön koşulda bu yapılamaz (seçilen satır büyünün içinde kalır). Bu iki teoremin hipotezlerini
`contracts/Returning`, `contracts/Limits` ve bir test, değişmezler ve `world_shift` ile üretiyor; kilitli biçim
onlardan türetilemez.
Seçenekler: (B) yeniden oturtmayı adımdan sonraya, çağrılanın köküne taşımak (orada `L.pre` açık); hipotezler
değişmez, yalnız `Limits`/`Calls` yeniden düzenlenir. (A) yalnız yakıtlı satırları kilitlemek (satıra bayrak),
öbürleri eski biçimde; `Limits`/`Calls` kilitli satırlar için ek hipotez ister. Öneri: B.

## C.2 B yolu bitti: güvenilen çağrı kuralı tik sayar, bütün mantık temiz (2026-12-20 23:00)

Güvenilen kural (`triples/src/Rule.antt`): `calls` artık `called runner m i z Φ`. Ölçüsüz (kısmi, atlayan) çağrılan:
`∃s. ticked s ∗ free (counted_row s)`, `counted_row s = (ticked (suc s) -∗ L.pre) ∗ (∀v. post -∗ Φ v)`: çağıran
bildiğini verir, çağrılanın ön koşulu bir adım fazlasını bilir. Ölçülü (toplam) çağrılan: eski `meets_row`. Neden:
`Closing` toplam kodun çağrılarını gövdeye gömer (fiziksel adım yok), tik orada sağlam olmazdı; toplam kod ölçüsüz
koda çağrı yapamadığı için orada `called_measured` ile hiç tik yok.
Uygunluk: çağrı adımı ödünç tikle ön koşulu açar (`called_open`, `calls_open`, `opened_calls`); yeni iş parçacığının
ilk çağrısı (`first_row`, `steps_in_first`) da sayılan bir adım. `picked` artık kilitli ön koşul (`held_pre`).
B: `Limits.switching` ve `Calls.switching` satırı adımdan önce değil, adım ön koşulu açtıktan sonra çağrılanın
kökünde seçer (`steps_in_row` + `repick`: hayalet adımda `within`/`is_total`, sonra satıra göre `by_cases` →
`solution`). Hipotezler (`AlwaysWithin`, `AlwaysTotal`) ve onları üreten `contracts` kanıtları değişmedi.
Kurucular: `called_now` (sep/Proofs/Rule) — eski biçim + `ticked 0 = emp`; `contracts` Steps/RunsMain,
universes Library, testler EventLoop/Host/Totality; specs `called_beside`/`after_beside`.
Denetim: 54/54 boş önbellekle. Sıradaki: yakıt (`fuel n := ticked (K - n)`), durma kolu, "her K için ilk K adım".

## C.2 durma kolu (2026-12-20 23:40), bütün mantık temiz

- `Machine.deadline : Option ℕ` (RunClaims'te de; `contracts/Link` şimdilik `none`).
- `past_deadline` = son tarih yoksa `never`, `some K` ise `ticked K`. `UnderDeadline t` = yoksa Unit, varsa `t < K`.
- Güvenilen kural: kısmi koda çağrı `called none = (∃s. ticked s ∗ free (counted_row s)) or past_deadline`:
  son tarihi bilen kod satır yerine durabilir. Yeni iş parçacığının ilk çağrısı (`first_row`) da aynı.
- Uygunluk: çağrı adımının ödüncü `UnderDeadline t` taşır (`on_tick`, Pool `lend`); `past_tick`/`past_lent`:
  son tarihten önce `ticked K ∗ lent t ⊢ never`. Yani durma kolu, son tarihe gelmeden hiç kullanılamaz; Limits/Calls
  ek varsayım istemeden ele alır. `take_step`/`booked`/`lends` `UnderDeadline books.ticks` ister; bugünkü
  (sonsuz koşu) teoremler bunu `Bodies.room`'dan alır, o da `Proved.no_deadline : M.deadline ≡ none`'dan.
- Kalan: (1) önek teoremi: `deadline = some K` için ilk K-1 adım güvenli (Safe'e `books.ticks ≤ adım` bağı,
  `room` adım sayısından); (2) derleyici: döngü metodu satırlarına yakıt (`ticked (K - n)`), 0'da durma kolu.

## C.2 önek teoremi kanıtlandı (2026-12-21 00:10), 54/54 temiz

- `Proofs/Adequacy.safe_before K (M.deadline ≡ some K) steps (step_count steps < K) n : ∥ Safe n s ∥₁`:
  son tarihli makinede K'dan az adımda ulaşılan her durum güvenli (`safe_trace` ile izi izinli). Durma kolu
  bunu bozmaz: son tarihten önce çağrı adımında çelişki (`past_lent`).
- Araçlar (`Adequate/Runs`): `SafeFor r n s` (r adım pay), `under_less`, `step_count`, `still_safe_for`,
  `reach_for`. `Advance.same_ticks` (düşünceler tik değiştirmez), `Preserved` adımın `after.ticks ≡ suc` bilgisini taşır;
  `Fair.advanced` tikleri yok sayar (kayıt eta'sı ile).
- "Son tarih yok" artık kayıt alanı değil: sonsuz teoremlerin parametresi (`Runs`, `Fair`, `Limits`, `Calls` için
  `room`; dışa açık `adequacy`/`total_call_returns`/`limited_call_is_within` için `M.deadline ≡ none`; `contracts` `refl`).
- Denetim: derleyicinin ürettiği kanıtlar `RattleTriples`/`RattleContracts`'a doğrudan atıf yapmıyor; sertifika verisi
  `checker`/`generated`/`glue` üzerinden denetleniyor, onlar temiz. Uçtan uca deneme sunucu derlemesinde.
- Kalan: (1) `safe_before`'ı gerçek koşulara (`Real.Steps`, kopya katmanı) ve `contracts`'ın üst teoremine bağlamak;
  (2) derleyici: döngü metotlarına yakıt satırları (`ticked (K - n)`), yakıt 0'da durma kolu.

## C.2 önek teoremi gerçek koşulara ve contracts'a bağlandı (2026-12-21 00:50), 54/54 temiz

- `Adequacy.trace_allowed_before K (deadline ≡ some K) state steps (model_steps state steps < K)`: gerçek makine
  koşusu (`Real.Steps`), kopya katmanıyla modele taşınır (`copied_steps`, `made_sure`); izi izinli.
  `model_steps` = modelin adım sayısı: her gerçek adım bir, uyanan bir iş parçacığı kalkarken bir fazla ekleyebilir.
  Gerçek adım sayısına göre üst sınır (en kötü ~karesel) kanıtlanmadı.
- `contracts/Link`: bağlanmış makinenin son tarihi artık parametre (`deadline : Option ℕ`); bugünkü bütün kullanımlar
  `none`. `linked_trace_before K`: son tarihli bağlanmış program için üst teorem. Program kanıtları zaten her ayarda
  (`AlwaysProved.in_any_setting`) kurulduğu için son tarihli makinede de geçerli.
- Derleyici için sonuç: yakıtlı (döngü metotlu) bir program son tarihsiz makinede kanıtlanamaz (yakıt 0'da durma kolu
  `never`); onun için `AlwaysProved` "son tarihli her ayarda" diye gevşetilmeli ve üst teorem `linked_trace_before`
  olmalı. Yakıt satırı: `fuel n := ticked (K - n)` (çağıran bildiğini verir, çağrılan bir fazlasını bilir).

## Son tarihsiz makinede yakıtlı programlar (linked_trace)

Sorun: yakıt 0'da durma kolu `past_deadline` ister; son tarihsiz makinede bu `never`, yani yakıtlı bir
döngü metodunun kanıtı orada hiç kurulamaz.

Çözüm: güvenlik bir önek özelliği, gerçek koşu son tarihe bakmıyor. Bir duruma `n` model adımında
varılmışsa, son tarihi `n + 1` olan makinede önek teoremi o durumu güvenli bulur
(`contracts/src/Link.antt`, `linked_trace`). Adım sayısı (`model_steps`, `linked_count`) artık
kanıtsız tanımlı, son tarihe de bağlı değil; bu yüzden aynı sayı her iki makinede geçiyor.

Kanıtlar `ProvedOn` kaydıyla veriliyor: `Ok : Option ℕ → Type 0` hangi son tarihlerde kanıtın
geçtiğini söylüyor. Sonsuz (son tarihsiz) sonuçlar (`link`, `in_some_setting`, Limits, Returning)
`Ok none` istiyor; eski `AlwaysProved` `everywhere` ile çevrilip `tt` veriliyor. Yakıtlı programlar
`Ok = HasDeadline` verir ve `linked_trace` ile her koşunun izine uyduğunu alır; ama sonsuz
koşu/dönüş sonuçlarını (Limits/Returning) almazlar — onlar zaten yakıtla doğru değil.

Denetlenmedi: `model_steps`'in gerçek adım sayısına göre üst sınırı (yaklaşık karesel) kanıtlı değil;
sonuç bunu gerektirmiyor, yalnızca bir sayının var olması yetiyor.

## Durma kolu çağrı izninin dışına alındı (2026-12-20 23:00)

Bulgu (derleyici tasarımında): yakıt 0'daki metodun gövdesinde döngüye geri dönen sınırlar `unmet`;
onlar üzerinden yapılan çağrı için çağrı izni (`CanCall`, satırın `z`'si) hiç kurulamaz. Durma kolu
`called`'ın içindeydi, yani `∃z. given CanCall (...)` altında: izin olmadan durulamıyordu. Onaylı
C planındaki biçim zaten "`calls`'ın ikinci kolu"ydu; uygulama bundan sapmıştı.

Değişiklik (güvenilen `triples/src/Rule.antt`):
`calls fold runner i Φ = (∃₁z. given CanCall (called …)) or stops fold`,
`stops fold = given (may_deadlock fold ≡ true) past_deadline`. Toplam kod (`IsTotal` ⇒
`may_deadlock ≡ false`) hiç duramaz; Closing (toplam çağrıları içe alan kanıt) bu yüzden etkilenmez.

Sağlamlık: durma kolu uygunluk kanıtında her yerde çelişki:
- çağrı adımında (`calls_open`, `steps_stopping`): ödünç tik ile `past_lent` (son tarihten önce);
- adımsız (seçilmiş satır) kolda `picked`'e de `or past_deadline` eklendi; onu tüketen Limits/Calls
  sonsuz-koşu sonuçları `room`'dan `no_past` ile çelişki çıkarır (son tarihsiz makinede);
- ana iş parçacığının ilk çağrısı (`first_call`, `thread_leads`): son tarih 0 olabilir (orada
  `past_deadline = emp`), bu yüzden ayrı bir dal, adımı `steps_stopping`.
- `SepWeaken`: zayıflatma `still_partial` ile kolu taşır.
Bütün çağrı kanıtları (derleyicinin `Steps.by_row`'u dahil) sol kolu `on_left` ile seçer.

## Derleyici tarafı haritası (2026-12-20 23:40): tik, formül diline girmeli

Mantık tarafı tamam: tik kaynağı, sayan çağrı kuralı, izinsiz durma kolu, önek teoremi, son tarihsiz
`linked_trace`. Derleyicinin yapması gereken: döngü metodunun yakıt n'deki satırının ön koşulunda
`ticked (K ∸ n)` (K = son tarih) olsun; gövdede yakıtlı her çağrı sayan kural ile (`ticked s` verir,
çağrılan `ticked (suc s)` alır), yakıt 0 gövdesinde döngü çağrıları durma kolu ile.

Engel: üretilen kanıtlar ön koşulu `Formula` olarak taşır (`row_of`: `pre = fgiven … (frunning …)`,
`Meets`: `mean (s.pre z arguments)`). `ticked` bir `Assertion`; formül dilinde karşılığı yok. Çerçeve
kuralıyla taşınan bir tik gövdedeki çağrılara ulaşmaz. Seçenekler:
1. `Formula`'ya `fticked` atomu (specs, güvenilen çekirdek değil) + `statements` ön koşula yazar +
   `proof-terms` çağrı yerinde sayan kuralı ve yakıt 0'da durmayı üretir. Ayrıca açıklamalarda döngü
   dışı sınırların her yakıtı vermesi (sabit 32 kalkar). Tahmin: mantıkta 1 gün, derleyicide (170 bin
   satırlık üç crate) birkaç gün ve 4–8 sunucu turu (her biri derleyici için 1–6 saat).
2. Döngü metotları kanıtsız (kabukta) kalır: köprü yolu (görev 31, bitti); serde kabukta, gerisi kanıtlı.

## Derleyici için mantık parçaları (2026-12-20 23:55), 54/54 temiz

- `ownership/src/Atom.antt`: `has_ticks : ℕ → Atom`, anlamı `ticked n`. Formülde `fatom (has_ticks n)`;
  derleyici döngü metodunun yakıt n'deki ön koşuluna `fatom (has_ticks (K - n))` yazacak.
- `contracts/src/Steps.antt` (derleyicinin çağrı kanıtlarının durduğu yer):
  - `by_row_counted … (ticks) (pre : ticked (suc ticks) ∗ P ⊢ mean (s.pre …))
     : Invokes claim (ticked ticks ∗ P) …` — ölçüsüz çağrılan, tik sayılarak;
  - `by_stopping … (partly : may_deadlock claim.fold ≡ true) (P ⊢ past_deadline) : Invokes claim P …`
    — her sonuç için, son tarih geçince durma;
  - `past_from K (deadline ≡ some K) : ticked K ⊢ past_deadline`.
- Dikkat: derleyici mantığın parmak izlerini gömüyor (`logic-hashes`): her mantık değişikliği
  derleyicinin yeniden kurulmasını ister (`./bootstrap.sh <eski derleyici>`).
- Sıradaki: bu parçaları uç uca kullanan bir test (yakıtla kendini çağıran kısmi fonksiyon,
  yakıt 0'da durma) `contracts/tests`'te; sonra derleyicinin üç crate'i.

## Yakıt formülde, `by_fuel` (2026-12-21 00:20), 54/54 temiz

- Düzeltme: sözleşme son tarih K'yı bilmez. Atom `has_fuel n`, anlamı `fuel n` (triples/Milestones):
  son tarih `some K` ise `ticked (K - n)`, `none` ise `emp`. (`has_ticks` kaldırıldı.)
- contracts/Steps: `ticked_mono`; K'lı modülde `fuel_ticks`, `fuel_next` (çağrının verdiği tik bir
  eksik yakıta yeter), `fuel_spent` (yakıt 0 ⇒ son tarih geçti), `by_fuel_call`, `by_fuel_stop`,
  ve derleyicinin kullanacağı tek adım
  `by_fuel … (row : ℕ → s.Ghost) … (pre : (i) → fuel i ∗ P ⊢ mean (s.pre (row i) …)) (j)
   : Invokes claim (fuel j ∗ P) … (post: row (below j))` — 0'da durur, `suc j`'de `row j` ile çağırır.
- `fuel_apart`/`fuel_together`: `mean (fatom (has_fuel i) ⋆ X)` ile `fuel i ∗ mean X` tanımca aynı.
- Derleyiciye kalan: (1) açıklamalar: döngü metodunun satırı yakıt i'de `fatom (has_fuel i) ⋆ ön koşul`;
  döngü dışı sınırlar her yakıtı versin; (2) kanıtlar: döngü çağrısında `by_fuel`, setting'in
  `HasDeadline` kanıtından K ve `on`.

## Uç uca: gerçek gövde kanıtı (2026-12-21 00:35), 54/54 temiz

- `contracts/src/Steps.antt` `invoking_fueled`: derleyicinin çağrılarda kullandığı `invoking_with`'in
  yakıtlı eşi. Çağrılanın satırları `rows : ℕ → c.Ghost`, `shape : c.pre (rows i) ≡ fatom (has_fuel i) ⋆ rest`;
  çağıranın elindeki `fuel n ∗ mean rest`; yakıt 0'da durur, değilse `rows (n-1)` ile çağırır.
  (Yardımcılar: `below`, `pulled`, `fuelled`.)
- Test `contracts/tests/src/Termination/Fueled.antt`: `fn spin() { spin(); }`, sözleşmesi
  `Ghost = ℕ`, `pre n = fatom (has_fuel n) ⋆ ftrue`, kısmi. `spin_meets : Implements spin [] (row_of spin_contract)`
  her son tarihli makinede, gerçek betik adımlarıyla (`implementing`, `have`, `invoking_fueled`, `refute`).
- Not: aynı yakıtla çağrı da kanıtlanabilir (çağrının tiki yeter); bu sağlamlığı bozmaz, çünkü
  güvenliği tikler (gerçek adımlar) taşır; yakıtın azalması yalnız 0'da durabilmek için gerekir.
- Derleyiciye kalan: döngü metodunun sözleşmesine yakıt hayaleti ve `fatom (has_fuel n) ⋆` ön koşul
  (açıklamalar/statements), döngü çağrısında `invoking_fueled` (proof-terms), setting'den K ve `on`.

- Ek (00:15): `invoking_method_fueled` (sınır üzerinden, serde'nin yolu) ve iki fonksiyonlu döngü testi
  (`ping` → `pong` → `ping`, iki ayrı satır, `ping_meets`/`pong_meets`); 54/54 temiz.

## Derleyicinin gerçek çağrı yolu (2026-12-21 00:25)

Derleyici `contracts/Steps`'in betik adımlarını doğrudan kullanmıyor; kanıtı sertifika verisi olarak
üretir, `checker` denetler (`checker/src/Proofs/Steps/Calls.antt` `call_is_sound`, `laws_of`). Çağrının
mantığı `typing/src/Rules/Calls/Callees.antt` `call_with_models`: çağrılanın açıklaması (`Callable`)
`statements/src/Proofs/Callable.antt` `triple_of c wanted floor` ile sözleşmeye döner (ön koşul
`fpre = fpassed ⋆ fobservation Requires ⋆ starred`), çağrı `calling_with … (by_row …)` ile yapılır.
Toplam kod için zaten bir bütçe var (`G.budget`, `floor_at`, `reach.height`).
Yani yakıtın derleyiciye giden yolu:
1. mantık (yerelde denetlenir): `Callable`'a "yakıtlı" işareti; `triple_of` yakıtlı çağrılanın
   hayaletine yakıt ve ön koşuluna `fatom (has_fuel n) ⋆` ekler; `call_with_models`'in yakıtlı eşi
   `by_row` yerine `by_row_counted`/`by_stopping` (`invoking_fueled`'in gösterdiği kalıp); `checker`'ın
   `call_is_sound`'u bu yolu da taşır;
2. derleyici: döngü metotlarının açıklamasına işaret ve çağrı sertifikasına yakıt seçimi.
`contracts/Steps`'teki `invoking_fueled` ve testleri bu kalıbın kanıtı olarak kalıyor.

## 1. aşama başladı (2026-12-21 00:45): `Callable.fueled`, 54/54 temiz

- `descriptions/src/Callable.antt`: `Callable.fueled : Bool` (döngünün genel metodu, bütçeyle çalışır).
  Derleyicinin kurucuları (`callable`, `callable_in`, `family_callable`) `false`; başka bir tanımdan
  türeyen kayıtlar (`restated`, `CalledLike`, `stated_as`) kaynağınkini taşır; işaretçi/nesne/tablo
  kurguları `false`.
- Bütçe sorusu: mevcut `Budget` yalnız toplam kodun (döngüde boyut ölçüsü) işi; yakıt yalnız kısmi
  çağrıda (`wanted.is_total = false`) devreye girecek, çakışmaz.
- Sıradaki tasarım kararı: `triple_of`'un `× Unit` yuvasına yakıt. Ön koşul yakıtı yalnız
  `fueled ∧ ¬is_total` iken alır; bugünkü (yakıtsız) çağrı yolu `call_with_models` bunu bir
  "yakıtsız" kanıtıyla (`c.fueled ≡ false` ya da toplam) geçmeli, yakıtlı yol `invoking_fueled` kalıbıyla.

## Güvenli yol: `row_at`'a dokunmadan (2026-12-21 00:30), 54/54 temiz

- Bulgu: her bildirim ve çağrı `row_at`'tan geçer (133 kullanım). Yakıtı oraya koymak bugünkü her
  kanıta dokunurdu. Onun yerine: `contracts/Steps` `fueled_contract c` (hayalete `Lift ℕ` yakıt,
  ön koşula `fatom (has_fuel n) ⋆`). Döngünün metodu düz satırı yerine bunu bildirir; başka her
  satır olduğu gibi kalır, bugünkü çağrı yolu değişmez.
- Döngü dışından çağıran yakıtı nereden bulur: `fuel_beyond m (K ≤ m) : emp ⊢ fuel m` — K ve üstü
  yakıt boş koşul; düz satırlı bir çağıran döngüyü yakıt K ile başlatır (test `start_meets`).
- Testler (`Termination/Fueled.antt`) artık döngü satırlarını `fueled_contract plain_spin` ile
  bildiriyor: `spin`, `ping`/`pong`, `start`.
- Derleyiciye kalan: döngü metotlarının bildirimi `fueled_contract (contract_at …)` olsun (açıklamalar,
  `Callable.fueled`'e göre), çağrılarda `invoking_fueled`'in checker/typing eşi.

## checker/typing yoluna köprü (2026-12-21 00:40), 54/54 temiz

- `typing/src/Rules/Calls/Fueled.antt` (yeni): `fueled_row_at c wanted floor =
  row_of (fueled_contract (contract_at (header_at c wanted floor) 0))` ve `declared_row_at`
  (`c.fueled`'e göre yakıtlı ya da düz). Gerçek açıklama sözleşmesiyle seviyeler uyuyor.
- `contracts/Steps` `by_row_fueled`: `by_row`'un yakıtlı eşi (aynı `Caller k`, aynı `P ⊢ mean (pre)`,
  çerçevede `fuel n ∗ P`; dönüş düz satırın son koşulu). typing'deki `call_with_models`'in yakıtlı
  eşi yalnız bu parçayı değiştirerek yazılacak (sıradaki).

## dene45 sonucu ve tipsiz λ (21 Ara)

dene45 (0ba7f1f33) derleyiciyi kurdu; `iki_seviye` kanıtlandı. `dongu` eski "leads back" reddini
geçti ama sözleşme denetiminde "a λ needs a type here" verdi (iki döngü metodunun bildirim satırı).
Kaynak: `descriptions/src/generics/picked.rt`, `Cycle::Spent` dalı listeye `λ _. λ _. unmet` koyuyordu;
liste öğesinin tipi çıkarılamaz. Düzeltme: mantıkta tipli `unmet_method : Implied → List Also →
Requirement` (`generated/Source/GenericMethods.antt`), derleyici onu adıyla yazar. Sunucuda doğrulanmadı.

## dene46: kanıt üretimindeki ret ve sonraki üç adım (21 Ara)

dene46 (5398941b1): `dongu` bildirim + sözleşmeyi geçti; `impl Sink for u8 { put }` içindeki
`it.serialize(self)` kanıt üretiminde reddedildi (`proof-terms/src/callees/calls/methods.rt`, LEADS_BACK).

Neden: iki taraf döngü metotlarında anlaşmıyor.
- Açıklama (`descriptions/.../generics/picked.rt` `generic_methods`): `Cycle::Below`'da döngü metodunu
  `lower.<ad>` ile listeye KOYAR; impl'in sözleşmesi `put-as-declared TOP_FUEL` = `-as-declared-from`
  (Below) olduğu için impl'den istenen sözleşmede `T::serialize` bir alt yakıtta vardır.
- Sözleşme (`statements/src/callable/constraints.rt` `add_table`): `method.leads_to(bounded)` olanı
  listeden ATAR. Kanıt üretici `position_of_need(GenericMethod(T, serialize))`'ı bulamaz → LEADS_BACK.

Adımlar:
1. statements: döngü metodu (`descriptions::generics::picked::of_a_cycle`'ın gördüğü) için
   `GenericMethod` kısıtını atma; sıra açıklamadaki `generic_methods` ile aynı olmalı.
2. impl kanıtları yakıta göre: döngüdeki bir impl metodu her yakıt için kanıtlanır (`on_fuel`):
   yakıt 0'da `unmet` (bağ karşılanamaz, kanıt boş), `suc n`'de gövde, çağırdığı döngü metotlarını
   `n`'deki kanıtlarla (`lower`) kullanır. Şu an impl'ler yalnız TOP_FUEL'de (picked.rt'deki shortcut).
3. proof-terms `show_by_impl`: somut tanık (u8) için döngü metodunun impl'ini, kendi kanıtının bir alt
   yakıttaki hâliyle anar (bugün kendi kanıtını aynı yakıtta anmak sonsuz geri dönüş olurdu).
Ara çare (Sohbet B için): ret mesajının önerdiği gibi tek tek impl'ler `proofs/` altında
`...-by_hand` ile elle kanıtlanabilir; serde'de çok impl olduğu için yalnız acil durumlar için.

## dene47–48 (21 Ara)

- dene47 (aed35e9fd, adım 1): LEADS_BACK geçildi; yeni ret "more bounds than --max-implied-bounds":
  döngü metodu seçim (pick) içinde de tutulunca `serialize`→`put`→`serialize` sonsuz açılıyordu.
- dene48 (2a64d45f3, adım 1b: yalnız dış kısıtlarda tut, `terms.picked.is_empty()`): o ret de geçti.
  Kanıt artık AnTT denetimine ulaşıyor; ret: `impl-Sink-for-u8-put-contract.at_generics … ≡ instance_of …`
  tip uyuşmazlığı (sözleşme tarafının kısıt terimi ile açıklamanın yakıtlı bildirimi hesaplanınca eşit
  çıkmıyor). Farkın yeri 4 KiB'tan sonra; dene49 antt hata metni sınırı geçici 256 KiB ile bunu gösterecek.
  Tahmin: açıklama `-as-declared 32 = from 31 (by_fuel 31)` ile `lower.serialize`'ı by_fuel üzerinden
  verir; sözleşme tarafı aynı kısıtı başka bir terimle (ör. `serialize-picked 32`) yazıyor.

## dene49 (21 Ara, kod 4b5d4a676): ilk fark bulundu

Derleyici kuruldu (1922 sn), iki_seviye geçti (283 sn), dongu AnTT denetiminde aynı yerde takıldı ama bu kez
hata ilk farkı açıkça veriyor. `impl-Sink-for-u8-put-contract.at_generics` (bulunan, ifadeler tarafı) ile
`instance_of … for_bound Serialize` (beklenen, açıklamalar tarafı) kısıt listesinde aynı sırada ayrılıyor:
beklenende `lasts_the_call (T'nin yaşam süreleri)`, bulunanda `generic_method_is { … }` (Serialize::serialize).

Neden: ifadeler tarafı (`statements/callable/constraints.rt` `keeps_cycle`) bir fonksiyonun kendi sınırında,
seçim dışındayken (picked boş) döngüye ait geri dönen metodu tutuyor. Açıklamalar tarafı
(`descriptions/generics/picked.rt` `generic_methods`) ise onu yalnız `Cycle::Below`'da soruyor. Impl'in kendi
metodu (`impl Sink for u8`'in `put`'u) `Cycle::Top`'ta tarif ediliyor (values.rt varsayılanı) → açıklamada
metot hiç yok, ifadede var.

Düzeltme (dene50): `generic_methods` koşulu `Cycle::Below | Cycle::Top`. Top'ta seçim terimi zaten
`<ad>-picked 32` (TOP_FUEL) dalından geliyor. Top bir döngü üyesinin kendi tanımında kullanılmıyor (döngü
üyeleri Spent/Below), yani kendine başvuran tanım oluşmaz. Risk: ifadeler tarafının `generic_method_is` içine
koyduğu seçim terimi `serialize-picked 32` ile aynı mı — dene50 bunu gösterecek.

Not: GEÇİCİ antt hata metni büyütmesi farkı göstermedi; Rattle kendi `…[N bytes]…` kısaltmasını yapıyor. Fark
"computed as far as they go" satırından okundu. Geçici değişiklik dene50'de de duruyor; dongu geçince geri alınacak.

## dene50 (21 Ara, kod 3f7f1dd9b): liste farkı kapandı, sonraki fark gizli

Derleyici tamam (2005 sn), iki_seviye geçti. dongu aynı denklemde (put'un `at_generics` ≡ `instance_of`)
takılıyor ama dene49'daki liste farkı yok: iki taraf artık serialize'ı aynı sırada soruyor. "computed as far
as they go" satırı `IfMarked` üzerinde bir ayrımı gösteriyor (`Never` / `Lift ⊥`), oysa `Never = Lift ⊥`
(ownership/Formula/Forms.antt:21): yazı farkı, gerçek fark değil. Gerçek fark kesilen parçada: antt her
tırnaklı parçayı ayrıca `SPAN_CAP` = 1200 baytta kesiyor (report.rs:189). dene51: GEÇİCİ olarak
SPAN_CAP 200_000, SPAN_TAIL 50_000. Aday: ifadeler tarafı generic_method_is'in koşullarını tanığın
üyelerinden (`T-Serialize.serialize-total_if/allows`), açıklamalar tarafı `serialize-picked 32`'den alıyor.

## dene51 (21 Ara, kod 6f85001ec): asıl fark — iki taraf serialize'ı farklı kuruyor

Derleyici tamam (2062 sn), iki_seviye geçti, dongu aynı denklemde. Büyütülen sınırla tam tipler göründü; "ilk fark"
alıntısı kendi kısa özetinde yine kesik, ekrandaki `Never`/`Lift ⊥` yazı farkı. Koddan çıkan asıl sebep:

- Açıklamalar (Top, düzeltmeden sonra): `generic_method … (serialize-picked 32)`. `serialize-picked 32`
  `by_fuel` ile kurulur; onun `S: Sink` sınırında döngüdeki `put` bir alt yakıtta (31, `Cycle::Below`) **sorulur**.
- İfadeler (`statements/traits/generic_methods.rt` `generic_method` → `open_method`/`close_method`):
  serialize'ı yerinde açar; iç sınırdaki `put` seçimin içinde olduğu için (picked boş değil, `keeps_cycle` yanlış)
  **atlanır**.

Yani ağaçlar bir kat aşağıda ayrılıyor. Seçenekler:
1. İfadeler, döngü metodunu yerinde açmak yerine açıklamanın global adını ansın (`<crate>::serialize-picked 32`):
   iki taraf aynı terimi yazar. İfadeler şu an açıklama crate'inin global'lerine hiç başvurmuyor → yeni bağ.
2. Açıklamalar Top'ta seçimin içini ifadeler gibi kursun (iç `put` atlanır): yakıtsız bir `serialize-picked-own`.
   Kolay ama serialize'ın impl'leri (serde'nin asıl durumu) yine LEADS_BACK'e düşer; dongu'da impl Serialize yok.
3. İfadeler iç döngü metodunu da yakıtla sorsun: ifadeler yakıtı bilmiyor, en büyük iş.
Tercih: 1 (tek kaynak, ses sağlamlığı açıklamadaki `by_fuel` kanıtına dayanır). Uygulanınca dene52.
GEÇİCİ antt tanısı main'de kalıyor (birleşik dalda geri alındı).

## Seçenek 1'in engeli (22 Ara, kod okuması)

İfadeler tarafının yazdığı terimler `Rattle.<crate>.contracts` kütüphanesine girer. Açıklamalar
(`Rattle.<crate>.descriptions`) bu kütüphaneyi içe aktarır (`descriptions/modules.rt:31`, `contents.rt:54`,
`claims.rt:777`) ve projeye ondan SONRA eklenir (`prover/contracts.rt:206-210`). Yani sözleşmeler
`serialize-picked 32`'yi anamaz: döngülü içe aktarma olur. Seçenek 1 ancak döngü ailesinin tanımları
(`-picked`, `-picked-from`, `-picked-spent`, `-as-declared…`) sözleşmelerden ÖNCE gelen ayrı bir kütüphaneye
taşınırsa olur; o tanımların gövdeleri yalnız mantık yardımcılarına ve sözleşmelerden önce gelenlere
(types, specs) dayanıyorsa bu mümkün. Sıradaki iş: bu gövdelerin neye başvurduğunu çıkarmak
(`claims.rt` 466-610, `generics/picked.rt` `describe_picked_method`). Dayanmıyorsa seçenek 2'ye (Top'ta iç döngü
metodu atlanır; dongu geçer, impl Serialize'lar sonra) ya da 3'e (ifadeler yakıtı öğrenir) dönülür.
Sonuç: taşınamaz. `-picked-from`/`-picked-spent` gövdeleri `describe_picked_method` ile kurulur ve sınırları
trait açıklamalarıyla (`for_bound {bound = Serialize T-type …}`, `Rattle.<crate>.descriptions.Serialize`) anlatır;
o açıklamalar sözleşmelere dayanır. Seçenek 1 kapandı. Kalanlar:
- 2: açıklama Top'ta ifadeler gibi kursun (iç döngü metodu atlanır). dongu'yu geçirir; ama Serialize'ı uygulayan
  bir impl'in gövdesi `sink.put` çağırınca LEADS_BACK geri gelir (serde'nin asıl durumu). Ara adım olarak değerli.
- 3: ifadeler (statements) yakıtı öğrensin: kendi sınırındaki döngü metodunu, iç döngü metodunu bir alt yakıtta
  sorarak açsın. `open_method`'a bir yakıt düzeyi eklemek; terimler açıklamanın `by_fuel` açılımıyla aynı olmalı.
  En doğru ama en büyük iş; tasarımı ayrı yazılmalı.
Öneri: önce 2 ile dongu'yu geçir (hangi denklemlerin tuttuğunu görmek için), 3'ün tasarımını ayrı not olarak yaz.

## Seçenek 2 uygulandı (22 Ara, dene52 bekliyor)

- `Cycle::Own` (values.rt): döngü metodunun yakıtsız "kendi seçimi"; içinde geri dönen metot atlanır (ifadelerin
  `open_method`'u gibi).
- `claims.rt` `add_generic_method`: döngü metodu için `<ad>-picked-own` tanımı (`describe_picked_method(.., Own)`).
- `picked.rt` `generic_methods`: Top'ta (impl'in kendi metodu) geri dönen döngü metodu `<ad>-picked-own` ile
  sorulur (dene50'de `-picked 32` idi → dene51 farkı). Below/Spent ve döngü içi tanımlar değişmedi.
- Beklenen: dongu'da put'un `at_generics ≡ instance_of` denklemi tutar. Ses sağlamlığı: impl'in kendi sınırı daha
  az şey sorar (iç put yok); bu, Serialize'ı uygulayan bir impl'in `sink.put` çağrısında LEADS_BACK olarak geri
  gelir — orası seçenek 3'ün (ifadelerde yakıt) işi. Sunucu denemesi: main tabanında (5398941b1 yedeği, CPX42).

## Seçenek 3'ün ilk hâli çürütüldü, düzeltildi (22 Ara)

`notlar/adim-model/src/Secenek3.antt`: yakıt yalnız sınırda sayılırsa (söz sınırsız) iki taban da (`unmet`, kesik)
her yakıtta başarısız (`plain_never`, `cut_never`); söz de bütçeli olursa her yakıtta geçer (`main_safe`). Sabit
TOP_FUEL başlık sınırlarına yetmez (`fixed_top_not_enough`). Derleyicinin hedefi: döngü metotlarına
`fueled_contract`, çağrılara `invoking_method_fueled`. Ayrıntı: `leads_back_secenek3.md`.
