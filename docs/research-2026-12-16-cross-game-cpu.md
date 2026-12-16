# Cross-game CPU learnings and what could transfer to Rustduck (16 Dec 2026)

Owner brief (16 Dec 2026): the non-chess games discussion — shogi, Go, Arimaa, Othello,
checkers, Connect Four, Gomoku, Xiangqi, backgammon — written up for the main agent.
Companion to `docs/research-2026-12-16-cpu-options.md` (the ranked Rustduck options); this
file records the cross-game evidence and the extra small ideas it suggests. Ideas are from
papers and public write-ups only.

## 1. What wins on a CPU in each game

**Shogi (closest to our game).**
- Top level is still **alpha-beta + NNUE on CPU**: YaneuraOu's search with NNUE evals (Suisho
  etc.) wins the WCSC and Denryu events (2024-2026 in its README); GPU deep-RL engines
  (dlshogi) exist but do not displace it.
- **NNUE was invented for shogi** (Yu Nasu 2018): king-relative features, pieces-in-hand
  inputs, incremental accumulators, king buckets; it reached Stockfish in 2019-2020.
- **Mate solving is built in**: df-pn / df-pn+ mate search (`go mate` in USI engines; e.g.
  KomoringHeights is a YaneuraOu-based df-pn+ solver; Gikou has mate-3 search) — an exact,
  CPU-only oracle, standard equipment.
- Large selectable opening books; rule handling (repetition / perpetual check, illegal pawn
  drop mate); move ordering informed by learned models (Gikou-era engines trained move
  ordering from pro records); hand-crafted evaluation items (piece value, piece efficiency,
  king safety — Gikou's README) still matter.

**Go.**
- Pre-2016 CPU Go was MCTS + **heavy playouts + RAVE/AMAF + pattern libraries** (Pachi,
  Fuego, Zen): about 5-6 dan EGF — strong but not superhuman. AlphaGo needed 48 CPUs + 8 GPUs
  (distributed version: 1920 CPUs + 280 GPUs).
- KataGo (David Wu, the Arimaa SHARP author) produced the CPU-relevant MCTS ideas:
  **uncertainty-weighted playouts** (downweight by the network's reported uncertainty),
  **ownership/score auxiliary heads**, **Gumbel / sequential-halving** search for few visits,
  graph search with transpositions (superko); it beat ELF at both low and high playouts.
- Policy-only Go nets are weak; modern CPU-only Go is weak.

**Arimaa.**
- The 2015 Arimaa Challenge (a game designed to defeat brute force: huge branching, deep
  plans, drawishness) was won by **SHARP (Wu) with iterative-deepening depth-limited
  alpha-beta + a carefully designed hand evaluation** — not MCTS, not deep learning. Papers
  on Arimaa MCTS and heavy playouts found them weak; Bonanza-method evaluation tuning with
  alpha-beta won.
- Modern deep-RL ResNet bots exist (bot_zoo) but there is no compute ecosystem.
- Lesson: even a search-hostile game fell to alpha-beta + eval when the eval was built from
  domain features (goal threats, trap control, mobility).

**Othello / Reversi.**
- **EDAX** is the canonical CPU engine: alpha-beta + pattern evaluation + **ProbCut /
  Multi-ProbCut** (statistical selective pruning — demonstrated effective in Othello and
  shogi, similar in checkers). Othello was weakly solved in 2023 (Takizawa) with massive
  compute and "considerable alpha-beta pruning" — brute alpha-beta, not a new paradigm.

**Checkers / Connect Four / Gomoku / Xiangqi.**
- Checkers: Chinook + huge retrograde endgame databases (10-piece DBs on CPU); solved 2007
  via databases.
- Connect Four (Allis 1988) and Gomoku (Allis 1994, threat-space / VCF search): solved by
  knowledge-based exact search on CPU.
- Xiangqi: Pikafish (Stockfish-derived alpha-beta + NNUE) is the top single-CPU engine — the
  same recipe as chess.
- Backgammon: TD-Gammon (1992), a self-play TD network with 1-ply lookahead and no deep
  search — the early proof that searchless learning can work in a high-variance,
  small-branching stochastic game (dice average out; chess is deterministic).

## 2. What I would take for Rustduck (beyond the ranked options file)

1. **A small NNUE state-feature block ("pieces-in-hand" analogue).** Our net has only the 768
   piece-square inputs: no castling rights, no en passant file, no repetition/rule context
   (the 50-move clock is handled by eval scaling in search). Shogi NNUE feeds pieces-in-hand
   and rule-state features; that is a recognised source of strength. Design: add a sparse
   block of a few feature rows — castling rights (e.g. one row per remaining right or a
   16-state hash), en passant file when capturable, maybe a "side has castled" bit — each
   costs 1-4 active rows per evaluation (row add/sub, like a piece; incremental cost ≈ 0).
   Trainer: encode the features in the same sparse row layout; new shape goes through the
   net gate/`stc`. Budget ≤0.5-1% NPS. Expected +0-5 Elo; cheap and orthogonal.
2. **df-pn mate solver** — already option C in the options file; the shogi precedent above is
   the reason it is worth a bounded spike (`go mate N` + mate-suite benchmark first).
3. **Threat-space / forcing-sequence search (VCF/VCT)** — Allis's threat-space search solved
   Gomoku; the chess analogue is a tree restricted to checks, captures and mating threats
   (VCF = continuous checks, VCT = threats too). First as an offline tool: solve rate and
   time on the tactical suite vs the current search. Only wire it in if it finds forced wins
   the search misses at equal nodes; otherwise it duplicates qsearch + df-pn.
4. **KataGo's low-visit MCTS tricks for the cousin engine** (only if the policy head and
   cousin from the options file get built): Gumbel + sequential halving for few-visit
   strength; uncertainty-weighted playouts (needs an uncertainty head — our in-engine
   eval-uncertainty test was killed under alpha-beta, but this is a different consumer);
   transposition/graph search; ownership/score auxiliary targets (we already train WDL +
   score-like targets through the pairwise head).
5. **Endgame databases (checkers / Othello solved-game lesson).** We already probe Syzygy;
   only cheap check: confirm what tablebase availability CCRL testers have and whether
   raising `SyzygyProbeLimit` above 5 helps there. No new work without that check.
6. **Learned move ordering (Gikou precedent).** Shogi engines trained move ordering from game
   records; our policy-order v0 lost as a per-node MovePicker (4-7% NPS for 2-6% nodes). Only
   the root-only policy head in the options file is still open; do not reopen per-node
   ordering without a new cost argument.
7. **Domain feature blocks remain a steady lane.** Passed pawns (+6.96 Elo network-only on
   Triumviratus), hand-relative features in shogi: one small block per net arm, cost budgeted
   (≤1% NPS), measured through the net gate. Not a big lever, but cheap and repeatable.

## 3. What not to take

- Heavy-playout CPU MCTS in the style of pre-DL Go (5-6 dan EGF; below our target and our
  alpha-beta energy budget).
- Searchless TD-style self-play (backgammon's dice variance; chess is deterministic, and the
  searchless ceiling is ~2300 internal Elo per DeepMind's 270M model).
- AlphaGo-scale compute assumptions.
- Solved-game retrograde methods (state space far too large for chess; only 7-man tablebases).
