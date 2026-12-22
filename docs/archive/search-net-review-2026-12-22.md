# Rustduck search and NNUE follow-up, 22 December 2026

*Codex review at `b8b6ac85`. Status and recommendations reflect the time of review.*

I've gone through the latest plan, the claims audit, the experimental branches, the training results and the diagnostic code for both search and net.

**My overall assessment is that Claude has done some genuinely good experimental work. However, I think we're closing some opportunities too readily, particularly on the net side.**

There are also a couple of specific experimental issues I'd correct.

## 1. Search — the scaling experiment was a success

I'm actually very pleased with this result.

| Nodes per move | Rustduck vs Clover | 95% interval |
|---|---:|---:|
| 100k | +10.9 | +0.6 to +21.2 |
| 500k | −10.1 | −20.4 to +0.1 |
| 2M | −9.4 | −20.2 to +1.4 |

The deterioration between 100k and 2M is statistically significant at **−20.3 Elo [−35.2, −5.4]**.

But the interesting finding is *where* it happens.

Rustduck loses its advantage somewhere between 100k and 500k nodes. Beyond that, there's no detectable further deterioration in this sample.

That changes my original hypothesis. I was concerned that Rustduck might be progressively falling further behind with depth. The evidence currently points towards a more localised problem.

The subsequent time-odds experiment was also worthwhile.

| Match | Elo vs Clover |
|---|---:|
| Equal time, 10+0.1 | −47.6 |
| Rustduck gets 1.5× time | +5.4 |
| Estimated result at throughput parity | Approximately −15 |

The estimate that speed accounts for roughly two-thirds of the gap is reasonable. There is uncertainty because giving an engine more clock time also changes time-management behaviour.

**I wouldn't repeat either experiment yet.** They have answered enough to guide the next round.

## 2. The delayed-decision investigation has a potential blind spot

I've inspected the actual `research/late-switch` implementation, including `scripts/diag/late_switch/drive.py`.

There is a discrepancy between the discovery and the experiment designed to explain it.

| What we're investigating | What the diagnostic currently does |
|---|---|
| Deterioration between 100k and 500k | Measures interventions up to 200k |
| Search decisions responsible for late discoveries | Samples individual interventions within the first 80k nodes |
| Representative engine configuration | Hash 64 rather than 256 |
| Comparison against arbitrary changes | Includes random depth changes and history noise |

The random controls are a good addition. The deeper 2M-node reference is also good.

However, imagine Rustduck first makes a consequential mistake at 250k nodes and recovers at 450k. The census can identify that the decision changed, but the current intervention experiment cannot directly investigate that particular event.

**I'd extend this investigation before accepting a negative conclusion.**

Specifically:

- Divide interventions into 0–100k, 100–200k and 200–500k.
- Match random interventions by remaining depth and point in the search.
- Use fresh positions at Hash 256.
- Measure improvements and regressions against deeper evaluations, including stable positions.
- Separate discovering the right move earlier from simply changing the move.

The agent is still working on this, so there's an opportunity to incorporate those changes.

## 3. Search ideas I'd genuinely revisit

The new [claims audit](../claims-audit-2026-12-22.md) is excellent. It uncovered several cases where the historical evidence was substantially weaker than the original verdict.

My ordering would be:

| Idea | My verdict | Reason |
|---|---|---|
| Null-move verification | **Retry** | Original implementation had the wrong sign and window |
| Move ordering by node type | **Investigate** | Significant remaining cost and insufficient diagnosis |
| Follow-up and evaluation history stack | **Retry in combination** | +2.5 [−1.5, +6.5] over 8,000 games |
| Cheap-feature uncertainty margins | **One timed test** | +3.0 [−3.5, +9.5] at fixed nodes |
| Quiescence capture history | Low-priority retry | Previous test was too imprecise |
| Interrupted iterations | Leave closed | Almost no opportunity under measured real clocks |
| Blanket late reductions | Leave closed | Convincing negative evidence |
| Singular verdict reuse | Leave closed | Multiple negative results |

The existing agents have already started investigating several of these, which is encouraging.

### One particularly interesting new finding

The blind speed study estimates that **26% of nodes are spent on moves searched before the eventual cutoff move**.

Obviously we can't recover all of that. Some earlier searches provide information that helps produce the eventual cutoff.

Nevertheless, I'd now make move ordering a higher priority than I did yesterday.

I'd investigate whether we can predict which *type* of move is likely to cut at a node before undertaking expensive quiet scoring. The measurements I'd want include cutoff rates conditional on TT support, node type, previous move, static evaluation distance and remaining depth.

That could connect the search and speed programmes particularly well.

---

## 4. Net — what happened to my proposals?

Here's my assessment of each one.

| Proposal | What happened | My verdict |
|---|---|---|
| Queen-aware experts | Dropped during offline sizing | Revisit through better routing study |
| Learned expert routing | In progress | Continue |
| King buckets per expert | Implemented, awaiting review/training | **Highest priority** |
| Threat auxiliary target | 2.9% worse evaluation loss | Close tested version |
| Hierarchical factorisation | 0.28% worse evaluation loss | **One controlled retry** |
| Pawn-structure inputs | In progress | Continue |
| Material-specialised output heads | In progress | Continue |
| Narrower transformer with more experts | Closed on cost estimates | Park, retain as unresolved |
| Same-width threat distillation | Never trained | Low priority |

So although the three headline proposals have been marked closed, several of the more interesting extensions are still active.

## 5. Queen-aware experts — the proxy failed

This is the first verdict I would qualify.

The agent established that only 11.3% of perspectives would change their assigned expert under the proposed queen-aware scheme.

That's useful information. I underestimated how effectively the existing material boundaries already separate queen and queenless positions.

However, the offline proxy also failed to reproduce the benefit of the material experts we already know work.

That means it has failed its own calibration test.

The 11.3% figure establishes the frequency of the change. It doesn't establish its value. A minority of positions can have disproportionate importance, particularly positions involving tactically significant material imbalances.

I agree with prioritising other experiments over a dedicated full queen-aware run. But I'd include queen presence as a candidate feature in the learned-routing investigation.

**Verdict: insufficient evidence to close the underlying idea, reasonable decision to defer the individual experiment.**

## 6. Hierarchical factorisation — I think we should retry this

This is the most interesting questionable negative on the net side.

The results at 1/10:

| Validation set | Control | Hierarchical | Difference |
|---|---:|---:|---:|
| g19 | 0.019353 | 0.019407 | +0.000054 |
| g13 | 0.018712 | 0.018794 | +0.000082 |
| T80 March | 0.023776 | 0.023819 | +0.000043 |

All three agree. The implementation received extensive correctness checks. The agent also identified the important confound themselves.

### The effective learning rate changed

The original factorisation has two independently updated contributions to each effective weight.

The hierarchical version has four.

With AdamW normalising each contribution independently, aligned updates can now produce twice the original effective change in an exported weight.

The experiment changed both:

- How information is shared between experts.
- How aggressively the effective weights move during training.

There is another suggestive observation in the results.

| Training checkpoint | Hierarchical loss disadvantage |
|---|---:|
| 25% | +0.000234 |
| 50% | +0.000206 |
| 75% | +0.000098 |
| 100% | +0.000082 |

The disadvantage diminishes as the learning rate falls. That is consistent with the learning-rate explanation, although it doesn't prove it.

### What I'd do differently

Before another full 1/10 run, measure the actual RMS change in the folded feature-transformer weights over identical early training batches.

Adjust the learning rates of the additional sharing components until the effective update magnitude approximately matches the original control.

Then run **one** properly controlled 1/10 comparison.

If that also loses, I'd park it.

The cost is approximately 2.5 GPU-hours for the candidate at the observed throughput. The competing use is another learning-rate schedule test. I'd personally give the controlled factorisation retry priority over a second speculative schedule variant.

## 7. Threat auxiliary target — the negative result is convincing

This was probably the most scientifically interesting experiment.

The agent established that:

- The shipped network has relatively limited ability to reconstruct the threat mask through a linear probe.
- The transformer is capable of learning the mask.
- The experimental network learned it extremely well.

| Metric | Result |
|---|---:|
| Existing net linear threat prediction R² | 0.25 |
| Auxiliary-trained net R² | 0.944 |
| Evaluation loss deterioration | 2.9% |
| Additional training cost | Approximately 18% |
| Additional deployed inference cost | Zero |

The experiment achieved exactly what I wanted in terms of learning the tactical representation. Unfortunately, evaluation got substantially worse.

I think my original proposal underestimated the competition for representational capacity between these objectives.

There's one qualification concerning the weight selection. The gradient estimate used to choose 0.02 was based on a fitted probe of the shipped network. The dynamics of training a fresh auxiliary head jointly with a changing transformer can be rather different. The auxiliary task also samples one position in four with compensation for the sampling rate.

So the chosen weight isn't necessarily optimal. But the size of the deterioration makes me reluctant to spend much more GPU time on tuning it.

### The proposed follow-up is worthwhile

Claude has already proposed continuing the training with the auxiliary target removed, alongside an equally continued control.

I like that experiment. It tests whether tactical pretraining provides a useful starting representation once the network is allowed to devote its full capacity to evaluation again.

I'd run that once.

If it fails, I'd move on from direct threat-mask prediction.

### One process issue

The diagnostic write-up says some preliminary probes were fitted on part of `val-g19`, which is the current protected validation set. They were diagnostic probes, and I found no indication that those positions were used to train the production candidate.

Nevertheless, I'd keep all future probe fitting on training-pool data and reserve the entire current validation set for scoring. The project explicitly requires that separation.

## 8. King buckets per expert — this is the one I'm most excited about now

The queen investigation uncovered something much more valuable than its original objective.

**Fourteen of our 64 feature blocks collectively see less than 0.2% of perspectives.**

That's approximately 22% of the transformer blocks serving an exceptionally small proportion of positions.

The agent has designed the following replacement:

| Opposing non-pawn material | King buckets |
|---|---:|
| 0–4 | 16 |
| 5–6 | 15 |
| 7–9 | 13 |
| 10–15 | 11 |
| 16+ | 9 |
| **Total** | **64** |

The preliminary measurements are particularly encouraging.

- Identical transformer parameter count.
- 35% fewer accumulator refreshes at depth 16.
- Approximately 1.4–1.6% fewer instructions per node.
- More specialised representation in lower-material positions.

This is a substantial development of the original proposal.

**I'd put this ahead of the next recipe experiment.**

I have two reservations about how it's being tested.

### A. It changes two things simultaneously

The proposed layout changes both the material bands and the distribution of king buckets.

If it wins, that's fine. If it loses, we won't know whether one improvement masked a larger regression.

I would retain a fallback layout with the existing four material bands and redistributed king buckets.

### B. The validation gate may reject a genuine improvement

The proposed gate requires validation loss to improve by 0.000030.

But this candidate could potentially gain speed as well.

Suppose the new architecture has effectively unchanged evaluation quality and achieves a genuine 2% increase in in-game throughput. That could still be a useful improvement.

I'd establish a separate advancement rule for speed-changing architectures **before the result arrives**. A near-neutral loss result accompanied by a reproducible throughput gain should remain eligible for timed testing.

This is the inverse of the lesson we learned from threats.

## 9. The narrower-network study was slightly too definitive

The speed agent did useful work directly measuring the cost of different shapes.

| Architecture | AVX-512 cycles/node | AVX2 cycles/node |
|---|---:|---:|
| 4 × H1280 | −5.5% | −7.0% |
| 4 × H1024 | −13.9% | −15.9% |
| 6 × H1024 | −12.0% | −13.9% |

The argument against proceeding is that H1024 previously lost approximately 32 Elo at equal nodes, while the speed improvement is worth considerably less.

That's a reasonable argument against training another ordinary H1024.

But the original purpose of six experts was to determine whether specialisation could recover some of that 32 Elo. The speed experiment measured only one side of that equation.

There's also counter-evidence from the earlier direct timed H1536 versus H1024 match, which was approximately level.

I'd park this because of GPU opportunity cost, but I'd avoid calling it disproven.

More interestingly, the study found that the layers after the transformer account for **12–16% of cycles**. That makes a cheaper head worth measuring.

I'd consider a smaller head with improved material routing before sacrificing transformer width.

---

## 10. The bigger process problem

There's a recurring tension across both programmes.

We've become very disciplined about preventing expensive experiments from running without evidence. That's good. But we're occasionally asking a cheap diagnostic to answer a question it demonstrably cannot answer.

| Diagnostic | Limitation |
|---|---|
| Queen-routing linear proxy | Failed to recover known expert gains |
| Fixed-node games | Can misrank changes affecting inference cost |
| Validation loss | Has historically misranked playing strength |
| Reduced-reply counts | Recently ranked known losing reductions favourably |
| Measured architecture speed | Cannot establish the evaluation quality of an untrained shape |
| Single-seed training | Cannot reliably distinguish small improvements from seed variation |

The solution isn't to run everything through CI. That would undo the benefits of the process audit.

I'd introduce three distinct classifications for unsuccessful experiments:

- **Rejected** — a sufficiently sensitive controlled experiment produced convincing negative evidence.
- **Parked** — the evidence or expected upside doesn't justify the next expense.
- **Unresolved** — the experiment was confounded or its diagnostic failed calibration.

That would prevent the project from accumulating a misleading history of apparently exhausted ideas.

## 11. What I'd actually run next

In priority order:

| Priority | Experiment | Additional resource |
|---|---|---|
| 1 | King buckets per material band | ~2.2 GPU-hours |
| 2 | Extend delayed-decision analysis through 500k | CPU diagnostics |
| 3 | Learning-rate-matched hierarchical factorisation | ~2.5 GPU-hours |
| 4 | Threat pretraining followed by evaluation-only continuation | ~2.2 GPU-hours for the pair |
| 5 | Correct null-move verification | Search testing |
| 6 | Move ordering by node type | CPU diagnostics |
| 7 | Cheaper output head and material routing | Profile first |

I'd allow the existing pawn, learned-routing and head-selection investigations to finish before commissioning anything else in those areas.

---

**My honest conclusion is that the ideas programme has been more successful than the merge count suggests.**

We now know where the Clover scaling deterioration occurs. We have a substantially better estimate of the throughput deficit. We've discovered that a fifth of the expert blocks are barely used. We've demonstrated that the existing architecture can learn tactical relationships extremely well, while exposing a real capacity trade-off.

Those are useful discoveries.

The two things I'd push hardest on are **the new king-bucket allocation and a properly controlled hierarchical factorisation retry**. On search, I'd make sure we actually investigate the full range where the scaling experiment identified a weakness.

I've added a [short follow-up to plan.md](../../plan.md#follow-up-on-search-and-nets-22-dec-recommendations-for-review) for the coordinator covering the experimental issues and recommended changes. It's uncommitted. I haven't altered any engine code, running jobs or queue priorities. My assessment is based on the recorded results and branch implementations, without independently retraining the networks or replaying the matches.
