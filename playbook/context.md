# Context

## Mission

Run the owner's own copy of GTA VI's Xbox Series build (`game_scarlett_master.exe` 1.0.2.1) on one small
Windows 10 PC through ReVIctory, a layer that turns the console's Direct3D 12.X into PC Direct3D 12, and make
it as stable and as fast as this hardware allows.

The goal now: **30 real frames a second, a middle of 33.3 ms or less**, with the Series S profile and frame
generation off, standing in the prologue's first room (the cell). Frame generation is a separate road and stays
off in every test here.

## The PC

| Part | Value | What it means for the work |
|---|---|---|
| Card | AMD Radeon RX 7600, 8 GB, RDNA3, driver 32.0.32029.2010 since 2026-12-05 | 8 GB forces the Series S profile; FSR 3.1 (FSR 4 is RDNA4 only) |
| Link | PCIe 3.0 x8 to the CPU, about 7.9 GB/s | Every byte the card reads from the PC's memory is dear |
| BAR | Resizable BAR on since 2026-12-05 (8 GB) | No D3D12 GPU upload heaps on Windows 10: the layer asks and gets `supported=false` |
| CPU | Xeon E5-2680 v4, 14 cores, 28 threads, AVX2, no AVX-512 | Weak single thread; Broadwell |
| RAM | 16 GB, page file fixed at 32,768 MB since 2026-12-02 | Less than ReVIctory asks for |
| OS | Windows 10 Pro 22H2, build 19045 | Hardware GPU scheduling off and staying off |

Source: RESEARCH.md section 2 and section 11.

## Today's numbers (2026-12-05)

All in the cell, Series S, the preset below, the diagnostics build.

| What | Number | Source |
|---|---|---|
| Frame, middle of 8 runs | 34.3 ms (29.2 fps) | RESEARCH.md:1891-1892, e3492ca |
| Frame, best run | 31.6 ms | same |
| Fast and slow runs | about 32 and about 35 ms, fixed at the load | RESEARCH.md:1898-1902 |
| Submitting thread's wait for the card | 25 to 26 ms (fast), 28 to 29 ms (slow) | same |
| Card busy | 96 to 99 % (Windows: 3D engine 96 to 98 %) | RESEARCH.md:1893-1895 |
| Card power and memory activity | 97 to 101 W of 165, memory 12 to 16 % busy: stalled, not full | RESEARCH.md:1856-1857 |
| Card memory | 94 to 97 % of the budget; 6,920 of 7,023 MB in run 170052 | RESEARCH.md:1947; log 170052 line 28386 |
| Windows on the card | cap 2,560 MB; 460 to 880 MB of windows still read from the PC's memory | RESEARCH.md:1946-1947 |
| Free room inside texture blocks | 892 MB (51 % of the blocks) at the end of run 170052; about 1 GB on average in earlier runs | log 170052 line 28388; RESEARCH.md:1794-1795 |
| Title's preparing time | 12 to 14 ms with the recompiled memory functions | RESEARCH.md:1878 |
| Work per frame | about 4,466 draws, 203 lists, about 8,000 small card commands, no pipeline over 1.1 ms | RESEARCH.md:1899, 1931 |
| History | 15 fps (12-01), 22 (12-03), 27 (12-04 morning), 29 (12-05) | commits of each day |

The card is the limit. What is left: about 1 ms in the middle, or about 3 ms to make slow runs safe.

## The preset

Today's runs are `C:\vt-pr\tools\matrix22.ps1 v5` (and its variants): `play-rx7600.ps1` of up5 plus three
switches, `VICTORY_PORT_CBV=1`, `VICTORY_SHADER_OPT=63`, `VICTORY_NATIVE_FP16=1`, and the menu keys of
matrix22.ps1 line 3.

- `play-rx7600.ps1` calls ReVIctory's `play.ps1` with `-NoGpuOpt -NoPcQuality` (line 132). So upstream's GPU
  block of `play.ps1` (lines 306-318) never applies here, and with it `VICTORY_RT_PRESET=nort` and
  `VICTORY_CARD_AWAKE=0` never applied either.
- `play.ps1` sets `VICTORY_CARD_AWAKE=1` by default (line 214). It is on in every run of ours.
- `play-rx7600.ps1` alone lacks `VICTORY_NATIVE_FP16` and `VICTORY_SHADER_OPT`: a run of that script without
  matrix22.ps1 is not the preset.
- The launcher's preset `presets\rx7600.txt` is the frame-generation preset of the plain build: 1,024 MB of
  windows, no recompiled functions, frame generation on. It is not today's test preset.

## Where things live

| What | Where |
|---|---|
| This repository | public (port-gellhorn on GitHub); `patches\rx7600.patch` applies to ReVIctory 0.5.0, 44406e7 (setup.ps1, `launcher\src\engine.rs`); made from up5's branch `release-0.2.0` for release 0.2.0 on 2026-12-06 |
| Engine copy (up5) | `C:\vt-pr\up5`, branch `keep/up5-split`, head 18fcf43: ReVIctory 0.5.0 plus our commits. Branch `release-0.2.0` (`C:\vt-pr\wt-rel`) is what the public patch holds: those commits, `crash-fixes`, B40, the start-page pictures out |
| Slow-state probe | worktree `C:\vt-pr\wt-slow`, branch `slow-state`, commit 72803d1 (parent 18fcf43), not pushed, not built |
| Upstream | remote `upstream` in up5 (ReTerryDavis/ReVIctory); other ports cloned as text only (upstream.md) |
| Run scripts | `C:\vt-pr\tools`: `matrix22.ps1` (variants), `run-game.ps1` (one run, mutex `port-gellhorn-run`), `run-medians3.ps1` (score), `shader-lab.ps1` and `detail-diff.ps1` (lab), `heap-lists.ps1`, `gpu-watch.ps1` (Windows counters), `isa.ps1` (card code). `card-sensors.ps1` and `sensors.ps1` poll ADL: owner's yes only |
| Engine scripts | `C:\vt-pr\up5\scripts`: `play.ps1`, `play-rx7600.ps1` |
| Logs | `%LOCALAPPDATA%\revictory\logs\play-<date>-<time>-fast-softpages.log`; runs are named by the time stamp (`170052`) |
| Lab captures | `C:\victory-captures\cell5\capture-1` (cell, 0.5.0), `C:\victory-captures\cell\capture-1` (older) |
| up5 data (saves, settings) | `C:\vt-pr\updata` (`victory.toml`: `data_dir`); shader cache `C:\vt-pr\up5cache` |
| Saves | `C:\vt-pr\updata\7952987A\saves\0009000000000001\00000000-0000-0000-0000-00007952987a\` |
| Title settings file | `C:\vt-pr\updata\7952987A\storage\settings\settings.xml` (and `.orig`); base builds use `%LOCALAPPDATA%\revictory\data\...` |
| Helpers' scratch | `%TEMP%\claude\...\scratchpad\helpers` (lost on cleanup; facts worth keeping go into this folder or RESEARCH.md) |

## Saves in short

- Path: `<data>\7952987A\saves\<XUID>\<SCID>\<Name>~<FNV-1a 64 of the name>\v<N>\{0, 1, manifest}`
  (`xgamesave.rs:1-19, 107-116`). The XUID is fixed at `0009000000000001` (`xuser.rs:61`); nothing in the path
  depends on the Windows user.
- Containers today: `Player` (written at most runs), `SARC0015` (the prologue autosave, 2026-12-01),
  `SettingsProfileSettings`. Beside `saves` sits `storage` (`cloudcache`, `cloudpers`, `settings`): copy both
  together, or the profile may read as empty (another port's note, not checked here).
- Custom profiles exist (`<data>\7952987A\save-profiles\<Name>\`, `profiles.rs`), untested here.
- No open-world save exists yet. test-flow.md, "Spot saves", has the plan; it needs the owner.
