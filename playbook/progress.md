# Progress

Where the work stands, newest first. One line per finished piece, with its run or commit; the numbers go to
RESEARCH.md and backlog.md as well.

## 2026-12-06

- Plan changed after the owner's first long play (plan.md, "What changed on 2026-12-06"): the city first (C1 to
  C5), hitch count beside the middle frame (T5), interior light (B36), the play session's crashes (B55).
- The owner's city save backed up (`C:\vt-pr\saves-spots\owner-2026-12-05`), the cell's too
  (`default-cell-2026-12-01`); test copy `City1` made in `save-profiles`.
- Owner: test runs muted and on the second monitor; work goes on with helpers, checkpoints committed.
  `run-game.ps1` moves the window and mutes the game itself; `locked.ps1` runs builds under the same mutex.
- Plan pushed (e8c8ffa). C1 started: `matrix22.ps1 -Which city-pics, city, city` (City1, stats and slow
  presents logged); window checked on the second monitor.
- Helpers started, each in its own worktree: release 0.2.0 engine side (R1 checks and review, B40, R3 patch,
  plain and diagnostics builds for R4), launcher side (B53, B41), the hitch counter (T5), keyboard and mouse
  (B54, release 0.2.1).
- C1 done: the city 44.0 and 46.5 ms (22.7 and 21.5 fps), the card only 74 to 82 % busy, 8 to 12.5 ms idle a frame;
  no hitch over 150 ms standing still. So the threads matter in the city (C5). Next runs: thread switches swapped
  in one run (`city-ab-cores`, `city-ab-hot`) and the card kept awake by turns (`city-awake`).
- Release prep helper done: runbook, notes, issue reply, description and README drafts (scratchpad). Its risks
  passed on: the start-page pictures (294733f) and NVIDIA's files must stay out of the new patch; an old engine
  must not run with the new preset.
- R2 done on branch `rel-launcher` (not merged): the Detail row removed (0.1.x "Lower" asked levels above the Series
  S's), the preset brought to the 0.5.0 engine (windows 2.5 GB, room kept, the memory half of the recompiled
  functions, half floats, clean-up 63; six switches 0.5.0 no longer reads dropped), and an older engine no longer
  counts as ready, so Play cannot run the 0.1.1 engine with the new preset. Build and 37 tests pass. The engine
  helper merges it with the new patch and runs the preset test against a 0.5.0 base.
- `city-ab-cores` (020103): the submitting thread on its own core, the title's threads anywhere, both: 44.6, 44.5
  and 45.0 ms against 43.3 with neither. Nothing; set aside as in the cell.
- `city-awake` (025506): the card kept awake 1 ms ahead in the city; the preset's `=1` stays. The city's draws
  changed from 8,300 to 5,600 between boots at the same spot, so city comparisons go inside one run.
- `city-ab-hot` (023728): `VICTORY_GUARD_HOT=60` 0.5 ms ahead in the city, the submitting thread 0.5 ms less;
  pictures next, then the preset (after 0.2.0).
- Engine side of 0.2.0 done: crash fixes checked (112 + 3 loader tests, the new gpu test), one review fix (2da3783:
  the compare-list cut only where parts are not joined), the new patch onto 44406e7 (10,581 lines, checked on a
  clean tree, NVIDIA's folder deleted before it, ReVIctory's start-page pictures left out), the launcher branch
  merged and its preset test run against the 0.5.0 base. Plain and diagnostics builds made; R4 runs started.
- A launcher screenshot job of a helper stuck behind a Windows dialog and held the build and run lock for 25
  minutes (02:13 to 02:37); stopped. The launcher's GUI is not run by helpers any more.
- T5 done on branch `hitch` (c58277b, not merged): the frame-rate line of every 5 s ends with
  `| worst=<ms>ms, over50=<n>, over100=<n>` over all presents since the line before, overlay or not;
  `run-medians3.ps1` prints hitches a minute and the worst frame beside its old line. In the city half the frames
  pass 50 ms, so `over100` and `worst` are the stutter numbers there. Found on the way: the frame-rate line's own
  fields cover only the last second of each 5 s, so a 120 s middle rests on about 23 one-second samples.
- Owner: "Gone Fishing" passes on the up5 engine (issue #3's crash). Release 0.2.0 goes out as soon as plan.md's
  "Before a release" holds; then the issue gets a reply quoting it, and the GitHub description and README are
  brought to the release.
- R4's first run (030310) opened the title's fresh setup: the release tree `wt-clean` had no `victory.toml`, so
  the engine used the launcher's data folder, where `City1` does not exist. Stopped, the empty `save-profiles`
  folder the run made there removed, up5's `victory.toml` (`updata`, `up5cache`) copied into `wt-clean` and
  `wt-kbm`. Rule: every worktree that runs the game gets that file first, and the first log line with
  `saves=` must point at `C:\vt-pr\updata`. R4 started again; its first run (031002) reads `updata\...\City1`.
- B54 built on branch `kbm` (4190bd2, 59678d7, 20e3e97; not merged): key caps in the title's prompts
  (`VICTORY_PROMPTS=keyboard`, from upstream), click to capture the mouse, raw mouse counts, the wheel as short
  d-pad presses in menus, W and S as gas and brake in the driver's seat (`title_seat.rs` from larp and Darner,
  GPL-3.0 like ours). All off by default and only with `VICTORY_KBM_GTA=1`. Compiles; 14 + 2 + 38 unit tests
  pass; diag build made. Not done: the 1:1 mouse camera (needs a per-frame hook on the camera thread).
- B54 reviewed (nothing blocking; with every switch off the same as 18fcf43) and its seven findings fixed on `kbm`
  (e14e600 to c0048a4): raw mouse counts on a window of their own thread at the poll's 125 Hz instead of once a
  frame on the title's thread; the cursor until the first relative report (Remote Desktop, tablets); no capture
  by a click in the pause menu; a released poll and 70 ms between wheel presses; the prompts need
  `VICTORY_KBM_GTA`; the seat reader skips guard pages and changes only after two equal reads; click, raw and
  wheel folded into `VICTORY_KBM_MOUSE=1`. 20 + 38 tests pass; diag build made. Next: the owner's five-minute
  play after R4, then the launcher row.
- The 0.2.0 engine's unit tests on the release tree: 700 graphics, 320 shader translator, 44 texture formats, 257
  system calls, none failed. The card's tests need the D3D12 runtime beside the test programs
  (`<target>\debug\D3D12`); without it 46 fail with "no SM 6.6 device".
- R4, release 0.2.0 in the city: plain 39.7 and 38.8 ms (25.2 and 25.8 fps), the card 95 to 96 % busy; diagnostics
  41.3 ms, 88 %. About 5,500 draws a frame in these boots.
- R4 done in the city: 15 minutes of the plain build (040152) at 35.3 ms (28.3 fps) over its last 13 minutes, the
  card 97 % busy, no lost device, no hang. A second diagnostics run 37.9 ms. So the city on 0.2.0: 35 to 41 ms,
  24 to 28 fps, standing still.
- The default saves in `updata` no longer load the cell: since 2026-12-05 they load a house, an interior with the
  light too strong (pictures of 041916). There release and up5 are equal, 36.7 against 37.3 ms (043130,
  042523). That house is the interior spot B36 asked for. The cell's backup of 2026-12-01 is now the profile
  `Cell1`; the `rel-cell` runs use it. The cell on the plain release build: 36.7 and 37.6 ms (044501, 045108),
  pictures right (043854). The house is backed up (`C:\vt-pr\saves-spots\house-2026-12-06`) and is the
  profile `House1`.
- R5 started: `rel-0.2.0` merged into main (the patch checked: no 925ac0a, no user path, no NVIDIA file, no start-page
  picture), the README's numbers filled in, the launcher at 0.2.0, tag `v0.2.0`.
- **Release 0.2.0 published** (https://github.com/luannzin/port-gellhorn/releases/tag/v0.2.0): GitHub's workflow
  built and attested the launcher; the engine built from a clean clone of the tag (`C:\pg-release-020`, base
  44406e7), packed without NVIDIA's files or the start page's pictures; `update.txt` and `engine-manifest.txt`
  signed; the launcher's 37 tests with the preset test, and both signature tests, passed on the tagged commit; nine
  files up, then published as latest. `releases/latest/download/update.txt` says 0.2.0. The GitHub description
  carries the release's numbers. Branches `rel-0.2.0`, `rel-engine`, `rel-launcher` and `claude/launcher-348d1a`
  and their worktrees removed. Issue #3 answered with the release, after the owner's yes to the text
  (https://github.com/luannzin/port-gellhorn/issues/3#issuecomment-7458966486). Left: the launcher's Video
  picture (still with the Detail row, to be taken once the launcher runs 0.2.0 here), `next-engine` (not merged).
- Morning: the owner asked for the interiors (B36), more tests, and a survey of other recent ports. Started: the
  house (`House1`) with pictures, one stand-in knob a run (`matrix22.ps1 -Which house-base, house-air0,
  house-amb3, house-air1, house-alpha1, house-hot, city-hot-pics`; the last two are GUARD_HOT=60's pictures);
  a helper surveying other ports (source text only); a helper merging `crash-fixes`, `hitch` and `kbm` into one
  measuring build, branch `up6` (worktree `C:\vt-pr\wt-up6`, target `C:\vt-pr\up6-target`).
- Why interiors go wrong (up5 `docs/fork-ray-tracing.md`): without rays the title leaves its indirect light at
  nothing indoors, and the preset's `VICTORY_AMBIENT=bounds` adds none, so rooms the sun does not reach are black;
  the bright cases come from air scattering and reflections that miss into the sky, each with its own bound
  (`VICTORY_AMBIENT_AIR`, default 2.5 indoors; `VICTORY_REFLECT_*`).
- `next-engine` deleted, locally and on GitHub, with the owner's yes: its two commits held only patches for
  ReVIctory 5ccd6e4 and 631b2ed, both older than 0.2.0's 44406e7. The repository has only `main` now.
- Owner: the frame rate swings a lot in play and hitches. A helper reads everything we noted, the code's pacing
  paths and the other helpers' reports, for a ranked plan of fixes and input-free tests for smoothness.
- N1 done: `up6` (ef1030d) = up5 + `crash-fixes` (2da3783) + `hitch` + `kbm`, no conflicts; hle 264, loader 115,
  prompts 38 tests pass; exe `C:\vt-pr\up6-target\diag\victory.exe`. N2 (its patch into main) under way.
- The house, first two pictures runs: the preset leaves the room nearly black but for windows and the TV
  (112715); `VICTORY_AMBIENT_AIR=0` is as dark and adds light specks on floor and ceiling (114043), so the air bound
  stays. The pictures runs cost about 12 ms a frame (49 ms against 37), so they score pictures, not frames.
- Smoothness plan (helper, scratchpad `smoothness.md`): standing still the city is steady (040152: every second
  34 to 40 ms over 15 minutes; all presents over 150 ms in 013950 fall in the load), so the swings come with
  moving: pipelines made in play (the preset waits 50 ms then drops the draw; larp waits for all and pre-starts a
  shipped list of 1,970), streaming threads left at idle priority (`VICTORY_TITLE_PRIORITIES=0`, only ever tested
  standing in the cell), our 33.3 ms cap that never holds a 35 to 56 ms frame (so the interval follows the work),
  and the driver's features on the focused window (Present 3 to 5 ms focused against 0.3 unfocused, 112715).
  Started on branches from `up6`: A/B names for the pipeline wait, a 50 ms cap and the texture pieces, with the
  hitch counts on the A/B phase line (`smooth-ab`); a waitable swap chain with a frame latency of 1
  (`present-wait`); larp's early pipeline list (`early-list`). Also asked: the launcher row for keyboard and mouse
  (`launcher-kbm`).
- N2 done: the patch from `up6` in main (d6a083d): the hitch fields and keyboard and mouse, all off by default,
  checked on a clean 44406e7. The launcher's "Keyboard and mouse" row now also sets `VICTORY_KBM_MOUSE`,
  `VICTORY_KBM_DRIVE` and `VICTORY_PROMPTS=keyboard` (335107b; 37 tests, clippy and fmt pass); the README's
  keyboard section says what each does (01f9c85). `up6` now holds release 0.2.0's three own commits too (bc9288f).
  Merged branches and their worktrees removed (`patch-up6`, `launcher-kbm`, `crash-fixes`, `hitch`, `kbm`,
  `release-0.2.0`).
- Survey of other ports (helper, source text only, scratchpad `survey.md`). Ranked for this PC: (1) larp's sweep
  without a GPU drain (5b29228; up5 drains the card before each sweep, `host.rs:6887-6907`, one frame of hitch
  every 1.5 s under relay stage 3); (2) host ray tracing for interiors (weeks; larp on an RX 7600 about 32 fps with
  it against 28 for a 0.5.0 fork, measured by the `extreme` fork); (3) larp's even pacing (fb0a3f0, about 35
  lines); (4) AVX2 compares for the refresh (6f1b3f4); (5) no live quads on AMD (a27760f, insurance against
  0x887A0006, none in our log); (6) the heap feed (B11, weeks). Two of our boot crashes have known causes and no
  code: `+0x2219650` (four times) is the Series S with upscaler scale 1.0, `+0x28f03e8` FidelityFX at scale 0.5 on
  the Series S. Already in up5: larp's DRED change, the view-heap cap, one upload per object per submission, the
  thunk cache flush. PortWatch (self-reported): larp-amd 24 fps normalized, CNF larp 26.2, ReVIctory 18.7.
- Port helpers started from `up6`, each in its own worktree and behind its own switch: the sweep without a drain
  (with an audit of every let-go path), the AVX2 compares, a check that the launcher can never write either crash
  setting; larp's even pacing goes to the present-wait helper (same function, `frame.rs:207`).
- The house, next two pictures runs, last picture of each compared (the runs stand still): `VICTORY_AMBIENT=0.3`
  (114620) is the first knob that makes the room readable: walls, beams, floor and the furniture on the right show,
  not washed out, the windows still bright. `VICTORY_AMBIENT_AIR=1` (115659) looks like the preset, nearly black
  with less haze at the windows. The pictures runs' frames (49.3, 50.5, 53.4, 50.0 ms) cannot price it, so next:
  0.3 against none swapped every 10 s in one run without pictures (`house-ab-amb`), 0.3's pictures in the city
  (it must not lift the street's shadows), and 0.5 in the house.
- larp's early pipeline list (helper, branch `early-list` 4aa6483, `VICTORY_EARLY_LIST=<file>`, off when unset;
  11 + 9 tests and the diag build pass): the keys are made the same way in both ports, but 186 of 200 sampled larp
  keys are already in our own `early-pipelines.txt` (5,257 keys), so on this PC it adds about 140 pipelines. And no
  larp code reads that list at its head; larp replays its own record of every pipeline made. So no gain here;
  parked. What it shows: our own list is a ready start for a new user's cold cache (the launcher's first run), a
  candidate for a later release.
- N3's first two fix branches done and merged into a test build `smooth1` (up6 + both, 38f502a; exe
  `C:\vt-pr\smooth1-target\diag\victory.exe`): `smooth-ab` (c282410) puts the worst frame and the counts over 50 and
  100 ms on every A/B phase line and adds A/B names for the 5 ms pipeline wait (`VICTORY_PIPELINE_WAIT_SHORT`), a
  50 ms cap (`VICTORY_CAP_50`) and 4 ms texture pieces (`VICTORY_TEXTURE_PIECE_SHORT`); it also stops a menu change
  of the cap from being saved for later runs when only the A/B made it. `present-wait` (53213b4): a waitable swap
  chain (`VICTORY_PRESENT_WAIT=1|2`, read at start, not with frame generation) and larp's even pacing
  (`VICTORY_EVEN_PACING=1`, live, from larp fb0a3f0). All off by default; unit tests and diag builds pass. Runs
  planned in the city at the launcher's 33.3 ms cap: `sm-even`, `sm-pw1`, `sm-pw2`, `sm-cap50`, `sm-hot`,
  `sm-cold` (matrix22).
- larp's AVX2 compares (helper, branch `diff-avx2` 89577d7, `VICTORY_DIFF_AVX2=1`, off by default; equal output by
  a test over every length to 300, unaligned starts and 400 random rounds; 702 graphics tests pass): about twice
  as fast per page in the bench (64 KiB unchanged: 4.67 against 1.70 us in cache, 1.2 us saved from RAM), but in
  up6 only the copies without a card copy go through it, 1 to 2 pages of 64 KiB a frame in today's logs, so about
  0.006 ms a frame. Parked: worth it only in a scene that sends many such pages.
- The boot crashes with known causes (helper, reading our crash log `revictory\data\7952987A\crashes.log`): six
  entries, not four alike. `+0x2219650` is the title's own break when an allocation aligned to 64 KiB fails, a
  general out-of-memory point; only two entries (rdx 0x882000) are larp's "Series S at scale 1.0". `+0x28f03e8`
  (12-01, 1280x720) is a divide by zero: on the Series S with the upscaler off, the game's own FidelityFX has
  tables for 1920x1080 only. The launcher could reach it: Series S with the upscaler off set no output, so a
  `settings.xml` written at another size would crash or not start. Fixed in main (5f0d1b7): on the Series S the
  launcher always sets `VICTORY_OUTPUT=1920x1080` (what the engine already pins with FSR on), and a test checks
  that no console and upscaler choice sets an output, scale or upscaler that crashes; 38 tests, clippy, fmt pass.
  The owner's in-play break of 12-05 (a 32 MB allocation after a stall at frame 1659) is another path, still open
  (B55). Engine-side guards proposed (B58).
- larp's sweep without the card's drain (helper, branch `sweep-no-drain` 3201253 and 658e8aa): our preset does reach
  the drain (relay on, late stage 3; at most once every 1.5 s, when flights are in the air). `VICTORY_SWEEP_SETTLE=0`
  skips it (default 1 = as before; kept when `VICTORY_UPCOPY_CHECK=1`); the frame line now ends with
  `sweep_drains=N (worst X ms), undrained=M`. Every path the sweep can free was read and goes through `retire`, a
  pool filled only after its submission ran, or the fence (table in the helper's report); none had to change. 701
  graphics tests pass both ways, but no test reaches the new branch, so the game run is the test. Merged into
  `smooth1` (566da8c) with the rest.
- The disk was down to 6.8 GB free (owner). Build folders of merged or parked branches deleted (cargo output, no
  links inside, rebuilt on demand): 50 GB, now 56.7 GB free. Left for the owner to decide: old pictures folders
  of 12-03 to 12-05 (about 16 GB, scored in RESEARCH.md), an old session's temporary clones of 12-02 (15.8 GB), the
  lab recordings in `C:\victory-captures` (21.7 GB).
- `smooth1` rebuilt with the sweep; the smoothness runs started in the city at the 33.3 ms cap: `sm-even`, `sm-sweep`,
  `sm-pw1`, `sm-hot`, `sm-cap50`, `sm-pw2`, `sm-cold`.
- **Owner's decision: the engine moves to larp-amd** (plan.md, "The engine moves to larp-amd"). The smoothness and
  interior runs on the ReVIctory engine stopped before they ran (the house's `house-alpha1` and `house-hot` had
  finished, `house-ab-amb` ran, not scored). Three helpers started: larp built and booted on this PC (L1), our own
  engine work ported onto larp (L2), the launcher and setup on larp (L3). Base: gamingwithhomie/larp
  `origin/amd-test` at 2a5bc74, 226 commits ahead of iceboerg00/larp-amd's fork base.
- L1 under way: larp built from source on this PC; its first boot started at 13:53 (larp makes every pipeline at the
  menu on a first run).
- L2 done (helper, `C:\vt-pr\larp-ours`, branch `gellhorn-port`, release build and 61 + 105 + 35 targeted tests
  pass, not run in the game). larp already has, by its own names: larp #103's guard, key prompts
  (`LARP_PROMPTS=keys`), mouse capture and raw mouse, keyboard driving (`LARP_KEYBOARD_DRIVING`), the Series S with
  1920x1080 pinned, data and cache folders (`LARP_DATA_DIR`, `LARP_CACHE_DIR`), the save read that ignores a failed
  delete. Moot on larp: ReVIctory's memory-path switches, the stand-in light. Ported, one commit each: the range
  allocator fix (xmem #466, ReVIctory #153; on by default, `LARP_RANGE_ALLOCATOR_FIX=0` off; 6ff41ff), the hitch
  counts on larp's 5 s present line (fefa914), and `LARP_SAVE_PROFILE` so the launcher's save profiles carry over
  (a bad name stops the start instead of writing into the main saves; 22f1d1c). Left for after the first numbers:
  the SSE4a replacement (count larp's emulated instructions first), sound decoding off the mixer thread, thread
  priorities, the uniform-branch translator change. Risks named for 8 GB: larp's 2,500 MB stream budget against
  the 2 GB pool that froze our prologue; `LARP_KEPT_MIPS_MB` growing (larp #889), 512 suggested.
- A fourth helper started on larp-ours: the CPU items of this Xeon that larp lacks, each behind a switch, off until
  a run shows it: SSE4a instructions patched at their first fault (larp emulates them every pass on Intel), sound
  decoding off the mixer thread, the frame threads' priority.
- L3 done (helper, `C:\vt-pr\wt-pg-larp`, branch `larp-base`: 4cbf76b, cecf2ba, 0a316ad, b8071eb; not merged, it waits
  for 0.3.0). `setup.ps1` and the launcher's Build clone larp at 2a5bc74 and apply `patches\larp-rx7600.patch` when
  it is not empty; beside `larp.exe` go the Agility SDK 1.621.0 (nuget.org, hash and Microsoft's signature) and FSR
  2.4.0 (hash and AMD's signature). Nothing of NVIDIA's is fetched or packed: `package.ps1` stops at an NVIDIA file
  name, every packed DLL must carry AMD's signature, the launcher refuses a package that lists an NVIDIA path. Four
  steps instead of six (no shader or warm-up steps: larp makes its pipelines at the menu). Every choice kept, now
  setting larp's values (`settings.ini` upscaler, frame generation and rate shared with larp's F10 menu;
  `--stream-budget 2500` on an RX 7600; `LARP_DISPLAY_MODE`, `LARP_RESOLUTION=1920x1080` on the Series S,
  `LARP_SKIP_INTRO`, `LARP_CONTROLS=mnk` and `LARP_KEYBOARD_DRIVING`, `LARP_*_DIR`, `LARP_NO_MODS`). On the first
  play the launcher copies ReVIctory's `saves` and `storage` into larp's data folder once, if larp has none; nothing
  moved or deleted. 37 tests (the crash-choice test restated for larp, the preset test against larp's source),
  clippy and fmt pass. README sections drafted with the numbers left to measure. Open: the boot's numbers, the
  launcher's pictures, the old `presets\rx7600.txt` and `patches\rx7600.patch` (removed at 0.3.0; git keeps them).
- The CPU items on larp done (helper, `gellhorn-port`, release build and tests pass, not run in the game), each off
  by default: `LARP_SSE4A_PATCH=1` (7e0e887; `extrq`/`insertq` with immediates replaced by plain code at their first
  fault; on up6 one `insertq` faulted 450 to 2,300 times a second before, none after), `LARP_AUDIO_DECODE_THREAD=1`
  (55a647a; decoding on four threads of ours in command order; on up6 the sound kept 92 to 100 % of real time
  against 68 to 100 % without), `LARP_FRAME_THREAD_PRIORITY=1` (7a861b7; larp's relay and frame threads above
  normal, priority only). The first two go on in our preset once one larp run shows their log lines and no crash.
- L1 done (helper, `C:\vt-pr\larp-amd`, branch `gellhorn`; audit of the source passed, release and diagnostics
  builds, four City1 boots with the players' settings, logs and pictures in `C:\vt-pr\larp-run`). Plain larp on this
  PC, boot 4 with a warm cache: middle frame 50.8 ms (19.7 fps), 18.5 fps standing; worst frame 2,316 ms; 1,835 of
  3,602 frames over 50 ms, 27 over 100 ms; the card 79 to 82 % busy; private memory 16.3 GB on this 16 GB PC (one
  8 s stall at 16.5 GB, so likely paging). Pictures right, interiors lit (`pics\20261206-151322`), a dark strip about
  16 px wide on the right edge. The first start held the menu 2,101 s for 60,619 pipelines on 4 workers (larp picks 4
  for 15 GiB of RAM), then about 25 min of world pipelines; a warm start holds it 34 s. Mesh pipelines are still made
  in play on a warm cache (12 waits of 0.25 to 2.7 s; "created from its blob" then "made (no blob)"). Boot 2 lost the
  device at world entry (0x887A0005 then 0x887A0006, exit -2005270523) while mesh pipelines were being made. So larp
  is slower here than our 0.2.0 (24 to 28 fps standing, other evening). Added to larp by L1: the `h` step of the input
  script (waits until larp frees the input), the card's busy share on the 5 s line, AMD guards in `dlss.rs` and
  `reflex.rs` (f5684f6), and `gellhorn\build.ps1`, `run-larp.ps1`, `score-larp.ps1`, `start.input`.
- L1's branch merged into ours (`gellhorn-port` d60ed74; the present-times line kept in the format our scorer reads).
  `run-larp.ps1` takes `-Target` and `-Source`, so one script boots plain larp or ours. Two helpers started on
  `gellhorn-port`, each in its own worktree: memory on a 16 GB PC (`mem16`, aim under 11 GB private) and the mesh
  pipelines made in play plus the device loss at world entry (`pipes`). One boot of ours with the CPU switches and
  512 MB of kept mips started.
- Our larp, one City1 boot (152323) with `LARP_SSE4A_PATCH=1`, `LARP_AUDIO_DECODE_THREAD=1`,
  `LARP_FRAME_THREAD_PRIORITY=1`, `LARP_KEPT_MIPS_MB=512`: all three switches log, no crash, picture right. Middle
  frame 53.6 ms (18.7 fps), worst 1,881 ms, 2,893 of 4,411 frames over 50 ms, 86 over 100 ms; private memory 16.4 to
  16.8 GB. The 5 s lines say why: 8,000 to 9,000 draws, frames 50 to 62 ms, **the card 78 to 88 % busy**, so about
  44 ms of card work a frame against about 35 ms on ReVIctory at the same spot (no ray tracing there). The card is
  the first limit on larp here, the CPU switches cannot show. A third helper started on the card's time (`card`,
  larp's `LARP_CARD_TIMES` sums first, then the cuts).
- The session ended with the three helpers (L1a to L1c) mid-work; their code was committed to their branches
  as it stood (`mem16` 97d9ed8, `pipes` c7fc70f, `card` a853e27, each untested in the game).
- **The card is not the limit after all.** The card helper's `LARP_CARD_TIMES` boot (153156, City1, about 54 ms
  frames) splits the graphics queue's 36.7 to 40.3 ms a frame: about 20 ms of draws, dispatches and the layer's
  own work, and 17 to 26 ms of the card idle between lists, which larp's busy share counts as busy: 10 to 17 ms
  waiting for a submission not yet sent (the CPU side), 6.4 to 7.3 ms behind a wait for the copy queue (uploads
  ahead of a submission), 2 to 4 ms after texture uploads and mip copies. So "78 to 88 % busy" was not 44 ms of
  work. The helper's `LARP_UPLOADS_ON_GRAPHICS=1` puts those uploads on the graphics queue so no host queue waits
  for the copy queue.
- The memory helper's report (154900): private 16.2 GB, working set 8.6 GB, up to 13,400 pages read in a second;
  the card's own memory 6,602 of a 6,728 MB budget, 1,815 MB of kept textures dropped in 30 s to stay under it;
  7.7 GB committed as write-combined buffers shared with the card (1.7 GB of it in RAM).
- larp upstream moved 52 commits to v1.1.12-amd (ce34809) since our pin: a host RAM floor before new card copies
  (#1162), unused mip and upload memory returned sooner (#1256), one cached pipeline recipe at a time (#1240), the
  stream budget lowered on its own under 10 GiB (#1122), an RDNA 2 world-entry ray-tracing crash fixed. Merged
  into `gellhorn-port` (e605e54) without conflicts, with the three helpers' branches, all their switches off
  unless set (fd06fdf). Its shader sources changed, so its first boot makes every pipeline again.
- Other ports on the same card (the `extreme` fork's notes, i5-12400F + RX 7600 8 GB + 32 GB RAM): larp
  1.1.6-amd about 32 real fps standing in the heavy city with the title's `lod_scale = 0.5`, against 28 for their
  ReVIctory fork; they found the CPU the limit and larp's F10 ray-tracing and texture options no help standing.
- Checkpoints on our larp (City1 boots, the three CPU switches and 512 MB of kept mips in each; baseline 152323:
  53.6 ms, 18.7 fps, 86 frames over 100 ms):
  - CP1 (155831), FSR at 0.5 instead of 0.667 and `LARP_TEXTURE_DETAIL=1`: 51.9 ms (19.3 fps), 69 over 100 ms,
    the card 73 % busy, picture right. Small, as the split above predicts: pixels are not the limit. Kept for now.
  - CP2 (160844), plus `LARP_UPLOADS_ON_GRAPHICS=1` and `LARP_CARD_TIMES=1`: 51.6 ms (19.4 fps). The copy queue
    wait is gone, but the uploads now take 11.2 to 11.6 ms a frame of the graphics queue themselves: they are bytes
    over PCIe 3.0 x8, and on the copy queue they overlapped. No gain; the switch stays off. The lever is the
    uploads' volume, not their queue.
  - CP3 (161526), plus the title's `lod_scale = 0.5` in larp's settings.ini (the `extreme` fork's setting): the
    title took 0.5 at the first apply, yet the draws stayed at a median of 8,137 a frame, 51.7 ms (19.3 fps). The
    title's LOD start-up writes 1.0 again, as found on ReVIctory (game-patch.md, route B). No gain; reverted.
  - The title's own values on the Series S (larp prints them now): the ray-traced shadows already low, `bvh_quality`
    low, GI and lighting medium, volumetrics and water at the console's own levels. Little left to cut there for a
    card doing about 20 ms of work.
  - Release builds compile out larp's debug lines, so the uploads' split by kind (`copy_line`: fed heap, buffer
    objects, taken buffers, pieces) needs a diagnostics build.
- CP4 (162106): the merged build (v1.1.12-amd with ours, fd06fdf), its first boot. The menu made every pipeline
  again in 2,064 s with 8 workers (`LARP_PRELOAD_THREADS=8`; 2,101 s with 4 in L1, so more workers buy nothing
  here). In the world 50.1 ms (20.0 fps), 15 frames over 100 ms, worst 887 ms, no device loss.
- CP5 (170021): the same build, warm: 51.3 ms (19.5 fps), 54 over 100 ms, worst 1,423 ms, the card 73 % busy. So
  v1.1.12 holds the frame (50.1 and 51.3 against 51.6 to 51.9) and is kept; its hitch counts vary between boots.
  Memory still about 16 GB committed: the title's heaps 4.3 GB (2.9 in RAM), the process heap 3.1 GB, write-combined
  buffers 7.6 GB (1.5 in RAM).
- **What holds the frame**: `C:\vt-pr\tools\thread-cpu.ps1` (each thread's share of a core over 10 s, with its
  start address) during CP5's world: the 14 busiest threads are all the title's own (start `+0x2215ea0` in the
  title image). One of them runs 74 to 92 % of a core, the next 56 to 60 %, twelve more 30 to 45 %; larp's own
  threads stay under 34 %. 9 to 11 of the 28 logical processors busy. So the title's main thread on this slow-core
  Xeon is the limit; the card waits for it (the 10 to 17 ms "not yet sent" above). Part of that thread's time may
  be larp's own code it calls (recording, system calls) and faults on title pages not in RAM (1.4 GB of its heaps
  out); a stack profile of that thread decides which (L1d).
- Two helpers done and merged into `gellhorn-port` (b490ea3, every switch off unless set): `LARP_LOD_HOLD` (keeps
  the title's LOD scale, small-object cull and vehicle bias at the asked values after its start-up resets them; the
  reason CP3's `lod_scale` did nothing), and five ports from other larp forks: larp PR #424's six `LARP_OPT_*` CPU
  cuts (kirksw), `LARP_HEAP_DEDUP` (large fed-heap ranges sent by changed 4 KiB pages), `LARP_COPY_RUNS_ORDERED`,
  `LARP_JOURNAL_INDEX`, `LARP_CLZERO_PTR_LOOP` (eyyun's PR #1386). Release build and tests pass. The finding of the
  forks' helper: no setting explains the `extreme` fork's 32 fps; its PC's single core is about twice ours.
- CP6 (183657), the release preset (`presets\larp-rx7600.txt`: everything above on, FSR at 0.5, textures one level
  coarser, `lod_scale=0.5` held, `LARP_PIPELINE_WAIT_MS=8`), warm cache, City1: **43.7 ms (22.9 fps)** against
  51.3 ms (19.5) in CP5; frames over 100 ms 10 against 54, worst 1,760 ms; the card 79 % busy; menu in 46 s, the
  world 55 s later. The hold put the title's 1.0 back to 0.5 (draws about 7,000 against 8,137); the dedup sends 4 to
  6 % of the large ranges announced. Pictures right, no crash, no device loss. Still under 0.2.0 standing in City1
  (24 to 28 fps); the owner asked for the release on larp anyway (2026-12-06 evening).
- House1 with the release preset: the device lost at world entry (0x887A0006) in 3 boots of 3, one of them with only
  CP5's switches, so not the new ports. With `LARP_D3D12_DRED=1` 2 boots of 2 pass (46.5 and 44.9 ms, interiors lit
  right); City1 with it 47.3 ms (21.1 fps), 3 frames over 100 ms. DRED goes into the preset; RESEARCH.md section 13.
- larp-base merged into main (3a117cc); launcher 0.3.0 tagged (89fcd34); the engine built for the release in
  `C:\pg-release-030`.
- After the release: the owner's save (emy, frame generation on) lost the device at world entry with DRED on and
  passed with it off (52.4 ms rendered). DRED is no cure; the owner said to keep it off; 0.3.1's preset drops it.
- The emy boot's counter showed the title's first clzero loop trapping about 30,000 times a second in the world.
  `LARP_CLZERO_PATCH` (ours, 1256da6 in `gellhorn-port`) patches each loop once into a `rep stosb` stub. City1 with
  it (194224): **41.9 ms (23.9 fps)** against CP6's 43.7, 2 frames over 100 ms, pictures right. The owner's play the
  same evening: 24 to 25 fps by the owner's count, "smooth". Into the preset and release 0.3.1.
- larp PR #1629 (`LARP_WAIT_SPIN_US`, vanya890), from the research helper's report: the one City1 boot with it and
  the clzero patch lost the device at world entry (194005). Parked on `park/wait-spin`; measure it alone later.
- The rest of that report, checked: no `rdpid` traps in our logs; HVCI already off; the RAM is 2 x 8 GB (two
  channels of four; the owner buys no RAM); the E5 v4 takes no turbo unlock (only v3 does); large pages do not fit
  in 16 GB; PR #1611 (scratch on the card) works on the card, which is not the limit. The kernel's Meltdown
  mitigation off is the owner's call (a security loss).
- 2026-12-07, the 40 ms wall (RESEARCH.md section 13, boots A to O): `LARP_MWAITX_PATCH` (ours) 40.8 ms against
  41.9; `lod_scale=0.35,small_cull_threshold=1.5` 39.9; `LARP_WAIT_SPIN_US=50` the same frame, frames over 50 ms 14 to
  32 against 30 to 45. Ruled out, several per boot: the card (FSR at a third gives the same 40.1 ms; the card is done
  0.3 ms after each present), RAM paging (2 GB free in play), `LARP_CORES=title` (44.4, worse), denormals (the title
  sets FTZ/DAZ), small buffers over the bus (already on the card), wake latency (spin 0/50/500/2000 us: 39.7, 39.5,
  40.3, 41.7), large pages (the owner granted "Lock pages in memory"; all 1,617 MB of the title's 2 MiB-page
  reservations right after a reboot: 39.9), the power plan (already Ultra Performance). What is left is the title's
  job graph at this Xeon's speed per core; larp 1.2.0 has no change there. Into release 0.3.2: the mwaitx patch, the
  wait spin, the 0.35/1.5 world detail, the window named Port Gellhorn.
- Release 0.3.2 published 2026-12-07 (tag on 0245aee, built and packed from a fresh clone in `C:\pg-release-032`,
  attestation and both signatures checked, `what_` 2 passed). Not tested in it: a save inside a house (House1).
- 2026-12-07 night, the hang at world entry (RESEARCH.md section 13): players on AMD under Windows 10 lost the device
  when the world first shows; House1 lost it in about 70 to 75 % of boots on 0.3.2. TdrDelay and DRED ruled out by the
  owner. Arms of House1 boots found it: ray tracing structure memory in larp's reserved buffers hangs this driver;
  with it whole 6 of 6 passed, positions or geometry whole did not help, no chunk went idle before the hang.
  `LARP_WHOLE` (ours, 849f607 in `gellhorn-port`) makes it whole on AMD by default. City1 cost none (40.1 against
  39.9 ms, 6.9 against 7.0 GB on the card).
- On top, five ports for the Xeon and 16 GB: larp PRs #1549 (DirectStorage workers capped by RAM, 4 not 28), #1277
  and #1640 (a quad-mask pipeline variant never holds the frame; `LARP_QUAD_VARIANT_WAIT` off), #1576, #1587 in part
  and #1447 (cuts in larp's threads). House1 3 of 3 (033130, 033411, 033645) and City1 39.9 ms (25.1 fps), 1 frame
  over 100 ms, with all of it. Into release 0.3.3. The arms' diagnostic switches stay in a stash, not in the patch.
- Release 0.3.3 published 2026-12-07 (tag on 72d457c, built and packed from a fresh clone in `C:\pg-release-033`,
  attestation and both signatures checked, `what_` 2 passed). A first tag pushed by mistake on 4db6dcb (the commit
  had failed) was deleted within a minute and its build cancelled before it made a draft.
- 2026-12-07 afternoon, release 0.4.0 work (RESEARCH.md section 13, "The first start"): our patch rebased on larp's
  AMD release 1.2.3-amd.2 (branch `gellhorn-123` in `C:\vt-pr\larp-123`, on top of `d33b40c7`), with #2233 and the
  menu's pipelines made on 12 threads on 16 GB while driver creations stay at 4 (cf0b9278 gives a crashed worker's
  place back). With the driver cache warm: 22.8 min on 4 threads, 11.2 on 12; cold on the new DXIL, about 23 min in two
  parts. The launcher's choosable shader cache folder merged (048dd78, 7807f84; 43 tests). City1 on the release build:
  39.2 ms (25.5 fps), 1 frame over 100 ms in 15 minutes, no device error, pictures right. House1 1 of 1 (140148).
- Release 0.4.0 published 2026-12-07 (tag on 4bda1fb, built and packed from a fresh clone in `C:\pg-release-040`,
  attestation and both signatures checked, `what_` 2 passed).
- 2026-12-07 evening, a player's report (launcher 0.3.3, two PCs under one Windows profile): an RTX 2080 Ti lost the
  card (0x887A0005) ten minutes into play with NVIDIA's shader heap at the driver's 512 MiB (larp's advisor said so)
  while 81,401 pipelines were made; an RX 6600 XT ended at the title's breakpoint after `dstorage: request failed:
  zlib … hr=0x8007000d` (bad bytes read; not the device loss 0.3.3 fixed). The log of the 2080 Ti holds steady at 9.3
  to 10 GB private, so the 24 GB "in use" players with 16 GB saw is commit, not a leak. The plan for 0.4.1 to 0.6.0
  is in the owner's private notes; the owner chose: 0.4.1 the launcher only, the engine fixes (larp #2378 sparse
  unmaps after copies, a DirectStorage re-read, RAM) in 0.5.0, and no release that makes players' shader caches
  start over without need (larp's translation cache key is the BLAKE3 of the translator's sources,
  `shader_cache.rs`, the package version and the translation switches; 1.2.4 changes the translator in 7 commits).
- Launcher 0.4.1 (da2baba): NVIDIA's shader heap read by `larp.exe nv-profile` and set from an administrator prompt
  (`--mb 2048`, 1024 on cards with 10 GB or less; `--remove` undoes it), reports with the last three logs, each with
  its start and end. 45 tests. The same engine as 0.4.0, so no cache starts over. Not run on an NVIDIA card here.
- Release 0.4.1 published 2026-12-08 01:11 UTC (tag on d2955d8, built and packed in `C:\pg-release-041`, attestation
  and both signatures checked, `what_` 2 passed).
- 0.5.0 engine, branch `gellhorn-050` (worktree `C:\vt-pr\larp-050`) on gellhorn-123, cherry-picks only, none in
  `larp-shader`, `shader_cache.rs` or `pipeline/`: #2378 sparse unmaps after copy writes, #2389 barrier scopes, #1774
  readback seqlock, #2537 realloc bookkeeping (its test needs mimalloc #2100, left out), #2248 title watchdog, #2231 mip
  reads, #2988 heap line in play.log, #1450 residency priorities, #1717 small GPU copies in shared heaps, #1230 empty
  lists not submitted (its test needs a mock we lack), #1557 fixed-function state dedupe, and the host RAM floor at 1/8
  of RAM (768 to 4,096 MiB; 2,048 on 16 GB). Ours: a DirectStorage request whose file bytes do not decode is read once
  more, and the log names the file. Left out: #1720-based de9b7f49 (missing base), #1448 present fast path (rewrites
  the retirement our `retire_release_at` uses; too risky for a crash-fix release), the preload-mode RAM cap (the
  launcher sets no named mode). larp-gpu and larp-hle tests pass (hle 207).
- 2026-12-07 night, boots of 0.5.0 (`boot-050.ps1` in the session scratchpad: `run-larp.ps1` with the release preset's
  values; the cache of `C:\vt-pr\larp-run` from 0.4.0): every boot loaded the pipelines in 16 to 32 s, so the picks
  keep players' caches. With #1230 and #1557 in, City1 lost the device at world entry twice (221442 without the
  preset's values, 221829 with them); without them City1 ran 180 s at 39.2 ms (25.5 fps), 13 frames over 50 ms, 1 over
  100 ms, 15.9 GB private against 16.2 GB on 0.4.0 (222148). #1230 and #1557 are left out (kept on
  `gellhorn-050-full`). House1 then lost the device at its first world frame (DXGI_ERROR_DEVICE_HUNG, 0x887A0006) in
  every boot: 0.5.0 (222645), 0.5.0 with `LARP_RESIDENCY_PRIORITY=0` and `LARP_HOST_RAM_FLOOR_MB=768` (222853),
  **released 0.4.0's own engine** (223031, `C:\pg-release-040`), and 0.5.0 with `LARP_WHOLE` on every class (223235).
  0.4.0 had entered House1 at 140148 with the same engine, cache and settings, so the world-entry hang is back on the
  1.2.3 base at some rate, or this PC's driver is worse after the night's first hang (not told apart: no reboot
  between). larp's RDNA 2 world-entry fix (d6fd4bfc) is already in the base.
- 2026-12-08, the hang's cause found by arms (RESEARCH.md, the 0.5.0 subsection of section 13): it is not what the
  first frames trace but when. Host RT off, every tracing dispatch dropped, or either half of the programs dropped:
  3 of 3 each. Empty TLAS, no build, ports off, all buffers whole, fast bind off, one queue, UAV barriers around
  tracing: all lost. 0.3.3 rebuilt: 2 of 3, so `LARP_WHOLE` only lowered the rate. Fix (gellhorn-050 387dc775):
  `LARP_RT_HOLD_FRAMES`, 60 frames on AMD, re-armed after 30 frames without tracing; `LARP_RAY_TRACING=off` as the
  way out. House1 8 of 8 with a hold (300 frames 3 of 3, 60 frames 5 of 5), 26.0 to 26.7 fps, light right after the
  hold; City1 040419 40.1 ms with the PC in use, no device error. The patch's `gellhorn/run-larp.ps1` had held the
  owner's user folder since 0.4.0; it now uses `$HOME` (b1fad8a8).
- Release 0.5.0 published 2026-12-08 (tag on 08c5d70, patch = gellhorn-050 b1fad8a8; built and packed in
  `C:\pg-release-050`, attestation and both signatures checked, `what_` 2 passed).
- 0.6.0, branch `gellhorn-060` on gellhorn-050 (580a0cd5): F11 turns frame generation on and off (`settings.rs`
  `toggle_frame_generation`, `overlay::note`), refused when `LARP_FRAME_GENERATION` is set, which `run-larp.ps1` does
  (clear it with `-Extra 'LARP_FRAME_GENERATION='` to try F11 there). City1 071854: FSR 2x on, 49 pictures a second
  shown, then off. Launcher: profiles (minimum, low, rx7600, standard, high; `settings::auto` by card and RAM), texture
  detail in settings.ini (the preset's `LARP_TEXTURE_DETAIL` line gone), the ray tracing switch, and the "By hand"
  variables (`extra`). 46 tests. Ray tracing off (RESEARCH.md, section 13): the drop mode lights wrong (065323,
  064910), empty TLAS + no build lost City1 at world entry (070228), the title's RT keys are already low on Series S
  (070657); so every profile keeps it on. Found: Windows variables never reach larp (`work::clean`), so 0.5.0's advice
  to set `LARP_RT_HOLD_FRAMES` there did nothing; the "By hand" box is the way.
- Release 0.6.0 published 2026-12-08 10:49 UTC (tag on 8c9cf32, patch = gellhorn-060 580a0cd5; built and packed in
  `C:\pg-release-060`, setup 7 min, attestation and both signatures checked, `what_` 2 passed, the published
  `update.txt` and `update.sig` the signed ones).
- 0.6.1, launcher only (owner: players must type nothing): after a run ends with 0x887A0005 or 0x887A0006 on an AMD
  card and one of larp's last two draw counts is under 1000, `play::change_after` sets `rt_hold=1`
  (`LARP_RT_HOLD_FRAMES=300`) for the next start, the time after `ray_tracing=off`; `last_change` names it on the Play
  page. The 42 lost-device runs of 12-07 and 12-08 had 0 or 1 in-world draw lines each. "By hand" says nothing there
  is needed to play. 47 tests. Patch unchanged, so no new engine download and the cache is kept.
- Release 0.6.1 published 2026-12-08 11:22 UTC (tag on b04b891; built and packed in `C:\pg-release-061`, setup 7 min,
  attestation and both signatures checked, `what_` 2 passed, the published `update.txt` and `update.sig` the signed
  ones). The 0.5.0 and 0.6.0 release notes now say nothing must be typed. Not tried on a real lost card: the rule was
  checked against the 42 logs, the wiring by the tests.
- 0.6.2, launcher only, from the pictures for the README (`--shots` in a home at `C:\pg-shots`, so no owner path shows):
  the Video page's profile row (six long choices) was wider than the window and pushed the Quality section left,
  cutting its words, since 0.6.0. `look::choice` now stacks the choices where a line has no room; checked in English,
  Portuguese and `--narrow`. The Controls page names F11. Ponytail review of 0.6.1: `own.reload()` dropped, the log
  read from its end without a Vec. New play.png (cut above the list of open programs), video.png and controls.png;
  saves.png is still right. The repository description says 0.6.1/0.6.2's launcher; its 20 topics are the limit.
- Release 0.6.2 published 2026-12-08 11:53 UTC (tag on 5d8e15b; built and packed in `C:\pg-release-062`, attestation
  and both signatures checked, `what_` 2 passed, the published `update.txt` and `update.sig` the signed ones).
  `C:\pg-shots` and `C:\Games\GTA VI` (an empty stand-in for the pictures) can go.
- 0.7.0, engine branch `gellhorn-070` on gellhorn-060 (b05bab50 lower values for `lod_scale`, `grass_lod`,
  `small_cull_threshold`, `manual_mip_bias` and water reflections; 6c429000 `upscaler_mode` potato, 0.25; 053a0a9d
  texture detail 3 levels down): the owner asked for this PC's best settings, an RDR2-style "potato" end, and a way to
  import settings. Launcher: seven profiles (potato, minimum, low, rx7600, standard, high, ultra) as columns of
  `settings::TABLE`, each written whole into settings.ini; a key with no line gets the profile's value at a start, so an
  update fills the world keys by itself. `settings::import` and the Video page's Import settings (a picked or dropped
  .ini, 256 KB at most, never `resolution` or larp's folders, Series S guard, Undo). City1 boots against the evening's
  baseline 134611 (23.1 fps, 359 over 50 ms): 133932 lod 0.25/cull 2/grass 0.5 24.8; 172522 Minimum 27.0 (64);
  173707 the new RX 7600 column 26.4 (12); 173147 Potato 29.9, the 30 limit (11); 174233 Ultra 19.7, 6,655 of 6,890
  MB. Disk C: ran full during the runs (crashed 135245); old release folders deleted with the owner's yes. Population
  density: no key, no tunable (the "Ped Population" group is wildlife), the scripts set it every frame; a hook into the
  title's population update would be needed (helper's scan tools in `C:\vt-pr\pop-scan`). 50 tests.
- Release 0.7.0 published 2026-12-08 21:25 UTC (tag on 267589f, patch = gellhorn-070; 15-minute run 175239: 26.5 fps,
  32 over 50 ms, no device error; built and packed from a fresh clone in `C:\pg-release-070`, attestation and both
  signatures checked, `what_` 2 passed, the published `update.txt` and `update.sig` the signed ones). The README
  picture came from `--shots` in `C:\pg-shots` (an empty `larp.exe` and an `engine.txt` with this patch's recipe).
