# Port Gellhorn launcher

One program, `port-gellhorn.exe`, that gets a Windows PC ready to run your own copy of the game, keeps its settings
and saves, and starts it. In English and Portuguese.

Official download: https://github.com/luannzin/port-gellhorn/releases. Port Gellhorn never gives you the game. Any
site, video or chat that offers "GTA VI for PC" with this name is fake.

## The first time

Six steps, one page each. Every step that is done stays done: you can close the window, or lose power, and it goes on
from there.

| Step | What happens | How long |
|---|---|---|
| Your PC | Shows what the game needs and what your PC has. Changes nothing | A moment |
| Game | You show where your copy is (`game_scarlett_master.exe`, version 1.0.2.1). It is only read | A moment |
| Build | Gets the engine's source code and builds `victory.exe` on your PC | 6 minutes on the test PC with 8 threads, longer when tools are missing |
| Shaders | The game's small drawing programs are translated for Windows | 6 minutes on the test PC |
| First play | Slow, and that is normal. Play 5 to 10 minutes, then close the game | Up to you |
| Warm up | The card's driver prepares what the game used, so the next play does not stutter | Minutes |

The test PC has an RX 7600, a processor with 28 threads and 16 GB of memory. A smaller PC needs longer.

## The pages

- **Play.** What is ready, how much memory is free, and the button. The window closes while you play, because the game
  needs the memory. A small process without a window stays, backs up your saves before and after, and opens the
  launcher again when the game ends.
- **Video.** Screen, detail, upscaler, frame generation, frame limit. A gold dot means the menu in the game (F1) can
  change it too while you play.
- **Controls.** Which key does what. Keys cannot be changed yet.
- **Saves.** Backups before and after each play, backups with a name, restore, undo, and zips in and out. No save
  states: Windows cannot store and rebuild a running program.
- **Logs.** The last 10 logs, and one button that makes a report. The report is a zip on your disk with names and
  folders taken out. It goes nowhere unless you send it. Look into it first.
- **Updates.** The launcher's version, the engine's, and the way back to the engine before.

Everything works with the keyboard alone: Tab and Shift+Tab move, Space or Enter presses, Page Up and Page Down scroll.
Nothing moves when Windows' animations are off.

## What it may download

| What | From | How it is checked |
|---|---|---|
| ReVIctory's source code | `github.com/ReTerryDavis/ReVIctory`, one fixed commit | The commit's id is a fingerprint of all that is in it |
| Rust libraries for the build | crates.io, fetched by cargo | `Cargo.lock` has the SHA-256 of each (`--locked`) |
| The Rust version the source names, only when missing | rust-lang.org, fetched by rustup | rustup's own SHA-256 list |
| D3D12 Agility SDK 1.621.0 | Microsoft, nuget.org | Fixed SHA-256 of the two DLLs, then Microsoft's signature |
| Git, Rust, Visual Studio Build Tools, only when missing | Microsoft's winget, in its own window, when you press Install | winget's own checks; it asks you first |
| A newer launcher | This repository's releases | The owner's Ed25519 key, size, SHA-256, newer versions only |

AMD's upscaler and frame generation files are part of ReVIctory's source. AMD's signature on them is checked. The button
for AMD's drivers opens AMD's page in your browser.

It never searches for, links to or downloads game files. It does not run as administrator, changes no Windows setting,
loads no other people's DLLs and sends nothing. The game gets a short list of environment variables and not all of
your PC's.

## Where things are

| Folder or file | What |
|---|---|
| `%LOCALAPPDATA%\revictory` | What the engine keeps: caches, saves (`data`), logs |
| `%LOCALAPPDATA%\revictory\overlay.txt` | Settings shared with the menu in the game |
| `%LOCALAPPDATA%\revictory\gellhorn.txt` | The launcher's own settings |
| `%LOCALAPPDATA%\port-gellhorn` | The source, the engine, backups, reports, downloads |

To remove it all, delete `port-gellhorn.exe` and these two folders. **Your saves are in them.** Nothing is in the
registry.

## Check a download

```powershell
Get-FileHash .\port-gellhorn.exe            # compare with SHA256SUMS.txt on the release page
gh attestation verify .\port-gellhorn.exe -R luannzin/port-gellhorn
.\port-gellhorn.exe --version               # the version and the file's own SHA-256
```

Windows may say that it does not know the program. It says that of every program without a paid certificate, and this
one has none.

## Build it

Rust (the version is in `rust-toolchain.toml`) and Visual Studio Build Tools with C++. In this folder:

```powershell
cargo test --locked
cargo build --locked --release              # target\release\port-gellhorn.exe
```

The tests use folders of their own and a fake engine (`examples\fake_victory.rs`). They never start the game or touch
real saves. One test runs the real `base\scripts\play-rx7600.ps1` with the fake engine and compares what it sets with
`..\presets\rx7600.txt`. Without `base\` it is skipped.

One more test is left out unless you ask for it. It does the whole engine build for real, as a player's PC would:

```powershell
cargo test --locked a_real_build -- --ignored --nocapture
```

To look at the pages without touching anything of yours, give it another folder in the place of `%LOCALAPPDATA%`:

```powershell
port-gellhorn.exe --home C:\some\empty\folder
```

A debug build also has `--shots FOLDER`: it saves a picture of each page in both languages and closes.

## Make a release

For the owner. Until step 1 is done, the launcher looks for no updates.

1. Once: make the key pair, on your own PC, outside the repository. Keep `gellhorn-key.pem` safe and never upload it.
   Without it, no launcher that is out there accepts an update any more.

   ```powershell
   openssl genpkey -algorithm ed25519 -out gellhorn-key.pem
   openssl pkey -in gellhorn-key.pem -pubout -outform DER -out gellhorn-public.der
   ([IO.File]::ReadAllBytes("$PWD\gellhorn-public.der")[-32..-1] | % { '0x{0:x2}' -f $_ }) -join ', '
   ```

   The last line prints 32 numbers. Put them in the place of the zeros of `KEY` in `src\update.rs`.
2. Set the version in `Cargo.toml`, commit, and push a tag with the same version (`v0.1.0`). GitHub builds it and makes
   a **draft** release.
3. Download `update.txt` from the draft. Write what is new into its `notes=` line, in one line. Sign it:

   ```powershell
   openssl pkeyutl -sign -rawin -inkey gellhorn-key.pem -in update.txt -out update.sig
   ```

4. Compare the SHA-256 in it with the file you get when you download `port-gellhorn.exe`, and check that with
   `gh attestation verify`.
5. Replace `update.txt` in the draft, add `update.sig`, publish.

## License and thanks

GPL-3.0-or-later, as the engine. The look, the updater and the release workflow follow
[Deskline](https://github.com/luannzin/deskline) by the same owner. The engine is
[ReVIctory](https://github.com/ReTerryDavis/ReVIctory) by its authors. Typefaces: Inter and Geist Mono, under the SIL
Open Font License (`assets\fonts`).
