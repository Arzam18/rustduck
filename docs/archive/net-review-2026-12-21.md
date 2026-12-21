# Rustduck NNUE review for the coordinator, 21 December 2026

I think the MoE success tells us something quite important about where to take Rustduck's net next.

**I'd make conditional specialisation the main architectural research direction, and training-only improvements the second.** I'd keep the current recipe experiments running alongside them.

The thing I particularly like about the MoE result is that it gives us a way to increase the intelligence of the evaluation without proportionally increasing the amount of computation performed during search.

That's especially valuable given our speed deficit against Clover.

## 1. What we've actually learned

Looking through the experiments, there's an interesting pattern.

| Experiment | Result | My interpretation |
|---|---|---|
| H1024 → H1536 | +32 Elo at equal nodes | More representational capacity pays |
| kb16 → kb32 | Approximately flat at 1/30 | Extra capacity needs meaningful specialisation |
| Material experts | +11.8 STC | Conditional capacity works |
| Experts continuation | +12.1 net gate | The architecture benefited from further training |
| Second continuation | −4.0 STC | Diminishing returns from repeating the recipe |
| Threat inputs | +7.3 pooled fixed nodes, approximately flat timed | Useful information, expensive delivery |
| Low-rank piece interactions | No convincing improvement on frozen net | Existing architecture already captures some of this |

I wouldn't write off threats altogether. The small-scale experiment actually predicted the direction of the full-scale fixed-node result reasonably well. The problem was translating that into timed strength.

The more interesting question is whether we can teach the network to understand threats **without calculating them explicitly during a game**.

## 2. My top five bets

These are my subjective estimates of the potential upside of successful implementations. They're research estimates, not measured predictions.

| Priority | Experiment | Potential upside | Inference cost |
|---|---|---:|---|
| 1 | Smarter expert routing | 5–20 Elo | Very low |
| 2 | Training-only auxiliary tasks | 5–20 Elo | Zero |
| 3 | Hierarchical expert factorisation | 3–15 Elo | Zero after folding |
| 4 | Pawn-structure inputs | 3–12 Elo | Low if incremental |
| 5 | Material-specialised output heads | 3–15 Elo | Very low |

I'd be particularly excited about the first three.

## 3. MoE v2 — make the experts smarter

This is where I'd go first.

The current architecture is actually relatively crude in how it chooses an expert.

Each perspective uses the opponent's non-pawn material:

- Knight or bishop = 3
- Rook = 5
- Queen = 9

With boundaries at 7, 16 and 28.

That worked remarkably well for a first attempt. But consider these positions.

| Opposing material | Value | Current expert |
|---|---:|---|
| Queen | 9 | 1 |
| Three minor pieces | 9 | 1 |
| Two rooks | 10 | 1 |
| Queen and rook | 14 | 1 |
| Two rooks and a bishop | 13 | 1 |

The demands on king safety, pawn structure, piece placement and tactical vulnerability are very different in these positions.

Yet we're asking the same specialist to deal with them.

### Experiment A — queen-aware experts

Keep exactly the existing parameter budget of 64 feature blocks. Change the routing to incorporate queen presence as well as remaining material.

For example, investigate allocating the four experts to:

- Low-material endings.
- Queenless middlegames and heavier endings.
- Reduced-material positions with queens.
- Heavy-material positions with queens.

Determine the actual boundaries from Rustduck's training distribution.

This is my favourite immediate experiment because it has a clean comparison against the existing architecture, requires no increase in network size, and should have minimal additional inference cost.

### Experiment B — learn the routing offline

This is the more ambitious version.

Instead of us deciding which material configurations belong together, let the training data tell us.

Represent each material configuration by a small signature containing information such as:

- Opposing queen presence.
- Number of rooks.
- Minor-piece composition.
- Remaining pawns.
- Own material.
- Material imbalance.

Then investigate which configurations benefit from similar evaluation parameters. Use their training gradients or measured cross-specialist performance to construct a small routing table offline.

Ship that table with the network.

The engine would still select one expert per perspective. There would be no neural routing network to evaluate during search.

I'd constrain the routing to avoid excessive accumulator refreshes and starvation of uncommon experts.

**This is the architectural punt I'd most like to take.**

### Experiment C — allocate king buckets differently by expert

There's another opportunity hiding in the current implementation.

We use the same 16 king buckets for all four material bands.

In the opening, the king is overwhelmingly likely to occupy the back two ranks. In an ending, the king can be anywhere and centralisation becomes important.

Why should those experts have identical spatial resolution?

I'd measure the occupancy and error distribution of all 64 existing blocks. Then try reallocating capacity between them while preserving the total parameter count.

For example, an endgame expert could have finer central king resolution while a heavy-material expert concentrates capacity around castled king positions.

This is precisely the kind of change that could make a 76 MB network more useful without making it larger.

## 4. Teach the net threats during training, then remove them

This is probably my favourite more speculative idea.

The threat experiment has given us evidence that explicitly providing tactical relationships helps evaluation. We've also established that calculating those relationships repeatedly during search has a meaningful cost.

What if we use threats as **training targets**?

During training, add temporary auxiliary heads.

```text
                    Position
                       │
              Feature transformer
                       │
              Shared representation
                       │
         ┌─────────────┼─────────────┐
         │             │             │
     Evaluation    Threat mask   Pawn structure
         │             │             │
      WDL loss     Auxiliary     Auxiliary
                      loss          loss
```

At export:

```text
                    Position
                       │
              Feature transformer
                       │
                   Evaluation
```

The extra heads disappear completely.

Potential auxiliary tasks include predicting:

- Which pieces are attacked.
- Which pieces are attacked by lower-value pieces.
- Which pieces are undefended.
- Passed pawns.
- King exposure.
- Whether a position contains an immediate tactical opportunity.

The hypothesis is that encouraging the transformer to encode these relationships makes the ordinary evaluation stronger.

There is no guarantee it works. Some tactical relationships may be too difficult for the existing representation to recover accurately, and auxiliary objectives can compete with the main evaluation objective.

But the upside is attractive.

- No larger shipped network.
- No additional evaluation instructions.
- No requirement for deeper search labels.
- Existing positions can supply the targets.
- The threat-feature work should provide reusable label-generation code.

I'd start with one auxiliary task, the existing en-prise mask, and one matched control.

I'd also consider a separate experiment distilling the existing threat-enabled network into an ordinary H1536 network of identical width. The previous unsuccessful H1536-to-H512 distillation involved a substantial capacity reduction, which complicates what we learned from it.

## 5. Give the experts a better way to share knowledge

This is a less glamorous idea that I think deserves serious attention.

Rustduck already has a training-time factoriser. The trainer learns shared feature weights alongside bucket-specific weights and folds them together for deployment.

With the new experts architecture, we could introduce an additional level of sharing.

Conceptually:

```text
Effective feature weight =
    globally shared knowledge
  + king-location knowledge
  + material-expert knowledge
  + specialist residual
```

For example, knowledge about a knight on an outpost might be useful across nearly all material bands. Knowledge about pawn cover around a particular king location might transfer across several bands. Knowledge about a queen attacking that king would be more specialised.

The existing 64 blocks could learn those relationships independently, but that spends training samples rediscovering common information.

A hierarchical factoriser could make transferring that knowledge easier.

Crucially, all four components could be added together when exporting the net. The deployed architecture would remain unchanged, subject to the existing quantisation constraints.

This could also make future experiments with six or eight material experts more viable.

I'd test this before substantially increasing the expert count.

## 6. I would still try pawn structure

This is already in the backlog, and I think it's a good idea.

Threat features have a particularly unfortunate characteristic for NNUE. Moving one piece can change a large number of attacks across the board.

Pawn structure is comparatively stable.

I'd investigate features such as:

- Passed pawns.
- Connected passers.
- Isolated pawns.
- Doubled pawns.
- Pawn chains.
- Open and semi-open files.

A pawn-only representation could be cached or updated when pawn structure changes, including captures and promotions.

I'd initially put it into a small input block feeding the head, with an explicit performance test before committing GPU time.

I would also compare it with the training-only pawn prediction approach above. That would answer whether Rustduck benefits more from explicitly supplying the information or learning to represent it internally.

## 7. Reconsider how the output heads are selected

Rustduck currently has this architecture:

```text
16 king buckets × 4 material experts
                   │
               H1536 × 2
                   │
              Pairwise head
                   │
        8 buckets by total piece count
```

The input specialisation has become considerably more sophisticated. The output specialisation still depends on total piece count.

That feels like an opportunity.

A position with queens and relatively few pawns can require a very different evaluation from a queenless position with the same number of pieces.

I'd test alternative selection of the existing eight heads using material composition, possibly including the two active expert bands.

Exactly one head still runs.

This is a relatively inexpensive architectural experiment, although it risks duplicating information the new experts already provide. I'd keep it separate from the expert-routing experiment so we can attribute any gain.

## 8. What about simply making the net bigger?

I'd resist H2048 for now.

We have a relatively expensive H1536 evaluation, and the current expert architecture already has a sizeable memory footprint.

There is, however, a bigger architectural experiment I would eventually run.

**More specialists with a narrower active transformer.**

| Architecture | Approximate packed FT size | Active width |
|---|---:|---:|
| Current 4 × H1536 | 75.5 MB | 1536 |
| 6 × H1024 | 75.5 MB | 1024 |
| 6 × H1280 | 94.4 MB | 1280 |
| 8 × H1024 | 100.7 MB | 1024 |

These figures assume the existing 16 king buckets and 8-bit transformer storage.

Can conditional specialisation recover enough of the lost width to produce a stronger engine at equal time?

The existing width results give good reason to be cautious. H1024 previously surrendered around 32 Elo at equal nodes. But a narrower, better-specialised network could give us a particularly valuable combination of evaluation quality and throughput.

I'd explore this after learning more about routing.

## 9. How I'd use the GPU

The current 1/10 calibration work is worthwhile. It correctly ranked the lambda and WDL-skip experiments, which is real progress in making the research process cheaper.

I'd finish `len15` and `sub102`. They answer important questions about training duration and unique data.

Then I'd run a deliberate architecture programme.

| Round | Experiment | Scale |
|---|---|---|
| 1 | Current experts control | 1/30 |
| 1 | Queen-aware routing | 1/30 |
| 1 | Hierarchical factorisation | 1/30 |
| 1 | Threat auxiliary head | 1/30 |
| 2 | Repeat promising candidates with second seed | 1/30 |
| 3 | Best candidate against matched control | 1/10 |
| 4 | Production training and quantisation | Full |
| 5 | Timed acceptance | CI |

The 1/30 tier has demonstrated some usefulness for architectural screening. I'd be more cautious about using it to eliminate training-objective changes, particularly auxiliary losses and factorisation. Those need confirmation at 1/10 if the evidence is ambiguous.

At the previously measured training rates, this is roughly a few hours of initial GPU screening, followed by a more expensive confirmation stage. I'd measure actual throughput for each new trainer before committing to the production run.

For every architecture with additional inference work, I'd require an early in-game NPS measurement and a timed screen.

## 10. How I would divide the net research effort

| Direction | Share |
|---|---:|
| Expert architecture and routing | 35% |
| Training recipe and optimisation | 25% |
| Training-only auxiliary objectives and factorisation | 25% |
| Data quality and generation | 15% |

I'd revisit that allocation immediately if the unique-data experiment shows a substantial gain.

I wouldn't spend the next fortnight exclusively training longer versions of the existing net. The first continuation worked extremely well, but the second already demonstrated that this isn't an indefinitely repeatable source of Elo.

---

## My recommendation

If you gave me control of the net research programme tomorrow, I'd commission three independent pieces of work:

1. **MoE v2.** Design and test better expert routing, starting with queen presence and material composition.
2. **Training-only tactical supervision.** Try to capture the threat gain with zero additional inference cost.
3. **Hierarchical factorisation.** Improve information sharing between the existing 64 specialist blocks.

All three preserve the possibility of shipping essentially the same evaluation workload that Rustduck has today.

The MoE result is especially exciting because we've only tested a handful of very simple ways of partitioning chess positions. There's a substantial design space left there, and we've already demonstrated that the choice of partition matters.

**I think the next major net breakthrough is more likely to come from changing what each part of the network learns than from giving the existing network another 20 billion training samples.**

That's where I'd place my bets.
