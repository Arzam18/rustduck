# Search audit and a proposal for learning from alternative futures

31 December 2026, main `ce3740d4`. The first section reports observations. The research section proposes experiments. No engine, training run or test queue changed.

## Two reproducible search problems

Run `python3 scripts/diag/clock_and_nodes.py` from a checkout with the embedded net. The [diagnostic](../scripts/diag/clock_and_nodes.py) builds in a temporary directory, uses no tablebases and exits nonzero on this revision. The private search probe is appended only to the temporary copy.

### A cached ordinary score can reverse a cutoff at halfmove 99

Use `k7/8/8/8/8/8/7Q/7K b - - 0 80`. Black has only king moves, none capture or mate. At clock 99 every legal move reaches Rustduck's draw rule. Search at ply 1 with window [−100, −99], Hash 1, embedded net. Begin each depth with new-game state. Change the clock to 99, then repeat after clearing only the transposition table (TT).

| Depth | Clock 0 | Clock 99, retained TT | Clock 99, cleared TT |
|---|---:|---:|---:|
| 2 | −1033 | −464 | −464 |
| 4 | −894 | −894 | 0 |
| 6 | −839 | −839 | 0 |

At depths 4 and 6 the warm search exits after one node. Zero is above beta and the cached upper bound is below alpha. This changes the decision. [TTEntry::fits_clock](../src/tt.rs#L47) accepts ordinary scores regardless of the clock. [Negamax](../src/search.rs#L2229) can return one before generating a move. The earlier tablebase fix covers a different score range.

Depth 2 exposes a second path. Even cold, [razoring](../src/search.rs#L2285) can pass straight to quiescence, where standing still appears possible. In a scratch copy I disabled only that shortcut at clock 99. Depth 2 then returned zero both ways, while the deeper failures remained. Also bypassing the ordinary negamax TT cutoff at 99 restored zero at all three depths, with clock-zero scores unchanged. These are diagnostic changes only. Frequency in games and effect on root choices are unknown.

**First test on a correctness branch.** At clock 99, before TT score reuse or static pruning, handle positions where every legal move is reversible and none mates. Preserve checkmate, stalemate, pawn moves, captures and mate on the hundredth halfmove. Test both signs, direct quiescence, clocks 98–100 and warming in both directions. Separately test restricting score reuse near the boundary while retaining move ordering and raw eval. A guard on reads alone still lets a draw searched at 99 leak into an earlier clock. Check stores too. Count changed decisions before widening the guard. Use the project's correctness gate.

### Small fixed-node searches can buy far more work with helpers

From startpos with Hash 1, `go nodes 1000` ended at **1,000 with one thread and 7,144 with four** in a fresh debug build. The existing release binary also reported 7,144 three times with four threads. Scheduling can change the excess.

[Search::should_stop](../src/search.rs#L491) checks the local limit every node. The helpers [start with no local limit](../src/search.rs#L1747) and normally reconcile shared work every 2,048 nodes. The observed excess was exactly three such batches. Final accounting includes them. The [integration test](../tests/uci_nodes.rs) exercises one thread.

For finite node limits, try reserving chunks from the remaining shared budget before doing the work, shrinking chunks near exhaustion. Return unused reservations on exit and distinguish outstanding reservations from completed nodes. Keep timed and one-thread paths unchanged. Test 1, 1,000, 2,047, 2,048, 2,049 and 100k at 1/2/4/8 threads with repeated searches and early stop. Check both total work and whether the main thread gets enough to finish an iteration. Until then, record actual totals in multi-thread studies.

This does not explain the [eight-thread loss at 500k](idea-reports-2026-12-29.md#cores-that-work-as-a-team). Extra work favours the threaded side. Single-thread network screens are unaffected.

### Two smaller performance leads

- [Root work](../src/search.rs#L1774) is indexed by origin and destination. Promotions to different pieces share a counter. The [clock rule](../src/search.rs#L1579) can treat time spent on several alternatives as confidence in one. A four-promotion fixture can check this. It is likely rare.
- Each [helper](../src/search.rs#L1894) allocates and updates a 4,096-entry vector of 64-bit root counts, although only the main search uses that fraction for timing. Skip the 32 KiB per helper and updates in an experimental build. Check all readers first, including instrumentation. Compare repeated short searches and game-length searches separately. No speedup measured here.

## What might change the scale of chess search?

**First choice — teach an incremental evaluator what happens to individual pieces under different continuations.** A position score says that one move is bad. It gives the learner little information about which defender will be displaced, which line opens or why a plausible alternative survives. Each search already contains several possible futures. Turn those into supervision, then discard the extra outputs for play. The ambitious goal is to move some multi-ply reasoning into a single incremental evaluation.

Imagine two legal moves that both appear to save a bishop. After one, a forcing reply drags a rook off the back rank. After the other the rook stays. The useful lesson is the difference in the rook's future job, even when neither bishop is captured and the opponent's best reply is quiet. For each candidate child, ask the net to predict what happens next using only that child's board. No future move or competitor score enters the engine at inference.

### What the evidence supports

| Research | Implication and limit |
|---|---|
| [Evidence of Learned Look-Ahead](https://arxiv.org/abs/2406.00877) and [follow-up on alternative lines](https://arxiv.org/abs/2505.21552) | Chess transformer activations contain information about later moves, including evidence for multiple continuations. This motivates predicting consequences. Neither study establishes that NNUE can learn them cheaply. |
| [RePAIR](https://arxiv.org/abs/2606.11860) | Recovering masked chess sequences produces meaningful representations. It can see context on both sides of a gap. Our deployed predictor must see only the present. |
| [Bootstrapping from Game Tree Search](https://papers.nips.cc/paper_files/paper/2009/hash/389bc7bb1e1c2a5e7e147703232a88f6-Abstract.html) and [Go-Exploit](https://arxiv.org/abs/2302.12359) | Earlier work learns from internal search nodes or restarts play from selected states. Our specific question is whether paired alternatives teach more per unit of search than additional independent positions. |
| [Diversifying AlphaZero](https://arxiv.org/abs/2308.09175) | Different policies can collectively solve more hard chess problems. Useful for generating genuinely distinct challenges. Puzzle gains alone do not establish timed engine strength. |

Rustduck's [sibling study](https://github.com/dukky/rustduck/blob/tactical-rank-1229/docs/tactical-rank-1229.md) asked whether a ranking metric predicted Elo across existing nets. The [temporal-label study](https://github.com/dukky/rustduck/blob/td-labels-1226/docs/td-labels-1226.md) blended later scalar scores. [Piece states](https://github.com/dukky/rustduck/blob/piece-states-1231/research/piece-states-1231/README.md) asks which current relations belong together. None settles whether learning the future of those relations changes play. The [attack-net attribution](https://github.com/dukky/rustduck/blob/44f529e0/docs/net-gain-2026-12-29.md) directs the first test toward quiet positions, especially those where stand pat or reverse futility matters.

### First day, one server, no GPU

Proposed rules for the next free research slot after the current work. Freeze these before seeing outcomes. The numerical thresholds are resource decisions, not published results.

1. **Use existing work first.** Check the 3,766 all-move roots for saved continuations and provenance. Use only Rustduck-generated labels for learning. If necessary take 4,000 fresh roots from distinct own games outside all validation and screen sets. Split by game before selection. Deduplicate transpositions across splits. Include ordinary turns as well as misses.
2. **Generate two plausible choices.** Select the top two by a shallow Rustduck search before consulting the judge. Force each separately with independent, cleared state. From each child follow four plies, checking legality and extending the recorded line by a fresh search if the PV ends. Keep terminal outcomes. Use a separate deeper budget for scoring both moves. Keep immediate captures and quiet cases separate. Budget example for 4,000 roots, two children, four 10k searches each and a 250k judge per child is 2.32 billion nodes before selection and controls. Pilot 100 roots first and cap the entire screen at one server-day.
3. **Predict changes, not board copies.** Track pieces by identity through moves, promotions and captures. From the child to plies 2 and 4 record survival, newly lost or gained defenders, opened slider lines to the king and newly created passed pawns. Predict only changes after the candidate move. Use a small fixed readout over the current evaluator's frozen hidden features. Compare against material, checks, static exchange, present relations, quiescence and current eval. A cheap baseline that predicts no changes will have high accuracy. Score by event family with held-out log loss.
4. **Measure headroom and learnability separately.** First give a fitted move chooser the actual future events, then predicted ones. Compare with the same chooser without them, a shuffle within phase and score bands, and equal-cost shallow extra search. A deeper independent judge measures the lost expected score of the selected move. Report losses newly introduced as well as repairs, with paired intervals by game. Include a planted advantage using the better move on a known fraction of mistakes. If the instrument misses it, the screen is inconclusive.
5. **Decision.** Continue if true events remove at least 20% of baseline regret and predicted events remove at least 5% with a positive lower 95% bound, beating shuffled events on untouched games. Report top-two coverage separately. A weak frozen readout only tests information present today. Strong true events with weak prediction justify one small representation experiment if piece states succeed. No evidence here can promote a net.

**If it survives**, use a training-only head on the shared accumulator. Compare ordinary training, identical paired positions with score labels alone, paired positions plus future events, and shuffled events. Match training samples, teacher nodes and starting weights. Include an equal-compute alternative with more ordinary data. Verify exported dimensions and inference cost. First screen at 1/10 scale, then replicate a winner and require timed games. To call it a leap, look for a gain that grows with training and persists at long time controls. A few Elo is useful but insufficient evidence.

### Two alternatives worth keeping

**Reuse an adversary's reply across a family of positions.** [Partition search](https://cdn.aaai.org/AAAI/1996/AAAI96-034.pdf) and [relevance zones](https://arxiv.org/abs/2510.00689) show ways to reuse local strategies in bridge and Go. I agree with the [earlier objection](https://github.com/dukky/rustduck/blob/outside-compute-1231/docs/outside-compute-2026-12-31.md) to transferring an NNUE score across boards. A narrower opportunity is to replay a forcing sequence against several sibling moves with a fresh legality check and fresh leaf evaluations. Example — a back-rank threat might defeat six candidate moves. Try to carry the *sequence* across siblings, allow the defender to deviate at every step and never cut solely because a pattern matched. First measure the fraction of total nodes in disjoint subtrees where an already discovered sequence would still work. Compare with TT, killers, countermoves and the first reply alone. [Earlier refutation hints](search-audit-2026-12-17.md) had low reach. Only pursue this if free replay can remove at least a quarter of total work after overlap, including static cuts in the denominator. Even that saves only about 23 Elo at the project's assumed 55 Elo per doubling. A breakthrough requires the savings to compound with depth.

**Train a challenger to find blind spots.** Freeze a Rustduck snapshot and let a second policy seek plausible continuations where the frozen engine changes its mind after more work. Require independent confirmation of a meaningful loss, then add both the trap and a matched safe alternative to training. The challenger generates data only. Compare with equal-cost random starts, high-disagreement sampling and more ordinary self-play. Evaluate on untouched games and a later snapshot. This differs from selecting high-error rows already in the pool. The main risk is generating rare puzzles that never repay their cost in games. Start only if the first experiment shows useful future events but ordinary self-play supplies too few of them.

I would keep the current piece-state test first, then spend the next CPU research slot on the paired futures experiment. No new rental or full training run is justified by this review.
