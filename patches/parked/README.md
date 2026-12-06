# Parked work on the ReVIctory engine

The engine moved to larp on 2026-12-06 (`playbook/plan.md`). These are the branches of the ReVIctory engine copy
(`C:\vt-pr\up5`) whose changes are in no release patch, kept here so nothing is lost if the local copy is. Each is
a plain diff against the commit named, made with `git diff --binary`. None is applied by `setup.ps1` or the
launcher. Results are in RESEARCH.md and `playbook/progress.md`.

| File | Branch, base | What | State |
|---|---|---|---|
| `revictory-smooth1.patch` | `smooth1` on `up6` bc9288f | A/B names and hitch counts per phase (`smooth-ab`), a waitable swap chain and larp's even pacing (`present-wait`), larp's sweep without the GPU drain (`sweep-no-drain`); all off by default | built, its city runs stopped by the move to larp |
| `revictory-diff-avx2.patch` | `diff-avx2` on `up6` bc9288f | larp's AVX2 compares for the refresh (`VICTORY_DIFF_AVX2=1`) | built, about 0.006 ms a frame here; parked |
| `revictory-early-list.patch` | `early-list` on `up6` ef1030d | larp's early pipeline list (`VICTORY_EARLY_LIST=<file>`) | built, adds about 140 pipelines here; parked |
| `revictory-slow-state.patch` | `slow-state` on `keep/up5-split` 18fcf43 | the card's own speed probe at each stats line (`VICTORY_CARD_PROBE=1`) | built, for the slow state (G1) |
| `revictory-xmem-watched-alloc.patch` | `xmem-watched-default-alloc` on 925ac0a | big `XMemAllocDefault` blocks from write-watched memory (`VICTORY_ALLOC_WATCHED_KB`) | 2026-12-01 experiment |
| `revictory-wt-h1-20261204.patch` to `-h4-` | `keep/wt-h1-20261204` to `-h4-` on their parent (the patch of 2026-12-04 on 925ac0a) | four helpers' experiments of 2026-12-04: the card's steps on the submit thread (h1), sends staged behind the queue (h2), indirect batches and shader lowering (h3), the card kept awake (h4) | measured or set aside that night (RESEARCH.md, section 11) |

Also kept as a local branch only: `keep/up-fe76ea0`, one test line on the older merged engine (631b2ed).
