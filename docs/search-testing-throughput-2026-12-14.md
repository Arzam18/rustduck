# Search testing throughput: a proposal for a discovery tier and larger effects

Date: 2026-12-14
Status: proposal for review. No queue, CI or policy changes have been applied.

## Summary

The STC/LTC rules fixed an important validity problem: short-game winners
were not reliably surviving at longer time controls. They did not fix
**throughput**. Every candidate still enters at the final gate: a single
24-wave `stcm`, about 20 hours on 18 runners, one test at a time. A 2–5
minute patch can therefore wait most of a day to be rejected by a margin too
small to interpret.

The missing pieces are:

1. a cheap **discovery tier** before STC/LTC (desktop, small number of games,
   multiple arms, reject-only);
2. an **effect-size gate**: only spend CI on candidates whose expected gain
   is large enough to measure cheaply;
3. **bigger expected effects** - mechanisms, net changes or coherent stacks,
   not individual +1–2 parameter tweaks;
4. accounting for all concurrent runner use, including SPSA, so the queue
   does not starve itself.

The existing acceptance rules should stay. This is about what happens before
them, not a relaxation of the final evidence standard.

## Why the current shape feels slow

- `stcm` allows 24 waves, 18 shards and a `[0, 3]` Elo SPRT. It is designed to
  resolve very small effects; that is why it is expensive.
- `lmp-deeper` started on 13 Dec at 21:30 UTC and was still running wave 24
  the next afternoon. That is roughly a full day for one mechanism.
- SPSA uses 12 shards while a `stcm` uses 18. The repository has 20 runners
  (`scripts/queue.py`), so the two cannot run at full width together. GitHub
  queues the excess shards; every stage takes longer.
- The queue is head-of-line: one long test blocks all pending tests. Four
  candidates waiting behind one 20-hour test is days of wall clock.
- A small negative result at the end of that wait is not a precise verdict.
  An interval like −3 to +2 says "we cannot distinguish this from zero, and
  it is not a +5 change". That is enough to kill it, but it should not have
  cost a day.

This is not a complaint about the search candidates or the agents building
them. It is a mismatch: agent time to propose a change is minutes; the
current path to a verdict is hours to days, and it is serial.

## The statistical point

Sample size scales approximately as **1 / effect²** at fixed confidence.

- A +2 Elo effect needs roughly 25 times as many games as a +10 Elo effect.
- A +10 change can be screened with a few thousand games; a +2 change needs
  tens of thousands to resolve.
- Therefore the most expensive thing we can do is test many small effects
  individually at high confidence.
- A tiny-margin rejection is evidence that the effect is not large, not
  proof that it is harmful. Kill it, but do it cheaply.

STC/LTC remains the right **acceptance** standard. It is not a good
**exploration** standard by itself.

## Proposal

### 1. Two-stage funnel

**Discovery (desktop, reject-only).**

- 1,000–2,000 games per arm at 10+0.1, or the existing 200k-node fixed-node
  screen when a time-to-depth check is the question.
- 3–5 candidate arms plus a dummy control; paired openings; same hash and
  thread settings; 2–3 near-strength opponents rather than the 11-anchor
  ladder set.
- A few hours at most for the whole screen. Most candidates should die here.
- A screen result is **not** an Elo claim. It is a triage decision.

**Confirmation (CI).**

- The current `stcm` → LTC → ladder path, unchanged, for screen survivors.
- Screen promotion should require an effect that is worth the CI time:
  roughly +5 or better on the screen, or a pre-registered mechanism reason
  to expect +5 or more.
- Keep both hashes, both bench counts and the current LTC verification.

### 2. Effect-size gate before building

Before a candidate enters any queue, state the expected effect and the
cheapest test that could reject it.

- Expected **+5 or more**: screen it; if it survives, queue STC/LTC.
- Expected **under +3**: do not test alone. Put it in an SPSA group, a
  coherent stack, or leave it.
- **Bench-identical speedups** merge on hashes and bench counts; no games.
- **Neutral cleanups** use a non-inferiority question, not a superiority
  test.

This is a pre-registration rule, not a promise that the estimate is right.
It stops the "build in five minutes, wait a day for a tiny margin" loop.

### 3. Multi-arm screens, with a control

One desktop session should test several candidates at once against the same
openings and champion, including a dummy arm. Report per-arm intervals and
the paired differences; do not promote on a single arm's noisy point estimate.

The number of arms is limited by desktop capacity and by multiple-comparison
risk. Use screens to reject and rank, not to declare a winner. A screen
winner still needs the normal CI gate.

### 4. SPSA for parameter families, stacks for coherent changes

- SPSA is the right tool for many small parameters: one candidate from the
  tuned family, then the normal STC/LTC path. Do not test 32 coordinates
  individually.
- A coherent stack of three to five related changes can be tested as one
  candidate, provided the components are expected to be non-negative and
  the stack has a single stated mechanism. Bisect only if the stack loses.
- Do not bundle unrelated changes and call the result attributable to one
  mechanism.

### 5. Account for all concurrent runner use

The 20-runner budget has to be split deliberately:

- a 24-wave `stcm` uses 18 shards plus the queue job;
- SPSA uses 12 shards;
- running both asks for more runners than exist and queues the excess.

The queue validator checks each mode against the foreground budget, but does
not include a concurrent SPSA. A future test-mode or scheduler change should
enforce a **total** cap, for example SPSA 12 + a smaller screen/test 6–8, or
run SPSA while the queue is idle. Changing this mid-run is not proposed.

### 6. Keep CI for confirmation and ladders

- Desktop/local machines do discovery and replay analysis.
- CI does STC confirmation, LTC, peer matches and ladders.
- Any analysis that can use stored games, traces or logs should not consume
  runner time.
- The 14 Dec five-arm desktop screen is the right pattern. Make it routine,
  not an exception.

### 7. Agent role

Agent time is now cheap relative to game time. Use it to:

- generate several variants of a mechanism at once, not one branch per idea;
- analyse root traces, quiet-scoring counts, qsearch events and stored games;
- write the pre-registered expected effect and kill rule before building;
- rank candidates for a multi-arm screen.

Do not use a fast agent to feed a slow serial queue one candidate at a time.

## What not to change

- Do not weaken the STC/LTC acceptance standard.
- Do not treat a fixed-node or desktop screen as proof of strength.
- Do not merge on a single noisy arm.
- Do not test tiny effects alone at high confidence.
- Do not let SPSA and an 18-shard SPRT run at full width without accounting
  for the runner cap.
- Do not spend CI time on bench-identical speedups or on analyses that can
  be replayed offline.

## Open questions for the owner

1. Add a `screen` mode to `scripts/queue-settings.json` (for example: 10+0.1,
   fewer shards, `max_waves` 4–6, `[0, 5]` or `[0, 8]`), or keep screening
   entirely on the desktop?
2. Should the queue prefer several small parallel screens over one 18-shard
   test when SPSA is running?
3. What is the minimum screen effect for promotion - +5, +8, or a
   mechanism-specific threshold?
4. How should SPSA be scheduled relative to the search queue? SPSA first,
   interleaved, or desktop-only?
5. Are 20 runners the account cap, or can more be added? The answer changes
   whether this is scheduling or capacity.
6. Which big-effect mechanisms get the next research slot? Current
   candidates include root allocation/root LMR, LMP depth, aspiration
   windows, qsearch structure, a new net generation and a threat-input
   architecture.

## Suggested first trial

Before changing queue policy:

1. Take the next candidate that would otherwise be queued.
2. Give it a 1,000–2,000-game desktop screen, with a dummy arm, at 10+0.1.
3. Record the screen result, time and runner-hours saved.
4. Send only a clear screen winner to the existing CI gate.
5. Compare the decision and cost with the last five `stcm` candidates.

If the screen reliably rejects the candidates that CI would reject, expand it.
If it produces false positives, keep it as a rejection-only filter and do not
promote on it.

## Metrics to watch

- candidates screened per desktop-day;
- screen-to-CI promotion rate;
- runner-hours per accepted change;
- time from patch to first verdict and to final verdict;
- CI queue depth and idle runner time;
- accepted changes that later fail LTC or the ladder.

The target is not "more tests". It is more **useful decisions per runner-hour**
and fewer days spent resolving effects too small to matter.
