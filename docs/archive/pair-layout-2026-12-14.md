# Embedded NNUE pair layout, 14 December 2026

Candidate `1f13245` against `56ad70d` (same engine as the merged `5d8625b`).
Group pairs that tend to activate together so the sparse first layer can skip
more all-zero groups of four. On 4,096 held-out openings the mean number of
active groups fell from 102.1 to 58.7. The net file stays fixed. At load time
the engine applies the same permutation to both halves of each feature row,
biases and corresponding output and head weights. External files keep their
original order. Recheck speed when changing the H1536 net.

## Desktop measurements

Locked release builds with `RUSTFLAGS="-C target-cpu=x86-64-v3"`, pinned to
one logical CPU. [Raw paired NPS](pair-layout-2026-12-14.csv). Gains are
geometric means of layout/base. Bench timing excludes engine startup, so
these figures do not measure the extra work at load time.

| Runtime | Depth | Alternating pairs | NPS gain |
|---|---:|---:|---:|
| AVX-512 fresh processes | 13 | 48 | +1.53% |
| AVX-512 fresh processes | 15 | 16 | +2.78% |
| Forced AVX2 fresh processes | 13 | 20 | +2.08% |
| AVX-512 warm processes | 13 | 64 | +2.30% |

Fresh depth 13 showed an order effect (arithmetic mean −0.10% with base
first, +3.30% with layout first). Depth 15 swung the other way (+5.72% and −0.07%). Before the final warm run we required
at least 2% gain and a positive lower 95% bound. Restart both engines for
each of eight blocks, alternating launch order. Warm each with one untimed
bench, then time eight pairs, alternating order within the block and reversing
the initial timing order every two blocks. The t interval across eight block
means of log ratios was **+0.10% to +4.55%**. Two blocks were negative.
Evidence for a gain is stronger than evidence for its precise size.

At 150k nodes with 16 MiB hash and a new game per position, search traces
matched on 64 held-out openings, 31 Clover misses and 32 oracle endgames
on each SIMD path. Respective timing gains were 3.17%, 1.63%, 1.75% on
AVX-512 and 1.93%, 0.55%, 0.81% on AVX2. No Elo estimate.

Release tests passed on x86 (85) and Apple Silicon (83), perft 8/8,
selftest 300. Bench nodes 186266, depth 13 1504625, depth 15 3717062.
Over 192859 evaluations the hashes matched for HCE `248c85c4a1cc6558`
and NNUE `fc15eac40792e0d0`. [Branch CI passed](https://github.com/dukky/rustduck/actions/runs/49395725075).

## Regeneration

Use UHO_Lichess_4852_v1.epd with SHA-256
`7a7f6470615a69c6cf23d565417701d38732876f480af90d67b42abade35644a`.
Join the first four fields with single spaces, deduplicate, sort by
`hashlib.sha256(('nnz14 '+fen).encode()).digest()` and append ` 0 1`
to each. Write the first 8192 lines to order.fen and the next 4096 to
hold.fen. Only the first set guides the 400000 swap attempts.

```sh
RUSTDUCK_PERM_FENS=order.fen RUSTDUCK_PERM_TEST=hold.fen \
RUSTDUCK_PERM_ORDER=order.txt RUSTDUCK_PERM_OUT=regen.bin \
cargo test --locked --release head_permute -- --ignored --nocapture
```

Reproduced all 768 indices in `src/nnue_layout.rs` and identical offline
bytes. Input SHA-256 `6c19a060d4666a0f74ffae865cf73d94f3942c3732552412cff5f17b48910f80`,
output `4413e44f25426731686ec41fbc00ae8b3b72cd5339b5818ca908c09cf5235c53`.
The embedded layout test compares the in-memory network serialized back
to bytes against the independent offline transformation.
