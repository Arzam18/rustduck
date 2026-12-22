# Search priority pilot, 14 December 2026

> **Note, 22 Dec 2026:** the pilot's pick was wrong: `lmr-root-close` then lost, -4.28 [-8.71, +0.16] over 6,336 games. Do not rank candidates on samples this small.

## Decision

Use the desktop result to break the queue's tie between two short tests.
Move `lmr-root-close` ahead of `lmr-root-pv`. Keep both candidates, their
original test modes and all ongoing work. The other two candidates remain
in the long lane. This pilot fell short of the roadmap's 2,000 games per
arm. No candidate has passed a strength gate on this evidence.

## Matched games

Each patch was applied separately to d660883, including the merged LMP
speedup. All binaries used locked release builds for x86-64-v3. Fastchess
played both colours on 64 distinct UHO_Lichess_4852_v1 positions per arm
with seed 141226, 200,000 reported nodes per move, one thread, 16 MB hash,
book off, no tablebases and the SPRT workflow's draw and resign settings.
Five arms ran concurrently with two games each. Every opening and its
colour reversal matched across arms. All 640 games ended normally or by
adjudication. The [raw paired scores](search-pilot-2026-12-14.csv) use
half-point units from the candidate's perspective (0 loss, 1 draw, 2 win).
The FEN column contains the SHA-256 of the PGN FEN tag value.

| Arm | Patch | W–D–L | Fastchess Elo ± 95% half-width | Pairs scoring 0, ½, 1, 1½, 2 |
|---|---|---|---:|---|
| close | lmr-root-close 8f64313 | 28–77–23 | +13.58 ±31.43 | 0,15,29,20,0 |
| pv | lmr-root-pv 8105a38 | 21–77–30 | −24.47 ±31.14 | 1,19,32,12,0 |
| nmp | nmp-allnode 5315845 | 33–65–30 | +8.14 ±31.51 | 1,13,32,18,0 |
| rep | fix-preroot-repetition c710451 | 32–62–34 | −5.43 ±34.57 | 1,19,25,19,0 |
| dummy | AspirationWindow 30 to 31 | 32–64–32 | 0.00 ±27.18 | 0,13,38,13,0 |

The dummy changes search slightly to measure sensitivity. It is not a
true identical-binary control. Across matched openings, close outscored
pv on 26, tied on 23 and lost on 15. The mean difference in game score
was +5.47 percentage points, with an approximate paired 95% interval
of −0.88 to +11.82 points (Student's t over 64 opening differences).
All five Elo intervals include zero. The close test also treats upper
bounds as scores. Its fixed-node result needs confirmation against the
clock before interpreting the mechanism.

## Correctness and work

All nine builds passed perft 8/8, 100 selftest positions with 3,048
make/undo checks and matched both HCE and NNUE hashes. Compared with
main's 3,717,062 nodes at depth 15, close used 4,311,051, pv 3,904,649,
nmp 4,047,469 and rep 3,764,854. Final moves agreed on all 13 positions.
The node counts describe work at this depth, not strength.

- The repetition fixture changed from draw to mate −2 on the second
  occurrence and stayed drawn on the third.
- `fix-stop-research` (7ce0d52) hit all 21 single-thread limits exactly.
- `aspiration-mate-window` (15e9a4e) completed mate in three at 10,361
  nodes instead of 14,225, under a 12,000-node cap that stopped main at
  depth six. The best move was unchanged.
- `node-count-once` (ef128b4) counted 3,048,198 nodes at depth 15.
  All 195 depth, score and first-move records agreed for this patch,
  the stop patch and the mate patch against main. The 18% count reduction
  is accounting only. Keep the old convention for the current series.

The stop, mate and accounting branches had separate fixture checks
instead of fixed-node games. The live deeper LMP test and SPSA continued
on GitHub. No new strength test or training run was dispatched.
