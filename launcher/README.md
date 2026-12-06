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
- **Video.** Screen, the console the game sees, upscaler, frame generation, frame limit. Those with F1 beside them can also be changed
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
| D3D12 Agility SDK 1.621.0, which the engine needs | Microsoft, nuget.org | Fixed SHA-256 of the two DLLs |
| A newer launcher | This repository's releases | The owner's Ed25519 signature, size, SHA-256, newer versions only |

Only when the engine is built on your PC:

| What | From | How it is checked |
|---|---|---|
| ReVIctory's source code | `github.com/ReTerryDavis/ReVIctory`, one fixed commit | The commit's id is a fingerprint of all that is in it |
| Rust libraries for the build | crates.io, fetched by cargo | `Cargo.lock` has the SHA-256 of each (`--locked`) |
| The Rust version the source names, only when missing | rust-lang.org, fetched by rustup | rustup's own SHA-256 list |
| Git, Rust, Visual Studio Build Tools, only when missing | Microsoft's winget, in its own window, when you press Install | winget's own checks; it asks you first |

Either way, Microsoft's and AMD's DLLs must carry their signatures, the new engine must answer before it is used, and
the one before is kept: Updates has a button that goes back to it when it is of this launcher's version. The game
starts only with the engine of this launcher's version, because its settings are for that engine: when an update of the
launcher brings a new engine, the Engine step comes back first. The button for AMD's drivers opens AMD's page in your browser.

A launcher built without the owner's key (see "Make a release") cannot check a signature. It looks for no updates and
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

Four tests are left out unless you ask for them. Two check a release ("Make a release"). Two build the engine and
translate the shaders for real, as on a player's PC, in an empty folder with a short path, and leave it there. The game is
only read:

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
them in the smallest window. How the pages should look is in `DESIGN.md`.

## Make a release

For the owner, in Windows PowerShell. Every line is one command, and the steps 3 to 7 stay in one window. Where the
version is `0.1.0`, put yours. Only the steps 1 and 5 need the private key, `gellhorn-key.pem`. It is in your user folder
here; put its path if it is elsewhere.

1. Once, and done for this repository: make the key pair. Keep `gellhorn-key.pem` safe, with a copy, and never upload it.
   Without it, no launcher that is out there accepts an update any more. The first line does not replace a key that is
   there:

   ```powershell
   if (Test-Path "$HOME\gellhorn-key.pem") { 'There is a key already.' } else { & "C:\Program Files\Git\usr\bin\openssl.exe" genpkey -algorithm ed25519 -out "$HOME\gellhorn-key.pem" }
   & "C:\Program Files\Git\usr\bin\openssl.exe" pkey -in "$HOME\gellhorn-key.pem" -pubout -outform DER -out "$HOME\gellhorn-public.der"
   ([IO.File]::ReadAllBytes("$HOME\gellhorn-public.der")[-32..-1] | % { '0x{0:x2}' -f $_ }) -join ', '
   ```

   The last line prints 32 numbers. They must be those of `KEY` in `src\update.rs`.
2. Set the version in `Cargo.toml`, run `cargo check` here so that `Cargo.lock` has it too, commit, and push a tag with
   the same version. GitHub builds the launcher (about 15 minutes) and makes a **draft** release, which only you see. It
   refuses a tag while `KEY` is missing: that launcher could never update itself.

   ```powershell
   git tag v0.1.0
   git push origin v0.1.0
   ```

3. Build the engine from that tag in a new folder, and pack it (about 15 minutes). The folder is not inside your Windows
   profile, because the engine keeps the path of its source and would give away your account's name:

   ```powershell
   git clone --branch v0.1.0 https://github.com/luannzin/port-gellhorn C:\pg-release
   cd C:\pg-release
   $env:RUSTFLAGS = "--remap-path-prefix=$HOME=."
   powershell -NoProfile -ExecutionPolicy Bypass -File setup.ps1
   Remove-Item Env:RUSTFLAGS
   powershell -NoProfile -ExecutionPolicy Bypass -File launcher\package.ps1 -Release base\target\release
   cd launcher\target\package
   ```

   `package.ps1` stops when `base\` is not the pinned commit with exactly this repository's patch on it, when the
   program is older than its source or has your account's name in it, or when one of AMD's DLLs lacks AMD's signature.
   Microsoft's DLLs are not packed: the launcher gets them from Microsoft.
4. Get the draft's files beside them, check that GitHub made the launcher from this repository, and write what is new into
   the line `notes=` of `update.txt`, in one line. Save and close:

   ```powershell
   gh release download v0.1.0 -R luannzin/port-gellhorn
   gh attestation verify port-gellhorn.exe -R luannzin/port-gellhorn
   notepad update.txt
   ```

5. Sign both lists:

   ```powershell
   & "C:\Program Files\Git\usr\bin\openssl.exe" pkeyutl -sign -rawin -inkey "$HOME\gellhorn-key.pem" -in update.txt -out update.sig
   & "C:\Program Files\Git\usr\bin\openssl.exe" pkeyutl -sign -rawin -inkey "$HOME\gellhorn-key.pem" -in engine-manifest.txt -out engine-manifest.sig
   ```

6. Let the launcher's own code check it all, as on a player's PC. It must say `2 passed`. If not, publish nothing:

   ```powershell
   $env:PACKAGE = "$PWD"
   cd C:\pg-release\launcher
   cargo test --locked -- --ignored what_
   ```

7. Put the files into the draft and publish it. The launcher looks for the engine only on the release of its own version,
   so they must all be there before the last line:

   ```powershell
   gh release upload v0.1.0 (Get-Item target\package\* -Exclude port-gellhorn.exe, SHA256SUMS.txt).FullName --clobber -R luannzin/port-gellhorn
   gh release edit v0.1.0 --draft=false --notes "What is new, for the release page." -R luannzin/port-gellhorn
   ```

## License and thanks

GPL-3.0-or-later, as the engine. The updater and the release workflow follow
[Deskline](https://github.com/luannzin/deskline), the look follows [echo](https://useecho.dev), both by the same owner.
Every picture is drawn by the program; nothing of Rockstar's or of the game is in it. The engine is
[ReVIctory](https://github.com/ReTerryDavis/ReVIctory) by its authors. Typefaces: Instrument Serif, Inter and Geist
Mono, under the SIL Open Font License (`assets\fonts`).
