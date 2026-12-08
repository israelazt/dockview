<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/luminifex-logo-dark.svg">
    <img src="assets/brand/luminifex-logo-light.svg" alt="Luminifex" height="96">
  </picture>
</p>

<h1 align="center">Luminifex</h1>

<p align="center">
  <b>See your game with no delay. Keep what just happened. Go live.</b><br>
  A light, open source capture app for Windows, for people who play, record and stream.
</p>

<p align="center">
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0A121A?style=flat-square">
  <img alt="Written in Rust" src="https://img.shields.io/badge/Rust-stable-0A121A?style=flat-square">
  <img alt="MIT license" src="https://img.shields.io/badge/license-MIT-00E5A8?style=flat-square">
  <img alt="Version 0.1.0, in development" src="https://img.shields.io/badge/version-0.1.0%20in%20development-00583F?style=flat-square">
</p>

<p align="center">
  <img src="assets/screenshots/recording.png" alt="The Creator recording the console, with Save clip and Back to the game" width="100%">
</p>

---

## Why Luminifex

Streaming tools are powerful but heavy. Simple viewers fall short. Luminifex opens and works, and grows with you: from watching your console on a monitor to going live every night.

- **Low latency.** About 1–2 ms of processing inside the app at 1080p60, as measured on the author's PC. Your capture card adds its own delay.
- **Any source.** A capture card, a screen or a single application window.
- **Instant replay.** Press `Ctrl+Alt+S` and the last seconds are saved, without compressing them again.
- **Separate files.** Game, voice and camera arrive unmixed and lined up, ready to edit.
- **Hardware encoding.** H.264 on your GPU.
- **Local and private.** No accounts and no telemetry. It only goes online when you go live.

---

## Four modes

| Mode | For | What it records |
|---|---|---|
| **Viewer** | Playing | Nothing runs in the background |
| **Creator** | Playing while recording | Takes and clips, one file per thing |
| **Studio** | Producing and streaming | The composed picture |
| **Settings** | Setting the app up | — |

`Tab` opens the Studio and goes back to the mode you were playing in. Whatever is being streamed, recorded or saved goes on when you change mode.

> The screenshots show the app's demo mode: a test pattern and made-up devices.

### Viewer

The picture, full screen, volume and a row of readouts: source, latency, frame rate and cost. Change the source from the first card, and press `C` to take a picture of the game. The controls hide when nothing moves.

<p align="center">
  <img src="assets/screenshots/viewer.png" alt="The Viewer with its readouts, Full screen and volume" width="100%">
</p>

### Creator

Everything the Viewer does, plus **Record**, **Save clip**, a microphone and a camera.

<p align="center">
  <img src="assets/screenshots/light.png" alt="The Creator in the light theme: console, camera and microphone" width="100%">
</p>

<details>
<summary><b>What is inside a take or a clip</b></summary>

<br>

A **take** is a folder such as `2026-12-05 14-30-12 Toma`:

| File | What it holds |
|---|---|
| `juego.mp4` | The clean game, without sound |
| `audio-juego.wav` | The game's sound |
| `audio-mic.wav` | Your voice, only if the microphone was heard |
| `camara.mp4` | The camera, from the same instant as the game |
| `audio-mic-limpio.wav` | Your voice cleaned by Dictifex, if you asked for it |
| `toma.json` | What each file is and how they line up |

A take goes on while the picture is gone. The Creator never records the sound of the whole PC, so when you capture a monitor the take has no game sound: capture the game's window instead.

**Save clip** writes a folder like it (`… Clip`) with the last seconds of everything, from the same instant. It also has a `clip.mp4` ready to share: the game's video with the sound inside. It never carries anything from before the buffer began to read the clean source.

The game is recorded at 60 frames a second at most. A 120 Hz source is still shown at 120.

**Cleaning your voice.** With [Dictifex](https://github.com/israelazt/dictifex) 0.2.0 or later installed (`fexarium install israelazt/dictifex`), set **Microphone** to **Dictifex** at the bottom of the Creator. After a take or a clip is saved, `audio-mic-limpio.wav` appears beside `audio-mic.wav`, which is never changed, and `toma.json` lists both. Stay quiet for a second when you start: that is how the noise is learned. How strong the cleaning is can be set in **Settings › Cleaning with Dictifex**. `clip.mp4` and `juego.mp4` do not carry the cleaned voice. Closing Luminifex stops a cleaning that is running; run it, or clean an older take, with `dictifex process "<folder>"` (that way `toma.json` is not changed).

**Hunting with the replay.** For a rare moment that may take hours, such as a shiny:

1. In the Studio's **Recording** section, set the replay to **3 min** (the Creator also changes it, with **−** and **+** beside **Save clip**) and the quality to **High**. Choose a camera only if the video will use it.
2. Play in the Creator. You do not need to record. The line under **Save clip** counts the replay up, then says `3:00 ready`.
3. When it happens, press `Ctrl+Alt+S`.

The clip is a folder with each part and `clip.mp4`, which opens on a phone or in any editor. A 3 minute clip takes about 1.8 GB (2.3 GB with a camera); turn `clip.mp4` off in **Settings › Replay** to halve it. If the moment is going to last longer than the replay, turn on **Record from the replay** and press **Record**: the take begins with what the replay already holds.

A signal that drops for a while does not empty the replay. A picture of another size does, and Luminifex says so.

**Camera.** Choose any capture card or webcam other than the main source; its sound is never used. A small view of it shows where the 9:16 box falls. If it arrives late, set its **delay**: the file is left as it is and `toma.json` carries the adjustment. While the replay is on, the camera is compressed at 20 Mbps, about 75 MB of memory for every 30 seconds.

</details>

### Studio

Scenes with free layers (capture card, camera, screen, window), smooth or cut transitions, scene hotkeys and streaming.

<p align="center">
  <img src="assets/screenshots/studio.png" alt="The Studio with scenes, layers, transitions and Go live" width="100%">
</p>

Recording in the Studio makes one MP4 with the composed picture and three audio tracks: the mix, the game and the microphone.

**Going live:** in the **Stream** section choose Twitch, YouTube, Kick or another service, paste your stream key (`Ctrl+V`, then Enter), pick the frame rate and bitrate, and press **Go live**. The key is kept encrypted for your Windows user and never shown again. If the connection drops, it reconnects by itself.

### Settings

Image quality, video mode, theme (auto, dark, light), language (English, Spanish) and how Dictifex cleans your voice.

<p align="center">
  <img src="assets/screenshots/settings.png" alt="Settings, with the list of shortcuts" width="100%">
</p>

---

## Shortcuts

| In the app | | Anywhere in Windows | |
|---|---|---|---|
| `F` / `F11` | Full screen | `Ctrl+Alt+S` | Save clip |
| `Esc` | Leave full screen | `Ctrl+Alt+R` | Start or stop recording |
| `Tab` | Studio | `Ctrl+Alt+F1`–`F9` | Scenes |
| `C` | Picture of the game | `Ctrl+Alt+F12` | Plain source |
| `H` | Show or hide the readouts | | |
| `V` / `A` | Next video / audio source | | |
| `↑` / `↓` | Volume | | |
| `←` / `→` | Audio sync | | |
| `P` | Image quality | | |

---

## Install

Luminifex is installed with [Fexarium](https://github.com/israelazt/fexarium), the family's installer: no administrator, checked downloads, and updates you can take back.

> **Not published yet.** The first release is still to come. Until then, [build it from source](#build-from-source).

```powershell
irm https://raw.githubusercontent.com/israelazt/fexarium/main/install.ps1 | iex
fexarium install luminifex
```

## Build from source

You need Windows 10 version 2004 or later (x64), a recent stable Rust toolchain and, to record or stream, a GPU with an H.264 encoder.

```powershell
git clone https://github.com/israelazt/luminifex.git
cd luminifex
cargo build --release -p luminifex   # target\release\luminifex.exe, one file
```

No capture card at hand? `luminifex.exe --test-pattern` shows colour bars.

<details>
<summary><b>Command line</b></summary>

<br>

| Option | What it does |
|---|---|
| `--video NAME` | Opens the card whose name contains `NAME` |
| `--screen N`, `--window TEXT` | Captures a monitor or a window instead |
| `--pip KIND:VALUE`, `--pip-size N` | A second source in a corner |
| `--record`, `--mic` | Starts recording; opens the microphone |
| `--stats`, `--log-stats FILE.csv` | Shows the statistics; writes them to a file |
| `--theme auto\|dark\|light`, `--lang auto\|en\|es` | Appearance and language |
| `--screenshot FILE.png` | Draws a few frames, saves them and exits |
| `--ui-preview` | Made-up devices and fixed settings, for screenshots |
| `--version` | Prints the version |

</details>

<details>
<summary><b>Where your data is</b></summary>

<br>

Settings are in `%LOCALAPPDATA%\Fexarium\Luminifex\settings.json` (a damaged file is kept as `settings.corrupt.json`). The log is `luminifex.log` in the same folder, and it turns over at 1 MB.

</details>

---

## Development

```powershell
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

Some tests use the GPU and the H.264 encoder. To skip them, on a CI runner or a PC busy with a game:

```powershell
$env:LUMINIFEX_NO_HARDWARE = "1"; cargo test --workspace
```

Dependencies only point downward, and a test guards it:

| Crate | What it is |
|---|---|
| `luminifex-domain` | Rules and data without Windows, disk or window, and the ports (traits) |
| `luminifex-stream` | The streaming protocol and its connection |
| `luminifex-platform` | The Windows side: capture, audio, encoder, GPU, compositor, recorder, hotkeys |
| `luminifex-ui` | The interface: builds a frame from a `Model` and returns `Action`s |
| `luminifex-core` | What each action does, against ports only, with a test rig of fakes |
| `apps/luminifex` | The program: window, event loop and wiring |

Read [`ARCHITECTURE.md`](ARCHITECTURE.md) before adding a feature.

<details>
<summary><b>Packaging, tools and fonts</b></summary>

<br>

`tools/package.ps1` makes what Fexarium installs: `dist/luminifex-<version>-windows-x86_64.zip`, with the program and [`fexarium.json`](fexarium.json), and its `.sha256`. A tag `v<version>` publishes both.

- `tools\ui_shots.ps1` takes the same screenshots every time, and `tools\ui_compare.py` compares two sets pixel by pixel.
- `tools\measure.ps1` takes the performance baseline with the capture card, for about 16 minutes.
- Fonts are cut down to what the interface draws. After adding an icon or a new kind of text, run `python tools/subset_fonts.py`.

</details>

---

## Fexarium

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/fexarium-logo-dark.svg">
    <img src="assets/brand/fexarium-logo-light.svg" alt="Fexarium" height="48">
  </picture>
</p>

Luminifex is part of **Fexarium**, a family of Windows apps that share one visual style through [Fexarium Kit](https://github.com/israelazt/fexarium-kit).

## License

[MIT](LICENSE). The bundled fonts keep their own licenses: see [`THIRD_PARTY.md`](THIRD_PARTY.md).

<p align="center">
  <sub>Fexarium · Free software</sub>
</p>
