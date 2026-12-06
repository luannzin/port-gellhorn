# Upstream and other ports: port or not

Read on 2026-12-05 (evening) from ReVIctory (ReTerryDavis/ReVIctory), VIctory-xmem, victory-low-end, vesper,
larp, WelcomeToVice, the PortWatch list and ReVIctory forks pushed in the last three days. Every upstream commit
named here is not in up5 (18fcf43), checked with `git merge-base --is-ancestor`. Already taken or settled: #128,
#135, `MIP_DROP` (17d8931), #143.

Rules for this file's sources (README.md, rule 4): source text only, cloned and read. Nothing of theirs is run,
built or installed without the owner's yes; ports are hand ports into up5, built by us.

## Landscape

PortWatch (4lwayz/portwatch-vi, `data/community.json` at fb136f4, 2026-12-06 00:02Z), scores on its RTX
4070-class reference: larp (CNF) 89.3 points, 28.0 fps (10 GB of card memory, 1.28 crashes an hour, 6 of 113
reports with evidence, a burst flag), ReVictory-RDNA3 78.5 / 20.8 (12 GB, burst flag), xmem 78.0 / 20.8,
ReVIctory 75.5 / 18.8, Darner 75.2 / 19.7, longroad 71.9 / 16.5. None of the top 12 fits 8 GB. Port Gellhorn is
tracked as new, not scored. Quiet since 12-03: victory-low-end, WelcomeToVice, vesper.

The two leaders were read in full on 2026-12-05 against this playbook. The RDNA3 fork (VGLALALA/ReVictory-RDNA3)
merged a131f17, 8b49bb2, 35c87fc, 0a29302, a Wave32-relax guard for AMD (0b6bf0e) and d16 integer table views;
it measured LICM and `GPU_RO_SKIP` as no gain on an RX 7900 XTX and turned `CARD_AWAKE` off as upstream did
(8c85adc). Its headline table compares whole builds that change several things at once, so no gain per switch
survives it. larp (gamingwithhomie/larp) merged #247 and lowers the title's stream budget with its categories
(B47). What we took from each is in backlog.md (B2, B11, B20, B47, B49 to B51).

## Port, in this order

| Rank | What | Why | Cost | Backlog |
|---|---|---|---|---|
| 1 | larp's stream budget with its categories (`pager.rs:189-227`), our own port | room is the lever; the pool alone froze the cast at 2,048 MB | about 40 lines beside `stream_limits.rs` | B47 |
| 2 | ReVIctory 627da77, the indirect-argument budget part only (`VICTORY_INDIRECT_BUDGET`, `CHECK_BUDGET`) | our lab puts the waits of the indirect limit at 0.75 to 1.4 ms (RESEARCH.md:1327); keeps the clamp dispatch, so arguments stay right | about 150 of the commit's 2,133 lines; `host.rs` beside our 302d61a | B4 |
| 3 | Stability: #175 parts 2 and 3, 35c87fc (#96), 8b49bb2 (#52), a131f17 (RDNA3 #71: windows written by shaders kept while mapped; the eviction runs in the cell) | up5 lacks the aside list's flight wait (`host.rs:333-407`, the id 553 device removal) and the EnhancedBarriersSupported check (`host/rec.rs:263`); 0xc000001d about 2 in 50 world loads | under 100 lines; #175 part 1 does not apply (no `relaxed_format_casting` in up5) | B20 |
| 4 | Shader passes: 985f2af, 91ba689, #161, #168 | `NATIVE_FP16` gave 0.15 ms; the chain fix should add; pure reads default on | medium: upstream split `lower.rs` (bdab6f0), ours is one file; one version bump for all four | B14 |
| 5 | larp #247 (`LARP_LOOP_EXIT`, `LARP_JOIN_EDGES`) | the same return-from-inside-a-loop pattern is in up5 (`lower.rs:12192-12205`); 256 to 144 registers on an RX 7900 XT (author) | about 316 lines by hand; version bump | B15 |
| 6 | #177 split barriers | 50.3 to 57.2 fps on an RX 9070 XT (author); up5 splits some barriers already (`list.rs`) | +727/-72 in 5 files; after rank 1 | B22 |
| 7 | #179 batch ping-pong, `VICTORY_BATCH_PFP` | about -0.1 ms of clamp span (author) | small; `shadow.rs` and `host.rs` hold four of our commits; after rank 1 | B27 |

## Measure first, port only on a lab result

| What | Test before porting | Backlog |
|---|---|---|
| xmem #611 geometry on the card (40.8 to 34.4 ms, +744 to 840 MB, RX 9070 XT 16 GB, Linux) | geometry heaps on the card in the lab; port only if over 1 ms for under 500 MB; it relies on xmem-only parts | B13 |
| larp heapfeed (the 174 MB heap fed at 17 title write events; `heapfeed.rs`, `heap_events.rs`) | bytes of the block written per frame in the cell5 capture | B11 |
| larp #393, #388 (heap and window policy for 8 GiB and under, -197 MB on a 5070M, another allocator) | after B5 shows where the room goes | B5, B10 |
| #113 more quality knobs (`detail.rs` about 565 lines; the rest of +7,539 is merge noise) | after B18 shows levels matter now | B18 |
| #180 LDS range coalescing (-0.03 to -0.06 ms a shader), #181 integer gather4 and folds (-20 % on some compute) | lab after rank 3 | B14 |
| `VICTORY_HEAP_TEXTURES_PIECE_MS=4` (aadf2cc), `VICTORY_PIPELINE_WAIT_MS=5` (286b574) | already in up5 as switches: one A/B run | B21 |
| `VICTORY_CARD_ACCOUNTING`, `VICTORY_LEVELS_ON_DEMAND` | already in up5: accounting run, then turns | B5 |

## Later, or only if a measurement asks for it

| What | Note |
|---|---|
| debafeb (#68) 256 KiB texture level floor, `VICTORY_LEVELS_ALL` | could free room; after B5 |
| #148 `VICTORY_SMALL_CARD` (8 GB policy, 1 GiB windows) | conflicts with our window room; none measured |
| #157 skip unchanged 256-byte blocks | MiniVI 383, same idea, set aside in RESEARCH.md (2.7 to 3.1 MB a frame here) |
| #123, #160 `TEX_PARK`, `SEGMENT_TIGHT` | opt-in, none measured |
| RDNA3 0b6bf0e guard and #78 (fc761e7), with 8aa7eb7 (#95) | up5 takes the split-LDS path on AMD once relaxed (`lower.rs:2282`): B49 |
| #162 to #165, #121, #125 LICM, barrier dedup, mask recipes | LICM no gain on a 7900 XTX |
| #124 wave fold | +5,412 lines, opt-in |
| xmem #626, #596, #552; larp and xmem submit-thread work (#172, #174, #156, #173, xmem #505 to #513, #355, #382); b7eb289, 676f08c recompiled binders | the card is the limit in the cell; for the cutscene and the open world (B37) |
| xmem #467 page-directory lookups | pairs with #168 |

## Beyond the frame

| Area | What | Note |
|---|---|---|
| Crash | 03d164e (#43) a stretch below 4 GiB for the 32-bit graphics heap; xmem #645 and larp #277 stride tables kept alive until list reset; 8bff52b `live.rs` slice | check whether our `live.rs` has the same mismatch |
| Hang | #153 range allocator lock gap (opt-in); e5653a4 the title's hang watchdog; larp #103 after the binoculars scene (a user's crash in that mission, issue #3: B52); larp #211 audio stall with no audio device | B52 first, the rest in the open world |
| Picture | 2d0ed64 (#41) black vehicle bodywork; b84ce67 (#49) UI by root size below 4K; 001123e (#84) water flow map; 4828a79 (#66) partly mapped textures; #186 water mosaic; #178 tree blink; larp #271 decal lanes; RDNA3 #80 / upstream 42a334d LDS bounds (on by default upstream; translator bump); RDNA3 #65 d16 integer table views (unseen on AMD, author) | when the street shows them |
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
| 6261a70 (#77) page budgets by card size | frees nothing here: title memory by address holds 5 pages (0 MB), log 235503 |
| The RDNA3 fork's `VICTORY_BENCH` flow (`scripts/bench.ps1`) | scripted input; the owner drives (README.md, rule 1) |
| staticman256's `play` branch (killflash v3, Anti-Lag 2, frame generation async, `VICTORY_TABLE_WRITES`) | frame generation items are off; `TABLE_WRITES` only on a measured need |
