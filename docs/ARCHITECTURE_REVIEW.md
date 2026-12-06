# Inspección del proyecto: qué se puede desacoplar (2026-11-12)

Revisión de solo lectura de los dos crates (`luminifex-core` y `luminifex-core`, ≈ 22.800 líneas con tests y ejemplos). Se midieron tamaños, funciones largas, qué toca qué campo de `App`, funciones duplicadas, dependencias entre módulos y densidad de tests.

## Veredicto

**La arquitectura de base es sana; los problemas están en cuatro puntos concretos.** El núcleo (`luminifex-core`) no depende de la interfaz, y dentro de la app las dependencias van en un solo sentido, sin ciclos. Lo que se ha vuelto difícil de mantener es:

1. **`App` en `main.rs`** es un objeto «dios»: 64 campos, 75 métodos, casi sin tests.
2. **Código repetido en el núcleo** (hilos, GPU, estado), que cada fuente nueva copia otra vez.
3. **`recorder.rs`** (1553 líneas) mezcla cuatro responsabilidades.
4. **Las cadenas de texto** (`i18n.rs`) obligan a editar cuatro sitios por cada mensaje nuevo.

## Cifras

| Medida | Resultado |
|---|---|
| Archivos más grandes | `main.rs` 2014 · `recorder.rs` 1553 · `compose.rs` 901 · `screen.rs` 885 · `encode.rs` 795 · `i18n.rs` 734 |
| `App` (`main.rs`) | **64 campos, 75 métodos**; los más largos tocan hasta 21 campos a la vez (`update_stats`, 118 líneas; `render`, 19 campos; `apply`, 166 líneas) |
| Campo más compartido | `settings`: lo usan 31 métodos; luego `cli` (16) y `recorder` (12) |
| Funciones de más de 150 líneas | `draw_replay_popover` 339 · `draw_pill` 204 · `apply` 166 · `screen::run` 164 · `App::new` 163 · `draw_popover` 152 |
| Densidad de tests | `main.rs` **0,2 por 100 líneas** (4 tests en 1961); `scene_runtime.rs`, `scene_actions.rs`, `audio.rs`, `gpu.rs` y las piezas de la píldora y los popovers: **0** |
| Dependencias entre módulos de la app | Sin ciclos. Una inversión: `stats_log → ui` (un registro de datos depende de un tipo de la interfaz) |

## Hallazgos

### A. `App` es un objeto «dios» (el más importante)
Cinco responsabilidades viven mezcladas en una sola estructura:

| Responsabilidad | Campos / métodos | Aprox. |
|---|---|---|
| **Fuentes y audio** | `source`, `source_kind`, `video_devices`, `audio_devices`, `video_index`, `audio_index`, `audio`, `monitors`, `windows`, `loopback`, `input_slot`; `select_video`, `select_audio`, `start_screen`, `route_audio`, `maintain_source`, `restore_screen`… | ≈ 350 líneas |
| **Replay, grabación y micrófono** | `recorder`, `saving`, `hotkey`, `mic`, `record_when_ready`, `last_saved`, `low_disk_warned`, `mic_level`…; `sync_replay`, `toggle_record`, `begin_recording`, `set_mic`, `poll_replay`, `save_replay`, `restart_recorder`… | ≈ 400 líneas |
| **Estadísticas y diagnóstico** | `stats`, `sampler`, `fps`, `fallback`, `switch_check`, `latency_*`; `update_stats` (118), `judge_switch`, `switch_to_compressed`… | ≈ 200 líneas |
| **Escenas** | `scene`, `overlays`, `scene_base` (ya en `scene_runtime.rs` y `scene_actions.rs`) | ≈ 600 líneas, bien separadas |
| **Ventana, dibujo y eventos** | `window`, `renderer`, `ui`, `controls`, `pointer`, `toasts`…; `render`, `window_event`, `apply`, `model` | ≈ 600 líneas |

Síntomas: `apply` es un `match` gigante que conoce a todos los demás; los métodos que mezclan estado de varios mundos (`update_stats` toca 21 campos) son los que no se pueden probar sin abrir una ventana; y cualquier funcionalidad nueva (escenas, transmisión, plugins) acaba tocando `main.rs`.

**Propuesta:** repartir `App` en **servicios que poseen su estado** (`Sources`, `ReplayService`, `StatsService`; `Scenes` ya casi lo es), cada uno con sus métodos y su propio archivo, y con una interfaz pequeña. `App` solo los coordina. Los servicios devuelven **eventos** («grabación terminada», «fuente perdida») en vez de llamar a `toast` directamente; la interfaz decide cómo mostrarlos. Ese mismo bus de eventos es el paso P-3 del plan de plugins.

### B. Código repetido en `luminifex-core`
| Qué se repite | Dónde | Cuánto |
|---|---|---|
| **Arrancar un hilo, guardar un `stop`, un `status` y esperarlo al soltar** (`Drop` con tiempo límite) | `ScreenCapture`, `VideoCapture`, `SceneCompositor`, `ReplayRecorder`, `TapCapture`, `AudioEngine` | 6 copias del `Drop` y 6 `set_status` |
| **Crear el dispositivo D3D11 con protección multihilo** | `screen.rs`, `compose.rs` (más `render.rs` y un ejemplo con variantes) | 3 copias |
| **Textura NV12, lectura a la RAM y publicación del frame**, `even`, `rect` | `screen.rs` (`Converter`) y `compose.rs` | ≈ 120 líneas casi idénticas |
| **Cola acotada que descarta lo más viejo** | `FrameTap` (`frame.rs`) y `AudioTap` (`pcm.rs`) | 2 copias del concepto |
| `cpu_seconds` | 3 ejemplos | 3 copias |

**Propuesta:** un `Worker` (hilo + parada + estado + cierre limpio) y un módulo `gpu` compartido (dispositivo, textura NV12, lectura al `Frame`). Es la base común que usaría cualquier fuente nueva, incluidas las de plugins.

### C. `recorder.rs` (1553 líneas, 927 de código)
Mezcla: la API pública de `ReplayRecorder` (≈ 290 líneas), el hilo del codificador (`run`, 130), el guardado de clips (`write_clip`, `SaveHandle`) y las sesiones de grabación normal (`RecCtx` y siete funciones `rec_*`, ≈ 250). **Propuesta:** `recorder/` con `mod.rs`, `thread.rs`, `session.rs`, `clip.rs`, y los tests (≈ 620 líneas) en su propio archivo.

### D. Tamaño de lo que queda en `compose.rs` y `screen.rs`
- `compose.rs`: geometría de capas (pura, sin Windows) + `Compositor` + hilo + tests. La geometría puede vivir junto al modelo de escena y probarse sin GPU.
- `screen.rs`: listado de monitores y ventanas + conversor GPU + hilo de captura. El listado es independiente de la captura.

### E. Interfaz: lo que queda grande
`draw_replay_popover` (339 líneas), `draw_pill` (204) y `draw_popover` (152) construyen todo en una sola función. **Propuesta:** secciones como componentes pequeños (un `fn` por sección, apoyados en `widgets.rs`). Además, `Stats` (un tipo de datos de medidas) debería vivir fuera de `ui` para que `stats_log` no dependa de la interfaz.

### F. Cadenas de texto (`i18n.rs`, 734 líneas)
Cada mensaje nuevo exige **cuatro ediciones**: el `enum`, la lista `ALL_KEYS` (con su longitud), el `match` en inglés y el `match` en español. Una macro que declare cada clave una sola vez, con sus dos textos, lo deja en una. También facilitaría que otros idiomas se añadan como datos.

### G. Pruebas
La lógica de decisión más delicada de la app (qué hacer al perder una fuente, cuándo avisar de poco disco, cuándo cambiar a MJPEG, cómo enrutar el audio) está en `main.rs` y casi sin tests porque necesita una ventana para ejecutarse. Al extraerla en servicios con entradas y salidas simples se puede probar sin ventana.

## Plan de desacoplamiento (priorizado)

Cada paso: sin cambio visible, comprobado con los mismos tests y, en la interfaz, con capturas comparadas píxel a píxel; commit y push al terminar.

| Paso | Qué | Valor | Esfuerzo / riesgo |
|---|---|---|---|
| D-1 ✅ | `Worker` común (hilo, parada, estado, cierre) en el núcleo | Quita 7 copias; base para fuentes nuevas | Bajo |
| D-2 ✅ | Módulo `gpu` compartido (dispositivo, textura NV12, lectura al `Frame`) | Quita ≈ 120 líneas duplicadas | Bajo-medio |
| D-3 ✅ | Partir `recorder.rs` en `recorder/` | Un archivo por responsabilidad | Medio (mucho movimiento, pocos cambios) |
| D-4 ✅ | Extraer `Sources` de `App` (fuentes, audio y enrutado) | Mayor reducción de `main.rs`; permite probar el enrutado | Medio-alto |
| D-5 ✅ | Extraer `ReplayService` (replay, grabación, micrófono) y `StatsService` | `App` queda como coordinador | Medio-alto |
| D-6 ◐ | Capa de eventos entre servicios y la interfaz | Quita el `toast` de la lógica; base del bus de plugins | Medio |
| D-7 ✅ | Macro de textos en `i18n.rs` | De cuatro ediciones a una | Bajo |
| D-8 ✅ | Dividir las funciones de dibujo grandes y mover `Stats` fuera de `ui` | Interfaz más fácil de ampliar | Bajo-medio |

**Orden recomendado:** D-1, D-2, D-7 (rápidos y sin riesgo), luego D-4 y D-5 con D-6 (el núcleo del desacoplamiento), y D-3 y D-8 cuando estorben. Cada uno se puede intercalar con funciones nuevas sin bloquearlas.

### Resultado de D-1 (2026-11-12)
`luminifex-core/src/worker.rs`: `Worker` (uno o varios hilos con una bandera de parada y un plazo de cierre; al soltarlo espera y, si un hilo sigue bloqueado en el controlador, lo deja terminar solo) y `StatusCell<T>` (estado compartido que no se envenena). Migrados `TestSource`, `VideoCapture`, `ScreenCapture`, `SceneCompositor`, `TapCapture`, `ReplayRecorder` y `AudioEngine`: siete `Drop` y tres `set_status` menos. 5 tests nuevos. Comprobado con los 351 tests y con la app real (capturadora + pantalla en la esquina + grabación; cierre en 326 ms, vídeo bien cerrado).

Cambio pequeño de comportamiento: `TestSource` esperaba a su hilo sin límite; ahora espera como máximo 2 s como las demás. `AudioEngine`, `TapCapture` y `ReplayRecorder` siguen con su estado propio dentro de `Shared`, porque guarda además otras cosas (ganancia, nivel, anillos).

### Resultado de D-2 (2026-11-12)
`luminifex-core/src/gpu.rs`: `create_device` (dispositivo con soporte de BGRA y de vídeo, protegido para varios hilos), `nv12_texture`, `Nv12Target` (textura de salida, su vista, la copia de lectura y `publish`, que devuelve la imagen como `Frame`), más `even`, `rect` y `failed`. `screen.rs` (`Converter`) y `compose.rs` (`Compositor`) dejaron de llevar cada uno su copia. 3 tests nuevos, uno con la GPU real.

Se quedaron fuera a propósito `render.rs` y el ejemplo `screen_probe`: crean el dispositivo con otras opciones (sin soporte de vídeo, nivel de características fijo), así que compartirlo obligaría a parametrizarlo sin ganar nada. Comprobado con 354 tests y con la app real (capturadora + pantalla en la esquina + grabación, cierre en 512 ms, vídeo de 13,7 MB).

### Resultado de D-7 (2026-11-12)
`i18n.rs` pasó de 734 a 334 líneas. La macro `strings!` declara cada clave una vez, `Clave => "English", "Español";`, y de ahí salen el `enum Key`, `ALL_KEYS` (con su longitud calculada) y las funciones `en` y `es`. Añadir un mensaje es **una línea**; no puede existir sin sus dos textos ni quedar fuera de la lista. Para otro idioma bastaría añadir un campo a la macro.

Comprobado volcando las 143 claves en los dos idiomas antes y después: **idénticas byte a byte**. Los usos (`i18n::Key::X`, `tr`) no cambian.

### Avance de D-5: estadísticas y cambio automático (2026-11-12)
Dos módulos nuevos en la app, sin ventana ni ajustes, con tests (10):
- `telemetry.rs`: `Telemetry` guarda los contadores de cada segundo (recibidas, mostradas, saltadas), la latencia media y el muestreador de CPU/memoria. `close_window` recibe los totales y devuelve las tasas.
- `auto_switch.rs`: `AutoSwitch` es la máquina de estados del cambio automático a MJPEG (observar la lentitud del USB, cambiar, juzgar a los 7 s, volver si no ayudó, no repetir). Solo decide; `App` actúa con `apply_switch_event`.

`App` pierde 14 campos (`fallback`, `auto_switched`, `fallback_tried`, `switch_check`, `last_*`, `latency_*`, `stats_updates`, `fps`, `sampler`…) y `judge_switch` / `switch_to_compressed`. Arreglo de paso: la resta de contadores podía desbordar si un contador retrocedía; ahora satura.

Comprobado con 365 tests y con la app real (50 fps recibidos y mostrados, 1,7 ms de latencia).

### Avance de D-5 (parte 2) y D-6: `ReplayService` (2026-11-12)
`replay_service.rs`: posee el recorder, el clip que se está guardando, los atajos globales, el micrófono con su medidor y la espera de «grabar cuando esté listo». No conoce ajustes ni ventana: recibe carpeta, segundos y dispositivo, y **devuelve `Notice`s** (clave + tipo de aviso) que `App` muestra como toasts. Es el primer uso real de la capa de eventos (D-6).

Lógica de decisión que antes estaba enterrada en `App` y ahora es una función pura con tests: qué hace pulsar «grabar» en cada estado (`decide_toggle`), el mensaje de cada final de grabación (`outcome_notice`), el aviso único de poco disco (`LowDiskWarning`) y el suavizado del medidor del micrófono (`smooth_level`). 7 tests nuevos.

`App` pierde 9 campos y 8 métodos; `main.rs` baja de 2020 a 1724 líneas. Comprobado con 372 tests y con la app real (capturadora + micrófono + grabación: MP4 de 7,3 s con vídeo y tres pistas de audio, cierre en 335 ms).

Regla del autor (2026-11-12): **`main.rs` solo orquesta; no debe tener lógica.** Eso fija el destino de lo que queda: `App` y sus métodos salen de `main.rs` (a `app/`), y `main.rs` se queda con la declaración de módulos y el arranque.

### `main.rs` sin lógica (2026-11-12)
Por la regla del autor, `main.rs` pasó de 1724 a **29 líneas**: la lista de módulos y `fn main() { app::run(); }`. `App` y todo lo que la rodea vive ahora en `app/`, un archivo por responsabilidad:

| Archivo | Qué contiene |
|---|---|
| `mod.rs` | `App`, `Source`, `SourceKind`, constantes |
| `startup.rs` | `run`, `App::new`, vista previa de dispositivos |
| `sources.rs` | elegir capturadora, pantalla o ventana; enrutado del audio |
| `replay.rs` | el lado de la app del replay, grabación y micrófono |
| `actions.rs` | `apply` (clics y teclas), `model`, volumen, ajustes |
| `stats.rs` | reúne las medidas y actúa sobre el cambio automático |
| `window.rs` | dibujar un frame, cursor, pantalla completa, capturas |
| `events.rs` | los callbacks de winit |
| `helpers.rs` | funciones pequeñas con sus tests |
| `scene_*.rs` | escenas y transiciones (antes sueltas en la raíz) |

Es un movimiento sin cambio de comportamiento (mismos 372 tests, mismo resultado con la app real). Lo siguiente es seguir sacando de esos archivos la **lógica de decisión** a servicios con tests, empezando por `Sources` (D-4).

### D-4: reglas de las fuentes, `sources.rs` (2026-11-12)
Módulo sin hilos ni ventana con lo que `App` decidía a mano, ahora con 7 tests:
- `SourceKind` y `AudioRoute`: de dónde sale el sonido según la fuente (tarjeta, sistema o un programa) y qué entrada del popover es la actual.
- `Reconnect`: cuándo reintentar un dispositivo perdido (una pausa, un intento, y vuelta a empezar). **Estaba copiada** en `maintain_source` y en `maintain_overlays`; ahora hay una sola.
- `find_window`: buscar una ventana por título (exacto primero, luego «contiene», nunca la propia). También estaba duplicada (CLI y escenas).
- `monitor_label`, `video_state_of_capture` y `video_state_of_screen`.

### Reglas puras sacadas de `actions.rs` (2026-11-12)
- `keys.rs`: qué hace cada tecla (`KeyCommand`), con tests; `on_key` solo ejecuta la orden.
- `settings.rs` (núcleo): `step_volume` y `step_audio_offset`. El paso de volumen redondea a porcentajes enteros, y ahora hay un test de que siete pasos de 5 % dan exactamente 35 %.
- `Source::video_state()`: el estado de la fuente se calculaba **dos veces** con el mismo `match` (en `model` y en `update_stats`); ahora hay uno, y `status_kind` lo convierte en la luz de estado.
- `resolution_label`, `mic_device_id` y `mic_index_of` (con prueba de ida y vuelta) en `app/helpers.rs`.

12 tests nuevos. Comprobado con teclas reales enviadas a la app: tres pulsaciones de ↓ dejan el volumen en 0,85 y dos de ← la sincronía en −20 ms.

`Stats` (el tipo de datos de las medidas) salió de `ui` y vive en `telemetry.rs`: `stats_log` ya no depende de la interfaz (era la única inversión de dependencias que señalaba la revisión).

Efecto menor: `--capture-window` ahora prefiere un título exacto antes que uno que solo lo contiene, como ya hacían las escenas. Comprobado con 379 tests y con la app real (capturadora + pantalla en la esquina, y una pantalla como fuente principal).


### Resultado de D-3 (2026-11-12)
`recorder.rs` (1548 líneas) pasó a `recorder/`: `mod.rs` (490: tipos compartidos y la API pública de `ReplayRecorder`), `runner.rs` (185: el hilo del codificador), `session.rs` (194: la grabación que pide el usuario, sus partes y su cierre), `clip.rs` (74: escribir el MP4 de un clip) y `tests.rs` (623). Solo se movió código; las únicas ediciones son la visibilidad (`pub(super)`) de lo que cruza archivos. Comprobado con los 206 tests del núcleo (los de grabación usan el codificador real) y con la app real: MP4 de 7,95 s con vídeo y tres pistas de audio.

### Resultado del punto D: `compose.rs` y `screen.rs` (2026-11-12)
- `geometry.rs` (245 líneas, sin Windows ni GPU): `even`, `output_size`, `fit_in`, `PixelRect` y `layer_geometry`, con sus 9 tests. Antes la aritmética estaba repartida entre `screen.rs`, `compose.rs` y `gpu.rs` (que tenía su propio test de `even`, repetido).
- `targets.rs` (183): `CaptureTarget`, `MonitorInfo`, `WindowInfo` y el listado de monitores y ventanas. `screen.rs` los reexporta, así que la API pública no cambia.
- `screen.rs` baja de 705 a 461 líneas y `compose.rs` de 751 a 593; lo que queda en ellos depende de la GPU y de los hilos.

Comprobado con 386 tests y con la app real (capturadora + pantalla en la esquina y una pantalla como fuente principal, grabando).

### Resultado del punto E: las funciones de dibujo (2026-11-12)
- `draw_replay_popover` (339 líneas) pasa a una medición previa (`ReplayLayout`) y una función por sección (título, estado, duración, pista, calidad, micrófono, guardar, carpeta). `draw_pill` (204) igual: `PillMetrics` y una función por grupo (estado, volumen, sincronía, replay, acciones). `draw_popover` (152): listas de dispositivos y opciones separadas, con `DeviceList` y `Choice` en lugar de tuplas.
- Dos widgets nuevos quitan el código repetido: `wash` (el resaltado al pasar el puntero, que estaba copiado unas diez veces) y `toggle_row` (una fila con icono, título e interruptor; el replay la usaba dos veces).
- **Verificación píxel a píxel:** las 8 capturas comparables (pastilla, ajustes, replay y escenas, en oscuro/inglés y claro/español) son idénticas antes y después. Las herramientas están en `tools/` (`ui_shots.ps1` y `ui_compare.py`) para cualquier cambio futuro de interfaz. Se ignoran el rótulo de resolución/fps de la pastilla (se mide en vivo) y las vistas de fuentes y estadísticas (muestran las ventanas reales y números en vivo).
- Para que las capturas fueran repetibles, en `--ui-preview` el patrón de prueba genera 1 fotograma por segundo (solo afecta a esa vista previa).

### Arranque de la app (2026-11-12)
`App::new` dejó de decidir: `pick_video`, `pick_audio` (último usado, el que empareja con el vídeo, o el primero; ignora un índice fuera de rango) y `startup_scene` (la de la línea de comandos, la guardada o ninguna) son funciones puras con 3 tests en `sources.rs`. El final del arranque, que estaba escrito dos veces (con y sin patrón de prueba), es `finish_startup`. Comprobado con la app real arrancando sin argumentos (restaura el último dispositivo) y con `--video C7`.

### Estado del plan (2026-11-12)
Hecho: D-1, D-2, D-3, D-4, D-5, D-7 y D-8, y `main.rs` sin lógica (29 líneas). **D-6 está a medias** a propósito: `ReplayService` ya devuelve `Notice`s en vez de llamar a `toast`, que es lo que quitaba la lógica de la interfaz, pero todavía no hay un bus de eventos genérico; eso solo hace falta cuando lleguen los plugins (P-3) y diseñarlo antes sería adivinar. Un detalle pendiente de ese paso: `Notice` usa `ToastKind` de `ui`, así que un servicio sigue conociendo un tipo de la interfaz.

Qué queda en `app/` y por qué: `App` sigue siendo el que une ventana, servicios y ajustes, y los métodos que quedan (`apply`, `model`, `render`, `update_stats`…) son la orquestación; las decisiones que había en ellos ya son funciones con tests. Cifras: `main.rs` 2020 → 29 líneas; `recorder.rs` 1548 → 5 archivos de ≤ 623; `i18n.rs` 734 → 334; 289 tests al empezar el día → 389.

La latencia del visor grabando (~9 ms) **no cambió** respecto al commit anterior al refactor (medida alternando los dos binarios); sin grabar es 1,8 ms.

## Lo que no conviene tocar
- La separación en dos crates y el sentido de las dependencias.
- `Model` y `Action` como frontera entre la lógica y la interfaz: funcionan bien.
- El modelo de escena (`scene.rs`) y `FrameSlot` con redirección: son pequeños y probados.
- Los ejemplos de medición (`*_probe`, `*_record`), salvo para compartir su `cpu_seconds`.
