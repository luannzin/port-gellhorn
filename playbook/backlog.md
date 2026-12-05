# Backlog

One ranked list, merged from six helpers' reports of 2026-12-05 and RESEARCH.md, duplicates joined, each
decision-driving claim checked (learned.md, "Claims checked"). Rank weighs the expected gain on the frame per
hour of work, with picture and stability risk counted against it. Work from the top; a row that waits for the
owner does not hold up the rows under it.

**Basis**: M measured (where), R read in code (file:line), G guessed. **Tests**: lab (one-frame replay), A/B
(live swap in one run), turns (boots by turns, sorted by fast and slow state), boot (one no-input run), read (code
or logs only). Paths are up5's (`C:\vt-pr\up5\crates\...`) unless named. **Owner** marks the rows that need
the owner's yes or eye (owner-decisions.md).

IDs are names, not ranks: the order of the table is the rank. A new row takes the next free number and goes
where it ranks.

When a row is done: one line in RESEARCH.md with run numbers, the row's status updated here, both pushed.

## Ranked

| ID | Idea | Counter | Basis | Cheapest test | Cost | Status |
|---|---|---|---|---|---|---|
| B1 | **Slow-state probe.** `VICTORY_CARD_PROBE=1` with `VICTORY_STATS_LOG=1`: at each stats line, 16 MB card to card, 16 MB PC to card, 2,048 copies of 256 bytes, timed by card stamps | the three "middle of K probes" times, fast against slow runs | M: slow runs are 3 ms longer on the card over the same work, nothing logged splits them (RESEARCH.md:1893-1908). R: probe in `host/spans.rs`, read in review | boots of the preset plus the two switches, until 2 fast (33.0 ms or less) and 2 slow (34.5 or more), at most 6. Copies 10 % longer in both slow runs: clocks (go to B23). PC to card 25 % slower: the bus. All within 3 %: placement (go to B6, B7) | built code; build minutes at Idle; runs about 45 min | ready: branch `slow-state` 72803d1 in `C:\vt-pr\wt-slow`, `cargo check` clean (helper), not built, not pushed. Runs beside `VICTORY_CARD_AWAKE=1` as the preset has it; note that in the write-up |
| B2 | **`VICTORY_CARD_AWAKE=turns`.** The preset keeps a 64-thread counting loop of about 2 ms on a compute queue, sent over and over while the title submits | wait for the card and frame per 20 s phase | R: on in every run (`play.ps1:214`; `presets\rx7600.txt:108`); upstream's GpuOpt sets 0 (`play.ps1:306-318`), never applied here; `host/awake.rs`. M: 19.0 against 19.1 fps on 12-02, when the submit thread was the limit (RESEARCH.md:936). G: 0 to 1 ms, sign unknown; it may bear on the fast and slow states | A/B in one run with `=turns` (the switch is read once, so not `VICTORY_AB`); split the frame lines by the log's "the card is kept awake, by turns" marks. Two runs, to see both states | zero code; 2 runs | new; no build needed |
| B3 | **Cheaper GI**: `VICTORY_RT_PRESET=nort` (rewrites GI preset 1: rays 0.25, 2 layers, budget 8, RT shadow subpasses off, no far trace) or `VICTORY_TITLE_QUALITY=globalIlluminationQuality=0` (the title's own cheap entry: 2 layers, budget 12, extra passes off). Alternatives, never stacked | frame; GI passes in a lab capture made with the setting | R: nort never ran (`play.ps1:317` inside GpuOpt, `play-rx7600.ps1:132` `-NoGpuOpt`, no log has the patch line); Series S runs GI level 1 (log 170052 line 150), `rt_preset.rs` patches entry 1 after a 256-byte check; GI 0 never measured (RESEARCH.md:1445-1449 lowered other levels). M: GI passes 0.72 to 0.84 ms each (RESEARCH.md:1919-1923). G: 1 to 3 ms | turns of three (preset, GI 0, nort), 2 runs each in the same state; check the patch line in each log; pictures in the corridor, the cell, the window | hours, switches only | **Owner** judges the picture |
| B4 | **Indirect-argument budget off** (the budget part of upstream 627da77: `#if CHECK_BUDGET` around the clamp shader's cost and fit, no mapped readback, blocker or close drain when `VICTORY_INDIRECT_BUDGET` is off) | the card's work alone (lab), then the frame | M: the whole indirect limit 2.6 ms at most, its waits 0.75 to 1.4 (RESEARCH.md:1327); upstream "said to save 2 ms" on an RX 9070 XT (RESEARCH.md:1974). R: not in up5. G: 0.75 to 1.4 ms | port behind the switch, lab A B A, then A/B if live, else turns | about 150 lines in `indirect.rs`, `indirect/batch.rs`, `host.rs` of a 2,133-line commit; hand merge beside 302d61a | not ported |
| B5 | **Count the room, then levels on demand**: one run with `VICTORY_CARD_ACCOUNTING=1` (splits the 727 MB nobody notes), then `VICTORY_LEVELS_ON_DEMAND=1` | the memory line: windows on the card, windows read from the PC's memory, holes, textures without room; frame second | M: holes 892 MB, 51 % (log 170052 line 28388); 250 MB more windows gave 1 ms (RESEARCH.md:1789-1793); 460 to 880 MB of windows left out (RESEARCH.md:1947). R: `draw.rs:3393`, `resource.rs:2661`, `tiles.rs:75-102`. G: device loss with reserved resources on this card | one accounting run (read only), then turns (or A/B if live) | hours | never run on today's preset |
| B6 | **HIGH residency priority for windows' card sides and title buffers' card copies** (reuse `vram::keep_first`) | count of fast runs; wait for the card | R: only targets, depth and UAV textures get HIGH (`resource.rs:4074-4078`, `vram.rs:774-786`). G | 6 runs by turns against without; fixed means 6 in a row at 33.0 ms or less, middle 32.5 or less | half a day | after B1, only if B1 reads "placement". Do not set texture blocks LOW first: they are read every frame |
| B7 | `VICTORY_VRAM_TARGET_PERCENT=75 VICTORY_TEXTURE_ROOM_PERCENT=80` | count of fast runs; windows on the card | G: the driver may settle placement differently with more headroom at the load | 5 runs by turns, count fast and slow | switches only | never run; after B1 |
| B8 | **Plain build numbers**: the preset on the plain (non-diagnostics) build | frame | M: plain 20.2 against diag 19.2 fps on 12-02, submit-bound (RESEARCH.md:871). G: smaller now that the card is the limit | turns, 2 and 2, same evening; the goal is judged on the build users run | 1 build, 4 runs | **Owner**: if `VICTORY_KEYS` is read only by the diagnostics build (unverified), the owner presses the menu keys |
| B9 | **Open-world spots**: a street by day, downtown | every counter, outside the cell | M: no number outside the prologue exists (since 12-02 only the cell) | the owner saves once per spot; restore before each boot (test-flow.md) | owner's time; under 1 min a restore | **Owner** drives and saves |
| B10 | **Windows take room later in a run** (with `VICTORY_TEXTURE_MIP_DROP=1`); read the existing `VICTORY_POOL_REPACK` first | windows on the card after the load; frame | M: MIP_DROP frees room the windows do not take, they reach their cap during the load (RESEARCH.md:1968-1970); repack moved 198 MB in 21 blocks in 170052 (line 28389). R: `pool.rs`, `shadow.rs` (`window_room_for`) | read first; then a switch, turns | 1 to 3 days (G) | open |
| B11 | **The 174 MB block of constants and skinning on the card by copy** (larp's `card_constants()` per list; or a ring-aware mirror of the written ranges) | the card's work (lab); the submitting thread's upkeep | M: the block's ceiling 1.3 ms, 2 ms of the lab's frame alone (RESEARCH.md:1773, 1990); mapping its pages to the card removed the device (RESEARCH.md:1990-1991). R: larp `host.rs:10444-10461` | read first: bytes of the block bound per frame in the cell5 capture; then lab | 3 to 4 days | open |
| B12 | **Skinning for ray structures that are never built**: `VICTORY_SKIP_PIPELINES` with the 30 `CSComputeSkinning*` hashes (victory-low-end skips them unless `VICTORY_RT_SKIN=1`) | the card's work (lab); characters in pictures | G: 1 to 3 ms (RESEARCH.md:490, inferred). M: `MS_VS_DepthSkin` 1.02 ms is depth, not ray work | lab A B A, then pictures of characters and reflections | hours | **Owner** judges the picture; overlaps B3 |
| B13 | **Geometry on the card** (VIctory-xmem PR 611) | the card's work of shadow atlas and G-buffer passes; card memory | M: 40.8 to 34.4 ms, +744 to 840 MB on an RX 9070 XT 16 GB (author). M: no spare 800 MB here | lab only: geometry heaps on the card (`VICTORY_REPLAY_OPENED=card,list=<file>`, list by `heap-lists.ps1`); port only if over 1 ms for under 500 MB | lab hours; port high (975 lines, xmem-only parts) | open |
| B14 | **Upstream shader passes**: 985f2af (FP16 chains), 91ba689 (FP16 finiteness, cache hash), #161 and #168 (pure reads); later #180, #181 | the card's work of compute passes (lab) | M: `NATIVE_FP16` alone 0.15 ms (35e18a8). G: the chain fix adds to it | port the four together, one translator version bump, shader set, lab against today's build | medium: hand port into our single `lower.rs` | not ported |
| B15 | **Fewer registers in translated loops** (larp PR #247: a loop at its limit leaves by a normal exit) | registers per shader, waves per SIMD, then the card's work | M: 256 to 144 registers, spills gone, on an RX 7900 XT (author). R: same pattern in up5 `lower.rs:12192-12205` | translate the two named shaders offline with and without, compare DXIL; then lab | about 316 lines, hand port; version bump | not ported. RGP only with the **owner's** yes (new program) |
| B16 | `VICTORY_MESH_SPLIT=0` (from upstream's GpuOpt block): mesh programs declared past 32 KiB instead of split over host groups | the card's work of mesh draws (lab) | R: `lower.rs:614-626` (AMD's driver takes it, D3D12 does not allow it); the shaders' cache key changes. M: mesh 354 commands, 4.9 ms timed alone (lab, 12-03). G | lab A B A after retranslation; pictures | hours | never run here |
| B17 | **Indirect clamp off** (`VICTORY_INDIRECT_CLAMP=0`), or one INDIRECT_ARGUMENT barrier on the direct path | the card's clamp work (lab, 1.08 ms over 150 commands); water picture | R: `draw.rs:323-357` (stale water upstream without the clamp), `draw.rs:6844-6859`. M: dropping the dispatch alone cannot keep arguments right (RESEARCH.md:1988-1989) | lab with picture; water needs a spot (B9) | switch hours; barrier 1 to 2 days | after B4; hang risk |
| B18 | **Quality levels again, the card now the limit**, one at a time: volumetrics, water, mirror, reflection | frame; wait for the card | M: nothing at 39 ms (RESEARCH.md:1445-1449) or at 77 to 80 % busy (RESEARCH.md:488). Not shadows: Series S already has the smallest cascades (1,280) and local tiles (384) | turns with `VICTORY_TITLE_QUALITY`, or live through the F1 menu if it holds the level | hours | **Owner** judges the picture |
| B46 | **FSR render size**: `-Fsr3 balanced` (1129x635), only if not enough `-Fsr3 performance` (960x540) | frame | M: pixels are about a fifth of the card's time (RESEARCH.md:698-702); performance has run on Series S before (run 170423). G: balanced 1 to 1.5 ms | turns against quality; check `expected_render` in the log; watch the first 60 s for a divide by zero (`resolution.rs:69-73`, a different path with the same kind of risk) | hours, a switch | **Owner**: picture, and whether a smaller render size still counts for the goal |
| B19 | **pc8 profile**: typed stores (float, int, byte) for the title's non-enum settings (manual mip bias, async compute, transfer queues, texture LOD scale, upgrades per frame, and the rest in game-patch.md) | memory line first (mip bias, texture levels), then frame | M: Series S sets mip bias -1.5 and particle shadows on, against defaults 0 and off (game-patch.md). G: 2 to 3.5 ms if 0.9 GB is freed | game-patch.md, "Order of proof" | 1 to 2 days of code | **Owner**: pictures; any write to `settings.xml` |
| B20 | **Stability fixes on reading**: #175 parts 2 and 3 (wait for the aside list's last flight; check EnhancedBarriersSupported before List7), 35c87fc (fault at a replaced console instruction), 8b49bb2 (compare list in its own call) | device removals and 0xc000001d per hour | R: up5 `host.rs:333-407`, `host/rec.rs:263` lack them. M: 0xc000001d about 2 in 50 world loads (author) | ship on reading; watch the next logs | under 100 lines | not ported |
| B21 | **Upstream switch defaults**: `VICTORY_HEAP_TEXTURES_PIECE_MS=4` (up5 32), `VICTORY_PIPELINE_WAIT_MS=5` (preset 50) | 1 % lows, hitches, submitting thread | R: upstream aadf2cc, 286b574 | one A/B run if both are live, else turns | zero | never run here |
| B22 | **Split barriers** (PR #177): depth-write and UAV-to-SRV barriers in halves, null UAV barriers folded | the card's work; barriers a frame | M: 50.3 to 57.2 fps on an RX 9070 XT (author). R: up5 `list.rs` splits some already | lab, switch around the split | +727/-72 in 5 files; after B4 | not ported; check EnhancedBarriersSupported in our logs first |
| B23 | **The card's clocks in fast and slow runs** | core and memory clock, link speed | G: hypothesis 1 of the slow-state report | the driver's own overlay or metrics log, not ADL polling | owner's time | **Owner**; only if B1 reads "clocks" |
| B24 | **Hottest windows on the card first** | the card's work (lab) | M: 4 ms a GB is spread over all windows, not a few hot ones (RESEARCH.md:1788), which argues against it. G | lab with `--only-buffers list=<top 250 MB by use>` | lab hours | open, low |
| B25 | `VICTORY_WINDOWS_SPARSE` (LucVIa): card room only where a window holds data | windows line | G | read first: is it in up5 or only in their source | read | open |
| B26 | `VICTORY_VOXEL_LIGHT` | the card's work, picture | M: 0.4 ms of the card (notes-lead) | A/B | zero | **Owner** if the picture changes |
| B27 | **Upstream #179**: clamp batches in two buffers, `VICTORY_BATCH_PFP`, small buffers pooled | clamp span | M: about -0.1 ms on an RX 9070 XT (author) | lab A/B | small; after B4 | not ported |
| B28 | **Far shadow cascades at half rate** (skip the far cascade's list on odd frames, keep its depth) | the card's work | M: cascade lists about 3.2 ms (lab). G: 1 to 1.5 ms | a diagnostics build that skips one list, lab | 3 to 5 days | **Owner** picture (shadow lag) |
| B29 | **GI screen probes at half rate** | the card's work | G: 1 to 2 ms | after B3, only if both GI options are refused | 3 days | **Owner** picture |
| B30 | **Dead-output passes**: passes no later pass reads | the card's work | G: 0 to 2 ms | read-after-write graph over a lab frame | 2 days | open |
| B31 | **Inputs of small dear passes promoted first** (`GenerateShaderBinOffsets` 0.86 ms, all waiting) | the card's work (lab) | M: pass time (RESEARCH.md:1925). G: bus reads | lab with that pass's inputs on the card | 1 day | open |
| B32 | **Merge the indirect calls** (multi-draw with count) | the card's work | M: 3,291 indirect mesh draws 5.4 ms, 914 indirect dispatches 4.5 ms (lab). G | lab: time of one empty indirect command first | 3 to 5 days | open |
| B33 | **Translator cuts on the ten dearest shaders** (half floats, wave operations) | the card's work | G: 0.5 to 2 ms | top shaders by time in the lab | 5 days or more | open; picture risk |
| B34 | **Compare chains of `ScreenProbes_ActivateRays`** as choices without jumps | the card's work | M: 0.24 ms at most (RESEARCH.md:1928-1930) | lab | days | open, low |
| B35 | **15 minutes on today's preset** | device errors, frame over time | M: last long run was the 1.5 GB preset (989c37d) | one `-long` boot | 15 min | open |
| B36 | **Light stand-in in dark rooms and at night** (`VICTORY_AMBIENT=bounds`) | pictures | M: halos gone in the cutscene; dark places never checked | capture in those places | needs B9 | **Owner** drives there |
| B37 | **Submitting-thread items**, for the cutscene and the open world: MiniVI 327, 363, 331, 305 and 306, 299; textures made outside the table's lock; `VICTORY_CHECK_ASIDE`, `VICTORY_WHOLE_WIDE`, `VICTORY_LIST_BATCH`, `VICTORY_CLAIM_TRY`; `VICTORY_GUARD_HOT=60` alone | the submitting thread's time; cutscene frame | M: 0.7 to 1.7 ms each on their source; `GUARD_HOT=60` cut faults 245 to 185 (RESEARCH.md:964) | A/B in the cutscene window (test-flow.md step 5) | each small | open; low in the cell, where the card is the limit |
| B38 | `VICTORY_TITLE_PRIORITY_MAX=0` (victory-low-end) | freezes of 5 to 15 s | M elsewhere, open world | open world only | zero | after B9 |
| B39 | **Write down `VICTORY_UP_QUEUE_KEEP_MB=256`** (`v5u`) | frame | M: a run exists, no line in RESEARCH.md | read: find and score its log | minutes | open |
| B40 | **`VICTORY_NATIVE_FP16=1` and `VICTORY_SHADER_OPT=63` into `play-rx7600.ps1`**, so a plain run of the script is the preset | none (housekeeping) | R: only matrix22.ps1 v5 sets them | shader set, one run that matches v5 | minutes | open |
| B41 | **Launcher preset** (`presets\rx7600.txt`) brought to today's measured settings | frame of the released build | R: it has 1,024 MB of windows, no recompiled functions, frame generation on | after B8 | an hour | **Owner**: it ships in a release |
| B42 | **Public patch onto 0.5.0**: `patches\rx7600.patch` still applies to 925ac0a; up5's work is published as numbers only | none (upkeep) | R: README.md:277, patch last changed 2026-12-04 | rebuild from a clean clone with `setup.ps1` | hours | **Owner**: changes what `setup.ps1` installs |
| B43 | **The save read error** "no save version has a readable manifest" (run 011800) | none | M: seen once, never explained | read `xgamesave.rs` | an hour | open |
| B44 | **Offer our fixes upstream** (BC7 decoding, face dots, others ReVIctory lacks) | none | R | small pull requests | hours each | **Owner**: each public post, text shown first |
| B45 | **Upstream memory policies for small cards**: 6261a70 (#77), debafeb (#68, `VICTORY_LEVELS_ALL`), #148 (`VICTORY_SMALL_CARD`), #157, #123 and #160 | memory line | R: none measured anywhere | read; port only what B5 shows we need | 60 to 600 lines each | open, after B5 (upstream.md) |

## Tooling for faster answers

Not the owner's call; each one cuts the cost of the rows above.

| ID | What | Why |
|---|---|---|
| T1 | Rescore the old logs with the window from the first steady line; shorten runs to about 290 s if the middles hold | one run read steady at 2 min 48 s; runs are 330 s |
| T2 | Join the `[gpu]` counter lines to `VICTORY_AB` phases and to `turns` marks in the scorer | each phase then reports its own counter, not only the frame |
| T3 | A run ledger file under `C:\vt-pr\tools` (one line per run) | today the only ledger is prose |
| T4 | Every new thread-side switch wired into `ab.rs` from its first commit | one run then decides, whatever the state |

## Set aside

Nothing is dropped. Older items: RESEARCH.md, "Set aside, and what would bring each back" (lines 1585-1623),
still valid.

| What | Why | Comes back when |
|---|---|---|
| A second queue for the title's compute | each compute run on its own queue costs 0.3 to 0.4 ms more; ceiling 4.2 ms (ca0afaa, RESEARCH.md:1326) | the layer's own steps stop putting 25 to 30 waits between queues. Hardware scheduling stays off |
| Sends on the copy queue | the same cross-queue waits (G) | as above |
| `VICTORY_INPLACE=0`, `VICTORY_INPLACE_WINDOWS=0` | the card saves 3 ms at most, the submitting thread pays 8 to 11 (RESEARCH.md:1776-1783) | the upkeep of copies is cheaper |
| `VICTORY_CARD_BUFFERS_MIN_KB=64` | 0.25 ms on the frame for 8 ms more on the submitting thread (RESEARCH.md:1755-1759) | the submitting thread has 8 ms spare in every scene |
| `VICTORY_BATCH_KEEP=1` | churn gone, frame not (RESEARCH.md:1860-1862) | batch buffers show up as a cost |
| The idle-thread fix (`VICTORY_TITLE_PRIORITIES` other than 0) | one fast run in three, as without (RESEARCH.md:1862-1866) | the title's own threads are the limit |
| `VICTORY_THIN_SPLIT` | 0.2 to 0.8 ms behind (RESEARCH.md:1909-1915) | the frame waits on lists |
| Full view heap | 35.0 against 31.9 ms, no counter gain (RESEARCH.md:1949-1953) | the small heap runs out |
| Borderless window | nothing (RESEARCH.md:1966) | composing shows up as a cost |
| Targets room 1.5 GB, upstream #143, xmem #563 | both counters worse (RESEARCH.md:1965, 1971-1973) | targets crowd out textures |
| Windows cap 3 GB | nothing over 2.5 GB: room is the limit (`play-rx7600.ps1` comment) | B5 or B10 frees room |
| 16 MiB texture blocks | no room the windows can use (RESEARCH.md:1795-1797) | a block layout that frees whole blocks |
| `VICTORY_FAST_MATH=1`, `VICTORY_SHADER_OPT=255` | lets the compiler drop what the console keeps; 255 no better than 63 (RESEARCH.md:1554-1555, 1703) | a picture check shows no difference over many scenes |
| `VICTORY_JOIN_BARRIERS_MORE`, `VICTORY_TARGET_BARRIERS`, `VICTORY_JOIN_CLAMP_BARRIERS`, `VICTORY_JOIN_BORROW` | nothing or worse (RESEARCH.md:1436, 1561-1562, 651) | a scene where the card waits on targets |
| Title texture limit under 3,072 MB | the first cutscene's cast freezes at 2,048 | never on this card |
| Texture blocks set LOW priority | risks textures leaving the card; they are read every frame (slow-state report) | B6 alone does not settle the slow state |
| GPU upload heaps, BAR windows (`VICTORY_WINDOWS_BAR_MB`, upstream #48 / 61845ab) | Windows 11 build 26080 or newer only (RESEARCH.md:1940-1944) | the owner moves to Windows 11 |
| Card memory visible to the CPU via Vulkan interop | new dependency; unlikely to open; would not pay, since room, not the path, is the limit (RESEARCH.md:1944-1948) | **owner's** yes and a case where the path matters |
| Patching D3D12Core's runtime check | patches a Microsoft binary; the driver may still refuse | **owner's** yes |
| vkd3d-proton | a third-party binary under our layer; weeks; likely slower (G) | **owner's** yes |
| Windows 11 | the owner stays on Windows 10 | the owner decides |
| Adrenalin tuning (clocks, memory timing, power limit) | stability; a hard reset came during sensor polling on 2026-12-05 | **owner's** yes |
| Kernel mitigations off | nothing (RESEARCH.md:241); the registry values were removed again | the submitting thread is the limit and system calls its largest part |
| Smaller title texture pool for room | freezes (see above) | never |
| More recompiled functions | the title's preparing time is already under the card (12 ms) | the cutscene or the open world is bound by the title's threads |
| Upstream #93 swizzle, #131, #116; aee625d; a6b5a99 | reverted upstream or never ours (upstream.md) | upstream brings them back, measured |
| Frame generation PRs (#87, Anti-Lag 2, #140, #169); hardware RT PRs; AVX-512 PRs; `GPU_RO_SKIP` (#155) | frame generation and RT are off; Broadwell has no AVX-512; no gain on a 7900 XTX | the goal changes, or new hardware |
