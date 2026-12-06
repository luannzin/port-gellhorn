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
- Owner: "Gone Fishing" passes on the up5 engine (issue #3's crash). Release 0.2.0 goes out as soon as plan.md's
  "Before a release" holds; then the issue gets a reply quoting it, and the GitHub description and README are
  brought to the release.
