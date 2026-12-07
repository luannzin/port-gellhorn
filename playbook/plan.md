# The plan, in order

Decided on 2026-12-05 (evening) from backlog.md and the owner's answers (owner-decisions.md); changed on
2026-12-06 after the owner's first long play (below). The order puts the largest gain for the people who use the
launcher first, then stacks measured gains one on another, each shipped in a release as soon as it is verified.
Work that needs no game runs alongside the runs, in helpers' worktrees; everything that needs the owner at the
PC is gathered into one session.

How every step ends: the measured result in RESEARCH.md, the row's status in backlog.md, the numbers in README.md
and README.pt-BR.md, the GitHub description if the headline number moved, a push to main, and a release when the
step changed what users get. Progress is noted in progress.md as it happens.

## The engine moves to larp-amd (2026-12-06, afternoon)

The owner's decision, after the survey and a day of small ports: the engine base moves from ReVIctory to CNF
larp's AMD channel (gamingwithhomie/larp `origin/amd-test`, pinned at 2a5bc74, GPL-3.0-or-later). larp has the
three pieces our ReVIctory engine lacks, each weeks of work here: the heap feed (no page guards, no CPU diffing),
host ray tracing (interiors lit right), and every pipeline made at the menu (no pipeline hitches in play). Its
small fixes ported one by one gave almost nothing on this PC (AVX2 0.006 ms a frame; its early list 93 % inside
ours). The owner wants results, many helpers at once, and no long run campaigns.

| Step | What | Who | State |
|---|---|---|---|
| L1 | larp built from source on this PC after an audit of its build scripts and binaries (no NVIDIA file loaded or shipped, no prebuilt exe); a run script with this PC's settings (Series S, FSR quality, frame generation off, 8 GB, the 33.3 ms cap, City1); one boot and its numbers | helper | done: 18.5 fps standing, 50.8 ms middle, 16.3 GB private on 16 GB, mesh pipelines still made in play, one device loss at world entry; merged into `gellhorn-port` (d60ed74) |
| L1a | larp to fit a 16 GB PC (aim under 11 GB private, no paging) | helper, then lead | helper stopped at a session's end; its memory map (`LARP_MEMORY_REPORT`) merged; upstream v1.1.12-amd's RAM fixes merged (fd06fdf), first boot CP4 under way |
| L1b | No pipeline made in play on a warm cache; the device loss at world entry | helper, then lead | done: the device loss at world entry is ray tracing structure memory in reserved buffers; `LARP_WHOLE` makes it whole on AMD (849f607), House1 6 of 6; release 0.3.3 |
| L1c | The card's time per frame | helper, then lead | done as a finding: the card does about 20 ms of work a frame; the rest of its "busy" share is waiting for the CPU (10 to 17 ms) and for uploads (about 7 ms behind the copy queue, 11 ms when on the graphics queue). Card-side cuts (FSR 0.5, textures, the title's settings) gave at most 1.7 ms (CP1 to CP3) |
| L1d | The title's main thread (74 to 92 % of a core, the limit, CP5): a stack profile of it (`LARP_STACKS` at many times, or the stacks sampled from outside) splits title code, larp code it calls and page faults; then, in order of sure gain: keep the title's heaps in RAM (larp's own RAM: 3.1 GB process heap, 846 MB of kept translations), cut larp's code on that thread, then the uploads' volume by kind (diagnostics build) | lead | next |
| L2 | Our own engine work that larp lacks, ported onto larp, one commit each (inventory first: crash fixes, hitch counter, keyboard and mouse, Series S and 8 GB settings) | helper | done: range allocator fix, hitch counts, save profiles (6ff41ff, fefa914, 22f1d1c) |
| L3 | Launcher and setup on larp: the variables mapped to `LARP_*`, setup builds larp at the pinned commit with `patches\larp-rx7600.patch`, players' saves and settings kept, NVIDIA files left out, the crash-choice test restated, README draft | helper | done (`larp-base`, 4 commits, 37 tests); merged at 0.3.0 |
| L4 | Join L1 to L3, one boot each in the city and the house (frame, hitch counts, pictures), the owner's play; it must beat 0.2.0 (24 to 28 fps standing in City1) | lead, owner | CP6 with the release preset: 22.9 fps standing in City1 (43.7 ms, 10 frames over 100 ms), pictures right; under 0.2.0 standing, released anyway at the owner's word (2026-12-06). The owner plays it with `C:\vt-pr\tools\play-larp.ps1` |
| L5 | Release 0.3.0 on larp (with keyboard and mouse, so 0.2.1 folds into it) | lead | done 2026-12-06 (89fcd34) |
| L6 | Release 0.3.1: `LARP_CLZERO_PATCH` (41.9 against 43.7 ms in City1), DRED off again | lead | done 2026-12-07 (a023ce0) |
| L7 | `LARP_WAIT_SPIN_US` (larp PR #1629) alone, City1 and House1, two boots each against the same evening's baseline (parked on `park/wait-spin`, one boot with it lost the device) | lead | done: 50 µs in release 0.3.2 (frames over 50 ms about halved, the frame the same) |
| L8 | Release 0.3.3: the world-entry device loss fixed in larp (`LARP_WHOLE`), five ports for the Xeon and 16 GB (#1549, #1277, #1640, #1576, #1587 in part, #1447) | lead | House1 3 of 3, City1 39.9 ms; released 2026-12-07 |
| L9 | Release 0.4.0: larp 1.2.3-amd.2 (`dfb8574`) as base, #2233, pipelines made on more threads at the menu with driver creations capped, the launcher's choosable shader cache folder | lead, helper | first start about 23 min (34 to 35 before), City1 39.2 ms over 15 min, House1 1 of 1; released 2026-12-07 |

Parked on the ReVIctory engine: `up6`, `smooth1` (the smoothness switches, the sweep without a drain),
`diff-avx2`, `early-list`, the interior stand-in tuning (N3 to N6, N8). They stay in C:\vt-pr\up5 for reference.

## What changed on 2026-12-06

The owner played the open world on the up5 diagnostics build (2026-12-05, about 22:00 to 23:40), the 1080p
picture stretched to the 2560x1440 desktop:

- It is playable and looks good stretched.
- **The city runs 15 to 20 real frames a second** (about 30 with the driver's frame generation). The goal of
  33.3 ms is 2 to 3 times away there, against 1 ms in the cell. The city is now where the frame is judged.
- **Drops and hitches** make it feel like stutter, not a smooth game. A middle frame number alone no longer
  judges a step: the hitch count does too.
- **Interiors are lit wrong**: too bright or black. Our preset adds no light where rays miss
  (`VICTORY_AMBIENT=bounds`), and every ray misses: the structure builder is off, and turning it on costs about
  40 ms a frame (`docs/fork-ray-tracing.md` in up5). The fix is the stand-in tuned in interiors, not real rays.
- **Three abnormal ends** in one evening (`crashes.log`): one hang of 20 s at frame 1659 ended by the title's
  own break (0x80000003 at `+0x2219650`, its thread start at `+0x2215eca`, near larp #55's watchdog at
  `+0x2215c35`), and two device resets (0x887A0007) with `VICTORY_RELAY=1`.
- The owner's progress is in a save profile of its own (`save-profiles/`), so the cell stays in `saves/`. A test
  copy of the city save, `City1`, is booted with `VICTORY_SAVE_PROFILE=City1`; backups in `C:\vt-pr\saves-spots`.

So: the city's first measurements go before the slow state (G1), smoothness and interior light become steps of
their own, and the crash work grows.

## Release 0.2.0: the 0.5.0 engine for everyone

0.1.1 gives 22 frames a second in the first room; our 0.5.0 copy gives 29 in the middle (34.3 ms). Moving users
to it is the largest gain we can hand out today, and it carries the crash fixes for issue #3.

**Done 2026-12-06**: published (https://github.com/luannzin/port-gellhorn/releases/tag/v0.2.0), issue #3
answered, description and READMEs brought to it.

| Step | What | Game needed | Backlog |
|---|---|---|---|
| R1 | Crash fixes on branch `crash-fixes` (larp #103's guard, ReVIctory #153, c8e29fa checked, the B20 items): checks and tests, review the diff line by line, ponytail review, merge into the release branch | no | B52, B20, B55 |
| R2 | Launcher: the Detail option fixed (text and behaviour, default "Like the console"); its preset brought to today's measured settings; `VICTORY_NATIVE_FP16` and `VICTORY_SHADER_OPT=63` into `play-rx7600.ps1`; `matrix22.ps1` keys cut to `30:Enter` | no | B53, B41, B40 |
| R3 | `patches\rx7600.patch` regenerated against ReVIctory v0.5.0 (44406e7) from up5 plus R1; `setup.ps1`'s base commit; the launcher's engine commit; the patch checked on a clean worktree | no | B42 |
| R4 | Plain build with `--features keys`, by turns against the diagnostics build (2 and 2), **in the city and the cell**, pictures, 15 minutes in the city in one run with the hitch count | yes, no driving | B8, B35 |
| R5 | Release 0.2.0: version bump, build and pack from a fresh clone, signatures, notes shown in the chat; a reply on issue #3 quoting the release (the owner passed "Gone Fishing" on this engine, 2026-12-06); the GitHub description and both READMEs brought to the release | no | — |

## After 0.2.0: the next steps (2026-12-06, late morning)

The owner, after the release: interiors still wrong, and in play the frame rate swings a lot and hitches, which is
the worst of it now. larp (by cnf) is the most stable port today; port its fixes. Everything finished goes to
main; helpers apply fixes in parallel, each in its own worktree from `up6`.

| Step | What | Who | State |
|---|---|---|---|
| N1 | `up6`: up5 plus `crash-fixes`, `hitch`, `kbm` in one measuring build (`C:\vt-pr\wt-up6`, `C:\vt-pr\up6-target\diag\victory.exe`); the runs move to it | helper | built, tests pass (ef1030d) |
| N2 | The public patch from `up6` into main (hitch fields, keyboard and mouse off by default), checked on a clean 44406e7 | helper, then lead | done (d6a083d) |
| N3 | **Smoothness**: a ranked plan of causes and fixes for the swings and hitches from all our notes, the code's pacing paths, larp's way; then one helper per fix, each A/B inside one run, scored by worst frame and over50/over100 | helpers, lead runs | plan under way |
| N4 | **larp's fixes**: the survey of other ports ranks what to port; one helper per item from `up6`: the sweep without a drain (5b29228), the AVX2 compares (6f1b3f4), the crash settings check; even pacing (fb0a3f0) with N3's present-wait | helpers | survey done, helpers started |
| N5 | **Interior light** (C4): the house (`House1`, black where the sun does not reach) with one stand-in knob a run and pictures; then a dark and a bright interior, then the preset | lead runs | runs under way |
| N6 | `VICTORY_GUARD_HOT=60` pictures in the house and the city, then the preset | lead runs | in the same batch |
| N7 | Release 0.2.1: keyboard and mouse with its launcher row, the owner's five-minute play; with N5 and N6 if they are done | helper, owner, lead | launcher row in main (335107b); the owner's play next |
| N8 | Whether the second screen, the window not in front or the mute change the frame (the cell gave 37 ms in tonight's runs against 35.0 before) | lead runs | after N5 |
| N9 | The owner's play on `up6` with the hitch counter, for the drops while moving | owner | when the owner has time |
| N10 | The launcher's Video picture without the Detail row, once the launcher runs 0.2.0 here | lead | open |

## The city first (new, 2026-12-06)

| Step | What | How it is tested | Backlog |
|---|---|---|---|
| C1 | **City baseline**: two boots of `City1` with no driving, one Enter, the stats lines and `VICTORY_PANEL_LOG`; pictures in the first to see the spot. Splits the frame into the card's time and the threads', counts presents over 150 ms and what the second boot's pipeline cache changes | boot, boot | B56 |
| C2 | **The hitch counter**: every stats line also gives the line's worst frame and its count over 50 and 100 ms, without the overlay; the scorer reads them | read, one boot | T5 |
| C3 | **Stutter by its cause**, as C1 and C2 show it: pipelines made while playing (`VICTORY_PIPELINE_WAIT_MS=5` live, B21), texture uploads (`VICTORY_HEAP_TEXTURES_PIECE_MS=4`, B21), the title's streaming threads (B38, B51), memory (B50) | A/B in one run where live, else turns; the hitch count first, the middle second | B21, B38, B51, B50 |
| C4 | **Interior light**: the stand-in's share (`VICTORY_AMBIENT` bounds, 0.3, 0.5) by turns in an interior, pictures; then the GI choice (G2) judged in the same interior | pictures, then the frame | B36, B3 |
| C5 | **The city's limit** decides the gains' order: if the card is the limit, G2 to G5 first; if the threads, B37 and the recompiled functions | read C1 | B37 |

## Release 0.2.1: keyboard and mouse

Built in a helper's worktree while the gains below are measured; it touches input, not the frame. Key pictures
in the title's prompts first, then click to capture the mouse, keyboard driving, a 1:1 mouse camera and the
wheel in menus (B54). The owner plays five minutes and judges it before the release.

## Then the gains, stacked

Each row goes into the preset when it wins by its own counter, and the next row is measured on top of it. Every
row is measured in the city (the frame and the hitch count) and checked in the cell. A release follows each row
that moved the frame or fixed something.

| Step | What | How it is tested | Expected (basis) | Backlog |
|---|---|---|---|---|
| G1 | The slow state: `VICTORY_CARD_AWAKE=turns` first (2 runs, zero code), then the probe (`VICTORY_CARD_PROBE`, up to 6 runs), then its fix (clocks, bus or placement) | A/B by turns marks; probe lines | up to 3 ms in slow runs, about 2 in the middle (M: 5 of 41 runs fast, cell) | B2, B1, B6, B7, B23 |
| G2 | Cheaper GI: nort against `globalIlluminationQuality=0` against the preset, the faster one in, if interiors stay right (C4) | turns of three, pictures | 1 to 3 ms (G) | B3 |
| G3 | The picture traded for frames: quality levels one step down, FSR Balanced and Performance, as launcher choices | turns; `expected_render` in the log | 1 to 3 ms (M: pixels are a fifth of the card's time) | B18, B46 |
| G4 | The title's stream budget with its categories, windows up to 3 GB | boots by turns, the memory line first | about 1 ms per 0.5 GB freed (G) | B47 |
| G5 | pc8: the title's own settings for this card (typed stores, `VICTORY_TITLE_AB` for live swaps) | memory line, then frame; pictures | 2 to 3.5 ms if 0.9 GB is freed (G) | B19 |
| G6 | The indirect-argument budget off, then the clamp and barrier work | lab, then A/B or turns | 0.75 to 1.4 ms (M: lab) | B4, B17, B22, B27 |
| G7 | Room on the card: accounting, levels on demand, windows that take room later, the 174 MB block fed at the title's write events, geometry on the card | memory line, lab, turns | 1 to 3 ms (G) | B5, B10, B11, B13, B50 |
| G8 | Shader work in one batch: skinning for ray structures skipped, Wave32 done right, upstream FP16 passes, loop exits, mesh split | count changed translations, lab A B A, pictures | 0.5 to 3 ms together (G) | B12, B49, B14, B15, B16 |
| G9 | The rest of the backlog by rank: half-rate passes, dead-output passes, merged indirect calls, translator cuts | as each row says | (G) | B26 to B34 |

## The owner's one session at the PC

The city save is done (2026-12-05). Still wanted, when the owner has time, in one sitting:

1. A save inside an interior that went too bright or black, and one in the street by day if `City1` is not.
2. Play to just before "Gone Fishing" and save there, then play the mission once on the 0.2.0 engine (the crash
   test of issue #3).
3. Stand still at each spot for one lab recording.

## Alongside, no game needed

| What | Why | Backlog |
|---|---|---|
| The run ledger, the scorer joined to A/B phases and `[gpu]` counters, rescoring old logs for shorter runs | every later step costs less | T1 to T4 |
| Pull requests upstream for our fixes, each text shown first | others gain, the project gets known | B44 |
| Notes kept current: RESEARCH.md, this folder, progress.md, the README numbers, issue #3 | rule 8 | — |

## How the PC is shared

Game runs and builds never overlap: both take the mutex `port-gellhorn-run` (`run-game.ps1` for runs,
`C:\vt-pr\tools\locked.ps1` for builds and tests). Helpers work in their own worktrees and target folders, never
in `C:\vt-pr\up5`, whose diagnostics build is the one the runs use. Test runs are muted and on the second
monitor (owner, 2026-12-06).

## Before a release

1. The diff reviewed (ponytail review on code), the patch applied to a clean worktree of its base.
2. The plain build measured against the last release by turns; pictures checked for faults; one run of 15
   minutes without a device error.
3. Version bumped in `launcher/Cargo.toml` and `Cargo.lock`; built and packed from a fresh clone on the exact
   commit that gets the tag (`launcher/README.md`, "Make a release"); signatures checked.
4. Release notes in the chat when published: what changed, the measured numbers, what is untested.
