# Arquitectura de Luminifex

Definida el 2026-11-12, después de desacoplar la app una vez (ver `docs/ARCHITECTURE_REVIEW.md`). El objetivo es **no tener que volver a desacoplarla**: cada tipo de código tiene un sitio, y el compilador impide que una capa importe lo que no debe.

## Los crates

| Crate | Es | Contiene | No puede |
|---|---|---|---|
| `luminifex-domain` | El **qué** | Reglas y datos puros: escenas, transiciones, geometría, ajustes, grabación como datos, diagnóstico, textos (`i18n`), paleta (`theme`), el **modelo de vista** (`Model`, `Action` y sus vistas), los **eventos** (`AppEvent`), los datos de dibujo (`Vertex`, `GlyphUpload`) y los **puertos** (traits) | Windows, hilos propios, disco, ventana |
| `luminifex-stream` | El **salir en directo** (portátil) | Empaquetado FLV, protocolo RTMP y el servicio que mantiene la emisión, sobre el puerto `Transport` (TCP/TLS). Solo depende de `domain`; se escribe una vez para Windows y Linux | Windows, Direct3D, la ventana |
| `luminifex-platform` | El **cómo** en Windows | Adaptadores: captura, audio, codificador, GPU, compositor, grabador, renderizador de vídeo y de interfaz (Direct3D), atajos, ajustes en disco, carpeta de clips, contadores. Implementa los puertos | Conocer la app o la interfaz |
| `luminifex-ui` | El **cómo se ve** | Construye un fotograma de interfaz (`Ui`, controles, panel de estadísticas, avisos) a partir de un `Model` y devuelve `Action`s y una lista de dibujo. Texto con cosmic-text | Windows, Direct3D, servicios, la ventana |
| `luminifex-core` | El **cuándo** (biblioteca) | `Core`: los servicios (`Replay`, `Sources`, `Scenes`, `SettingsStorage`, `Telemetry`, `AutoSwitch`…), cómo se compone el `Model` y qué hace cada `Action`. Trabaja **solo contra puertos** | winit, Windows, la interfaz, `platform` |
| `luminifex` (binario) | La **raíz de composición** y la ventana | `main`, la ventana y el bucle de eventos (winit), el cursor y la pantalla completa. Crea los adaptadores reales, se los da a `Core`, y conecta `Core` ↔ `ui` ↔ renderizador | Lógica |

```
                       luminifex (binario)
                 /          |          |         \
         luminifex-ui   luminifex-core   |   luminifex-platform
                 \          |          |         /
                          luminifex-domain
```

Las flechas solo van hacia abajo. `ui`, `app` y `platform` no se ven entre sí: se hablan por `Model`, `Action`, `AppEvent`, los puertos y los datos de dibujo, que viven en `domain`, y solo el binario los conecta. Como son crates distintos, romper la regla **no compila**.

## Cómo se reparte el trabajo en tiempo de ejecución

- **`Core` coordina; los servicios son dueños de su estado.** Cada servicio guarda lo suyo y nada más; no hay estado compartido mutable entre ellos. `Core` (12 campos) los reparte el trabajo y es el único que junta lo que toca varios a la vez (ajustes, ventana, eventos):
  - `SourcesService` (`sources_service/`): los dispositivos, los monitores y las ventanas; la fuente principal (capturadora, pantalla, ventana o patrón) y cómo se mantiene viva; el audio (tarjeta o *loopback*) y su recuperación. Posee la máquina de fuentes.
  - `ScenesService` (`scenes_service/`): el compositor, las capas superpuestas con sus fuentes, la capa base y la transición entre escenas.
  - `ReplayService` (`replay_service/`): el replay, los clips, la grabación y el micrófono.
  - `SettingsStorage` (`settings_storage/`): cuándo se escriben los ajustes (agrupado, a lo sumo dos veces por segundo) y qué pasa si falla.
  - `Telemetry` y `AutoSwitch`: los contadores de cada segundo y el cambio automático a modo comprimido.
  Un servicio no llama a otro: `Core` le pasa lo que necesita (por ejemplo, el *tap* de audio del replay a `SourcesService::route_audio`, o el entorno del compositor, `SceneEnv`, a `ScenesService`). Lo que decide algo que depende de varios servicios (elegir una capturadora y recordarla, arrancar la fuente de una capa) vive en `Core`, en `core/`.
- **La toma (Grabar en el Creador) es otra forma de escribir lo que el grabador ya tiene**, sin un segundo codificador: el búfer lee la fuente limpia (`FrameFeed::Clean`), el hilo del grabador escribe el vídeo sin audio, y los sonidos van a un WAV cada uno desde las mismas colas de audio, con el mismo reloj. `toma.json` dice qué hay y cómo encaja; es el contrato con el editor. La toma es del `ReplayService`, no del modo: cambiar de modo no la para.
- **La cámara del Creador es una fuente aparte** (`CameraService`): su propia captura, en NV12, que publica en un slot que no es el de la fuente principal ni el de la salida; su sonido no se abre nunca. Cuándo está abierta lo decide `Core` (reglas R13 de `docs/CREATOR_PLAN.md`). Su vista la dibuja el renderizador bajo la interfaz, así que no entra en la foto, la emisión ni las grabaciones. La comprime un hilo propio (ver abajo) y en la toma va a `camara.mp4`, con el mismo cero de tiempo que `juego.mp4`; el retraso no se aplica al archivo: va en `toma.json` como `offset_ms` negativo. Un fallo de la cámara no para la toma.
- **La cámara se comprime una sola vez, siempre que el búfer la tenga** (D17). El hilo `camera-recorder` (`recorder/camera_feed.rs`, `camera_video.rs`) vive en el grabador: guarda en su propio `ReplayRing` los mismos segundos que el del juego, con una imagen clave cada medio segundo, y durante una toma escribe además `camara.mp4` (`take_camera.rs` es lo que la toma y el hilo se dicen). `Core::sync_camera_feed` da al búfer la cámara elegida en el Creador y ninguna fuera; con una grabación pedida o en marcha no se cambia.
- **El clip por partes es lo que ya está en memoria, cortado** (`recorder/clip_take.rs`): sin volver a comprimir, una carpeta con `juego.mp4`, `camara.mp4`, los WAV y `toma.json`, como una toma. Es por partes si el búfer lee la fuente limpia, sea cual sea el modo (R14), y no lleva nada anterior a ese momento: el grabador apunta desde cuándo (`Shared::clean_from`) y `Core` corta el sonido del PC antes de cambiar de imagen.
- **Guardar no copia las imágenes** (`CAZA_PLAN.md`, S2): el anillo las guarda en un `Arc` y un clip se lleva los punteros. El `clip.mp4` listo (`recorder/ready_clip.rs`) sale de esa misma ventana. Una toma puede empezar en el anillo: lo atrasado se escribe de pocos en pocos milisegundos (`ActiveRecording::catch_up`) para no parar al codificador.
- **El modelo de vista se compone en `Core`**, con una función por servicio (`replay_view`, `sources_view`, `scenes_view`…) que recibe datos neutros del servicio y devuelve la parte del `Model` que le toca. Cada una se prueba sola. `Core::model()` solo las junta.
- **Órdenes entran, eventos salen.** La interfaz devuelve `Action`; `Core::apply(action)` la ejecuta contra los servicios. Los servicios devuelven `AppEvent` (por ejemplo «clip guardado», «fuente perdida»), sin ningún tipo de interfaz; el binario decide cómo mostrarlo (hoy, un aviso). Es una lista que se vacía en cada vuelta del bucle; cuando lleguen los plugins se amplía a un bus.
- **Lo que `Core` pide a la ventana lo pide por un puerto**, `Host`: pantalla completa, excluir la ventana de las capturas, elegir una carpeta. El binario lo implementa con winit y Windows.
- **El binario no decide nada**: cada vuelta del bucle es «leer entrada → `Core::tick` → `Core::model` → `ui.frame(model)` → dibujar → `Core::apply(acciones)`».

## Los cuatro modos de Luminifex

La ventana tiene cuatro modos, y cada uno hace lo suyo (ver `docs/CREATOR_PLAN.md`; el Estudio y Ajustes, además, `docs/MODES_PLAN.md`):

| Modo | Es | Vive en |
|---|---|---|
| **Visor directo** | Jugar: la imagen, dos piezas que se ocultan (pantalla completa; volumen y foto) con la cabecera, y las lecturas del HUD, con la fuente principal limpia. No graba | `ui`: `viewer/`, `hud`, `hud_cards`, `source_picker` |
| **Creador** | Jugar grabando: consola, cámara y micrófono en fichas, el pie con guardar clip y grabar, y su capa de pantalla completa | `ui`: `creator/`; la cámara: `camera_service.rs`, `core/camera.rs` |
| **Modo Estudio** | Producir: escenas a la izquierda, capas y opciones a la derecha (audio, grabación, **emisión**, datos), la barra de transición bajo la imagen y el pie | `ui`: `studio/`, `canvas_bar`, `scene_editor` |
| **Ajustes** | Configurar la app: calidad de imagen, modo de vídeo, tema, idioma, bandeja. Vista propia que reemplaza el contenido | `ui`: `settings/`; `domain`: `settings_view`; `app`: `core/settings_actions.rs` |

El modo es **un solo valor** (`AppMode`, en `domain::navigation`) en el modelo y en `Core`. El visor y el Creador son los *modos de juego* (`AppMode::is_player`). Al cambiar de modo (R1-R3 de `docs/CREATOR_PLAN.md`):

- **R1:** los dos modos de juego comparten las reglas de la fuente y de la pantalla completa; cada uno dibuja su propia pantalla (`viewer/`, `creator/`) con los mismos componentes de `arena/`.
- **R2:** en Ajustes mandan las reglas del modo del que se vino; en los demás, las del propio modo.
- **R3:** mientras la salida está en uso (emisión, grabación en marcha o esperando, clip guardándose), cambiar de modo no apaga el búfer ni cambia la imagen; al quedar libre se aplican las reglas del modo.

Las escenas son del Estudio (R6): en los modos de juego la escena se para y se ve la fuente principal, y abrir la app en el visor no la arranca ni avisa de lo que le falte.

Esto vive en `luminifex-core/src/core/follow_mode.rs`. Lo compartido (el motor de interfaz, el texto, las opciones, el marco de la ventana) no es de ningún modo. **Una guarda** (`architecture.rs`, `a_mode_of_the_interface_never_reaches_into_another`) falla si un archivo de un modo nombra un módulo de otro.

Pendiente de este diseño: que `Model` y `Action` también se partan por modo (`ViewerView`/`ViewerAction`, `StudioView`/`StudioAction`); hoy solo Ajustes tiene los suyos.

## Reglas

1. **Todo lo que toca hardware, disco o la ventana está detrás de un puerto** (trait en `domain`). Los servicios se prueban con dobles falsos, sin capturadora, GPU ni ventana. El adaptador real vive en `platform` (o, para la ventana, en el binario).
2. **Multiplataforma (decidido 2026-11-14):** (el binario concentra lo no portable en `apps/luminifex/src/os/`: `windows.rs` es la implementación real y `other.rs` responde «no disponible»; el CI de Linux comprueba que dominio, app, interfaz, plataforma y el binario compilan allí y que sus tests pasan) la app será para **Windows, Linux e iOS**. Hoy solo hay adaptador de Windows (y el binario lo exige con un `compile_error!`), pero cada decisión debe dejar la puerta abierta: nada del sistema operativo fuera de `platform` (el crate `windows` no se usa en `domain`, `app` ni `ui`), todo lo del sistema detrás de un puerto con un nombre neutro (`ScreenGrabber`, `ImageOutput`, `SelectionOverlay`, no `Gdi…`), y la lógica (reglas, selección, geometría, formatos, nombres de archivo) en `domain`/`app`, que son portátiles. Un puerto nuevo se escribe pensando en qué haría Linux (X11/Wayland, PipeWire) e iOS (sandbox: no hay captura de pantalla global fuera de la propia app) antes de fijar su forma; lo que no tenga sentido en una plataforma (por ejemplo, el capturador de pantallazos en iOS) se declara como no disponible allí, no se simula.
3. **Receta de una función nueva**, siempre en este orden:
   1. Modelo y reglas puras en `domain`, con tests.
   2. Un puerto, si necesita hardware, disco o ventana.
   3. El servicio en `app`, probado con un doble falso del puerto, y su parte del `Model`. Lo que cambia el comportamiento de `Core` (una acción, una tecla, un `tick`) se prueba con el **`Rig`** (`luminifex-core/src/testing/`): un `Core` completo sobre dobles de todos los puertos y un reloj manual (`Core::tick_at`), sin tocar sus campos internos.
   4. El adaptador en `platform`.
   5. La vista en `ui`: lee del `Model`, emite `Action`s.
   6. El cableado en el binario (y solo eso).

   Si una función no cabe en esta receta, se discute antes de escribirla.
4. **Guardas automáticas** (tests que corren con `cargo test`): ninguna fuente de más de **400 líneas** (los de tests, de 1000) y las dependencias de cada `Cargo.toml` solo las permitidas por la tabla de arriba. Una excepción se escribe en el propio test, con su motivo.
5. **Convenciones**
   - Un error que el usuario debe conocer es un `AppEvent`; uno que no, se registra con `log_warn!` / `log_error!` / `log_info!` (de `luminifex-domain`; van a `%LOCALAPPDATA%\Fexarium\Luminifex\luminifex.log`). Una guarda prohíbe `println!`/`eprintln!` en el código de producción. Los fallos de hardware se devuelven como `Result<_, String>` a través de los puertos.
   - Un puerto se llama por lo que **necesita** el servicio (`ReplayBuffer`), no por cómo se implementa (`Mf…`).
   - Un servicio expone **datos** (`buffer_info()`), no vistas; la vista la compone `Core`.
   - Una función pura que decide algo va en `domain` o en el servicio, con su test; nunca en `Core::apply` ni en el binario.

## El contrato con Dictifex

Luminifex y Dictifex no comparten código. Después de guardar, Luminifex ejecuta `dictifex process <carpeta> --noise … --echo … --voice … --target … --json` y lee una línea de JSON (el ejemplo que ambos prueban está en `tests/data/dictifex-process.json`). Dictifex escribe `audio-mic-limpio.wav` junto a `audio-mic.wav`, que no toca; Luminifex añade la pista a `toma.json`. Hace falta Dictifex 0.2.0 o posterior, instalado por Fexarium; `LUMINIFEX_DICTIFEX` apunta a otro `.exe` para desarrollar y probar.

## Dónde va cada cosa

| Quiero… | Va en |
|---|---|
| Una regla de decisión (qué hacer cuando…) | `domain`, como función pura con tests |
| Un tipo que cruza capas (`Action`, `AppEvent`, `Model`, un puerto) | `domain` |
| Leer un dispositivo, un archivo o la GPU | `platform`, tras un puerto de `domain` |
| Coordinar varias cosas con estado (grabar, escenas, medidas) | un servicio en `app` |
| Lo que un cambio de modo hace con lo que está corriendo (escena, replay, micrófono) | `app`: `core/follow_mode.rs` |
| Las reglas de la toma: sus archivos, `toma.json`, el tiempo que cabe | `domain`: `take.rs`; de qué imágenes lee el búfer, `frame_feed.rs` |
| Escribir la toma | `platform`: `recorder/take.rs` (la toma en marcha), `take_audio.rs` y `wav.rs` (sus sonidos) |
| Pedir la toma y lo que se enseña de ella | `app`: `replay_service/recording.rs` y `take.rs`, `core/take_view.rs`; `ui`: `creator/`; `domain`: `take_words.rs` (lo que dicen los avisos) |
| Las reglas de la cámara: su estado, el retraso, la guía 9:16 | `domain`: `camera.rs` |
| La cámara abierta y cuándo lo está | `app`: `camera_service.rs`, `core/camera.rs` |
| Ver la cámara | `ui`: `creator/`; `platform`: `render/inset.rs`; binario: `shell/camera_view.rs` |
| Comprimir la cámara y escribirla en la toma | `platform`: `recorder/camera_feed.rs`, `camera_video.rs`, `take_camera.rs`; `app`: `replay_service/take_camera.rs` |
| Las reglas del clip (desde dónde se corta) | `domain`: `replay.rs` (`clip_since`, `window`) y `take.rs` (`opening`) |
| El clip por partes | `platform`: `recorder/clip_take.rs`; `app`: `replay_service/clips.rs` |
| Las reglas de la limpieza de voz: qué se le pide a Dictifex, qué contesta, qué versión sirve | `domain`: `voice_clean.rs` y `take.rs` (la pista `mic_clean`) |
| La cola de limpiezas, una cada vez, y cuándo se encola una toma o un clip | `app`: `voice_service.rs`, `replay_service/voice.rs`, `core/voice.rs` |
| Lanzar `dictifex.exe` (otro programa: sin ventana, prioridad baja, en un *job object*) y escribir `toma.json` después | `platform`: `dictifex.rs`, tras el puerto `VoiceCleaner` |
| Convertir datos del servicio en lo que muestra la pantalla | una función `*_view` en `app` |
| Dibujar o reaccionar al ratón | `ui` |
| Un botón, una fila, un deslizador, el foco del teclado (el diseño Arena) | `ui`: `arena/`, que no sabe nada de pantallas |
| Un color o una medida | `domain`: `theme.rs` y `design.rs`; una guarda impide escribir colores en `ui` |
| Algo de la ventana (cursor, pantalla completa, foco) | el binario, tras el puerto `Host` |
| Crear un objeto real y pasárselo a otro | el binario |
| Un hilo o un recurso de Windows | `platform` |

## Estado de la migración

- [x] Desacoplar `App` en módulos y servicios con tests (D-1…D-8).
- [x] Paso 1: `luminifex-domain` con los módulos puros.
- [x] Paso 2: `luminifex-core` → `luminifex-platform`, importar el dominio directamente, `settings` y `replay` al dominio, `SettingsStore` como primer puerto.
- [x] Paso 3a–3c: `clips`, `hotkey` y `perf` a `platform`; tipos de grabación al dominio; puertos y eventos del replay; `ReplayService` probado con dobles falsos.
- [x] Paso 4: `Model`, `Action` y todas sus vistas (`domain::view`), `i18n` y `theme` están en el dominio; la búsqueda del idioma de Windows pasó a `platform::system_lang`. Los datos de dibujo (`Vertex`, `GlyphUpload`) se mueven con la interfaz en el paso 5.
- [x] Paso 5: los datos de dibujo (`Vertex`, `GlyphUpload`, `DrawList`) y `Stats` están en el dominio; `UiGpu` recibe una `DrawList` en lugar del `Ui` entero; y los renderizadores de Direct3D (`render`, `ui_gpu`) viven en `platform`.
- [x] Paso 6: crate `luminifex-ui` (la interfaz, sin Windows ni Direct3D; solo depende de `domain` y de cosmic-text). Lleva sus fuentes y sus 105 tests.
- [x] Paso 7: puertos hechos: `SourceMachine`, `SystemProbe`, `StatsSink`, el resto de `ReplayMachine` y `Host` (la ventana). Todos los mensajes al usuario son `AppEvent`.
- [x] Paso 8: `luminifex-core` es una **biblioteca** que solo depende de `luminifex-domain` (`Core`, con su API pública: `model`, `apply`, `on_key`, `tick`, `take_events`…), y el binario `luminifex` es solo la ventana (`Shell`, el `Host` real y la raíz de composición `run`). Los cinco crates de la tabla existen y el compilador impone las dependencias.
- [x] Paso 9: guardas automáticas (`crates/luminifex-domain/tests/architecture.rs`): dependencias permitidas por crate y límite de 400 líneas de código por archivo (1000 en `tests.rs`). Se partieron `encode`, `compose`, `render`, `scene_runtime` y `controls/scenes`.

- [x] Arnés de `Core` (bloque 1 de `docs/HARDENING_PLAN.md`): `testing/` con dobles de `ReplayMachine`, `SourceMachine`, `SystemProbe`, `StatsSink` y `Host`, y `Rig` para construir un `Core` sobre ellos. Los tests de conjunto están en `core/tests.rs`.

- [x] `Core` en servicios (bloque 8 de `docs/HARDENING_PLAN.md`): `SourcesService`, `ScenesService` y `SettingsStorage` son dueños de su estado y tienen tests propios; `Core` pasó de 23 a 12 campos. La guarda de tamaño ahora corta solo en `#[cfg(test)] mod tests` (antes, un `#[cfg(test)] mod x;` arriba del archivo la dejaba sin contar casi nada).

Cada paso deja la app funcionando, con todos los tests, una prueba con la app real y la comparación de la interfaz píxel a píxel, y se commitea y sube por separado.
