# Luminifex architecture

Defined on 2026-11-12, after decoupling the app once (see `docs/ARCHITECTURE_REVIEW.md`). The goal is **never having to decouple it again**: every kind of code has a place, and the compiler stops a layer from importing what it should not.

## The crates

| Crate | Is | Holds | Cannot |
|---|---|---|---|
| `luminifex-domain` | The **what** | Pure rules and data: scenes, transitions, geometry, settings, recording as data, diagnostics, texts (`i18n`), palette (`theme`), the **view model** (`Model`, `Action` and their views), the **events** (`AppEvent`), the drawing data (`Vertex`, `GlyphUpload`) and the **ports** (traits) | Windows, its own threads, disk, window |
| `luminifex-stream` | **Going live** (portable) | FLV packaging, the RTMP protocol and the service that keeps the stream up, over the `Transport` port (TCP/TLS). Depends only on `domain`; written once for Windows and Linux | Windows, Direct3D, the window |
| `luminifex-platform` | The **how** on Windows | Adapters: capture, audio, encoder, GPU, compositor, recorder, video and interface renderers (Direct3D), hotkeys, settings on disk, clips folder, counters. Implements the ports | Knowing the app or the interface |
| `luminifex-ui` | **How it looks** | Builds one frame of interface (`Ui`, controls, statistics panel, notices) from a `Model` and returns `Action`s and a draw list. Text with cosmic-text | Windows, Direct3D, services, the window |
| `luminifex-core` | The **when** (library) | `Core`: the services (`Replay`, `Sources`, `Scenes`, `SettingsStorage`, `Telemetry`, `AutoSwitch`…), how the `Model` is composed and what each `Action` does. Works **against ports only** | winit, Windows, the interface, `platform` |
| `luminifex` (binary) | The **composition root** and the window | `main`, the window and the event loop (winit), the cursor and full screen. Creates the real adapters, hands them to `Core`, and connects `Core` ↔ `ui` ↔ renderer | Logic |

```
                       luminifex (binary)
                 /          |          |         \
         luminifex-ui   luminifex-core   |   luminifex-platform
                 \          |          |         /
                          luminifex-domain
```

Arrows only point down. `ui`, `core` and `platform` do not see each other: they talk through `Model`, `Action`, `AppEvent`, the ports and the drawing data, which live in `domain`, and only the binary connects them. Being separate crates, breaking the rule **does not compile**.

## How the work is shared at run time

- **`Core` coordinates; services own their state.** Each service keeps its own and nothing else; there is no shared mutable state between them. `Core` (12 fields) hands them their work and is the only one that joins what touches several at once (settings, window, events):
  - `SourcesService` (`sources_service/`): devices, monitors and windows; the main source (capture card, screen, window or pattern) and how it is kept alive; audio (card or *loopback*) and its recovery. Owns the source machine.
  - `ScenesService` (`scenes_service/`): the compositor, the overlaid layers with their sources, the base layer and the transition between scenes.
  - `ReplayService` (`replay_service/`): replay, clips, recording and microphone.
  - `SettingsStorage` (`settings_storage/`): when settings are written (grouped, at most twice a second) and what happens if it fails.
  - `Telemetry` and `AutoSwitch`: the per-second counters and the automatic switch to compressed mode.
  A service does not call another: `Core` passes it what it needs (for example, the replay's audio *tap* to `SourcesService::route_audio`, or the compositor environment, `SceneEnv`, to `ScenesService`). Whatever decides something that depends on several services (choosing a capture card and remembering it, starting a layer's source) lives in `Core`, in `core/`.
- **The take (Record in the Creator) is another way of writing what the recorder already has**, with no second encoder: the buffer reads the clean source (`FrameFeed::Clean`), the recorder thread writes the video without audio, and each sound goes to its own WAV from the same audio queues, on the same clock. `toma.json` says what there is and how it lines up; it is the contract with the editor. The take belongs to `ReplayService`, not to the mode: changing mode does not stop it.
- **The Creator's camera is a separate source** (`CameraService`): its own capture, in NV12, published in a slot that is neither the main source's nor the output's; its sound is never opened. `Core` decides when it is open (rules R13 of `docs/CREATOR_PLAN.md`). The renderer draws its view under the interface, so it is not in the screenshot, the stream or the recordings. Its own thread compresses it (see below) and in a take it goes to `camara.mp4`, with the same time zero as `juego.mp4`; the delay is not applied to the file: it goes in `toma.json` as a negative `offset_ms`. A camera failure does not stop the take.
- **The camera is compressed only once, whenever the buffer has it** (D17). The `camera-recorder` thread (`recorder/camera_feed.rs`, `camera_video.rs`) lives in the recorder: it keeps in its own `ReplayRing` the same seconds as the game's, with a key frame every half second, and during a take also writes `camara.mp4` (`take_camera.rs` is what the take and the thread say to each other). `Core::sync_camera_feed` gives the buffer the camera chosen in the Creator and none outside it; with a recording requested or running it does not change.
- **A clip by parts is what is already in memory, cut** (`recorder/clip_take.rs`): without compressing again, a folder with `juego.mp4`, `camara.mp4`, the WAVs and `toma.json`, like a take. It is by parts if the buffer reads the clean source, whatever the mode (R14), and carries nothing from before that moment: the recorder notes since when (`Shared::clean_from`) and `Core` cuts the PC's sound before changing picture.
- **Saving does not copy the pictures** (`CAZA_PLAN.md`, S2): the ring keeps them in an `Arc` and a clip takes the pointers. The ready `clip.mp4` (`recorder/ready_clip.rs`) comes from that same window. A take can start in the ring: the backlog is written a few milliseconds at a time (`ActiveRecording::catch_up`) so the encoder is not stopped.
- **The view model is composed in `Core`**, with one function per service (`replay_view`, `sources_view`, `scenes_view`…) that takes neutral data from the service and returns its part of the `Model`. Each is tested alone. `Core::model()` only joins them.
- **Commands go in, events come out.** The interface returns `Action`; `Core::apply(action)` runs it against the services. Services return `AppEvent` (for example "clip saved", "source lost"), with no interface type; the binary decides how to show it (today, a notice). It is a list emptied on each turn of the loop; when plugins arrive it grows into a bus.
- **What `Core` asks of the window it asks through a port**, `Host`: full screen, excluding the window from captures, choosing a folder. The binary implements it with winit and Windows.
- **The binary decides nothing**: each turn of the loop is "read input → `Core::tick` → `Core::model` → `ui.frame(model)` → draw → `Core::apply(actions)`".

## The four modes of Luminifex

The window has four modes, and each does its own thing (see `docs/CREATOR_PLAN.md`; Studio and Settings also `docs/MODES_PLAN.md`):

| Mode | Is | Lives in |
|---|---|---|
| **Direct viewer** | Playing: the picture, two pieces that hide (full screen; volume and screenshot) with the header, and the HUD readings, with the clean main source. Does not record | `ui`: `viewer/`, `hud`, `hud_cards`, `source_picker` |
| **Creator** | Playing while recording: console, camera and microphone as tiles, the footer with save clip and record, and its full-screen layer. Half a screen has its own arrangement (`creator/layout.rs`) | `ui`: `creator/`; the camera: `camera_service.rs`, `core/camera.rs` |
| **Studio** | Producing: scenes on the left, layers and options on the right (audio, recording, **streaming**, data), the transition bar under the picture and the footer | `ui`: `studio/`, `canvas_bar`, `scene_editor` |
| **Settings** | Configuring the app: picture quality, video mode, theme, language, tray. Its own view that replaces the content | `ui`: `settings/`; `domain`: `settings_view`; `app`: `core/settings_actions.rs` |

The mode is **a single value** (`AppMode`, in `domain::navigation`) in the model and in `Core`. The viewer and the Creator are the *player modes* (`AppMode::is_player`). On a mode change (R1-R3 of `docs/CREATOR_PLAN.md`):

- **R1:** both player modes share the rules for the source and full screen; each draws its own screen (`viewer/`, `creator/`) with the same `arena/` components.
- **R2:** in Settings the rules of the mode you came from apply; elsewhere, the mode's own.
- **R3:** while the output is in use (streaming, a recording running or waiting, a clip being saved), changing mode neither stops the buffer nor changes the picture; once free, the mode's rules apply.

Scenes belong to the Studio (R6): in the player modes the scene stops and the main source is shown, and opening the app in the viewer neither starts it nor warns about what it lacks.

This lives in `luminifex-core/src/core/follow_mode.rs`. What is shared (the interface engine, text, options, the window frame) belongs to no mode. **A guard** (`architecture.rs`, `a_mode_of_the_interface_never_reaches_into_another`) fails if a file of one mode names a module of another.

Pending in this design: splitting `Model` and `Action` by mode too (`ViewerView`/`ViewerAction`, `StudioView`/`StudioAction`); today only Settings has its own.

## Rules

1. **Everything that touches hardware, disk or the window is behind a port** (a trait in `domain`). Services are tested with fakes, without a capture card, GPU or window. The real adapter lives in `platform` (or, for the window, in the binary).
2. **Cross-platform (decided 2026-11-14):** (the binary keeps what is not portable in `apps/luminifex/src/os/`: `windows.rs` is the real implementation and `other.rs` answers "not available"; the Linux CI checks that domain, core, interface, platform and binary compile there and that their tests pass) the app will be for **Windows, Linux and iOS**. Today there is only a Windows adapter (and the binary demands it with a `compile_error!`), but every decision must leave the door open: nothing of the operating system outside `platform` (the `windows` crate is not used in `domain`, `core` or `ui`), everything of the system behind a port with a neutral name (`ScreenGrabber`, `ImageOutput`, `SelectionOverlay`, not `Gdi…`), and logic (rules, selection, geometry, formats, file names) in `domain`/`core`, which are portable. A new port is written thinking of what Linux (X11/Wayland, PipeWire) and iOS (sandbox: no global screen capture outside the app itself) would do before fixing its shape; what makes no sense on a platform (for example, the screenshot grabber on iOS) is declared unavailable there, not faked.
3. **Recipe for a new feature**, always in this order:
   1. Model and pure rules in `domain`, with tests.
   2. A port, if it needs hardware, disk or window.
   3. The service in `core`, tested with a fake of the port, and its part of the `Model`. What changes the behaviour of `Core` (an action, a key, a `tick`) is tested with the **`Rig`** (`luminifex-core/src/testing/`): a complete `Core` over fakes of every port and a manual clock (`Core::tick_at`), without touching its internal fields.
   4. The adapter in `platform`.
   5. The view in `ui`: reads from the `Model`, emits `Action`s.
   6. The wiring in the binary (and only that).

   If a feature does not fit this recipe, discuss it before writing it.
4. **Automatic guards** (tests that run with `cargo test`): no source over **400 lines** (test files, 1000) and each `Cargo.toml` depends only on what the table above allows. An exception is written in the test itself, with its reason.
5. **Conventions**
   - An error the user must know about is an `AppEvent`; one they need not is logged with `log_warn!` / `log_error!` / `log_info!` (from `luminifex-domain`; they go to `%LOCALAPPDATA%\Fexarium\Luminifex\luminifex.log`). A guard forbids `println!`/`eprintln!` in production code. Hardware failures come back as `Result<_, String>` through the ports.
   - A port is named for what the service **needs** (`ReplayBuffer`), not for how it is implemented (`Mf…`).
   - A service exposes **data** (`buffer_info()`), not views; `Core` composes the view.
   - A pure function that decides something goes in `domain` or in the service, with its test; never in `Core::apply` or in the binary.

## The contract with Dictifex

Luminifex and Dictifex share no code. After saving, Luminifex runs `dictifex process <folder> --noise … --echo … --voice … --target … --json` and reads one line of JSON (the example both test against is in `tests/data/dictifex-process.json`). Dictifex writes `audio-mic-limpio.wav` next to `audio-mic.wav`, which it does not touch; Luminifex adds the track to `toma.json`. It needs Dictifex 0.2.0 or later, installed by Fexarium; `LUMINIFEX_DICTIFEX` points to another `.exe` for development and testing.

## Where each thing goes

| I want to… | It goes in |
|---|---|
| A decision rule (what to do when…) | `domain`, as a pure function with tests |
| A type that crosses layers (`Action`, `AppEvent`, `Model`, a port) | `domain` |
| Read a device, a file or the GPU | `platform`, behind a port in `domain` |
| Coordinate several stateful things (recording, scenes, measures) | a service in `core` |
| What a mode change does to what is running (scene, replay, microphone) | `core`: `core/follow_mode.rs` |
| The rules of a take: its files, `toma.json`, how much time fits | `domain`: `take.rs`; which pictures the buffer reads, `frame_feed.rs` |
| Write the take | `platform`: `recorder/take.rs` (the running take), `take_audio.rs` and `wav.rs` (its sounds) |
| Ask for a take and what is shown of it | `core`: `replay_service/recording.rs` and `take.rs`, `core/take_view.rs`; `ui`: `creator/`; `domain`: `take_words.rs` (what the notices say) |
| The rules of the camera: its state, the delay, the 9:16 guide | `domain`: `camera.rs` |
| The open camera and when it is open | `core`: `camera_service.rs`, `core/camera.rs` |
| See the camera | `ui`: `creator/`; `platform`: `render/inset.rs`; binary: `shell/camera_view.rs` |
| Compress the camera and write it into the take | `platform`: `recorder/camera_feed.rs`, `camera_video.rs`, `take_camera.rs`; `core`: `replay_service/take_camera.rs` |
| The rules of a clip (where it is cut from) | `domain`: `replay.rs` (`clip_since`, `window`) and `take.rs` (`opening`) |
| The clip by parts | `platform`: `recorder/clip_take.rs`; `core`: `replay_service/clips.rs` |
| The rules of voice cleaning: what Dictifex is asked, what it answers, which version works | `domain`: `voice_clean.rs` and `take.rs` (the `mic_clean` track) |
| The cleaning queue, one at a time, and when a take or clip is queued | `core`: `voice_service.rs`, `replay_service/voice.rs`, `core/voice.rs` |
| Launch `dictifex.exe` (another program: no window, low priority, in a *job object*) and write `toma.json` afterwards | `platform`: `dictifex.rs`, behind the `VoiceCleaner` port |
| Turn service data into what the screen shows | a `*_view` function in `core` |
| Draw or react to the mouse | `ui` |
| A button, a row, a slider, keyboard focus (the Arena design) | `ui`: `arena/`, which knows nothing of screens |
| A colour or a measure | `domain`: `theme.rs` and `design.rs`; a guard forbids writing colours in `ui` |
| Something of the window (cursor, full screen, focus) | the binary, behind the `Host` port |
| Create a real object and pass it to another | the binary |
| A thread or a Windows resource | `platform` |

## Migration status

- [x] Decouple `App` into modules and services with tests (D-1…D-8).
- [x] Step 1: `luminifex-domain` with the pure modules.
- [x] Step 2: `luminifex-core` → `luminifex-platform`, import the domain directly, `settings` and `replay` into the domain, `SettingsStore` as the first port.
- [x] Step 3a–3c: `clips`, `hotkey` and `perf` to `platform`; recording types to the domain; replay ports and events; `ReplayService` tested with fakes.
- [x] Step 4: `Model`, `Action` and all their views (`domain::view`), `i18n` and `theme` are in the domain; looking up the Windows language moved to `platform::system_lang`. The drawing data (`Vertex`, `GlyphUpload`) moves with the interface in step 5.
- [x] Step 5: the drawing data (`Vertex`, `GlyphUpload`, `DrawList`) and `Stats` are in the domain; `UiGpu` takes a `DrawList` instead of the whole `Ui`; and the Direct3D renderers (`render`, `ui_gpu`) live in `platform`.
- [x] Step 6: crate `luminifex-ui` (the interface, with no Windows or Direct3D; depends only on `domain` and cosmic-text). It carries its fonts and its 105 tests.
- [x] Step 7: ports done: `SourceMachine`, `SystemProbe`, `StatsSink`, the rest of `ReplayMachine` and `Host` (the window). All messages to the user are `AppEvent`.
- [x] Step 8: `luminifex-core` is a **library** that depends only on `luminifex-domain` (`Core`, with its public API: `model`, `apply`, `on_key`, `tick`, `take_events`…), and the `luminifex` binary is only the window (`Shell`, the real `Host` and the composition root `run`). The five crates of the table exist and the compiler enforces the dependencies.
- [x] Step 9: automatic guards (`crates/luminifex-domain/tests/architecture.rs`): allowed dependencies per crate and a limit of 400 lines of code per file (1000 in `tests.rs`). `encode`, `compose`, `render`, `scene_runtime` and `controls/scenes` were split.

- [x] `Core` harness (block 1 of `docs/HARDENING_PLAN.md`): `testing/` with fakes of `ReplayMachine`, `SourceMachine`, `SystemProbe`, `StatsSink` and `Host`, and `Rig` to build a `Core` over them. The whole-app tests are in `core/tests.rs`.

- [x] `Core` into services (block 8 of `docs/HARDENING_PLAN.md`): `SourcesService`, `ScenesService` and `SettingsStorage` own their state and have their own tests; `Core` went from 23 to 12 fields. The size guard now cuts only at `#[cfg(test)] mod tests` (before, a `#[cfg(test)] mod x;` at the top of a file left almost nothing counted).

Each step leaves the app working, with all tests, a run with the real app and a pixel-by-pixel comparison of the interface, and is committed and pushed on its own.
