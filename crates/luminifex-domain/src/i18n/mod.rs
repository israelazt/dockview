//! UI strings in American English and Latin American Spanish.

/// Languages the interface is available in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Es,
}

pub use crate::settings::LangMode;

/// Resolving the stored preference against the detected system language.
pub trait LangModeExt {
    fn resolve(self, system: Lang) -> Lang;
}

impl LangModeExt for LangMode {
    /// Resolves the preference given the detected system language.
    fn resolve(self, system: Lang) -> Lang {
        match self {
            Self::Auto => system,
            Self::En => Lang::En,
            Self::Es => Lang::Es,
        }
    }
}

impl Lang {
    /// Maps a Windows LANGID to a supported language. Any Spanish variant
    /// maps to Spanish; everything else falls back to English.
    pub fn from_langid(langid: u16) -> Self {
        const LANG_SPANISH: u16 = 0x0A;
        if langid & 0x03FF == LANG_SPANISH {
            Self::Es
        } else {
            Self::En
        }
    }
}

/// Declares every translatable string once, with both texts, and builds from
/// that the [`Key`] enum, [`ALL_KEYS`] and the two lookups. A key cannot exist
/// without both translations, and the list cannot fall out of step with the
/// enum, because there is nothing to keep in step.
macro_rules! strings {
    ($($key:ident => $en:literal, $es:literal;)*) => {
        /// Every translatable string.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Key {
            $($key),*
        }

        /// All keys, for completeness tests.
        pub const ALL_KEYS: [Key; [$(Key::$key),*].len()] = [$(Key::$key),*];

        fn en(key: Key) -> &'static str {
            match key {
                $(Key::$key => $en),*
            }
        }

        fn es(key: Key) -> &'static str {
            match key {
                $(Key::$key => $es),*
            }
        }
    };
}

strings! {
    Live => "Live", "En vivo";
    Connecting => "Connecting…", "Conectando…";
    Disconnected => "Disconnected", "Desconectado";
    NoDevice => "No device", "Sin dispositivo";
    Volume => "Volume", "Volumen";
    Sync => "Sync", "Sincronía";
    Settings => "Settings", "Ajustes";
    Fullscreen => "Full screen", "Pantalla completa";
    Video => "Video", "Video";
    Audio => "Audio", "Audio";
    ImageQuality => "Image quality", "Calidad de imagen";
    PresetPerformance => "Performance", "Rendimiento";
    PresetBalanced => "Balanced", "Equilibrado";
    PresetHigh => "High", "Alta";
    Theme => "Theme", "Tema";
    Language => "Language", "Idioma";
    Auto => "Auto", "Automático";
    Dark => "Dark", "Oscuro";
    Light => "Light", "Claro";
    English => "English", "English";
    Spanish => "Español", "Español";
    Statistics => "Statistics", "Estadísticas";
    Performance => "Performance", "Rendimiento";
    Display => "Display", "Pantalla";
    Diagnosis => "Diagnosis", "Diagnóstico";
    DeviceMode => "Device mode", "Modo del dispositivo";
    Received => "Frames received", "Frames recibidos";
    Shown => "Frames shown", "Frames mostrados";
    Dropped => "Frames skipped", "Frames saltados";
    AppLatency => "App latency", "Latencia de la app";
    Cpu => "CPU (this app)", "CPU (esta app)";
    GpuPerFrame => "GPU per frame", "GPU por frame";
    Memory => "Memory", "Memoria";
    AudioBuffer => "Audio buffer", "Búfer de audio";
    Monitor => "Monitor", "Monitor";
    WindowSize => "Window", "Ventana";
    Bandwidth => "Mode data rate", "Datos del modo";
    Measuring => "Measuring…", "Midiendo…";
    FindHealthy => "Everything looks good.", "Todo parece estar bien.";
    FindNoVideo => "No video device found. Check the cable and the capture card.", "No se encontró ningún dispositivo de video. Revisa el cable y la capturadora.";
    FindVideoLost => "The capture card stopped responding. Trying to reconnect…", "La capturadora dejó de responder. Intentando reconectar…";
    FindNeedsUsb3 => "This mode needs a fast USB 3 port. Try a USB 3 port without a hub, or a lower mode.", "Este modo necesita un puerto USB 3 rápido. Prueba un puerto USB 3 sin hub, o un modo menor.";
    FindCaptureLow => "The device sends fewer frames than its mode promises. Low light (webcams), a busy USB port or the source itself can cause this.", "El dispositivo envía menos frames de los que anuncia. La poca luz (en webcams), un puerto USB saturado o la propia fuente pueden causarlo.";
    FindDropping => "Some frames are being skipped. Try the Performance image quality.", "Se están saltando frames. Prueba la calidad de imagen «Rendimiento».";
    FindHighCpu => "The app is using a lot of CPU. Close other heavy programs.", "La app usa mucha CPU. Cierra otros programas pesados.";
    FindSlowGpu => "Drawing takes a big part of each frame. Try the Performance image quality.", "Dibujar ocupa gran parte de cada frame. Prueba la calidad de imagen «Rendimiento».";
    FindAudioLost => "The audio device was lost. Choose it again in Settings.", "Se perdió el dispositivo de audio. Vuelve a elegirlo en Ajustes.";
    VideoMode => "Video mode", "Modo de video";
    TransitionSmooth => "Smooth", "Suave";
    TransitionCut => "Cut", "Corte";
    TransitionBarTitle => "Transition", "Transición";
    CanvasSnap => "Snap", "Imán";
    CanvasGrid => "Grid", "Cuadrícula";
    CanvasFit => "Fit", "Ajustar";
    ModeCompressed => "Compressed", "Comprimido";
    FindSwitched => "Switched to a compressed video mode because the USB port could not carry the uncompressed one. Use a USB 3 port and choose Auto in Settings to try again.", "Se cambió a un modo de video comprimido porque el puerto USB no podía con el modo sin comprimir. Usa un puerto USB 3 y elige «Automático» en Ajustes para volver a probar.";
    InstantReplay => "Instant replay", "Repetición instantánea";
    ReplayOff => "Off — turn it on to keep the last moments.", "Apagada: actívala para guardar los últimos momentos.";
    ReplayRecording => "Recording", "Grabando";
    ReplayStarting => "Starting…", "Iniciando…";
    ReplayUnavailable => "Not available on this PC.", "No disponible en este PC.";
    ReplayKeep => "Keep the last", "Guardar los últimos";
    ReplayHint => "A clip has at least this much. Hotkey: {hotkey}", "Un clip tiene al menos este tiempo. Atajo: {hotkey}";
    ReplayMemory => "Uses about {size} of memory.", "Usa unos {size} de memoria.";
    ReplayMemoryLimit => "Uses about {size} of memory. This is the longest this PC's memory allows.", "Usa unos {size} de memoria. Es lo más largo que permite la memoria de este PC.";
    Microphone => "Microphone", "Micrófono";
    MicDefault => "Automatic", "Automático";
    MicUnavailable => "Microphone not available", "Micrófono no disponible";
    ToastMicOn => "Microphone is on", "Micrófono activado";
    ToastMicOff => "Microphone is off", "Micrófono apagado";
    ToastRecStarted => "Recording started", "Grabación iniciada";
    ToastRecSaved => "Recording saved", "Grabación guardada";
    ToastRecFailed => "Could not record", "No se pudo grabar";
    ToastStopRecordingFirst => "Stop the recording first", "Detén primero la grabación";
    ToastRecDiskFull => "Recording stopped: the disk is almost full", "Grabación detenida: el disco está casi lleno";
    ToastRecNewPart => "The picture changed size: recording continues in a new file", "La imagen cambió de tamaño: la grabación sigue en un archivo nuevo";
    ToastRecNoSignal => "There is no video signal to record", "No hay señal de video para grabar";
    ToastLowDisk => "Low disk space: the recording will stop if it fills up", "Poco espacio en disco: la grabación se detendrá si se llena";
    ToastRecNoSpace => "Not enough free disk space to record", "No hay espacio suficiente en el disco para grabar";
    RecordingQuality => "Recording quality", "Calidad de grabación";
    QualityNormal => "Normal", "Normal";
    QualityHigh => "High", "Alta";
    QualityHint => "A recording takes about {size} per hour.", "Una grabación ocupa unos {size} por hora.";
    ChangeFolder => "Change…", "Cambiar…";
    ToastFolderNotWritable => "Cannot save to that folder", "No se puede guardar en esa carpeta";
    ToastQualityChanged => "Quality changed: the replay buffer starts over", "Calidad cambiada: el búfer del replay empieza de nuevo";
    SourceCapture => "Capture card", "Capturadora";
    SourceScreen => "Screen", "Pantalla";
    SourceApp => "Application window", "Ventana de aplicación";
    SourceCamera => "Camera", "Cámara";
    SourceNoCamera => "No camera", "Sin cámara";
    SourceScreenWord => "Screen", "Pantalla";
    SourcePrimary => "primary", "principal";
    ToastSourceLost => "The captured window closed: back to the capture card", "La ventana capturada se cerró: de vuelta a la capturadora";
    ToastSourceFailed => "That window cannot be captured: back to the capture card", "No se puede capturar esa ventana: de vuelta a la capturadora";
    ToastAudioLost => "The capture card's sound stopped: reconnecting", "El sonido de la capturadora se detuvo: reconectando";
    ToastSettingsNotSaved => "Your settings could not be saved", "No se pudieron guardar tus ajustes";
    StudioTitle => "Studio", "Estudio";
    StudioVolume => "Volume", "Volumen";
    StudioRecord => "Record", "Grabar";
    StudioStopRecording => "Stop recording", "Detener grabación";
    StudioSources => "Sources", "Fuentes";
    StudioScenes => "Scenes", "Escenas";
    StudioLayersSources => "Layers & sources", "Capas y fuentes";
    StudioAudio => "Audio", "Audio";
    StudioRecording => "Recording", "Grabación";
    StudioStream => "Stream", "Emisión";
    StreamService => "Service", "Servicio";
    StreamOther => "Other", "Otro";
    StreamServer => "Server address", "Dirección del servidor";
    StreamServerHint => "Paste the server address", "Pega la dirección del servidor";
    StreamKeyTitle => "Stream key", "Clave de emisión";
    StreamKeyHint => "Paste your stream key", "Pega tu clave de emisión";
    StreamKeySaved => "Saved. Paste another to replace it", "Guardada. Pega otra para cambiarla";
    StreamFps => "Frames per second", "Imágenes por segundo";
    StreamBitrate => "Video bitrate (kbps)", "Bitrate de vídeo (kbps)";
    StreamGoLive => "Go live", "Emitir";
    StreamStop => "Stop streaming", "Detener emisión";
    StreamAdvice => "{service} recommends {min}–{max} kbps", "{service} recomienda {min}–{max} kbps";
    StreamAdviceLow => "Yours is low: the picture may look soft", "El tuyo es bajo: la imagen puede verse blanda";
    StreamAdviceHigh => "Yours is high: the platform may refuse it or recompress it", "El tuyo es alto: la plataforma puede rechazarlo o recomprimirlo";
    StreamHealthGood => "Connection stable", "Conexión estable";
    StreamHealthWeak => "Connection unstable: some pictures are being lost", "Conexión inestable: se están perdiendo imágenes";
    StreamHealthPoor => "Connection poor: lower the bitrate or check your network", "Conexión mala: baja el bitrate o revisa tu red";
    StreamReconnects => "{n} reconnections", "{n} reconexiones";
    StreamLiveDetails => "{kbps} kbps · {lost} lost", "{kbps} kbps · {lost} perdidos";
    StreamHint => "What the viewer shows is what goes out, with the sound of the game and the microphone. The key is kept encrypted for your Windows user.", "Se emite lo que ves en el visor, con el sonido del juego y del micrófono. La clave se guarda cifrada para tu usuario de Windows.";
    StudioStats => "Statistics", "Estadísticas";
    TipStudio => "Open the Studio panel with every tool (Tab)", "Abrir el panel Estudio con todas las herramientas (Tab)";
    TipStudioClose => "Close the Studio panel (Tab)", "Cerrar el panel Estudio (Tab)";
    StartupFailedTitle => "Luminifex could not start", "Luminifex no pudo iniciar";
    StartupFailedWindow => "The window could not be created.", "No se pudo crear la ventana.";
    StartupFailedGraphics => "Direct3D could not be started. Updating the graphics driver may fix it.", "No se pudo iniciar Direct3D. Actualizar el controlador de la tarjeta gráfica puede arreglarlo.";
    StartupFailedLog => "Details are in the log:", "Los detalles están en el registro:";
    ToastAudioBack => "The sound is back", "El sonido volvió";
    ToastMicLost => "The microphone disconnected: reconnecting", "El micrófono se desconectó: reconectando";
    ToastMicBack => "The microphone is back", "El micrófono volvió";
    ToastPipLost => "The corner source stopped and was taken off the picture", "La fuente de la esquina se detuvo y se quitó de la imagen";
    ToastSceneMissing => "Part of the scene is not available right now", "Una parte de la escena no está disponible ahora";
    ScenePlain => "Single source", "Fuente simple";
    SceneNew => "New scene", "Nueva escena";
    SceneLayers => "Layers", "Capas";
    SceneAddSource => "Add a source", "Añadir una fuente";
    SceneBaseTag => "base", "base";
    SceneLayerOne => "layer", "capa";
    SceneLayerMany => "layers", "capas";
    ScenePlainNote => "Direct source", "Fuente directa";
    SceneDefaultName => "Scene {n}", "Escena {n}";
    TipScenes => "Scenes: arrange several sources in one picture", "Escenas: combina varias fuentes en una sola imagen";
    TipSceneDelete => "Delete this scene", "Borrar esta escena";
    SceneEditLayers => "Edit layers on the picture", "Editar capas en la imagen";
    ToastHotkeyBusy => "The capture hotkey is used by another program", "Otro programa usa el atajo de captura";
    ToastPrintScreenWindows => "Windows keeps Print Screen: turn off \"Use the Print screen button to open screen capture\" in Accessibility > Keyboard", "Windows se queda con Impr Pant: desactiva «Usar el botón Impr Pant para abrir la captura de pantalla» en Accesibilidad > Teclado";
    ToastScreenshotSaved => "Screenshot saved", "Captura guardada";
    ToastScreenshotCopied => "Screenshot copied", "Captura copiada";
    ToastScreenshotFailed => "Could not take the screenshot", "No se pudo hacer la captura";
    ToastScreenshotSavedCopied => "Saved and copied", "Guardada y copiada";
    ToastStreamLive => "You are live", "Estás en directo";
    ToastStreamReconnecting => "The connection dropped: trying to reconnect", "Se cortó la conexión: intentando reconectar";
    ToastStreamBack => "Back live", "De vuelta en directo";
    ToastStreamFailed => "The stream ended: the server refused it or the connection is lost", "La emisión terminó: el servidor la rechazó o se perdió la conexión";
    ToastStreamNoKey => "Enter your stream key first", "Primero escribe tu clave de emisión";
    ToastStreamBadAddress => "Enter the server address (rtmp:// or rtmps://)", "Escribe la dirección del servidor (rtmp:// o rtmps://)";
    ToastStreamStartFailed => "The stream could not be started", "No se pudo iniciar la emisión";
    ToastStreamPoor => "The connection is losing many pictures: lower the bitrate or check your network", "La conexión pierde muchas imágenes: baja el bitrate o revisa tu red";
    ToastStreamStopped => "Stream ended", "Emisión terminada";
    ToastCreatorShowsOutput => "You see what is being streamed or recorded", "Ves lo que se está emitiendo o grabando";
    ToastRecordInCreator => "Recording and clips are in the Creator", "Las grabaciones y los clips se hacen en el Creador";
    ToastNoTakeWhileLive => "You cannot start a recording here while live", "Aquí no se puede empezar a grabar mientras emites";
    ToastMicStillOpen => "The microphone is still open", "El micrófono sigue abierto";
    ToastTakeWithoutMic => "Recording without your voice: the microphone is off", "Grabando sin tu voz: el micrófono está apagado";
    ToastTakeWithoutCamera => "The camera gives no picture yet: recording without it", "La cámara no da imagen: se graba sin ella";
    ToastTakeCameraFailed => "The camera could not be recorded: everything else goes on", "No se pudo grabar la cámara: lo demás sigue";
    ToastClipWithoutCamera => "The camera gives no picture now: the clip may go without it", "La cámara no da imagen ahora: el clip puede ir sin ella";
    ToastTakeGameLost => "The game's picture is gone: the take goes on with its sound", "Se perdió la imagen del juego: la toma sigue con el sonido";
    ToastTakeGameBack => "The game's picture is back", "Volvió la imagen del juego";
    ToastTakeCameraLost => "The camera gives no picture: the rest of the take goes on", "La cámara no da imagen: el resto de la toma sigue";
    ToastTakeCameraBack => "The camera is back in the take", "La cámara vuelve a la toma";
    ToastFinishTakeFirst => "Finish the take before going live", "Termina la toma antes de emitir";
    ToastTakeWithoutGameSound => "No game sound from a whole monitor: capture the game's window instead", "Un monitor entero va sin sonido del juego: captura la ventana del juego";
    TakeGame => "Game", "Juego";
    TakeMic => "Microphone", "Micrófono";
    TroubleGame => "No game picture", "Sin imagen del juego";
    TroubleMic => "Microphone lost", "Micrófono perdido";
    TroubleCamera => "No camera", "Sin cámara";
    TroubleDisk => "Low disk space", "Poco espacio";
    TakeNoGameSound => "No game sound", "Sin sonido del juego";
    TakeMicOff => "Microphone off", "Micrófono apagado";
    TakeTimeLeft => "{n} left", "Quedan {n}";
    NavViewer => "Live view", "Visor directo";
    NavCreator => "Creator", "Creador";
    NavStudio => "Studio mode", "Modo Estudio";
    SettingsGroupImage => "Picture", "Imagen";
    SettingsGroupLook => "Appearance", "Apariencia";
    SettingsGroupApp => "App", "Aplicación";
    SettingsKeepInTray => "Keep running in the tray", "Seguir en la bandeja";
    SettingsKeepInTrayHint => "The window closes, but the replay and the hotkeys stay on.", "La ventana se cierra, pero el replay y los atajos siguen activos.";
    NavSettings => "Settings", "Ajustes";
    NavEncoderReady => "READY", "LISTO";
    NavEncoderActive => "ACTIVE", "ACTIVO";
    NavEncoderNone => "NO ENCODER", "SIN CODIFICADOR";
    NavDrops => "DROPS/s", "PÉRDIDAS/s";
    NavOffline => "Offline", "Sin emitir";
    NavConnecting => "Connecting", "Conectando";
    NavLive => "LIVE", "EN DIRECTO";
    NavReconnecting => "Reconnecting", "Reconectando";
    StripLabel => "Shortcuts:", "Atajos:";
    StripStudio => "Studio", "Estudio";
    StripFullscreen => "Full screen", "Pantalla completa";
    StripSaveClip => "Save clip", "Guardar clip";
    StripRecord => "Record", "Grabar";
    StripScenes => "Scenes", "Escenas";
    HudLatency => "LATENCY", "LATENCIA";
    HudUltraLow => "ULTRA LOW", "ULTRA BAJA";
    HudLow => "LOW", "BAJA";
    HudMedium => "MEDIUM", "MEDIA";
    HudHigh => "HIGH", "ALTA";
    HudReplayArmed => "REPLAY ARMED", "REPLAY ARMADO";
    HudReplayStarting => "REPLAY STARTING", "REPLAY INICIANDO";
    HudReplayOff => "REPLAY OFF", "REPLAY APAGADO";
    HudReplayNone => "NO REPLAY", "SIN REPLAY";
    HudHealth => "Pipeline health", "Salud del pipeline";
    HudDrops => "drops/s", "pérdidas/s";
    BarSave => "Save clip", "Guardar clip";
    BarRecord => "Record", "Grabar";
    BarCapture => "Screenshot", "Captura";
    TipReplayLength => "Length of the clip: {seconds}. Click to change it", "Duración del clip: {seconds}. Pulsa para cambiarla";
    TipCapture => "Take a screenshot", "Hacer una captura de pantalla";
    TipMicOn => "Turn the microphone on", "Encender el micrófono";
    TipMicOff => "Turn the microphone off", "Apagar el micrófono";
    TipCameraView => "Show or hide the camera", "Mostrar u ocultar la cámara";
    TipCameraDelay => "How late the camera arrives compared to the game", "Cuánto llega tarde la cámara respecto al juego";
    CameraAbsent => "Camera not connected", "Cámara desconectada";
    CameraBusy => "In use by another source", "En uso por otra fuente";
    CameraOpening => "Opening the camera…", "Abriendo la cámara…";
    CameraNoSignal => "No camera signal", "Cámara sin señal";
    CameraDelayValue => "Delay {n} ms", "Retraso {n} ms";
    TipHudHide => "Hide the readouts (H)", "Ocultar los datos (H)";
    TipStill => "Take a picture of the game (C)", "Foto del juego (C)";
    StripStill => "Photo", "Foto";
    TipHudShow => "Show the readouts (H)", "Mostrar los datos (H)";
    HealthOk => "PIPELINE HEALTHY", "PIPELINE SANO";
    HealthAttention => "NEEDS ATTENTION", "REQUIERE ATENCIÓN";
    RailLog => "Open the log", "Abrir el registro";
    WindowMinimize => "Minimize", "Minimizar";
    WindowMaximize => "Maximize", "Maximizar";
    WindowRestore => "Restore", "Restaurar";
    WindowClose => "Close", "Cerrar";
    TrayTip => "Luminifex", "Luminifex";
    TrayNewCapture => "New screenshot", "Nueva captura";
    TrayOpen => "Open Luminifex", "Abrir Luminifex";
    TrayQuit => "Quit", "Salir";
    SnapModeRect => "Rectangle", "Rectángulo";
    SnapModeWindow => "Window", "Ventana";
    SnapModeFull => "Full screen", "Pantalla completa";
    SnapModeFree => "Free-form", "Forma libre";
    SceneRename => "Rename this scene", "Renombrar esta escena";
    SceneDeleteAsk => "Delete it?", "¿Borrarla?";
    SceneDeleteYes => "Delete", "Borrar";
    SceneDeleteNo => "Cancel", "Cancelar";
    TipSources => "Choose what to capture: a capture card, a screen or an application", "Elegir qué capturar: una capturadora, una pantalla o una aplicación";
    TipReplay => "Instant replay options", "Opciones de la repetición instantánea";
    TipSave => "Save the last {seconds} as a clip ({hotkey})", "Guardar los últimos {seconds} como clip ({hotkey})";
    TipSaveOff => "Instant replay is off: turn it on to save clips", "La repetición instantánea está apagada: actívala para guardar clips";
    TipRecord => "Start recording ({hotkey})", "Empezar a grabar ({hotkey})";
    TipRecordStop => "Stop recording ({hotkey})", "Detener la grabación ({hotkey})";
    TipRecordCancel => "Cancel: still waiting to start ({hotkey})", "Cancelar: aún esperando para empezar ({hotkey})";
    TipSettings => "Settings: devices, image and language", "Ajustes: dispositivos, imagen e idioma";
    TipFullscreen => "Fullscreen (F)", "Pantalla completa (F)";
    TipExitFullscreen => "Leave fullscreen (Esc)", "Salir de pantalla completa (Esc)";
    TipVolume => "Volume (↑ ↓ or the mouse wheel)", "Volumen (↑ ↓ o la rueda del ratón)";
    SaveClip => "Save clip", "Guardar clip";
    OpenFolder => "Open folder", "Abrir carpeta";
    ToastClipSaved => "Clip saved", "Clip guardado";
    ToastClipFailed => "Could not save the clip", "No se pudo guardar el clip";
    ToastTurnOnFirst => "Turn on instant replay first", "Activa primero la repetición instantánea";
    ToastReplayOn => "Instant replay is on", "Repetición instantánea activada";
    ToastReplayOff => "Instant replay is off", "Repetición instantánea desactivada";
    ToastSaving => "Saving clip…", "Guardando clip…";
}

/// A length of time as people say it: `45 s`, `2 min`, `1 min 30 s`.
pub fn duration_label(seconds: u32) -> String {
    match (seconds / 60, seconds % 60) {
        (0, s) => format!("{s} s"),
        (m, 0) => format!("{m} min"),
        (m, s) => format!("{m} min {s} s"),
    }
}

/// A memory size for people: `640 MB`, `1.5 GB`.
pub fn size_label(bytes: u64) -> String {
    let mb = bytes as f64 / 1e6;
    if mb < 1000.0 {
        format!("{:.0} MB", (mb / 10.0).round() * 10.0)
    } else {
        format!("{:.1} GB", mb / 1000.0)
    }
}

/// Looks up `key` in `lang`.
pub fn tr(lang: Lang, key: Key) -> &'static str {
    match lang {
        Lang::En => en(key),
        Lang::Es => es(key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_a_non_empty_string_in_both_languages() {
        for key in ALL_KEYS {
            for lang in [Lang::En, Lang::Es] {
                assert!(!tr(lang, key).is_empty(), "{key:?} in {lang:?}");
            }
        }
    }

    #[test]
    fn all_keys_list_has_no_duplicates() {
        for (i, a) in ALL_KEYS.iter().enumerate() {
            assert!(!ALL_KEYS[i + 1..].contains(a), "{a:?} listed twice");
        }
    }

    #[test]
    fn spanish_and_english_actually_differ_where_expected() {
        assert_eq!(tr(Lang::En, Key::Settings), "Settings");
        assert_eq!(tr(Lang::Es, Key::Settings), "Ajustes");
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(duration_label(5), "5 s");
        assert_eq!(duration_label(45), "45 s");
        assert_eq!(duration_label(60), "1 min");
        assert_eq!(duration_label(90), "1 min 30 s");
        assert_eq!(duration_label(600), "10 min");
        assert_eq!(duration_label(0), "0 s");
    }

    #[test]
    fn the_replay_hint_keeps_its_placeholder_in_both_languages() {
        for lang in [Lang::En, Lang::Es] {
            assert!(tr(lang, Key::ReplayHint).contains("{hotkey}"), "{lang:?}");
            assert!(tr(lang, Key::ReplayMemory).contains("{size}"), "{lang:?}");
            assert!(tr(lang, Key::QualityHint).contains("{size}"), "{lang:?}");
            assert!(
                tr(lang, Key::ReplayMemoryLimit).contains("{size}"),
                "{lang:?}"
            );
        }
    }

    #[test]
    fn any_spanish_langid_maps_to_spanish() {
        assert_eq!(Lang::from_langid(0x0C0A), Lang::Es); // es-ES (modern)
        assert_eq!(Lang::from_langid(0x080A), Lang::Es); // es-MX
        assert_eq!(Lang::from_langid(0x540A), Lang::Es); // es-US
        assert_eq!(Lang::from_langid(0x0409), Lang::En); // en-US
        assert_eq!(Lang::from_langid(0x0416), Lang::En); // pt-BR falls back
    }

    #[test]
    fn auto_follows_the_system_and_manual_overrides_it() {
        assert_eq!(LangMode::Auto.resolve(Lang::Es), Lang::Es);
        assert_eq!(LangMode::Auto.resolve(Lang::En), Lang::En);
        assert_eq!(LangMode::En.resolve(Lang::Es), Lang::En);
        assert_eq!(LangMode::Es.resolve(Lang::En), Lang::Es);
    }

    #[test]
    fn every_key_is_listed_once_and_in_order() {
        // `ALL_KEYS` is built from the same declaration as the enum, so the
        // first key is the first one declared and the count matches.
        assert_eq!(ALL_KEYS[0], Key::Live);
        assert_eq!(ALL_KEYS.last(), Some(&Key::ToastSaving));
        assert!(ALL_KEYS.len() > 100);
    }
}
