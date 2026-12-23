# Where to point the agent army: breakthrough bets for #1

**Status:** research note, 22 December 2026 (Hermes/DeepSeek, for the owner). No work
adopted, no gate or queue changed. Prompt: the owner asked where to look for a
breakthrough that could put Rustduck at #1, even briefly, given that Stockfish can copy an
idea and out-compute us on the retest.

**Framing.** Any clean algorithm the top engines can read gets copied within weeks and
their compute wins the retest. An edge that lasts has to come from something they cannot
copy immediately:

- a **trained artifact** (data + weights) that takes months of compute to replicate;
- a method tied to a **different compute profile** (GPU / MCTS) or to a specific list
  (CCRL single-CPU, 2+1);
- a change **Stockfish's testing regime would not merge** (niche at 1 CPU / 2+1 / a
  specific time control, or high variance).

No single paper does this. Expect several +10–30 Elo moves stacked, shipped faster than
they are copied. Current: 3697 ±5 (22 Dec); #10 = 3758; Stockfish 19 = 3792.

Related: [`research-2026-12-11-literature.md`](research-2026-12-11-literature.md) (eval
uncertainty, learned time management, data selection), [`claims-audit-2026-12-22.md`](claims-audit-2026-12-22.md),
[`peer-analysis-2026-11-19.md`](peer-analysis-2026-11-19.md).

## LLM-era research that maps to chess (2023–26)

### 1. Search distillation ("amortised search")

- *Grandmaster-Level Chess Without Search* (Ruoss et al. 2024, arXiv:2402.04494):
  ~15B Stockfish action-value labels distilled into a 270M transformer → 2895 Lichess
  blitz with no search.
- *Evidence of Learned Look-Ahead in a Chess-Playing Neural Network* (Jenner et al.,
  NeurIPS 2024, arXiv:2406.00877): Lc0's policy/value net computes look-ahead in one
  forward pass.
- For us: train NNUE on **values from deep search** (e.g. 50–200k-node labels), not only
  5k-node WDL. This is different from `pos-pilot-1222`, which changed *which positions*
  entered training, not the *labels* (closed 22 Dec 19:40 UTC: val-g19 +3.5%).
- First test: 5–10M ordinary positions labelled with a fixed 100k-node search value →
  1/10 net against the same positions with game-outcome targets; gate on val-g19, then
  100k-node games.

### 2. Policy head for move ordering (+ RL later)

- No top alpha-beta engine ships a learned policy for ordering; Stockfish has none;
  Lc0's policy is what its search is built on. Literature on policy ordering in
  alpha-beta: "a positive but inconclusive gain" (a 2026 ray/inductive-bias paper).
- First test: the p1 policy (38.2% held-out top-1) as an ordering prior at the root/PV;
  switch off = bench-identical; SPRT at 10+0.1.
- Later: RL-train the policy from search (Gumbel MuZero, ICLR 2022) — that lives in the
  MCTS lane.

### 3. Data-mixing laws

- *Data Mixing Laws* (Ye et al. 2024, arXiv:2403.16952; ICLR 2025); Apple's scaling laws
  for optimal data mixtures: fit val loss against source mix, choose the optimum.
- `net-screen-1222`: loss predicts games badly for data-mix/target changes (+0.24
  correlation, scatter 7.2 Elo), so choose with games, not loss.
- Also the held CC-BY pools (Incipit 78.2B, IronRook 23.4B positions); revisit with the
  unique-data games (test 42) in hand.

### 4. Looped / recurrent-depth networks

- *Reasoning with Latent Thoughts* (arXiv:2502.17416, ICLR 2025), Huginn: reuse the same
  weights for extra depth. A tiny eval net that refines itself (weight-tied block) is a
  genuine architecture test at NNUE prices; it has to stay cheap per node.

### 5. Test-time compute, verifiers, RL, training imports

- *Scaling LLM Test-Time Compute* (Snell et al., ICLR 2025): sampling N candidates +
  a verifier beats a bigger model. Chess's alpha-beta is the search; the transferable
  piece is the verifier (= value net ranking policy candidates) — the same as a policy
  head.
- RL for the policy (Gumbel MuZero; GRPO/RLVR) — MCTS lane only.
- Training imports: μP parameter transfer from 1/10 screens; EMA/SWA weight averaging;
  curricula; QAT variants. (Model soups were rejected 22 Dec: averaging successive nets
  gains ≤0.000015 in float before the i8 rounding costs more.)

## Traditional AI chess engines do not use

- **Proof-number search** (PN, PN², df-pn): the standard solver for shogi tsume and Go
  life-and-death, absent from chess engines. Neural-guided df-pn exists in Hex (Gao,
  Müller, Hayward 2017). First step: a prototype mate/forcing-line prover on positions
  where alpha-beta fails; measure cover at a fixed budget. Ceiling probably small, but a
  genuine blind spot.
- **Best-first minimax / conspiracy-number search** (Korf & Chickering 1996; McAllester):
  memory-heavy and beaten historically; revisitable with cheap NNUE.
- **Metareasoning** (Russell & Wefald 1989): value-of-computation for time allocation.
  We have tried simple TM nets (+2.8% vs a 10% bar); this is a different proposal. Low
  prior.
- **CFR / opponent models**: points against a fixed pool, not general Elo (the "beyond
  contempt" lane).
- **Retrograde / TB**: 8-man partials, or TB → net distillation; niche, cheap to test.
- **Algorithm portfolios**: pick a search configuration per position by predicted gain.
- **Model-predictive control with a nominal opponent** (Bertsekas et al.,
  arXiv:2409.06477): a second engine as value oracle in a one-ply lookahead. The 22 Dec
  root-challenger pilot was closed by the owner: MCTS is to be strong as its own engine;
  a design where Rustduck picks the move is not wanted.

## Chess-specific blind spots

- **Learned search control**: a tiny net predicting reductions / pruning decisions (LMR,
  futility, ProbCut) per position. Everyone uses hand-tuned constants plus SPSA. Highest
  ceiling, highest risk; give it a kill rule (2–3 weeks, 1/10 screen first).
- **Uncertainty-aware pruning margins**: a per-position predicted sigma for ProbCut and
  pruning margins. The 11 Dec literature check found no prior work (Giraffe proposed
  bounds and never followed them; a chess transformer's value-error head,
  arXiv:2409.12272). Still open.
- **History / context in the eval**: repetition, 50-move clock, previous positions or
  pawn structure; Leela conditions on 8 plies, NNUE does not.
- **Next input family after threats**: pawn-pair / threat interactions, king-safety maps.

## Ranked: where I would point the agents

1. **Deep-search-label distillation** — published evidence, fits the pipeline, we own the
   deep engine.
2. **Policy head for ordering** — the one LLM-ish artifact no top alpha-beta engine has;
   cheap first SPRT.
3. **Data-mixing laws + held CC-BY pools** — games-first; cheap.
4. **Learned search control** — 2–3 week research bet with a kill rule.
5. **Proof-number / df-pn tactical module** — prototype, measure worst case.
6. **Cheap 1/10 screens**: looped eval net, TB distillation, etc.

## Do not redo (closed or parked on 22 Dec)

More SPSA (bounded by test throughput), more 1% speed hunts (speed run 3 done), history
tweaks (`search-hist-stack` +2.5 capped), hybrid retries (owner closed 22 Dec),
`lazy-eval` (rejected −10.5), cheap margins (parked), pawn inputs (parked), LR shape
hold (rejected), threats-first (rejected), position-wise training (failed), weight
sharing (unresolved), narrower nets (closed), null-move verification (closed),
repetition fix (closed), shared net copy (parked), model soups (rejected).

## The #1 ask

Even one of these landing is +10–30 Elo. #1 needs several at once and shipping faster
than Stockfish can replicate; the durable moat is data + weights (the artifact), not the
idea.
