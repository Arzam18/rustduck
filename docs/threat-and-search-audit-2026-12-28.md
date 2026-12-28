# Threat net and search experiments, 28 December 2026

Codex review of [the plan at 053a9ce4](https://github.com/dukky/rustduck/blob/053a9ce4/plan.md), OpenBench results, trainer logs, the live CUDA command and the landing script. This is a snapshot during training. The proposals below have no compute allocated.

**Keep the H1024 run going.** Its timed advantage over H1536 survived longer games. The choice of 512 relation columns is reasonable but less certain. The most useful question across the search projects is whether we can predict when another doubling of work improves the move enough to justify its cost.

## What the games establish

After the [27 December review](threat-net-review-2026-12-27.md), the direct matches settled the total width. These are one-tenth-scale nets, UHO openings, one thread and 256 MB hash. Values are Elo for the first net over the second. A dash means no completed comparison reported here. Limited rows are clipped to ±127 during training.

| Against the same a-s1 control | 100k nodes | 10+0.1 | 60+0.6 | OpenBench tests |
|---|---:|---:|---:|---|
| Wide attack features, optimised for timed games | +23.8 | +10.3 | +9.2 | 175, 177, 178 |
| Full relations, 512 | +79.9 | +25.5 | +23.5 | 179–181 |
| Full relations, 256 | +71.7 | — | — | 182 |
| Limited 256 | +66.3 | +22.9 | — | 185, 195, 197 incomplete |
| Limited 512 | +75.8 | +22.0 | — | 186, 196, 198 incomplete |

The earlier simple threat features were worth about +7 at 200k nodes and level on the clock. Wide initially lost 48 Elo at 10+0.1 (176). Optimising the same evaluation recovered about 58 Elo. Full relations encode the attacker, target and both squares, including friendly defences. Their much larger gain per node left room to pay for the extra work.

| Direct comparison | 100k nodes | 10+0.1 | 60+0.6 | Tests |
|---|---:|---:|---:|---|
| H1536, 256 vs 512 | — | −2.6 | +1.0 | 183, 184 |
| H1536, limited 256 vs limited 512 | — | +5.2 | −5.9 | 187, 189 + 202 |
| Limited 512, H1024 vs H1536 | −7.6 | +16.8 | +13.7 | 205, 200, 204 |

**Total width.** H1024 lost at 100k nodes [−13.5, −1.8] but won at both 10+0.1 [+11.0, +22.6] and 60+0.6 [+6.2, +21.3]. The same exported nets (B30DE8C0 and EF76AE29) played all three matches. The short and long matches used different engine revisions. Test 201 stopped at 80 games and is excluded.

**Relation width.** The long result for 512 over 256 was +5.9 [+0.6, +11.1]. Tests 189 and 202 each played 2,000 games on different builds with the same two networks (B894306A and EF76AE29). That gives one training seed. The short match favoured 256 by +5.2 [−0.5, +10.9]. Neither comparison tested H1024, where relations touch half the accumulator instead of one third. If width is revisited, compare H1024/256 directly with H1024/512 on the production head, same code and paired openings. Replicate a close result with a second training seed.

**Clipping.** At H1536/512, exported losses on g13, g19 and held-out March moved from 0.018081 / 0.018632 / 0.023028 to 0.018094 / 0.018638 / 0.023027. Test 188 favoured limited 256 over unrestricted 256 by about 10 Elo at short time. Test 190 played zero games. The direct timed effect at 512 remains uncertain.

## What was running on the rented RTX 5090

The live process matched the launcher for H1024. The [engine description on the preparation branch](https://github.com/dukky/rustduck/blob/threat-net-h1024-1229/net/desc/h1024.net) specifies where the 512 columns go.

| Setting | Observed command or configured later stage |
|---|---|
| Network | 88,905,360 trainable parameters, kb64-a, 1,024 columns per perspective, 75,040 full relation rows, 512 columns clipped to ±127 |
| Head | Pairwise-skip, 16 then 32, eight output buckets, no linear output |
| Main | 32 rounds × 2,135,413,826 samples, factorised, seed 1, learning rate 0.0002 down to 0.000001 |
| Continuation | 16 rounds, seed 3, starting rate 0.00005 |
| Quantisation-aware finish | 3 rounds, seed 4, starting rate 0.00001, keep best quantised validation loss |
| Shared | Batch 16,384, lambda 0.5, WDL skip 4, about 108.91 billion sample presentations over all stages |

The command listed 116 files, comprising pool8, 57 CI9 files, 53 local files and five T80 months (January, February, April, May and June 2024). March was excluded. The experimental BT4 and blended labels were absent. This checks the listed sources, without independently reconstructing the contents of each pool. The generic rental filename Hm1.bin maps to the H1024 warm start. The trainer recognised a one-bucket initial network.

At 23:15 UTC main round 18/32 had quantised g13 loss 0.018146 at about 3.43M samples/s. The 23 December net finished its main stage at 0.018364. **Use the 24 December kb64a-both curve for attribution** where available. The width screens used a 32-wide pairwise head. Production uses the champion's 16-wide pairwise-skip head, which already won +11.9 at full scale (156). The combined effect cannot be obtained by adding the earlier Elo results.

The landing script checks both hashes, trainer agreement, incremental updates, four x86 execution paths, benchmark equality, perft and selftest. These checks were pending at review time. After export, compare against the current champion at equal nodes and both time controls, inspect AVX2 and AVX-512 separately, and look for changes with depth. A rough planning guess of +20 to +35 Elo has no statistical interval. Use the normal merge gate and tune after the net earns it.

## How to interpret the search ceilings

Perfect knowledge of missed quiets was worth +94 Elo, yet real predictors failed. A fitted pruning rule saved 37.8% of nodes to depth 14 while worsening move quality at equal nodes. Keep the agents' original pass criteria. For survivors, insert a **degraded oracle** before investing in a model. Vary missed opportunities, false alarms and cost independently. Include a shuffled control and measure the real search with the extra work charged. Split by opening line and judge with independent deeper searches.

### First priority — stopping and best-first search

The interim costs to match a 100k search were 3% with perfect allocation, 6% with ordinary search stopped in hindsight and 11% with random order stopped in hindsight. A lucky early iteration can make all three look cheap. Preserve the [repeat-search and random-target controls](https://github.com/dukky/rustduck/blob/best-first-1228/docs/best-first-1228.md).

Record the chosen move at 25k, 50k, 100k, 200k and 400k nodes. Have a separate deeper judge score the change from each doubling, including cases where more work hurts. A wrong move may be very hard to repair. A close decision may be cheap to resolve. Predict the expected gain using only signals available before continuing.

Construct a whole-game ceiling by allocating those increments under the same total clock, respecting the increment and time available at each turn. Compare with today's time manager. Replay fixes the future positions, so confirm any practical policy in timed games. Compare best-first allocation against ordinary search with the same stopping rule to isolate where to search from when to stop.

### Second priority — search feedback and uncertainty

Refitted correction history explained 26.6% of static error and search statistics reached 47.0%. Captures alone accounted for much of the gain. Check what remains after quiescence and the hash entry, with every feature timestamped before the decision it is meant to change.

Separate correcting the score from predicting its reliability. Freeze the threat net and fit small outputs for upward and downward errors beyond a meaningful margin. Test one decision at a time, starting with a static cutoff or a reduced fail-low. Compare against the score, depth, bound, history and tactical signals already available. Correlated sibling errors and selection of the maximum complicate propagating a full distribution through the tree.

### Other studies, in suggested order

| Study | What would change the decision |
|---|---|
| Teamwork | Eight threads at 1M total nodes looked roughly like one at half budget. Measure work continuing after another thread has found a usable bound. Compare Lazy SMP, diverse root choices and helpers searching refutations. Limited direct value for single-thread ratings. |
| Evolving rules | After recovering reverse futility, hide a known 5–10 Elo improvement. Can evolution recover it against equal-cost random controls? Check fitness ranking within the best quarter of candidates. |
| Large-net briefing | Measure whether advice still helps several plies later after accounting for the root move and hash information. Charge the briefing once per move. |
| Similar-position memory | Retrieve residual errors after the current net's prediction. Exclude the same game and near-duplicate lines. Compare against a regression on the same activations as memory grows. |
| Free moves and fortresses | Separate quiet plans from forcing tactics. For fortresses, count false draws in winning positions and weight gains by actual encounter frequency. |
| Hard-to-answer moves | Hold objective move quality within a narrow band and test on unseen opponents and clocks. |
| Conspiracy numbers | Interim gain +0.4 [−0.8, +1.6] AUC points missed the +5 bar. Low priority absent new evidence. |

## Five additional experiments for review

1. **Rescue a dangerous node.** When an oracle detects a serious missed quiet, reduce pruning for all its siblings. Charge the extra work. If that pays, predicting a dangerous position may be easier than identifying the exact move.
2. **Compare the old and new nets offline.** Does disagreement predict static cutoff errors, unstable lines or gains from deeper search beyond ordinary uncertainty signals? If so, predict disagreement from the new net's activations alone.
3. **Train on verified search mistakes.** Compare equal sample budgets of ordinary self-play, internal search positions and positions with confirmed costly pruning errors. Keep a representative independent holdout to detect selection bias.
4. **Test conditional NNUE evaluation.** Give an oracle a cheap subset of columns and the full evaluation. Measure savings when the cheap result preserves the decision, including accumulator maintenance, branching and memory traffic. Establish a useful ceiling before training two outputs.
5. **Try to refute the favourite.** Give a small, charged budget to the opponent reply or alternative root move that eventually overturns the current choice. Degrade the oracle and compare with simply continuing ordinary search.

For the next review, prioritise the whole-game stopping ceiling and old/new net disagreement. Both can inform the uncertainty study before another architecture run. No change to the running experiments or queue is implied.
