# Port Gellhorn launcher

One program, `port-gellhorn.exe`, that gets a Windows PC ready to run your own copy of the game, keeps its settings
and saves, and starts it. In English and Portuguese.

![The page "Play" of the launcher](pictures/play.png)

Official download: https://github.com/luannzin/port-gellhorn/releases. Port Gellhorn never gives you the game. Any
site, video or chat that offers "GTA VI for PC" with this name is fake.

## The first time

Six steps, one page each. Every step that is done stays done: you can close the window, or lose power, and it goes on
from there.

| Step | What happens | How long |
|---|---|---|
| Your PC | Shows what the game needs and what your PC has. Changes nothing | A moment |
| Game | You show where your copy is (`game_scarlett_master.exe`, version 1.0.2.1). It is only read | A moment |
| Engine | Downloads the ready-made engine, `victory.exe`, and checks it. Or builds it on your PC from its source code, if you prefer that | Minutes. Building: 6 minutes on the test PC with 8 threads, longer when tools are missing |
| Shaders | The game's small drawing programs are translated for Windows | 6 minutes on the test PC |
| First play | Slow, and that is normal. Play 5 to 10 minutes, then close the game | Up to you |
| Warm up | The card's driver prepares what the game used, so the next play does not stutter | Minutes |

The test PC has an RX 7600, a processor with 28 threads and 16 GB of memory. A smaller PC needs longer.

## The pages

- **Play.** What is ready, how much memory is free, and the button. The window closes while you play, because the game
  needs the memory. A small process without a window stays, backs up your saves before and after, and opens the
  launcher again when the game ends.
- **Video.** Screen, detail, upscaler, frame generation, frame limit. Those with F1 beside them can also be changed
  while you play, in the menu that F1 opens.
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
| The ready-made engine | This repository's release of the same version | The owner's Ed25519 signature on a list with the version, and the size and SHA-256 of the zip and of every file in it |
| A newer launcher | This repository's releases | The owner's Ed25519 signature, size, SHA-256, newer versions only |

Only when the engine is built on your PC:

| What | From | How it is checked |
|---|---|---|
| ReVIctory's source code | `github.com/ReTerryDavis/ReVIctory`, one fixed commit | The commit's id is a fingerprint of all that is in it |
| Rust libraries for the build | crates.io, fetched by cargo | `Cargo.lock` has the SHA-256 of each (`--locked`) |
| The Rust version the source names, only when missing | rust-lang.org, fetched by rustup | rustup's own SHA-256 list |
| D3D12 Agility SDK 1.621.0 | Microsoft, nuget.org | Fixed SHA-256 of the two DLLs |
| Git, Rust, Visual Studio Build Tools, only when missing | Microsoft's winget, in its own window, when you press Install | winget's own checks; it asks you first |

Either way, Microsoft's and AMD's DLLs must carry their signatures, the new engine must answer before it is used, and
the one before is kept: Updates has a button that goes back to it. The button for AMD's drivers opens AMD's page in your
browser.

A launcher without the owner's key in it (see "Make a release") cannot check a signature. It looks for no updates and
no ready-made engine, and builds the engine on your PC.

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
real saves. One test runs the patch's `play-rx7600.ps1` with the fake engine and compares what it sets with
`..\presets\rx7600.txt`. It needs ReVIctory's own script from `base\` and is skipped without it.

Two tests are left out unless you ask for them. They build the engine and translate the shaders for real, as on a
player's PC, in an empty folder with a short path, and leave it there. The game is only read:

```powershell
$env:REAL = 'C:\some\empty\folder'; $env:GAME = 'D:\path\to\game_scarlett_master.exe'
cargo test --locked a_real_build -- --ignored --nocapture
cargo test --locked the_real_shaders -- --ignored --nocapture
```

When the engine moves to another ReVIctory commit, these change together, and a test fails when one is forgotten:
`COMMIT` (and `AGILITY`) in `src\engine.rs`, the same in `..\setup.ps1`, `..\patches\rx7600.patch` and
`..\presets\rx7600.txt`.

To look at the pages without touching anything of yours, give it another folder in the place of `%LOCALAPPDATA%`:

```powershell
port-gellhorn.exe --home C:\some\empty\folder
```

A debug build also has `--shots FOLDER`: it saves a picture of each page in both languages and closes. `--narrow` takes
them in the smallest window, `--with-key` with the ready-made engine as it is once the owner's key is there. How the
pages should look is in `DESIGN.md`.

## Make a release

For the owner. Until step 1 is done, the launcher looks for no updates and no ready-made engine.

1. Once: make the key pair, on your own PC, outside the repository. Keep `gellhorn-key.pem` safe and never upload it.
   Without it, no launcher that is out there accepts an update any more.

   ```powershell
   Set-Alias openssl "$env:ProgramFiles\Git\usr\bin\openssl.exe"    # Git for Windows brings it; once in each window
   openssl genpkey -algorithm ed25519 -out gellhorn-key.pem
   openssl pkey -in gellhorn-key.pem -pubout -outform DER -out gellhorn-public.der
   ([IO.File]::ReadAllBytes("$PWD\gellhorn-public.der")[-32..-1] | % { '0x{0:x2}' -f $_ }) -join ', '
   ```

   The last line prints 32 numbers. Put them in the place of the zeros of `KEY` in `src\update.rs`.
2. Set the version in `Cargo.toml`, run `cargo check` so that `Cargo.lock` has it too, commit, and push a tag with the
   same version (`v0.1.0`). GitHub builds it and makes a **draft** release. It refuses a tag while the key is missing:
   that launcher could never update itself.
3. Download `update.txt` from the draft. Write what is new into its `notes=` line, in one line. Sign it:

   ```powershell
   openssl pkeyutl -sign -rawin -inkey gellhorn-key.pem -in update.txt -out update.sig
   ```

4. Compare the SHA-256 in it with the file you get when you download `port-gellhorn.exe`, and check that with
   `gh attestation verify`.
5. Build the engine from the same commit, without your Windows account's name in it, and pack it:

   ```powershell
   subst P: "$PWD\base"    # a drive letter for the folder, until the last line: the program keeps the path of its source
   Push-Location P:\
   cargo clean --release -p victory-core    # or cargo may use the part with that path again
   $env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=."; cargo build --locked --release -p victory
   Remove-Item Env:RUSTFLAGS
   Pop-Location
   powershell -NoProfile -ExecutionPolicy Bypass -File launcher\package.ps1 -Release base\target\release
   subst P: /D
   openssl pkeyutl -sign -rawin -inkey gellhorn-key.pem -in launcher\target\package\engine-manifest.txt -out launcher\target\package\engine-manifest.sig
   ```

   `package.ps1` stops when `base\` is not the pinned commit with exactly this repository's patch on it, when the
   program is older than its source, or when a DLL lacks its maker's signature. It also needs Microsoft's `LICENSE.txt`
   and `LICENSE-CODE.txt` beside the two DLLs in `base\bin\agility-1.621.0`. `setup.ps1` does not put them there: they are
   in the package it unpacks, in `%TEMP%\d3d12-agility-1.621.0\x`.
6. Replace `update.txt` in the draft. Add `update.sig` and the five files of `launcher\target\package`: the engine, its
   source, `engine-manifest.txt`, `engine-manifest.sig`, `SHA256SUMS-engine.txt`. Publish. The launcher looks for the
   engine only on the release of its own version, so both must be there together.

## License and thanks

GPL-3.0-or-later, as the engine. The updater and the release workflow follow
[Deskline](https://github.com/luannzin/deskline), the look follows [echo](https://useecho.dev), both by the same owner.
Every picture is drawn by the program; nothing of Rockstar's or of the game is in it. The engine is
[ReVIctory](https://github.com/ReTerryDavis/ReVIctory) by its authors. Typefaces: Instrument Serif, Inter and Geist
Mono, under the SIL Open Font License (`assets\fonts`).
