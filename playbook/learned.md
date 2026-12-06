# What we learned

Measured facts first, then the lessons of lost time, then the claims of 2026-12-05 checked against code and
logs. Line numbers are RESEARCH.md unless a file is named.

## Measured facts

### Where the frame goes

| Fact | Number | Source |
|---|---|---|
| The card is the limit in the cell | 96 to 99 % busy; the submitting thread waits 25 to 29 ms a frame for it | 1893-1902 |
| The card is stalled, not full | 97 to 101 W of 165, its memory 12 to 16 % busy | 1856-1857 |
| Shape of the card's work | about 8,000 small commands; 2,531 dispatches 12.5 ms, 3,291 indirect mesh draws 5.4 ms; no pipeline over 1.1 ms | 1930-1931 |
| Dearest passes now | `GatherRaymarchedLocalLightsClassified20` 0.84, `GenerateShaderBinOffsets` 0.86 (all waiting), `ScreenProbes_ActivateRays` 0.78, `Gather_Classified_11` 0.72 ms | 1919-1925 |
| The card's time, a helper's split | bus reads 7 to 10 ms, dispatch start and wait 5.6, clamp passes up to 2.6, shader code 3 to 8 | 1857-1859 |
| Pixels are a small share | 1280x720 to 960x540 saved 4 to 5 ms when the frame was about 50 ms | 698-702 |
| Lab ceilings | second compute queue 4.2 ms, indirect-argument limit 2.6 ms (its waits 0.75 to 1.4), game memory over the bus: written blocks 0.9, read-only blocks 1.25, the 174 MB block 1.3 | 1321-1331, 1985-1991 |

### Room on the card is the lever

| Fact | Number | Source |
|---|---|---|
| Windows on the card | about 4 ms of the card's work per GB, spread over all windows, not a few hot ones | 1784-1788 |
| In the game | 2 GB of windows against 1.5: 1.0 ms less in both pairs; 250 MB more gave 1 ms | 1789-1793 |
| Lab, everything on the card | card work 33.7 to 28.0 ms; the windows 2.8 ms, with the 174 MB block 5.5 | 1766-1776 |
| Title buffers on the card | nothing | 1773 |
| Room kept, not ReBAR | ReBAR and a new driver: 35.9, 33.9, 35.2 ms, no change; GPU upload heaps refused on Windows 10 | 1933-1948, 1361aaf, d0dd794 |
| Free room in texture blocks | 0.9 to 1.1 GB, about half of the blocks; windows reach their cap during the load and later ones stay out | log 170052 line 28388; 1794-1795, 1968-1970 |
| Small textures packed (`VICTORY_POOL_SMALL=1`) | 1.2 GB less card memory | 750-759 |
| Texture limit under 3,072 MB | the first cutscene's cast freezes (2,048) | presets\rx7600.txt:51 |

### Fast and slow runs

| Fact | Number | Source |
|---|---|---|
| Two states, fixed at the load | about 32 against 35 ms; the card about 3 ms longer over the same work | 1898-1902 |
| How often fast | one run in three (12-04 evening); 5 of 41 runs from 12-04 20:04 to 12-05 17:06 | 1866-1867; slow-state report |
| Same in both | draws, lists, preparing time, dropped pipelines, Windows' placement (6.8 to 7.2 GB on the card, 4.9 to 5.1 in the PC), the `[vram]` line, over-budget moments, free PC memory, focus | 1868-1869, 1893-1908 |
| Not the cause | thread counts, where threads run (`VICTORY_LANE_CORE`, `VICTORY_TITLE_FREE`), batch buffers, title priorities, which windows sit where (addresses change every run), RT programs (0.22 to 0.24 ms) | 1844-1874, 1889-1890, 1905-1908 |
| Left | the card's own speed (clocks, bus) or where the title's memory sits inside the card; the probe in backlog B1 splits the two | slow-state report |

### What gave, what did not (2026-12-03 to 12-05)

| Change | Result | Source |
|---|---|---|
| Recompiled memory functions (`VICTORY_RECOMP=ring,readback,sync,alloc,lod`) | ahead in each pair; preparing 20 to 13 ms; on | 1886-1888, 0b7a89e |
| Whole `VICTORY_RECOMP=1` | inmate shirt noise once (chance or rare fault); watch it in every picture run | 1879-1886 |
| Half floats (`VICTORY_NATIVE_FP16=1`) | 0.15 ms, pictures right | 35e18a8 |
| Constants read once per group (`VICTORY_PORT_CBV=1`) | 36.6 ms for 38.8 | cb18adf |
| 0.5.0 base | same frame as 0.3.0, pictures right; 0.3.0 had been 1.2 ms faster than 925ac0a | 96458f8, bbd2357 |
| Separate compute queue | 0.3 to 0.4 ms more per compute run | ca0afaa |
| `VICTORY_THIN_SPLIT` | 0.2 to 0.8 ms behind in each phase | 1909-1915 |
| `VICTORY_BATCH_KEEP=1` | churn gone, frame not | 1860-1862 |
| Full view heap | 35.0 against 31.9 ms, no counter gain | 1949-1953 |
| `VICTORY_TEXTURE_MIP_DROP=1` | 34.8 against 33.7 ms; frees room the windows do not take | 1964, 1968-1970 |
| Targets room 1.5 GB (`VICTORY_CARD_ROOM_FOR_TARGETS_MB=1536`, like upstream #143) | 34.9 ms, both counters worse | 1965, 1971-1973 |
| Borderless window | 35.0 ms, nothing | 1966 |
| `VICTORY_CARD_BUFFERS_MIN_KB=64` with room | 0.25 ms less, but the submit thread 8 ms more | 1755-1759 |
| `VICTORY_INPLACE=0` or `VICTORY_INPLACE_WINDOWS=0` | upkeep 8 to 11 ms on the submit thread for 3 at most on the card | 1776-1783 |
| 16 MiB texture blocks | no room the windows can use; 32 MiB stays | 1795-1797 |
| `VICTORY_GUARD_HOT=200` | 94 faults fewer, submit thread 0.7 ms slower, frame 0.3 ms slower | 1613 |
| Quality levels one step down (light, hair, particles, fog volume 0; fog, water 3) | 39.4, 39.2, 39.2 ms: nothing in the cell | 1445-1449 |
| `VICTORY_CARD_AWAKE=1` | 19.0 against 19.1 fps on 2026-12-02, when the submit thread was the limit; never measured since the card became the limit | 936 |

## Lessons of lost time

1. **Driven runs for everything.** On 12-01 about 20 driven runs of 4 to 7 minutes ended at 15 fps. Card-side
   questions go to the lab first (minutes, no game); only lab winners go to the game.
2. **One pair of runs decides nothing.** Fast and slow states make two runs disagree by 3 ms. Live switches go
   in one run with `VICTORY_AB`; only switches read at load need runs by turns, and then until each side has 2
   runs in the same state.
3. **Cold pipelines.** Runs after a translator change or a new heap ran with pipelines still being made (the
   big-heap runs of 12-05, the first run after the driver change at 88.4 ms). Make the shader set and one
   warm-up run first; a run with pipelines still being made is not a result.
4. **Helpers' claims.** A helper claimed the preset lacks `VICTORY_NATIVE_FP16`: wrong for today's runs
   (matrix22.ps1 v5 sets it), right for `play-rx7600.ps1` alone. On 12-05 another helper ranked a cause the logs
   rule out. Every claim is checked in code or logs before it drives a run.
5. **One place only.** Since 12-02 only the cell was measured; the open world never. A street save was asked
   for on 12-04 and is still missing.
6. **Results not written down.** `VICTORY_UP_QUEUE_KEEP_MB=256` has a variant (`v5u`) but no line in
   RESEARCH.md. Every run gets a line, even "nothing".
7. **Switches no one looked at.** `VICTORY_RT_PRESET` and `VICTORY_CARD_AWAKE` sat in `play.ps1` for days;
   nobody read what `-NoGpuOpt` leaves out. Read the whole switch path of the preset before a new idea.

## Claims checked on 2026-12-05

Six helpers' reports (notes-lead, test-flow, upstream-watch, wild-ideas, game-patch, slow-state). Each claim
that drives a decision, marked **confirmed**, **wrong** or **unverified**.

| Claim | Mark | What the check found |
|---|---|---|
| `VICTORY_RT_PRESET` never ran | confirmed | Set only inside the GpuOpt block (`play.ps1:317`); `play-rx7600.ps1:132` passes `-NoGpuOpt`; no log since 12-01 holds the patch line "rt preset: patched GI preset 1 table" |
| The nort patch fits Series S | confirmed | Live `globalIlluminationQuality=1` (log 170052 line 150); the patch rewrites preset 1 at +0x6b4d860 after a 256-byte check (`rt_preset.rs`) |
| Only render targets, depth and UAV textures get residency priority | confirmed | `resource.rs:4074-4078` (`!reserved && flags & (TARGET, DEPTH, UNORDERED)`), `vram.rs:774-786` (HIGH), the only `SetResidencyPriority` in the crates; on by default (`VICTORY_VRAM_PRIORITY`), 709 textures kept first in 170052 |
| 892 MB holes in texture blocks | confirmed | log 170052 line 28388: 892 MB, 51 %; 812 MB in blocks under half full; repack moved 198 MB in 21 blocks (line 28389) |
| Title settings route and member offsets (game-patch) | confirmed, one part wrong | Getter thunk +0x504c1b0, apply +0x22434a0, 32-bit enum stores, offsets match `title_quality::KNOBS`. Wrong: `scalingMode` (0x144) is not in KNOBS; it is only in `docs/title-patch-candidates.md` |
| settings.xml path (game-patch) | wrong for up5 | It names `%LOCALAPPDATA%\revictory\data\...`; up5 reads `C:\vt-pr\updata\...` (`victory.toml`). Same values in both |
| Upstream 627da77 (indirect budget) not in up5 | confirmed | not an ancestor of 18fcf43; no `VICTORY_INDIRECT_BUDGET` in up5 |
| PR #177 (split barriers) not in up5 | partly wrong | The PR is not in up5, but up5's `list.rs` already splits some barriers (BEGIN_ONLY, END_ONLY). Gain on this card unknown |
| larp #247 loop pattern exists in up5 | confirmed | `lower.rs:12192-12205` (`abort_block` returns from inside the loop), LOOP_LIMIT 601, `count_iteration` 12156-12189 |
| Saves format | confirmed | FNV-1a container folders (`xgamesave.rs`), fixed XUID (`xuser.rs:61`), the containers as listed |
| #93 swizzle and aee625d are reverted upstream | confirmed in part | ca49e25 deletes 5,472 lines of texture pattern code; aee625d comes before the revert 8746753. That upstream `pool.rs` equals 0.5.0's was not re-checked |
| Window copies demoted at the load cause the slow state (wild-ideas route 1) | wrong as ranked | 750 MB demoted would drop `other` by about 750 MB and raise `shared`; slow runs show `other` 940 to 1,031 MB against 940 to 1,020 in fast ones. A small demotion (under 100 MB) is worth about 0.4 ms, not 3 |
| directionalShadowQuality 1 to 0 cuts shadow cost (wild-ideas route 6) | wrong | 0 is 1,536 a cascade, 1 is 1,280 (`title_quality.rs:22-23`); Series S already has the smallest |
| Texture block compaction is 3 to 6 days of new code (wild-ideas) | incomplete | `VICTORY_POOL_REPACK` exists and runs (log line 28389); read `pool.rs` before designing anything new |
| `Gather_Classified_11` 2.86 ms (game-patch) | out of date | 2.86 ms was before the constants switch; 0.72 ms now (1923) |
| 2 min 48 s from launch to steady (test-flow) | unverified | one run's reading (170052, a slow run); rescore old logs before shortening runs |
| The title boots into the newest save without keys | unverified | no run tried it; early boots without keys stopped at the terms screen |
| The title writes non-enum values back to settings.xml | unverified | the risk game-patch names for typed stores; check after the first such boot |
| `VICTORY_KEYS` is read only by the diagnostics build | unverified | test-flow's reading, not checked |
| #177 and larp #247 gains on this card | unverified | measured by their authors on RX 9070 XT and RX 7900 XT |
| Contents of PRs #175 and #179 | unverified | read by upstream-watch through `gh`, not re-read |
| `VICTORY_CARD_AWAKE=1` is on in our runs | confirmed, new | `play.ps1:214` default; GpuOpt would set 0 but never runs; `presets\rx7600.txt:108` too. No report named it |

### Second check, the same evening: PortWatch's two leaders (larp, ReVictory-RDNA3) and issue #3

| Claim | Mark | What the check found |
|---|---|---|
| B11's larp source (`card_constants()`) is the 174 MB block | wrong | `card_constants()` (larp `host.rs:10744-10790`) is a 1 MiB per-list buffer for constants the card writes; the 174 MB heap is larp's `heapfeed.rs`, fed at 17 title events |
| up5 lowers the title's stream pool without its categories | confirmed | only `POOL_LIMIT` 0x9c3_e060 in up5 (`stream_limits.rs:166`, `title_stream.rs:68`); no category address anywhere in the crates |
| up5 lacks the guard that keeps shader-written windows while mapped (a131f17) | confirmed | no `mapped_idle_evictable` in up5's crates |
| `VICTORY_WAVE32_RELAX` is safe to try in up5 on AMD | wrong | `lower.rs:2282` takes the relaxed path on any host once relaxed, and its else branch splits LDS; the RDNA3 fork guards it |
| Upstream dropped `VICTORY_CARD_AWAKE=1` | confirmed | 8c85adc removed the default from `play.ps1`; upstream main keeps the switch, off by default (`awake.rs:1`, `:66`), and its launcher asserts it is unset (`choices.rs:803`) |
| The commit low line is 8 GiB | confirmed | `commit.rs:56` (`LOW: u64 = 8 << 30`, `VICTORY_COMMIT_LOW_MB`) |
| 6261a70 frees card memory here | wrong | title memory by address holds 5 pages (0 MB), log 235503 line 20752 (helper's reading) |
| Idle windows are let go in the cell | confirmed, new | 685 windows, 3,244 MB by the end of log 235503 (helper's reading) |
| PortWatch's larp lead is a measured 28 fps | unverified | 6 of 113 reports with evidence, a burst flag, normalized to an RTX 4070, 10 GB of card memory |
| Launcher 0.1.x "Detail: Lower" asks for levels above the Series S | confirmed | RESEARCH.md:1439-1451 (the preset's "one step under" went the wrong way); issue #3 helper found HEAD's option does nothing while its text remains (not re-read) |
