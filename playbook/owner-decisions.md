# Waiting for the owner

Each point needs the owner's yes before anyone acts on it. Short, with what it unlocks. Ask with the exact text
or command shown first.

## For the next evening's runs

| # | Question | Unlocks |
|---|---|---|
| 1 | Do the menu keys of `matrix22.ps1` line 3 (`30:Enter,42:Enter,46:Down,50:Enter,54:Down,58:Enter`) stand allowed for every no-input run we start? A helper read that they are; confirm. | B1, B2, B3, B5 and every boot by turns |
| 2 | Look at the GI pictures: preset, `globalIlluminationQuality=0`, `VICTORY_RT_PRESET=nort` (corridor, cell, window). Which, if any, is acceptable? | B3, the largest cheap gain left (1 to 3 ms, guessed) |
| 3 | If the plain build does not read `VICTORY_KEYS`: press the menu keys for 4 plain-build runs | B8, the number users would see |

## Pictures (one look each, same spot or dialogue line as before)

| # | Change | Unlocks |
|---|---|---|
| 4 | Skinning for ray structures skipped: characters and their reflections | B12 |
| 5 | Quality levels one step down, one at a time: volumetrics, water, mirror, reflection | B18 |
| 6 | Smaller render size (`-Fsr3 balanced`), and whether it still counts for the goal of 30 real frames | B46 |
| 7 | The pc8 members that change the picture (mip bias, texture level, LOD scale, decorations, scaling mode, reflections' samples, motion blur, smoke shadows, flares) | B19 |
| 8 | Voxel light, far cascades at half rate, GI probes at half rate, if they come to pictures | B26, B28, B29 |

## Places and saves

| # | Question | Unlocks |
|---|---|---|
| 9 | Drive past the prologue and save at a street by day and downtown (and a driving route if wanted) | B9, every open-world number, B36, B38, the street half of pc8 |
| 10 | Back-up and spot sets under `C:\vt-pr\saves-spots`, restored over `C:\vt-pr\updata\7952987A\saves` and `storage` before each run; where the owner's own play keeps its saves | B9 without losing the owner's progress |
| 11 | The first boot with a swapped save set, with today's keys, to learn whether it lands in the spot | B9 |
| 12 | Standing still at the PC in spot runs, and one recording run per spot for the lab | lab answers outside the cell |
| 13 | The save-profiles route (`save-profiles\<Spot>`, a different XUID per profile; untested) | an alternative to restoring sets |
| 14 | Using the F1 live toggles or the Cheats tab's time-of-day lock during runs (the owner's clicks) | live A/B of title settings by hand; the same light in every spot run |

## Files, programs, settings

| # | Question | Unlocks |
|---|---|---|
| 15 | Any write to the title's `settings.xml` (route F, or the launcher restoring it when pc8 is off) | B19's non-enum members if the title writes them back |
| 16 | The card's clocks in fast and slow runs: the driver's own overlay or metrics log (no ADL polling) | B23, if the probe B1 reads "clocks" |
| 17 | Radeon GPU Profiler (a new program) for register counts | B15's second step; the offline DXIL compare needs nothing |
| 18 | Vulkan interop (a new dependency), a patch of D3D12Core, vkd3d-proton, Windows 11, Adrenalin tuning | set aside today; each comes back only with a yes |

## Public steps

| # | Question | Unlocks |
|---|---|---|
| 19 | Moving the public patch from ReVIctory 925ac0a to 0.5.0 (changes what `setup.ps1` installs) | B42; users get today's work |
| 20 | Bringing the launcher's preset to today's measured settings, and the next release (0.1.0 and 0.1.1 are out) | B41 |
| 21 | Each pull request offered upstream (BC7 decoding, face dots, others), text shown first | B44 |
| 22 | pc8 as a launcher default or in `presets\rx7600.txt` | B19 shipped |
| 23 | Post the drafted reply to issue #3 (the crash in "Gone Fishing"), with or without asking for the user's save | the user's answers; B52 |
| 24 | Download and unpack the user's `report-20261205-185813.zip` yourself into a folder of your choice (we may not download a stranger's file), so we read its logs as text | the cause of issue #3 |
| 25 | A release 0.1.2 with crash fixes for that mission (larp #103's guard, ReVIctory #153, c8e29fa) and the Detail option fixed | B52, B53; needs a save from before the mission to test |
