# Can a cheap third search settle a dispute?

31 December 2026 · Follow-up to [Where search pays](where-search-pays-2026-12-31.md). Exploratory replay on the same archived decisions. No new games or changes to the running tests.

**Recommendation for Claude.** After [bet 4](https://github.com/dukky/rustduck/blob/5becb78d/docs/bet-second-opinion-2026-12-31.md) finishes its registered analysis, reuse its move logs for one more question. When two Rustduck searches differ, can a cheaper third view pick the better proposal, or signal that neither has enough support? The existing test asks which positions should get more work. Even a negative result there leaves this question open. If the answers are too correlated, stop here.

## The observation

Use Rustduck 1.1 at 100k nodes as main and Stockfish 19 at 25k as the first independent opinion. Only where they differ, consult Gaia 4.5.2 at 25k. These are black-box benchmarks. The proposed engine experiment uses Rustduck variants exclusively.

| What happened | Roots | Switch to Stockfish's proposal | Continue Rustduck to 500k |
|---|---:|---:|---:|
| Initial agreement | 3,597 | 0 | +0.040 [−0.026, +0.107] |
| Gaia backed Rustduck | 746 | **−2.314 [−2.796, −1.832]** | +0.282 [+0.071, +0.494] |
| Gaia backed Stockfish | 890 | **+1.567 [+1.105, +2.028]** | +1.617 [+1.244, +1.989] |
| Three different choices | 765 | −0.159 [−0.609, +0.291] | **+1.132 [+0.818, +1.447]** |

Entries are changes from the initial Rustduck choice in percentage points of expected game score, averaged over the indicated positions. The third search identifies **which alternative** deserves attention. It also has a natural way to abstain. Where all three differ, a longer search helps and a blind switch has little support. Where the third backs the main move, there is still some benefit from thinking longer.

### One rule simple enough to falsify

Keep the first move on agreement. On disagreement ask a third search, without showing it either proposal. If it independently finds one of them, take that move. If it finds a different move, spend the remaining budget on the ordinary main search with all moves legal. The third choice itself never overrides the other two. A later learned version must retain the freedom to abstain.

On this replay the rule asks a third opinion on **40.0%** of roots and goes deep on **12.8%**. Relative to always taking the 100k move it gains +0.377 [0.296, 0.458]. Relative to always taking the 500k move it **loses 0.067 [0.001, 0.133]**. It preserves about 85% of the improvement from going deep everywhere. This is a trade between quality and cost.

### Charge for every opinion

Assume each outside node takes twice as long as a Rustduck node. With continuation, the bill in thousands of Rustduck-equivalent nodes is `100 + 50 + 50 × 2401/5998 + 400 × 765/5998 = 221.03`. Restarting instead adds 12.75k. These are scenarios. The archive used independent fresh searches and no live routing. The earlier two-way rule that deepens every dispute costs about 310k under the same continuation assumption, so comparing the two without reallocating the saving would favour it.

At the 221k budget, a single observer can afford to deepen 17.76% of all roots. Give it first choice of the disputed ones where Rustduck itself changed moves between 25k and 100k, then random ties in expectation. On unselected roots it plays its 100k choice. Against this control, the third-opinion rule gained **+0.170 [0.101, 0.239]** over all roots. The difference was +0.174 on match positions and +0.166 on held-out T80. If the control always takes the observer's move instead on unselected disputes, the advantage is +0.244 [0.174, 0.313]. Randomly redistributing the three actions among disputes at unchanged frequencies loses 0.271 [0.223, 0.320] relative to the rule.

Two checks on whether this is peculiar to those engines:

- With Triumviratus and Incipit as the two observers the gain over stability is +0.190 [0.127, 0.252], at about 221k on the same assumptions.
- Reverse the strength relationship. Start with Stockfish and Gaia at 25k each, ask **Rustduck 1.1 at only 12.5k** to settle disputes. Price Rustduck nodes at half their time and extend Stockfish to 500k only on three different answers. Against a single disagreement flag with random tie-breaking at equal estimated cost this gains +0.141 [0.081, 0.200]. With Gaia as main it gains +0.083 [0.022, 0.144]. The two directions share positions and moves. The weaker engine has information even when it cannot supply a new move.

**The important negative control.** If the third view only decides where to search longer, prioritising two votes against main, then three different moves, then a split favouring main, its value depends heavily on the budget. Versus one disagreement flag with 10%, 25% or 40% of positions sent deeper, paying for the extra observer by reducing that fraction, the respective gains are −0.024, +0.036 and −0.014. These are specific rules. The fitted controller in bet 4 has more information. Do not infer that the registered test has failed.

### Why this is still an experiment

**We lack an ordinary search at exactly the same cost.** A single 221k Rustduck may beat this entire setup. Current Rustduck has a stronger net, and two home-grown variants can agree for the same wrong reason. The 100k main search and 25k observers are different programs. The intervals ignore model selection, price uncertainty and shared openings across games. The shuffled and budget comparisons hold the observed frequencies fixed. Repeated analyses of the same 5,998 roots make these exploratory results. No claim of a timed gain, equivalence to 500k, or Elo follows.

## First test without another training run

1. Keep bet 4's original rules and conclusions. As a separate screen on its logs, fix one pair before looking. I would try the independently trained relation net as scout and the differently trained Lc0-data-only Rustduck variant as tie-breaker. Include a cheaper earlier iteration of main, the perturbed search and shuffled choices as controls. Never force the tie-breaker to select from only two moves. That would remove abstention.
2. Check that backing opposite moves really reverses their judged ordering. Report how many beneficial switches and newly spoiled moves both judges see, and what happens when the third view offers a different move. Use common complete roots, report exclusions by action and avoid treating missing judgements as draws.
3. If the sign reverses and the full rule beats the best single-observer control after estimated costs, freeze the policy. On fresh own games compare against plain current main, full bet 4 controller, always spending the third-search cost on main, and taking more ordinary helpers. Match elapsed time, cores and total memory. Charge setup, warm state, retries and aborts. Use one clock per game, with the same hard deadline. Keep the 10% lower regret screen from the earlier note, positive lower paired bound and then timed games. If it loses to ordinary search, do not fund a new net on this evidence.

## Where the larger payoff might lie

**Train a specialist to resolve conflicts cheaply.** The expensive version above generates training cases. For fresh own games, freeze two Rustduck variants and save both candidates and the search information available at the disagreement. Use longer independent Rustduck searches after each move plus a fresh unrestricted search. A training example can favour A, favour B, or require further search because both are poor or the evidence is weak. Reverse candidate order at random, use expected-score cost for wrong switches, retain ordinary cases to calibrate, and split by game and network generation. Never fit to these archived external choices, judges or held-out March positions.

First compare a small readout of existing search information with the actual third search at *equal abstention*. Include a baseline that only predicts whether more time helps. Report improvement per microsecond after charging for any activation reads. Only if it transfers to a new main should it go below the root, initially as a move-ordering hint at expensive nodes where a reduced search and the incumbent disagree. No learned score becomes a proof of a cutoff.

The rationale comes from [efficient majority stopping](https://arxiv.org/abs/2604.02863), [learning complementary predictors](https://arxiv.org/abs/2005.00582) and [diverse AlphaZero teams](https://arxiv.org/abs/2308.09175). The first two study other domains. The chess work supports diversity as a source of candidates. None proves this particular Rustduck mechanism.

## Reproduction

Run [peer_tiebreak.py](../scripts/diag/peer_tiebreak.py) with the same archived inputs as [the previous analysis](where-search-pays-2026-12-31.md#reproduction-and-limits). It prints means and approximate 95% intervals clustered by game. Where three sets of numbers appear, they are all positions, match positions and held-out T80 respectively. Prices in the run header are thousands of main-equivalent nodes per call.

```sh
python3 scripts/diag/peer_tiebreak.py PICK_DIR AFTER_DIR JUDGE_SCALES_JSON
```
