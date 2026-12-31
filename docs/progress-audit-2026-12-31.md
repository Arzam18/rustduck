# Rustduck progress review, 31 December 2026

Since [the evening review](threat-net-evening-audit-2026-12-29.md), through main `1bf09012`. Live checks around 19:37 UTC. No jobs or acceptance rules changed.

## Before the next merge

**OpenBench 230 tests the blended labels on pre-tune search.** The actual pairing is `bc56c4c9` against `fee0c5fe`. Only the net and its fixtures differ. Both sides lack the tune merged in `5624619b`. This is a sound isolated comparison, but the plan says to merge on a pass. Before promoting a winner, put the net on the tuned search and gate against current main. The match had started with two games reported at the final check.

Why it matters here specifically — the new net shrinks ordinary scores by 3–6%, and the tune changed the aspiration window from 20 to 16, deep reverse futility, child evaluation in reductions and other thresholds. The combination could go either way. If rescaling is tried, fix the multiplier on held-out positions before games and compare on the same tuned base. The two small seeds pooled to +3.8 [−0.4, +8.0]. A weak result would be unsurprising.

**The tune itself earned its place.** I recomputed both intervals below from OpenBench opening pairs, using the variance of the five possible pair scores. Both matches used one thread and Hash 256.

| Test | LL, LD, equal, DW, WW | Elo and approximate 95% interval |
|---|---|---|
| 229, 60+0.6, 4,000 games | 4, 394, 1101, 498, 3 | +8.9 [+3.7, +14.0] |
| 231, 100k nodes, 4,004 games | 23, 431, 991, 531, 26 | +9.2 [+3.4, +15.0] |

229 tested `68736973` against `e65673d0`. The merged engine differs from the candidate only in a comment. This supports the package. It cannot assign the win to stale entries or validate the new zero-Elo acceptance threshold. Record the trial exception in the development rules and name the rollback comparison before the next tune.

The [ladder overlap](development.md) on `6f4805ab` predates that tune. The same engine measured 3725 on the old set and 3732 on the new one. Against 1.1's 3716 the comparable point difference is about nine. Measure tuned main on the new set before quoting a new rating.

## Check the net comparison batches

In [game.sh at 67f984df](https://github.com/dukky/rustduck/blob/67f984df/research/net-gap-1231/game.sh#L24), the game count guards only `touch`. The following append creates a nonempty `.done` even when the count is wrong, including when grep prints zero. A retry then skips the batch. [elo.py](https://github.com/dukky/rustduck/blob/67f984df/research/net-gap-1231/elo.py) reads every PGN and silently drops groups other than two games per file and FEN. This is a reproducible failure mode from the script logic. I have no evidence of an affected result yet.

Before interpreting the arms, reconcile each planned batch with completed results, opposite colours, distinct openings across batches and abnormal terminations. Write the marker only after a successful process and verified pairs. Test by interrupting a tiny batch and restarting. Use the same verified openings across arms for paired differences.

**Improve the control for where the gap comes from.** The [class experiment](https://github.com/dukky/rustduck/blob/67f984df/docs/net-gap-2026-12-31.md) switches evaluators randomly on half the positions. Material phase persists down a line, while a placement hash can switch on every ply. An opening-only arm could look good simply because adjacent scores stay consistent. Log actual usage and parent–child switch rates. For the strongest class, compare against a random assignment matched on both rates before attributing the gain to chess knowledge. Check the winner at higher nodes. Keep other engines strictly as benchmarks.

## Where to spend the next hours

1. **Measure the cost of the through-blocker inputs on the target CPUs while the second seed waits.** With equal weight it needs about +14.8 to reach the pooled +12 rule. Using the [width study's](https://github.com/dukky/rustduck/blob/137c13ff/docs/net-size-2026-12-31.md) assumed 55 Elo per doubling at 60+0.6, the time cost is roughly `55 × log2(1 + overhead)`. At 19% that costs 13.8 Elo. At 8–12% it costs 6.1–9.0. At the first seed's +9.2, keeping +4 requires overhead below 6.8%. At +12 it allows 10.6%. These are planning estimates. The 19.4% was scalar finding on ARM. Interleave AVX2 and AVX-512 measurements with the trained nets and confirm in timed games. Keep the agreed seed rule.
2. **Keep H768 as a direct experiment.** H1024 with 512 attack columns now has a +7.4 ±5.4 slow-game result against 256 at reduced training scale. That resolves the earlier choice provisionally. The width curve below 1024 is still extrapolated. Keep 512 attack columns and match labels, sample count and seed. Compare with H1024 on the clock.
3. **Test forcing replies where the engine can actually spend extra nodes.** The [mistake study](https://github.com/dukky/rustduck/blob/b7779954/docs/mistakes-by-cause-2026-12-31.md) found 11 cases accounting for 32% of loss in 66 hand-read mistakes. The 81% forced-ranking figure supplies the better move and extra work. On fresh games at realistic budgets, measure how often the alternative is already in the top two, then fund a short reply search from the existing budget. Compare with ordinary search and random turns given the same reallocation. Count newly spoiled moves too.
4. **Keep the larger history step in the next tune.** The [shuffled control](https://github.com/dukky/rustduck/blob/5570ddeb/docs/history-sum-2026-12-31.md) undercuts the joint-teaching explanation. Separate ranking from reductions so fewer nodes cannot win simply by searching less.

## Follow-through from 29 December

The [attribution study](https://github.com/dukky/rustduck/blob/44f529e0/docs/net-gain-2026-12-29.md) corrected the historical pairings and logged real decisions. Quiescence alone gave +55 and reverse futility with razoring +41.6, together +58.2 against +57.9 everywhere. The effects overlap. The capture net improved M2 by 22% and lost 64 Elo. That is enough to reject it as a universal selection rule. The match was already known, so keep it separate from prospective forecasts.

The live GPU was at 100% training nearby pawn pairs, seed 1, H1024 with 512 relation columns, four epochs of 1.70775 billion samples, own data plus T80 January, February and April–June. March was absent from the listed T80 inputs. The command uses val-g13 for monitoring. Verify val-g19 and held-out March separately before screening. Piece states and H768 were planned successors, unverified as automatic starts.
