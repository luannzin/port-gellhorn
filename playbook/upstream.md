# Upstream and other ports: port or not

Read on 2026-12-05 (evening) from ReVIctory (ReTerryDavis/ReVIctory), VIctory-xmem, victory-low-end, vesper,
larp, WelcomeToVice, the PortWatch list and ReVIctory forks pushed in the last three days. Every upstream commit
named here is not in up5 (18fcf43), checked with `git merge-base --is-ancestor`. Already taken or settled: #128,
#135, `MIP_DROP` (17d8931), #143.

Rules for this file's sources (README.md, rule 4): source text only, cloned and read. Nothing of theirs is run,
built or installed without the owner's yes; ports are hand ports into up5, built by us.

## Landscape

PortWatch, updated 2026-12-05 22:21Z, on its RTX 4070-class reference card: larp 27.8 fps (11 GB of card memory,
1.42 crashes an hour), ReVictory-RDNA3 21.1, xmem 20.9, darner 19.6, ReVIctory 18.8, vesper 12.8. Quiet since
12-03: victory-low-end, WelcomeToVice, vesper. The RDNA3 fork merged part of 627da77, a Wave32-relax fix and d16
integer table views, and measured LICM and `GPU_RO_SKIP` as no gain on an RX 7900 XTX.

## Port, in this order

| Rank | What | Why | Cost | Backlog |
|---|---|---|---|---|
| 1 | ReVIctory 627da77, the indirect-argument budget part only (`VICTORY_INDIRECT_BUDGET`, `CHECK_BUDGET`) | our lab puts the waits of the indirect limit at 0.75 to 1.4 ms (RESEARCH.md:1327); keeps the clamp dispatch, so arguments stay right | about 150 of the commit's 2,133 lines; `host.rs` beside our 302d61a | B4 |
| 2 | Stability: #175 parts 2 and 3, 35c87fc (#96), 8b49bb2 (#52) | up5 lacks the aside list's flight wait (`host.rs:333-407`, the id 553 device removal) and the EnhancedBarriersSupported check (`host/rec.rs:263`); 0xc000001d about 2 in 50 world loads | under 100 lines; #175 part 1 does not apply (no `relaxed_format_casting` in up5) | B20 |
| 3 | Shader passes: 985f2af, 91ba689, #161, #168 | `NATIVE_FP16` gave 0.15 ms; the chain fix should add; pure reads default on | medium: upstream split `lower.rs` (bdab6f0), ours is one file; one version bump for all four | B14 |
| 4 | larp #247 (`LARP_LOOP_EXIT`, `LARP_JOIN_EDGES`) | the same return-from-inside-a-loop pattern is in up5 (`lower.rs:12192-12205`); 256 to 144 registers on an RX 7900 XT (author) | about 316 lines by hand; version bump | B15 |
| 5 | #177 split barriers | 50.3 to 57.2 fps on an RX 9070 XT (author); up5 splits some barriers already (`list.rs`) | +727/-72 in 5 files; after rank 1 | B22 |
| 6 | #179 batch ping-pong, `VICTORY_BATCH_PFP` | about -0.1 ms of clamp span (author) | small; `shadow.rs` and `host.rs` hold four of our commits; after rank 1 | B27 |

## Measure first, port only on a lab result

| What | Test before porting | Backlog |
|---|---|---|
| xmem #611 geometry on the card (40.8 to 34.4 ms, +744 to 840 MB, RX 9070 XT 16 GB, Linux) | geometry heaps on the card in the lab; port only if over 1 ms for under 500 MB; it relies on xmem-only parts | B13 |
| larp `card_constants()` (the constants block copied on the card per list) | bytes of the 174 MB block bound per frame in the cell5 capture | B11 |
| #113 more quality knobs (`detail.rs` about 565 lines; the rest of +7,539 is merge noise) | after B18 shows levels matter now | B18 |
| #180 LDS range coalescing (-0.03 to -0.06 ms a shader), #181 integer gather4 and folds (-20 % on some compute) | lab after rank 3 | B14 |
| `VICTORY_HEAP_TEXTURES_PIECE_MS=4` (aadf2cc), `VICTORY_PIPELINE_WAIT_MS=5` (286b574) | already in up5 as switches: one A/B run | B21 |
| `VICTORY_CARD_ACCOUNTING`, `VICTORY_LEVELS_ON_DEMAND` | already in up5: accounting run, then turns | B5 |

## Later, or only if a measurement asks for it

| What | Note |
|---|---|
| 6261a70 (#77) page budgets by card size | RT is off here, smaller gain |
| debafeb (#68) 256 KiB texture level floor, `VICTORY_LEVELS_ALL` | could free room; after B5 |
| #148 `VICTORY_SMALL_CARD` (8 GB policy, 1 GiB windows) | conflicts with our window room; none measured |
| #157 skip unchanged 256-byte blocks | MiniVI 383, same idea, set aside in RESEARCH.md (2.7 to 3.1 MB a frame here) |
| #123, #160 `TEX_PARK`, `SEGMENT_TIGHT` | opt-in, none measured |
| 8aa7eb7 (#95) and RDNA3 fork #78, Wave64 under `VICTORY_WAVE32_RELAX` | `WAVE32_RELAX` untested here |
| #162 to #165, #121, #125 LICM, barrier dedup, mask recipes | LICM no gain on a 7900 XTX |
| #124 wave fold | +5,412 lines, opt-in |
| xmem #626, #596, #552; larp and xmem submit-thread work (#172, #174, #156, #173, xmem #505 to #513, #355, #382); b7eb289, 676f08c recompiled binders | the card is the limit in the cell; for the cutscene and the open world (B37) |
| xmem #467 page-directory lookups | pairs with #168 |

## Beyond the frame

| Area | What | Note |
|---|---|---|
| Crash | 03d164e (#43) a stretch below 4 GiB for the 32-bit graphics heap; xmem #645 and larp #277 stride tables kept alive until list reset; 8bff52b `live.rs` slice | check whether our `live.rs` has the same mismatch |
| Hang | #153 range allocator lock gap (opt-in); e5653a4 the title's hang watchdog; larp #103 after the binoculars scene; larp #211 audio stall with no audio device | open world, later |
| Picture | 2d0ed64 (#41) black vehicle bodywork; b84ce67 (#49) UI by root size below 4K; 001123e (#84) water flow map; 4828a79 (#66) partly mapped textures; 627da77 `mapped_idle_evictable`; #186 water mosaic; #178 tree blink; larp #271 decal lanes | when the street shows them |
| Sound | #183, #126; xmem #457, #629 | larp #1 skipped: up5 has its own `DSP_ASYNC` |
| Saves | larp #275 keeps the last complete save when a newer one is unreadable; #146 PS5 save import | #146 is a tool of theirs: not run here |
| Stutter | xmem #637 `VICTORY_PIPELINE_KICK`; larp #185 | open world |

## Do not take

| What | Why |
|---|---|
| #93 swizzle, #131, #116 | reverted upstream by ca49e25 (5,472 lines of texture pattern code removed) |
| aee625d | undone with the revert 8746753 that follows it |
| a6b5a99 | reverts something we never had |
| #48 / 61845ab | BAR windows need GPU upload heaps: Windows 11 only |
| #143, xmem #563 | the same idea, measured worse here (RESEARCH.md:1965, 1971-1973) |
| #87 frame generation async, Anti-Lag 2, #140, #169 | frame generation is off |
| cc22fb9, #133, #134 (AVX-512) | Broadwell has none |
| Hardware RT PRs | RT is off |
| `GPU_RO_SKIP` (#155) | no gain on an RX 7900 XTX (RDNA3 fork) |
| staticman256's `play` branch (killflash v3, Anti-Lag 2, frame generation async, `VICTORY_TABLE_WRITES`) | frame generation items are off; `TABLE_WRITES` only on a measured need |
