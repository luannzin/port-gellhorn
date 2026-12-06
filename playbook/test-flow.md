# Test flow

How to turn an idea into a measured answer with the fewest runs. The owner drives; we start only runs that
need no input past the menu keys (README.md, rule 1).

## Before anything

1. **Name the counter** the change should move first: the card's work (lab), the submitting thread's wait for
   the card, the title's preparing time, the memory line (windows on the card, holes, textures without room),
   or the frame. Judge the change by that counter; the frame second.
2. **Pick the cheapest step that can move it** (table "Which step answers which question" below).
3. **Read the switch's path**: where it is read (once at start, or live), whether `play-rx7600.ps1` or the
   GpuOpt block already sets it, whether the translator's cache key changes.
4. **Build at Idle priority**, the diagnostics build, never while the game runs. If the translator or a shader
   default changes: make the shader set (`*-shaders` variant, about 6 minutes) and one warm-up run that is not
   a result.
5. **For a translator change, count the programs whose translation changes** before the lab (`victory shaders`
   reports it; larp #247 checked that of 26,084 programs only the targeted ones changed). A change aimed at one
   shape that changes thousands of programs is a bug or a cost; bump `TRANSLATOR_VERSION` when any changes.

## The steps

### 1. Lab first, for card-side questions (no game)

- Record once, then replay: `victory replay <capture> --compare --awake --loops 9` against
  `C:\victory-captures\cell5\capture-1`; retranslate with `shader-lab.ps1`, read passes with `detail-diff.ps1`.
  `--image` for the picture of that frame.
- Answers: the card's work per pass and per frame, the frame's picture.
- Does not answer: the submitting thread, streaming, stutter, fast or slow state, anything over many frames.
- Noise: up to 1 ms between replays of one set (RESEARCH.md:1547-1548). Run A, B, A; keep the middle. Read
  "the card's work alone", not the lab's frame (its frame has copies the game never makes).
- Time: minutes, mostly retranslation.
- Only winners go to a game run; the evening's winners share one confirming run set.
- Expect less in the game than in the lab: the RDNA3 fork's replay put two switches at 3 to 5 times what its
  game runs showed (their `docs/my-pc/README.md:226-230`, RX 7900 XTX). The game run is the judge.

### 2. Live A/B inside one run

- `VICTORY_AB=<seconds>,<switch>[,<switch>...]`: up to 8 switches, `A+B` as one group, every combination in
  turn; each phase logs frames, mean, middle, p90 and draws; the first second of a phase is left out
  (`ab.rs`). Both sides share the run's fast or slow state, so one run decides.
- Only switches the layer reads live can go in `VICTORY_AB`; check `ab.rs` and the switch's reader first. A
  switch read once at start (kept in a `OnceLock`, for example) cannot; give it a `turns` mode like `VICTORY_CARD_AWAKE=turns` (20 s on, 20 s off, the
  log marks each change) or make it live.
- Small effects: 1 or 2 switches a run (4 phases). Screening: up to 3 (8 phases).
- Wire every new thread-side switch into `ab.rs` from the start.
- Score each phase by its own counter too, not only the frame: join the `[gpu]` lines to the phase marks by
  time (not built yet; backlog T2).
- Write the gap as the mean of the pair differences with its spread (for example 27 pairs of 5 s:
  -0.26 ± 0.19 ms, the RDNA3 fork's runs 13 and 14). A spread as large as the gap asks for a second run.

### 3. Runs by turns, for switches read at load

- A, B, A, B, each a boot. Sort each run into fast (median 33.0 ms or less) or slow (34.5 or more) with
  `run-medians3.ps1`; a run between the two (33.5 to 33.9 ms happen) is counted apart. Compare A and B only
  inside one state. Stop when each side has 2 runs in the same state;
  at most 8 runs.
- With one fast run in eight (5 of 41 on 12-04 and 12-05), most pairs will be slow against slow; that is fine.
  Say in the write-up which state each run was in.

### 4. Pictures

- A run with `-pics` (`VICTORY_CAPTURE`) is a run of its own: it adds about 8 ms to the submitting thread.
- One picture run per evening for every switch proven that evening. Look at the inmate's shirt (orange, with
  its letters) and the cell's window in every picture run.
- Every change that alters the picture waits for the owner's judgement (owner-decisions.md).

### 5. Cutscene, for questions about the submitting thread

The prologue cutscene needs no input and comes back every boot. It is bound by the submitting thread, so it shows
gains the cell hides. Score it as its own window.

### 6. Open-world spots (needs the owner)

- The owner plays to a spot and saves; we keep one set of `saves` and `storage` per spot and restore it before
  each run (below). Then the same no-input boot as in the cell.
- One lab capture per spot (`VICTORY_RECORD`, `VICTORY_RECORD_AT=300`, or create `<folder>\go`), so card-side
  questions in that spot go back to step 1.

## Run length and scoring

- `run-game.ps1` takes the mutex `port-gellhorn-run`, waits until no victory process runs, sleeps 5 s, starts
  `play-rx7600.ps1 -Log -SkipIntro` hidden and closes it after N seconds: 330 s by default, 420 for A/B and
  recording, 500 for `-first`, 900 for `-long`.
- `run-medians3.ps1`: the middle of the `[gpu]` fps lines over the last 120 s, the last 8 s left out.
- One run read steady about 2 min 48 s after launch (170052). Before shortening runs, rescore the old logs with
  the window starting at the first steady line and check the middles do not move. No game needed for that.
- A run with pipelines still being made is not a result. Under 5 % on the frame reads as nothing unless its own
  counter moves.

## The run ledger

One line per run, in RESEARCH.md's write-up of the evening and, once built (backlog T3), in a ledger file under
`C:\vt-pr\tools`: date and time stamp, build (commit), variant, switches, spot, cache warm or cold, fast or slow,
middle, the counter named before the run, other use of the PC. RESEARCH.md stays the narrative.

## How many runs decide

| Kind | Decides when |
|---|---|
| Lab | 3 replays of each side, A B A; the gap larger than 1 ms or repeated in every pair |
| Live A/B | one run of 330 to 420 s; the side ahead in most neighbouring phase pairs; a second run if the gap is under 0.3 ms |
| Turns | 2 runs of each side in the same state, at most 8 runs |
| Something called fixed (the slow state) | 6 runs in a row each at 33.0 ms or less, their middle 32.5 or less; by chance under 0.2 % |

## Time per kind of question

| Kind | Steps | Wall time |
|---|---|---|
| Card side (pass, barrier, shader) | build, retranslate, lab A B A; the game run shared by the evening's winners | 5 to 10 min, plus a share of one run |
| Live switch | build, one A/B run of 7 min; pictures once an evening | about 10 to 17 min |
| Read at load | build, 4 to 8 boots of 6 min, sorted by state | 30 to 55 min |
| Shader default | build, shader set 6 min, warm-up run 6 min, then as above | 45 to 70 min |
| Open world | restore a spot set (under 1 min), then as above | as above, once a spot exists |

## Which step answers which question

| Question | Step |
|---|---|
| A pass or shader cheaper on the card? Same picture? | 1, or 1 on a spot's capture |
| The submitting thread or the title's threads cheaper? | 2, 5 |
| Memory placement chosen at load | 3 |
| Streaming, stutter, traffic, density | 6 |
| Right over many frames? | 4 |

## Spot saves (needs the owner's yes for each point)

1. One-time backup, game closed: copy `C:\vt-pr\updata\7952987A\saves` and `...\storage` to
   `C:\vt-pr\saves-spots\cell-<date>\`. Keep sets under `C:\vt-pr`, outside `%LOCALAPPDATA%`.
2. The owner plays to a spot and saves, closes the game; copy `saves` and `storage` to
   `C:\vt-pr\saves-spots\<spot>\` with a `spot.txt` (date, save title, build, place).
3. Before each run, only with no victory process and the mutex free: mirror the spot's `saves` and `storage`
   into `C:\vt-pr\updata\7952987A\`, then check blob sizes against the set.
4. The owner's own play must not use the test data folder, or is saved as its own set after each session: a
   mirror restore erases newer progress.
5. If a whole-folder swap misbehaves, swap only the `SARC*` containers.

Spots, in order: the cell (have it), a street after the prologue by day, downtown, beside traffic if a save
restores there. Whether the title boots into the newest save with today's keys is not known: the first spot boot
answers it.

Third-party saves: none found on 2026-12-05. Any would be untrusted data read by the title's parser, and no tool
that comes with one is run. The owner's own saves are the source.
