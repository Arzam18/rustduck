# Rustduck search efficiency roadmap

> **Note, 22 Dec 2026:** Clover's 1.44-1.51x speed advantage is from AVX2 machines before the 22 Dec speed merge; on CI runners it was
> about 1.36x, also before that merge. Exact speed work was not finished: that merge saved ~6% cycles. See the [claims audit](claims-audit-2026-12-22.md).

21 December 2026

The goal is to close the equal-time gap to Clover 9.1 by improving
Rustduck's search tree and reducing the cost per node. Tree work is the
main research track. Exact speed work runs alongside it on the shipped
net. Clover is a frozen black-box benchmark.

## What the last few weeks tell us

| Finding | Implication |
| --- | --- |
| The 18 December 100k-node match was −4.5 ±8.8 Elo against Clover over 2,000 games. The measured Clover throughput advantage was 1.44–1.51× on the tested x86 paths. | Faster nodes should help. Fixed-node parity at one budget leaves open how the engines scale at deeper budgets and under real clocks. |
| On 60 positions, the labelled-depth node ratio went from 1.52× at depth 14 to 1.97× at 18. These depth labels are engine-specific. The latest 10+0.1 gauge in the 19 December record was −50.4 Elo. | Use depth and node ratios to locate work. Use matched-clock games to measure progress against Clover. |
| Two blanket late all-node reductions saved roughly 10–15% of depth-16 nodes and lost about 16 Elo at LTC. The failed-cut variant saved 3% and lost 11.3 Elo. Some earlier fixed-node gainers also lost at LTC. | Count missed replies as well as saved nodes. A quiet that rarely cuts can still decide a game. |
| Targeted LMR retry found held-out reversals, but it recovered fewer per extra node than the uniform one-ply comparator on that small sample. The original uniform estimate rested on one confirmation. Retry lost the STC gate, and giving the ply back upfront showed no signal on fresh roots. | Keep the paired replay method. Measure the cost and root impact of a different allocation before implementing another retry. |
| The singular path budget was productive. A stricter extension trigger lost 18.5 Elo at LTC, and two variants that reused singular verdicts lost 6.2 and 3.9 Elo. | Study verification cost and the usefulness of the resulting extensions separately. |
| Splitting the per-ply NNUE records improved NPS about 2%. Recent picker, SEE and refresh micro-optimizations preserved play but showed no repeatable gain. | Profile whole-search savings on current main before building another hot-loop variant. |

See the [17 December search audit](search-audit-2026-12-17.md), [15 December
Clover depth comparison](archive/clover-depth-gap-2026-12-15.md), [20 December
process review](archive/process-audit-2026-12-20.md), [reduced-quiet
replays](https://github.com/dukky/rustduck/blob/d574cb54/docs/archive/reduced-quiets-2026-12-20.md),
[21 December speed screens](archive/search-speed-2026-12-21.md), [laptop
screens](archive/quiet-check-picker-2026-12-21.md), [queue verdicts](https://github.com/dukky/rustduck/blob/48e37565/log.jsonl).

## First work package — measure which reductions we can move

**Start with the [paired replay tool](https://github.com/dukky/rustduck/tree/d574cb54/scripts/diag).** Freeze a Rustduck revision,
its embedded net and the openings. Put related positions from one game
in the same split. Use ordinary middlegames for development and fresh
UHO middlegames for the held-out test. Keep the known misses and forcing
positions as a separate tactical check. Report the ordinary, held-out and tactical sets separately so that tactical
regressions remain visible.

1. **Calibrate the diagnostic.** Replay current search alongside the
   already-rejected late all-node or failed-cut policy, with the original
   parameter values where possible. Measure which disagreements actually
   reach the root. Include duplicate unchanged replays. If this setup
   cannot expose the known failure, report its blind spot and retain the
   timed test as the discriminator.
2. **Measure both directions on the same search prefix.** At remaining
   depth 6–12, sample quiets by rank, node type, current reduction and
   distance from alpha. For each sampled move, compare the current probe
   with one ply more and one ply less from matching board, window, TT
   and history state. End the replay after the trial so its updates stay isolated
   from subsequent samples. Count extra or saved nodes and
   side-of-alpha reversals. Use existing full-depth verification plus
   one deeper confirmation on disagreements. On a subset, replay the
   whole root with the candidate policy enabled to measure how often
   local changes alter a root move or delay a verified refutation.
3. **Test a budget-neutral reallocation first.** In development, choose
   at most one simple Rustduck signal that identifies where giving a ply
   back helps, and where taking one away is cheaper. Compare against
   current main and a uniform one-ply change matched for aggregate node
   cost. Fit the budget on the development set, then keep the policy
   and parameters fixed for the held-out games. Use root-level costs
   for the whole-policy comparison, since nested subtree counts cannot
   be added. Report confirmed reversals and root misses per million
   nodes saved or spent, with uncertainty grouped by source game.
4. **Advance one candidate if the trade-off holds.** It should preserve
   or improve root decisions at roughly equal work, or save measurable
   whole-search work while keeping the tactical cases intact. Choose
   the candidate based on the held-out comparison and inspect concrete
   regressions before the timed screen. If neither arm separates from
   the controls, close this signal and move to the second package.

The aim is a better distribution of depth. This can mean a smaller tree,
or the same size tree that finds better replies. Record which one the
data supports.

## Second work package — singular verification and extensions

Instrument current main with mutually exclusive accounting for time
spent searching alternatives and time spent in the extended subtree.
Break it down by remaining depth, node type, TT support and how much
extension has already been spent along the path. Capture both ways an
error matters: extending a move unnecessarily and failing to extend a
move whose extra depth changes the root decision.

First compare the current verification depth with one ply less for
a specific, observable class of verifications. Use the current verdict
and a deeper check as references, then measure the root impact under a
matched node budget. Keep the extension trigger unchanged for this
comparison. Candidate work starts only if a class saves substantial
whole-search work with stable outcomes. Earlier cached-verdict variants
and blanket cuts to extension frequency are closed at their tested
settings. If the current counters locate the cost mainly in extended
lines, switch the diagnostic to path-budget allocation and preserve
the same extension count at matched work.

## Parallel speed track — reduce the cost of the same tree

1. **Re-profile the current shipped build.** Use a pinned x86 core,
   counters where available, and paired runs with a duplicate-main
   control. Report native AVX-512 and forced AVX2 on the desktop
   separately. Confirm a suggested AVX2 win on an idle AVX2-only VPS
   where possible. Use the laptop for the ARM cross-check and short
   game screens. Keep startup and steady-state search measurements
   separate.
2. **Count deferred NNUE work before implementing a structural change.**
   Measure materialization chains by length, context changes, how often
   an intermediate accumulator is reused after undo, and the bytes
   read and written. If same-context updates to intermediates with zero observed reuse account
   for enough cycles, prototype combining
   their feature deltas for one materialization pass. Preserve the
   checkpoints needed by sibling searches and undo, and verify all
   supported feature-row formats. Compare accumulate-from-scratch and
   make/undo tests, full search traces, both eval hashes and default and
   deeper bench signatures. Abandon the prototype if the measured
   ceiling is below the local speedup bar.
3. **Use the strongest measured platform opportunity next.** Linux
   large pages already showed a measurable benefit in the previous
   plan. Continue the Windows equivalent only where the existing host
   setup permits a fair on/off comparison and fallback can be verified.
   Leave the latest small picker, SEE and refresh patches parked until
   a new profile identifies a larger removable cost.

A planning target remains the earlier 8–12% cumulative NPS improvement
by mid-January. Even +10% NPS
would leave a 1.31–1.37× Clover throughput advantage on the earlier
measurements, so the tree track remains necessary.

## Decision and testing loop

| Stage | What it answers |
| --- | --- |
| Frozen baseline | Record Rustduck and Clover revisions, net, suite and seed, hash, threads, CPU path and clock. Repeat the 100k-node comparison only if the base or net has materially changed. Add a deeper bounded fixed-node comparison to test scaling and a paired 60+0.6 gauge for long-clock transfer when capacity permits. Avoid interpreting older clocks and newer builds as a single trend. |
| Mechanism screen | Use paired replays, one comparator, held-out positions and concrete failures. An exact speed variant must preserve the eval hashes and bench/search traces, then show a repeatable speed gain against measured A/A noise. |
| Laptop or OpenBench screen | Fixed nodes help isolate changes to the allocation of search work. Short timed games can reveal an obvious throughput penalty. A few hundred laptop games can catch a gross loss; the recent 192-game screens had intervals about ±31–33 Elo. Scale a promising survivor using OpenBench when there is spare capacity. |
| GitHub acceptance | One focused tree candidate at a time. Use the standing LTC gate for changes that alter pruning or reductions, with STC as an optional screen. Exact speed changes use the existing speedup lane after the project parity and performance checks. Keep correctness repairs as their own branch with their regression fixture. |
| Clover checkpoint | After a small stack of verified search changes, or a material net change, repeat the frozen equal-time peer match. Publish the elapsed throughput, fixed-node result, and equal-time result together. Depth curves help explain the result. |

Keep one tree policy in the timed discovery stage while an earlier screen can still inform the
next choice. Use the wait for diagnostics or exact speed work. A fixed-depth node saving nominates
a policy for screening. The matched-clock result, its uncertainty, and unresolved tactical misses
determine whether to spend the LTC lane. If timed evidence stays flat or unclear, record what the
test ruled out before choosing another policy. Promote exact speed changes separately when both
search parity and a repeatable throughput gain are demonstrated.

The first deliverable is a paired replay summary with saved nodes,
newly missed replies, root impact, and the known-negative control.
The parallel deliverable is a current CPU profile and a ceiling
estimate for deferred accumulator work. Only build a match candidate
once one of those measurements identifies a useful lever. Record closed
arms and trigger conditions in the roadmap. Keep the threat-net
training schedule and its matched control outside this work.
