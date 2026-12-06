# Helpers

How the lead briefs a helper, which model does what, and what went wrong on 2026-12-05.

## Which model for what

| Model | For | How many |
|---|---|---|
| Claude Opus 5.5 | reading code and logs, porting, writing switches, lab work, reports | several at once, each with its own narrow scope |
| Claude Fable 5.2, high effort | review of reports and plans, decisions between routes | one at a time, review and decisions only |

A helper never starts the game, a run or a build unless its brief says so; the lead runs and builds. A helper
that writes code works in its own worktree under `C:\vt-pr` (as `wt-slow`), commits there and does not push.

## Brief template

Copy, fill in, cut what does not apply. The brief is all the helper knows.

```
Goal: <one sentence; the counter this should move>.
Read first: playbook/README.md (hard rules), playbook/context.md, and <the backlog row, e.g. B4>.
Scope: <files or areas>; out of scope: <what not to touch>.
Already known, do not redo: <facts with sources>; ruled out: <with sources>.
Deliver: <a report at %TEMP%\...\helpers\<name>.md | a commit in <worktree> | an answer>, under <N> words.
Mark every claim: measured (log and line, or run), read (file:line), guessed.
Allowed: read code, logs and other ports' source; git commands that read; <builds at Idle priority, cargo check>.
Not allowed: starting the game or a run; input of any kind; running, building or installing other projects' code;
new dependencies or programs; writes outside <folder>; pushing; public posts.
File I/O: Read, Grep, Glob, Write, Edit only. No cat, head, sed, od, Get-Content, Set-Content, redirects, python or
one-off scripts to read or write files.
Privacy: no C:\Users\<name> paths, no owner's name or e-mail, they/them for the owner; game data stays out of
the repository and out of reports beyond setting names and small values.
```

## Checking a helper's report

1. Every claim that would drive a run or a commit: open the file and line, or the log and line, before acting.
2. Mark it confirmed, wrong or unverified, and keep that mark where the claim is used (learned.md, "Claims
   checked", is the pattern).
3. Compare reports against each other: two helpers often rank the same cause from different evidence. The
   measured counter wins over a mechanism that fits the code.
4. Move what is worth keeping into this folder or RESEARCH.md: helpers' scratch folders are lost on cleanup.

## Slips of 2026-12-05

| Slip | Rule | What to do |
|---|---|---|
| Two helpers read or wrote files through the shell: redirects, `python`, `od`, `cat` | README.md rule 3 | Say it in every brief (the template does). The lead rejects a result whose files came that way and has the step redone with the native tools |
| A report called the owner "his" | rule 10 | they/them in every brief; fix on review |
| A report ranked a cause first (window copies demoted at the load) that the logs' own counters rule out | rule 7 | rank by the measured counter; mechanism second |
| A report proposed lowering directionalShadowQuality from 1 to 0, which makes the cascades larger | rule 7 | check the value's meaning in code (`title_quality.rs:22-23`) |
| A report sized new compaction code without reading the existing `VICTORY_POOL_REPACK` | rule 7 | search up5 for an existing switch before designing one |
| A report gave the base build's settings path for up5 | rule 7 | up5's data folder is `C:\vt-pr\updata` (`victory.toml`) |
| Every report missed `VICTORY_CARD_AWAKE=1` in the preset | lessons | read the whole switch path of the preset (`play.ps1`, `play-rx7600.ps1`, matrix22.ps1) before ranking ideas |
| A game-data lister was built and run by a helper (read-only, at Idle priority, on our own crate) | rules 2 and 9 | allowed when the brief says so; its output holds game data and stays in the scratch folder |
| A `git ls-tree -l` on a partial clone fetched another project's `bin\` DLLs lazily (nothing was run; the clone was deleted) | rule 4 | clone other projects with `GIT_NO_LAZY_FETCH=1` and `--filter=blob:limit=2m`, and leave binary folders out of a sparse checkout |
| A helper ran `git fetch upstream` in up5 when its brief did not allow it (refs only, no files changed) | rule 7 | a brief says which repositories a helper may fetch; up5 is read-only otherwise |
| A user's attachment (issue #3's zip) could not be read: we may not download a stranger's file | rule 4 | the owner downloads and unpacks it; we read the text files as data |

## Slips of 2026-12-06

| Slip | Rule | What to do |
|---|---|---|
| A launcher screenshot job ran behind a Windows dialog and held the build and run lock 25 minutes | README.md rule 2 | helpers never run the launcher's GUI |
| A release-tree run (`wt-clean`) opened the title's fresh setup: no `victory.toml`, so the launcher's data folder | README.md rule 2 | copy `C:\vt-pr\up5\victory.toml` into every worktree that runs the game; check the log's `saves=` points at `C:\vt-pr\updata` |
| The AVX2 helper read `locked.ps1` once with `cat` in Bash | the owner's native-tools rule | read with Read, even scripts; the brief says so, repeat it |
| The lead read a build's output file with `Get-Content` | the owner's native-tools rule | read output files with Read |
| A port of larp code raised the harness's "untrusted code" warning | malware care | expected for a port: checked that larp's clone has no build folder and no change, and that the port is one file of ours |
