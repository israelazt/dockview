# Fexarium

A family of Windows apps for people who play, stream and record:

- **Luminifex** — live viewer, Creator and Studio modes (capture, scenes, recording, replay, streaming).
- **Capifex** — screenshots (a replacement for the Snipping Tool). Being split out of Luminifex.
- **Motifex** — video editor. Reserved; not started.

This repository is a Rust workspace (a monorepo). The plan to split the app into the family is
[`docs/FEXARIUM_PLAN.md`](docs/FEXARIUM_PLAN.md). The old C#/WPF viewer was removed from this
branch; it is still in `main`. Until the split is done, the code still uses the old name
(`luminifex-*` crates, `luminifex.exe`).

## Modes

| Mode | For | Recording |
|---|---|---|
| **Live view** | Playing: the picture, full screen, volume, readouts, a picture of the game (`C`) | Nothing runs in the background; clips and recordings are made in the Creator |
| **Creator** | Playing while recording: the same, plus *Save clip*, *Record* and the microphone | *Record* makes a take and *Save clip* a folder like it, each thing in its own file (below) |
| **Studio** | Producing: scenes, layers, transitions, streaming | The composed picture |
| **Settings** | Setting the app up | — |

Scenes belong to the Studio: the viewer and the Creator show the main source
clean, unless something is being streamed, recorded or saved.

`Tab` opens the Studio and goes back to the mode you were playing in. Whatever is
being streamed, recorded or saved goes on when you change mode.

A **take** is a folder (`2026-12-05 14-30-12 Toma`) with `juego.mp4` (the clean
game, without sound), `audio-juego.wav`, `audio-mic.wav` (only if the microphone
was heard) and `toma.json`, which says what the files are and how they line up.
It goes on while the picture is gone, and the Creator never records the sound of
the whole PC: capturing a monitor, a take has no game sound, so capture the
game's window instead.

**Save clip** in the Creator writes a folder like a take
(`2026-12-05 14-30-12 Clip`) with the last seconds of everything, from the same
instant and without compressing again: `juego.mp4`, the camera if there is one,
each sound that was heard and `toma.json`. It never carries anything from before
the buffer began to read the clean source, so nothing of a scene or of the sound
of the whole PC gets in. In the Studio, *Save clip* is one MP4, as before.
Whatever is saved or recorded, the game is recorded at 60 frames a second at
most; a 120 Hz source is still shown at 120.

The Creator can also record a **camera**: choose it in the list of sources (any
capture card or webcam other than the main source; its sound is never used). A
small view of it sits above where the bar is and stays there when the bar hides,
with two lines marking the 9:16 box, and a
button shows or hides it without taking it out of the take. In a take it goes to
`camara.mp4`, from the same instant as the game. If it arrives late compared to
the game, set the **delay** under its view (it shows with the bar): the file is left as it is and
`toma.json` carries the adjustment for the editor.

So that a clip has it too, in the Creator the chosen camera is compressed all the
time the replay is on, at 20 Mbps: about 75 MB of memory for every 30 seconds,
counted in the memory shown for the replay, which shortens the longest clip a PC
allows.

## Layout

Five crates under `crates/`, with dependencies going only downward (a test
guards it):

| Crate | What it is |
|---|---|
| `luminifex-domain` | Rules and data without Windows, disk or window: scenes, settings, recording, diagnosis, texts, the view model and the ports (traits) |
| `luminifex-platform` | The Windows side: capture, audio, H.264 encoder, GPU, compositor, recorder, hotkeys, settings on disk. Implements the ports |
| `luminifex-ui` | The interface: it builds a frame of controls from a `Model` and returns `Action`s |
| `luminifex-core` | `Core`: the services and what each action does, against ports only. Has a test rig (`src/testing/`) with fakes of every port |
| `luminifex` | The program: the window, the event loop and the wiring of the real adapters |

Read `ARCHITECTURE.md` before adding anything: it has the rules and the recipe
for a new feature. What the product is and what it aims for (under its future name,
Luminifex) is in `docs/LUMINIFEX.md`. The other documents are plans, each with its own
status:
`docs/ROADMAP.md` (what is left, in order, with the decisions that block it),
`docs/STREAMER_PLAN.md` (what a gaming streamer needs, what we have and what is missing),
`docs/HARDENING_PLAN.md` (robustness and quality),
`docs/STUDIO_PLAN.md` (the side panel), `docs/CAPTURE_PLAN.md`, `docs/REPLAY_PLAN.md`,
`docs/UI_PLAN.md`, `docs/PLUGINS_PLAN.md`; `docs/PLAN.md` is the historical migration plan.

## Build, test and run

Windows 10/11 x64 and a recent stable Rust toolchain.

```powershell
cargo build --release -p luminifex      # target\release\luminifex.exe, one file
cargo run -p luminifex                  # run it (debug build)
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

### Installing, and developing as before

Developing does not change: `cargo run`, `target/release/luminifex.exe` and the
tools work exactly as above, with or without the installer. A development run
and an installed copy share the same settings (`%APPDATA%\Fexarium\Luminifex`).

To make what a user gets, `tools/build_installer.ps1` builds the release and
packages it into `dist/`: an installer (`Luminifex-Setup-<version>.exe`,
per user by default, no administrator, Start menu entry, uninstaller that asks
whether to delete the settings) and a portable zip with just `Luminifex.exe`,
each with a `.sha256`. It needs [Inno Setup 6](https://jrsoftware.org/isdl.php)
(`winget install JRSoftware.InnoSetup`). `tools/test_installer.ps1` installs it
into a scratch folder, checks it and uninstalls; the CI does both whenever the
installer changes (`installer.yml`) and on each release tag (`release.yml`).
The version is the one in `Cargo.toml`; `luminifex.exe --version` prints it.
An unsigned installer makes SmartScreen warn: `build_installer.ps1 -Sign` signs it
when a certificate is given (`LUMINIFEX_SIGN_PFX`, `LUMINIFEX_SIGN_PASSWORD`).

Some tests use the GPU and the H.264 encoder and take about a quarter of a
minute. To skip them (a CI runner, or a PC that is busy with a game):

```powershell
$env:LUMINIFEX_NO_HARDWARE = "1"; cargo test --workspace
```

## Going live

Studio mode, **Stream** section: choose the service (Twitch, YouTube, Kick or another), paste the stream key (`Ctrl+V`, then Enter; it is kept encrypted for your Windows user and never shown again), pick the frame rate and the bitrate and press **Go live**. What the viewer shows goes out, with the sound of the game and the microphone. The tab row shows *Connecting…* and then *Live*; if the connection drops it reconnects by itself.

## Command line

`luminifex.exe [options]`: `--video NAME` (a card, by part of its name),
`--screen N` or `--window TEXT` (capture a monitor or a window instead),
`--pip KIND:VALUE` and `--pip-size N` (a second source in a corner),
`--record`, `--mic`, `--stats`, `--log-stats FILE.csv`, `--theme auto|dark|light`,
`--lang auto|en|es`, `--test-pattern` (colour bars, no card needed),
`--screenshot FILE.png` (draw a few frames, save and exit) and `--ui-preview`
(fake devices and fixed settings, for screenshots).

Keys: `F`/`F11` full screen, `Esc` leave it, `V` next card, `A` next audio
input, `Up`/`Down` volume, `Left`/`Right` audio sync, `P` render preset,
`I` statistics.

Settings are kept in `%APPDATA%\Fexarium\Luminifex\settings.json` (a damaged file is kept
as `settings.corrupt.json`). The log is `%APPDATA%\Fexarium\Luminifex\luminifex.log` (it turns
over at 1 MB into `luminifex.log.old`); the release build has no console window,
but from a terminal it prints there as well.

The fonts are cut down to what the interface draws: after adding an icon or a
new kind of text, run `python tools/subset_fonts.py` (needs `pip install
fonttools`; the full fonts are in `crates/luminifex-ui/assets/fonts/full/`). Tests
fail if a text or an icon is missing from the cut fonts.

## Checking the interface

`tools\measure.ps1` takes the performance baseline (it opens the program with the
capture card for about 16 minutes; do not run it while playing) and
`tools\stats_summary.py` summarises a `--log-stats` file or the start-up times in
the log.

`tools\ui_shots.ps1` takes the same screenshots every time and `tools\ui_compare.py`
compares two sets pixel by pixel (it needs Python with Pillow and numpy).
