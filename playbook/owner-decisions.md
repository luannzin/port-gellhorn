# The owner's decisions

Answered on 2026-12-05 (evening). "Owner" is the owner's own answer; "lead" is a decision the owner handed to
the lead ("for what I didn't mention, decide the best way; time and effort are no limit, only results count").
Each point says what it unlocks. A new question goes to the end with the next free number.

## Standing answers

- **Releases follow the work.** Every verified gain or fix goes out in a new release, because people use the
  launcher. A release still needs its checks (plan.md, "Before a release") and the
  release notes shown in the chat when it is published. (Owner)
- **Reduced picture quality is accepted** where it buys frames: lower quality levels, a smaller render size with
  FSR, and the pc8 members that change the picture. Pictures are still checked for faults (wrong colours,
  missing objects, black surfaces), not for beauty. (Owner, items 5 to 7)
- **No limit on effort.** Choose the route that gives the result, not the cheap one. (Owner)
- **Take the known answer at once (2026-12-06).** When another project already has what we need, port or adopt it
  now, split over many helpers, whatever its size; few runs, only those that prove a result. (Owner: "ele tem oq é
  necessário e tu ainda não fez? não importa o trampo")
- **Work on to the finished build (2026-12-06).** Keep every note, the README and the repository current as each
  piece lands; stop only when the finished build is ready for the owner's own performance test. (Owner)

## Answers

| # | Question | Answer | Unlocks |
|---|---|---|---|
| 1 | Menu keys for no-input runs | Owner: the title shows one menu; one Enter starts the loading screen. Allowed: `VICTORY_KEYS=30:Enter` only (the old six-key list goes). Lead: the first run with it checks that the log reaches the room | B1, B2, B3, B5 and every boot |
| 2 | Which GI option | Owner: the one that gives the gain. Lead: measure nort and `globalIlluminationQuality=0` against the preset by turns; the faster one goes in if its pictures have no faults | B3 |
| 3 | Plain-build runs and the menu keys | Lead: the plain build is built with `--features keys` (it reads `VICTORY_KEYS` then, `victory-hle` `gameinput.rs:1466`), so no presses by the owner | B8 |
| 4 | Skinning for ray structures skipped | Lead: yes; the lead checks characters and reflections in the pictures | B12 |
| 5 | Quality levels one step down | Owner: yes | B18 |
| 6 | Smaller render size with FSR | Owner: yes; it counts for the goal if the frame is real (no frame generation) | B46 |
| 7 | pc8 members that change the picture | Owner: yes | B19 |
| 8 | Voxel light, far cascades and GI probes at half rate | Lead: yes, each by its own counter, pictures checked | B26, B28, B29 |
| 9 | Street saves | Lead: yes, needed for every open-world number. The owner drives once: a street by day, downtown, a short drive, and a save just before "Gone Fishing" (issue #3) | B9, B36, B38, B52, the street half of pc8 |
| 10 | Spot save sets restored before each run | Lead: yes. Sets under `C:\vt-pr\saves-spots\<spot>` (`saves` and `storage` together); restored only into the test data folder `C:\vt-pr\updata\7952987A`, game closed; a full backup of that folder first. The owner's own play uses the launcher's folder (`%LOCALAPPDATA%\revictory\data`), never the test one | B9 |
| 11 | First boot with a swapped save | Lead: yes, as the first spot run | B9 |
| 12 | Standing still in spot runs, one lab recording per spot | Lead: yes, when the owner is at the PC | lab outside the cell |
| 13 | Save profiles (`save-profiles`) | Lead: no for now; restoring sets is simpler and already planned | — |
| 14 | F1 toggles or the time-of-day lock by the owner's clicks | Lead: no for now; the same spot at the same time of the save is enough | — |
| 15 | Writes to the title's `settings.xml` | Lead: yes, only the test folder's copy (`C:\vt-pr\updata\...\settings.xml`), with the game closed and `.orig` kept; never the user's own folder | B19 |
| 16 | The card's clocks in fast and slow runs | Lead: yes if B1 reads "clocks": the owner turns on the driver's own metrics log in Adrenalin for those runs (no ADL polling) | B23 |
| 17 | Radeon GPU Profiler | Lead: yes in principle, for register counts and per-pass card time; at download time the lead names the file, AMD's official source and its size, and the owner confirms that one download | B15, B1 follow-ups |
| 18 | Vulkan interop, a patched D3D12Core, vkd3d-proton, Windows 11, Adrenalin tuning | Lead: no. Room on the card is the limit, not the path to it; patching Microsoft's runtime or a third-party layer adds risk for no measured gain; Windows 11 is the owner's own no; tuning risks stability (a hard reset came during sensor polling). Kept in "Set aside" | — |
| 19 | The public patch and the release engine move from 925ac0a to our 0.5.0 copy | Lead: yes. The 0.5.0 copy runs 29 fps in the middle against 22 for 0.1.1, and has the AMD crash fixes (c8e29fa) | B42, B52 |
| 20 | The launcher's preset brought to today's measured settings | Lead: yes, in the next release | B41 |
| 21 | Pull requests upstream | Lead: yes, prepared; each text is shown to the owner before it is posted (README.md rule 6 stays) | B44 |
| 22 | pc8 as the launcher's default | Lead: yes once measured faster with pictures free of faults; "Like the console" stays as a choice | B19 shipped |
| 23 | The reply to issue #3 | Owner: posted on 2026-12-05, with the save request | — |
| 24 | The user's report zip of issue #3 | Owner: not downloaded for now | — |
| 25 | Crash fixes for "Gone Fishing" and the Detail option, in a release | Owner: yes. Ported on branch `crash-fixes` (`C:\vt-pr\wt-crash`); the base is item 19 | B52, B53 |
| 26 | The engine base | Owner (2026-12-06): move to larp's AMD channel ("se o negocio é ir para o larp amd, então vai, pode começar o port"). Pinned at gamingwithhomie/larp `origin/amd-test` 2a5bc74; larp may be built and run from source after an audit; NVIDIA files still never loaded or shipped | plan.md L1 to L5 |

## Open

None. New questions go here.
