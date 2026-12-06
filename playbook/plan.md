# The plan, in order

Decided on 2026-12-05 (evening) from backlog.md and the owner's answers (owner-decisions.md). The order puts the
largest gain for the people who use the launcher first, then stacks measured gains one on another, each shipped
in a release as soon as it is verified. Work that needs no game runs alongside the runs; everything that needs the
owner at the PC is gathered into one session.

How every step ends: the measured result in RESEARCH.md, the row's status in backlog.md, the numbers in README.md
and README.pt-BR.md, the GitHub description if the headline number moved, a push to main, and a release when the
step changed what users get.

## Release 0.2.0: the 0.5.0 engine for everyone

0.1.1 gives 22 frames a second in the first room; our 0.5.0 copy gives 29 in the middle (34.3 ms). Moving users
to it is the largest gain we can hand out today, and it carries the crash fixes for issue #3.

| Step | What | Game needed | Backlog |
|---|---|---|---|
| R1 | Crash fixes on branch `crash-fixes` (larp #103's guard, ReVIctory #153, c8e29fa checked, the B20 items): review the diff line by line, ponytail review, merge into the release branch | no | B52, B20 |
| R2 | Launcher: the Detail option fixed (text and behaviour, default "Like the console"); its preset brought to today's measured settings; `VICTORY_NATIVE_FP16` and `VICTORY_SHADER_OPT=63` into `play-rx7600.ps1`; `matrix22.ps1` keys cut to `30:Enter` | no | B53, B41, B40 |
| R3 | `patches\rx7600.patch` regenerated against ReVIctory v0.5.0 (44406e7) from up5 plus R1; `setup.ps1`'s base commit; the launcher's engine commit; the patch checked on a clean worktree | no | B42 |
| R4 | Plain build with `--features keys`, by turns against the diagnostics build (2 and 2), pictures, 15 minutes in one run | yes, no driving | B8, B35 |
| R5 | Release 0.2.0: version bump, build and pack from a fresh clone, signatures, notes shown in the chat; answer on issue #3 that the fixes are in, untested in that mission here | no | — |

## Release 0.2.1: keyboard and mouse

Built while the gains below are measured; it touches input, not the frame. Key pictures in the title's prompts
first, then click to capture the mouse, keyboard driving, a 1:1 mouse camera and the wheel in menus (B54). The
owner plays five minutes and judges it before the release.

## Then the gains, stacked

Each row goes into the preset when it wins by its own counter, and the next row is measured on top of it. A
release follows each row that moved the frame or fixed something.

| Step | What | How it is tested | Expected (basis) | Backlog |
|---|---|---|---|---|
| G1 | The slow state: `VICTORY_CARD_AWAKE=turns` first (2 runs, zero code), then the probe (`VICTORY_CARD_PROBE`, up to 6 runs), then its fix (clocks, bus or placement) | A/B by turns marks; probe lines | up to 3 ms in slow runs, about 2 in the middle: the goal itself (M: 5 of 41 runs fast) | B2, B1, B6, B7, B23 |
| G2 | Cheaper GI: nort against `globalIlluminationQuality=0` against the preset, the faster one in | turns of three, pictures | 1 to 3 ms (G) | B3 |
| G3 | The picture traded for frames: quality levels one step down, FSR Balanced and Performance, as launcher choices | turns; `expected_render` in the log | 1 to 3 ms (M: pixels are a fifth of the card's time) | B18, B46 |
| G4 | The title's stream budget with its categories, windows up to 3 GB | boots by turns, the memory line first | about 1 ms per 0.5 GB freed (G) | B47 |
| G5 | pc8: the title's own settings for this card (typed stores, `VICTORY_TITLE_AB` for live swaps) | memory line, then frame; pictures | 2 to 3.5 ms if 0.9 GB is freed (G) | B19 |
| G6 | The indirect-argument budget off, then the clamp and barrier work | lab, then A/B or turns | 0.75 to 1.4 ms (M: lab) | B4, B17, B22, B27 |
| G7 | Room on the card: accounting, levels on demand, windows that take room later, the 174 MB block fed at the title's write events, geometry on the card | memory line, lab, turns | 1 to 3 ms (G) | B5, B10, B11, B13, B50 |
| G8 | Shader work in one batch: skinning for ray structures skipped, Wave32 done right, upstream FP16 passes, loop exits, mesh split | count changed translations, lab A B A, pictures | 0.5 to 3 ms together (G) | B12, B49, B14, B15, B16 |
| G9 | The rest of the backlog by rank: half-rate passes, dead-output passes, merged indirect calls, translator cuts | as each row says | (G) | B26 to B34 |

## The owner's one session at the PC

Batched so the owner drives once. When the owner has time, in one sitting:

1. Play past the prologue and save at a street by day, downtown, and before a short drive.
2. Play to just before "Gone Fishing" and save there, then play the mission once on the 0.2.0 engine (the crash
   test of issue #3).
3. Stand still at each spot for one lab recording.

After it: spot sets under `C:\vt-pr\saves-spots`, the first boot with a swapped save, and from then on every
step above is measured in the cell and in the street (B9, B36, B38, B21, B51, the street half of pc8).

## Alongside, no game needed

| What | Why | Backlog |
|---|---|---|
| The run ledger, the scorer joined to A/B phases and `[gpu]` counters, rescoring old logs for shorter runs | every later step costs less | T1 to T4 |
| Pull requests upstream for our fixes, each text shown first | others gain, the project gets known | B44 |
| Notes kept current: RESEARCH.md, this folder, the README numbers, issue #3 | rule 8 | — |

## Before a release

1. The diff reviewed (ponytail review on code), the patch applied to a clean worktree of its base.
2. The plain build measured against the last release by turns; pictures checked for faults; one run of 15
   minutes without a device error.
3. Version bumped in `launcher/Cargo.toml` and `Cargo.lock`; built and packed from a fresh clone on the exact
   commit that gets the tag (`launcher/README.md`, "Make a release"); signatures checked.
4. Release notes in the chat when published: what changed, the measured numbers, what is untested.
