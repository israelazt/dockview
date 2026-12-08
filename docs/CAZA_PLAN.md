# Plan: la repetición del Creador, fina para cazar shinies

> Estado: **código hecho; faltan las pruebas del autor** (2026-12-08; ver «Estado»). Lo escribe Opus y lo ejecuta Sonnet, una tarea cada vez. Las decisiones con **(D)** esperan al autor en la PAUSA 0; las demás están cerradas. **Prioridad: el autor lo usa esta semana.** Va antes que `DICTIFEX_PLAN.md` y `MULTISTREAM_PLAN.md`.

## Qué se quiere

Lo pidió el autor (2026-12-07):

- Hacer **shiny hunting** jugando en el Creador, horas seguidas, **sin grabar** y gastando pocos recursos.
- Cuando sale un shiny, **volver unos 3 minutos** y guardar ese clip.
- Ahora, contenido corto (vertical). Después, contenido largo.

Así que hacen falta cuatro cosas:

1. Guardar un clip de 3 min **no puede notarse**: ni un tirón en la imagen, ni imágenes perdidas en el búfer, ni un pico de memoria.
2. Horas de búfer encendido **no pueden estropear nada**: ni la memoria ni la sincronía del sonido.
3. Lo que se guarda tiene que **servir para editar ya**, aunque Motifex aún no exista.
4. Lo que se usa esta semana tiene que ser **una build fija y probada**, no lo último de la rama.

## Dónde estamos (comprobado el 2026-12-07)

### Lo que ya funciona en el código

| Qué | Dónde |
|---|---|
| El Creador: el juego limpio, la cámara aparte, los medidores, Grabar y Guardar clip. Bloques A a D y de E-0 a E-2 de `CREATOR_PLAN.md`, con sus pruebas 🖥 pasadas (44 de 44 del grabador) | `CREATOR_PLAN.md`, «Estado» |
| Guardar clip en el Creador deja una **carpeta** `… Clip` con `juego.mp4`, `camara.mp4`, `audio-juego.wav`, `audio-mic.wav` y `toma.json`, sin volver a comprimir (D18) | `recorder/clip_take.rs` |
| 3:00 es una de las duraciones que se ofrecen (`REPLAY_STEPS` tiene `180`) | `settings.rs:177` |
| La memoria máxima es el 20 % de la RAM. En este PC (16 GB) son unos 3,2 GB | `settings.rs:189` |
| Tus ajustes de hoy: repetición encendida, **2:00**, **40 Mbit/s**, y una cámara elegida (la segunda capturadora) | `%APPDATA%\Fexarium\Luminifex\settings.json` |
| Con 3:00, 40 Mbit/s y la cámara a 20 Mbit/s (D15): **unos 1,37 GB de RAM**. Sin cámara: unos 0,91 GB | `replay_memory_bytes` |
| El codificador del búfer va en CBR, con un keyframe por segundo y sin imágenes B. 0-2b midió el codificador de la GPU al 28 % y la CPU al 75 % de **un** núcleo (de 12 hilos), con la app sola grabando una toma. Sin grabar y en el Creador no se ha medido | `encode/encoder.rs:103`, «Estado» de `CREATOR_PLAN.md` |
| El búfer **no corre en el Visor** (D2). Entre el Creador, el Estudio y Ajustes no se reinicia | `core/follow_mode.rs:13` |

### Lo que falta o está mal

| # | Qué | Por qué importa para cazar |
|---|---|---|
| P1 | **Guardar copia todo el búfer, con el búfer bloqueado.** `clip_parts` (`recorder/clip_take.rs:172`) clona cada imagen (`EncodedFrame.data` es un `Vec<u8>`) **dentro del cerrojo del anillo** y en el hilo que pide guardar, antes de pasar al hilo de fondo. Lo mismo hace `ReplayRing::window` con la cámara | Con 3:00, eso copia **unos 1,4 GB** de golpe. Durante la copia el codificador no puede meter imágenes en el anillo, y la memoria sube al doble un momento. Con 30 s no se nota; con 3 min, probablemente sí. **Nunca se ha medido** |
| P2 | **Ningún clip del Creador se ha guardado con la app real.** No existe la carpeta `Videos\Luminifex`, y en `Videos\Dockview` solo están las tomas de las medidas del 2 de diciembre. Las PAUSAS D y E y «Con el cable» siguen sin hacer | Lo que se va a usar esta semana no se ha probado como se va a usar |
| P3 | **Guardar un clip no deja nada en el log**: ni el tamaño, ni la duración, ni lo que tardó | Si algo sale mal a mitad de una caza, no hay rastro |
| P4 | **Nunca se ha probado una sesión larga.** `LUMINIFEX.md` pide 8 h sin cierres, y no está medido | Una caza son horas con el búfer encendido |
| P5 | **El clip del Creador es solo una carpeta.** Motifex no existe todavía | Para publicar rápido, hay que montar a mano el vídeo y los WAV en otro editor |
| P6 | **Qué vacía el búfer.** Se sabe que lo vacía un codificador nuevo (`runner.rs:85`, al cambiar el formato de la imagen) y apagar el micrófono vacía el del micrófono. No se sabe qué pasa si la consola entra en reposo o se cae la señal HDMI un momento | Perder los 3 min justo antes de un shiny es el peor fallo posible |
| P7 | El bloqueo de E-3 (`toma.json` con un `kind` desconocido) sigue abierto | No frena la caza, pero lo necesitan `DICTIFEX_PLAN` y Motifex |
| P8 | `fx-kit` lleva 4 commits por delante de `migration/rust` (la interfaz pintada con el kit) | Hay que elegir con qué se hace la build de la semana |

## Fuera de este plan

| Qué | Por qué |
|---|---|
| El editor (Motifex) y exportar en vertical | Es otro plan. Aquí solo se hace que el clip se pueda abrir en cualquier editor (S4) |
| Bajar el coste con VBR en lugar de CBR | Primero hay que medir con imágenes reales del juego. Va en «Después» (C-1), no esta semana |
| El búfer en disco para guardar más de 15 min | Para el contenido largo se usa **Grabar** (la toma), que ya existe. S5 permite que la toma empiece con lo que ya tiene el búfer |
| Atajos desde el mando de la consola | El mando habla con la consola, no con el PC. Se usa el atajo del teclado |

## Cómo se trabaja

Valen las reglas de «Cómo se trabaja» de `CREATOR_PLAN.md`, la 🖥 y la 👤 de `MULTISTREAM_PLAN.md` (reglas 13 y 14) y estas tres:

1. **La build de uso no cambia en la semana** salvo un arreglo de este plan que haya pasado su prueba. Cada build de uso se etiqueta con `uso-AAAA-MM-DD` (solo en local, sin push de la etiqueta salvo que lo diga el autor), y en «Estado» se apunta qué etiqueta está usando el autor.
2. **Nada de este plan toca la interfaz del kit.** Si una tarea necesita un texto nuevo en la pantalla, usa los componentes que ya hay.
3. Lo medido va a «Estado» con la máquina, la build y la duración.

## Decisiones

| # | Decisión | Por qué |
|---|---|---|
| S1 | **(D) Ajustes de caza:** Creador, repetición **3:00**, calidad **Alta (40 Mbit/s)**, y la cámara solo si se va a usar en el vídeo. Es un cambio de ajustes, no de código | Un vídeo vertical recorta un tercio del ancho del juego y lo amplía 1,8×, así que los defectos de compresión se multiplican: para vertical, conviene la calidad alta. La memoria cabe (1,37 GB de 3,2 GB). Con «Sin cámara» se ahorran 0,46 GB y un codificador |
| S2 | **Guardar no copia: comparte.** El anillo guarda cada imagen en un `Arc`, así que tomar la ventana de un clip es clonar punteros (unas 11 000 por 3 min) y el cerrojo dura microsegundos. Igual para la cámara. Los sonidos se extraen como hoy (unos 35 MB por pista), pero **fuera** del cerrojo del vídeo | Arregla P1 de raíz. La memoria no sube al guardar y el codificador no espera |
| S3 | **Cada clip deja una línea en el log**: `clip saved: 180.4 s, 912 MB, snapshot 0.3 ms, written 2.1 s, camera yes, mic yes`. Si falla, el motivo. Nunca la ruta completa | P3. Diagnosticar sin preguntar |
| S4 | **(D) Además de la carpeta, un `clip.mp4` listo:** el mismo vídeo del juego (sin volver a comprimir), con tres pistas AAC (mezcla, juego y micrófono), como el clip del Estudio. Va **dentro** de la carpeta y la cámara no entra (sigue en `camara.mp4`). Un ajuste lo apaga, y viene **encendido** mientras Motifex no exista | P5. Se abre en el móvil, en CapCut o en cualquier editor, sin montar nada. Cuesta unos 0,9 GB más de disco por clip de 3 min. Esto cambia D18 de `CREATOR_PLAN.md`, así que lo decide el autor |
| S5 | **(D) «Grabar» empieza con lo que tiene el búfer.** Si la opción está encendida, la toma empieza en lo más antiguo del búfer (hasta 3:00 atrás) y sigue hasta que se para. Un ajuste lo controla, y viene **apagado** | Para el contenido largo y para cuando la captura dura más que el búfer: sale el shiny, pulsas Grabar y no pierdes el principio. La toma ya puede empezar en el anillo (D-4 usa `ReplayRing::window(origin, ..)`); 0.1 confirma cuánto falta |
| S6 | **Que el búfer no se vacíe sin necesidad.** Un corte de señal **no** lo vacía. Si la imagen vuelve con el mismo formato, se sigue en el mismo anillo con el hueco congelado, como hace la toma (D10). Solo un formato distinto, que exige otro codificador, lo vacía, y entonces se avisa: «La repetición empezó de nuevo: cambió la imagen» | P6. Lo que se pierde, se dice |
| S7 | **(D) La build de la semana** se hace desde `migration/rust` con los arreglos de este plan. `fx-kit` sigue aparte hasta que el autor revise la interfaz del kit | P8. Esta semana manda la estabilidad. El kit cambia la interfaz, no la repetición |
| S8 | **Lo que dice la barra del Creador:** el tiempo que ya tiene el búfer («Repetición 1:12 de 3:00» mientras se llena, y «3:00 listos» después), con `buffered_seconds`, que ya existe en `ReplayView` | Al empezar a cazar sabes desde cuándo un clip ya trae los 3 min |

## Presupuestos (se miden; si no se cumplen, es un bloqueo)

| Qué | Límite | Se mide en |
|---|---|---|
| Tiempo que el cerrojo del anillo está tomado al guardar 3:00 | ≤ 1 ms | 1.1 (prueba), 0.2 y 3.1 🖥 |
| Pico de memoria al guardar 3:00 | ≤ +100 MB sobre el búfer (hoy, unos +1,4 GB) | 0.2 antes y 3.1 después |
| Imágenes que pierden el búfer y la pantalla mientras se guarda | 0 | 0.2 antes y 3.1 después |
| Tiempo hasta que el clip de 3:00 está en disco | ≤ 10 s (con `clip.mp4`, ≤ 15 s) | 3.1 |
| Memoria del proceso tras 4 h en el Creador | La de la primera hora ± 50 MB | 3.2 |
| Sincronía de un clip guardado en la hora 4 | `juego.mp4` y `audio-juego.wav` difieren ≤ 40 ms (`tools/mp4_times.py`) | 3.2 |
| CPU media del Creador sin grabar, con la repetición de 3:00 | ≤ 1 núcleo (≤ 8 % del total en el 3600X) | 0.3 y 3.2 |
| Codificador de la GPU | ≤ 35 % sin cámara y ≤ 60 % con cámara | 0.3 |

## Bloques

### Bloque 0 — Ver cómo está de verdad

#### 0.1 Inventario (solo lectura)

- **Pasos:** apuntar en «Estado»:
  - todo lo que llama a `ReplayRing::clear`, a `PcmRing::clear` y a la creación de un codificador nuevo, y qué evento real lo dispara (cambio de formato, caída de señal, cambio de modo, cambio de calidad, cámara);
  - qué pasa hoy en `runner.rs` si la imagen se va y vuelve con el mismo formato;
  - desde qué hilo se llama a `save_take` (¿el de la interfaz?);
  - cuánto falta para S5: cómo empieza hoy una toma y si `TakeWriter::begin` puede recibir un `origin` del pasado;
  - si el escritor del clip del Estudio (`write_clip`) se puede llamar sobre la misma ventana para S4.
- **Hecho cuando:** está en «Estado». Lo que contradiga S2, S4, S5 o S6 es un bloqueo.

#### 0.2 Sonda: lo que cuesta guardar hoy (🖥)

- **Archivo:** nuevo `luminifex-platform/examples/save_probe.rs`.
- **Pasos:** con `testsrc` a 1080p60, un búfer de 180 s a 40 Mbit/s (y uno de cámara a 20 Mbit/s), llenarlo y guardar un clip por partes tres veces. Medir:
  - el tiempo dentro del cerrojo del anillo (con una marca de tiempo alrededor de `with_ring`, solo en el ejemplo);
  - el pico de memoria del proceso (`GetProcessMemoryInfo`);
  - las imágenes que el codificador no pudo meter en el anillo mientras tanto;
  - el tiempo hasta que la carpeta está escrita.
  
  Nota: `testsrc` pesa poco al comprimirse, así que se fuerza el tamaño con imágenes de ruido (ya existe `overlay_stripe`; si no basta, se añade ruido en el ejemplo).
- **Hecho cuando:** los números de **antes** están en «Estado».

#### 0.3 Medida: una caza de 30 min (👤 y 🖥)

- **Pasos:** el autor, con la build de hoy y los ajustes de S1, caza durante 30 min con `--log-stats measurements/caza-antes.csv --stats`. Guarda un clip de 3:00 en el minuto 20 y otro en el 29. Después, `python tools/stats_summary.py measurements/caza-antes.csv 15 1785`.
- Sonnet apunta en «Estado»:
  - CPU, GPU, codificador y memoria;
  - las imágenes saltadas alrededor de cada guardado;
  - si el clip abre en un editor y empieza junto.
  
  Es, además, la **PAUSA D** de `CREATOR_PLAN.md` con la app real.
- **Hecho cuando:** está en «Estado».

**PAUSA 0.** El autor confirma S1, S4, S5 y S7, y mira 0.1, 0.2 y 0.3.

### Bloque 1 — Que guardar no se note

#### 1.1 El anillo comparte las imágenes (S2)

- **Archivos:** `luminifex-domain/src/replay.rs` y sus usos en `recorder/` (`clip_take.rs`, `clip.rs`, `camera_feed.rs`, `camera_video.rs`, `take.rs`).
- **Pasos:**
  1. `ReplayRing` guarda `Arc<EncodedFrame>`.
  2. `clip_since` y `window` devuelven `Vec<Arc<EncodedFrame>>`. El primer fotograma, cuya marca de tiempo cambia `opening`, se clona **solo él**.
  3. Los escritores reciben `&[Arc<EncodedFrame>]`, o un `impl Iterator<Item = &EncodedFrame>` si queda más simple.
  4. `clip_parts` saca los punteros dentro del cerrojo, lo suelta, y luego extrae los sonidos.
  5. `EncodedFrame` no cambia: la emisión y el resto siguen igual.
- **Pruebas:**
  - las de `replay.rs`, las de `recorder/` y las de `clip_take_tests.rs` pasan **sin cambiar lo que comprueban** (solo los tipos);
  - nuevas: `a_window_shares_the_pictures_instead_of_copying_them` (con `Arc::ptr_eq`) y `only_the_first_picture_of_a_window_is_copied`.
- **Hecho cuando:** pasan, y las 🖥 del grabador corren en serie con permiso. El número de 0.2, repetido con este cambio, va a «Estado».

#### 1.2 El log de cada clip (S3)

- **Archivos:** `recorder/clip_take.rs` y `recorder/clip.rs` miden; `replay_service/clips.rs` escribe con `log_info!` al recogerlo.
- **Pasos:** `SavedClip` gana `seconds`, `bytes`, `snapshot_us` y `write_ms`. La línea sigue S3. Si falla, `log_warn!` con el motivo.
- **Pruebas nuevas:** `a_saved_clip_says_how_long_and_how_big` (con el doble) y `a_failed_clip_says_why`.
- **Hecho cuando:** pasan.

#### 1.3 Lo que se ha llenado (S8)

- **Archivos:** la franja de la barra del Creador (`take_strip.rs` o el que diga 0.1), y `i18n`.
- **Pasos:** con la repetición encendida y sin toma, la franja dice «Repetición 1:12 de 3:00» mientras `buffered_seconds < keep_seconds - 1`, y después «3:00 listos». En inglés, «Replay 1:12 of 3:00» y «3:00 ready».
- **Pruebas nuevas:** `the_strip_counts_the_replay_until_it_is_full`, `a_full_replay_says_it_is_ready`, y que cabe en la ventana más pequeña en los dos idiomas.
- **Hecho cuando:** pasan. Se apunta «pendiente de ver».

### Bloque 2 — Que el clip sirva ya

#### 2.1 Una caída de señal no vacía el búfer (S6)

- **Archivos:** `recorder/runner.rs`, y lo que diga 0.1.
- **Pasos:**
  - Se crea un codificador nuevo **solo** si cambia el formato (ancho, alto, fps del grabador).
  - Si la imagen se va y vuelve igual, se sigue con el mismo anillo. El hueco queda congelado (la última imagen dura hasta la siguiente, como en la toma, C-0) y, al volver, se pide un keyframe.
  - Si el formato cambia de verdad, se vacía y se avisa: evento nuevo `ReplayRestarted`, aviso `Info`, «La repetición empezó de nuevo: cambió la imagen» / «The replay started over: the picture changed».
- **Pruebas nuevas:**
  - `a_signal_that_comes_back_the_same_keeps_the_buffer`;
  - `a_new_format_empties_the_buffer_and_says_so`;
  - `a_clip_across_a_gap_lasts_what_the_clock_says`.
- **Hecho cuando:** pasan, las 🖥 del grabador siguen pasando y en «Estado» se apunta qué hace la consola real al entrar y salir de reposo (👤, en 3.1).

#### 2.2 El `clip.mp4` listo (S4, solo si el autor lo confirma)

- **Archivos:** `recorder/clip_take.rs`; `settings.rs` solo para el campo (`creator_ready_mp4: bool`, `#[serde(default = "default_true")]`), y la fila en Ajustes › Repetición.
- **Pasos:** después de escribir las partes, con la **misma** ventana de imágenes (S2: sin copiar), se llama al escritor del clip del Estudio para escribir `clip.mp4` en la carpeta. Si falla, las partes se quedan y se avisa. `toma.json` **no** lo menciona: no es una pista, es una comodidad.
- **Pruebas nuevas:**
  - `a_creator_clip_also_leaves_a_ready_mp4` (🖥);
  - `turning_it_off_leaves_only_the_parts`;
  - `a_failed_ready_mp4_keeps_the_parts`.
- **Hecho cuando:** pasan.

#### 2.3 Grabar desde el búfer (S5, solo si el autor lo confirma)

- **Archivos:** los que diga 0.1. Por lo visto en D-4: `recorder/take.rs` y `recorder/session.rs`, `replay_service/recording.rs` y `settings.rs` (solo el campo `record_from_replay: bool`).
- **Pasos:**
  - Con la opción encendida, el `origin` de la toma es el primer keyframe del anillo (de vídeo y de cámara), y los WAV empiezan con lo que tienen los `PcmRing` desde ese instante.
  - `toma.json` lleva `started` con la hora real del primer fotograma, no la de pulsar.
  - El indicador de grabación muestra el tiempo **desde el origen**.
- **Pruebas nuevas:**
  - `a_take_from_the_replay_starts_with_what_it_had`;
  - `its_sounds_start_at_the_same_instant`;
  - `with_the_option_off_a_take_starts_now`;
  - `the_folder_and_started_say_the_real_start`.
- **Hecho cuando:** pasan, con las 🖥 corridas.

### Bloque 3 — La prueba de uso

#### 3.1 La build de uso y su prueba corta (👤)

- **Pasos:**
  1. `cargo build --release -p luminifex` en la rama de S7. Se etiqueta `uso-<fecha>`.
  2. El autor repite 0.3 con esta build (`caza-despues.csv`), y además:
     - deja que la consola entre en reposo y la despierta;
     - desconecta y conecta el HDMI;
     - guarda dos clips seguidos con el atajo.
  3. Sonnet compara con 0.3 y comprueba la línea del log de cada clip y los presupuestos.
- **Hecho cuando:** los presupuestos de guardar se cumplen. Si no, es un bloqueo, con los números.

#### 3.2 La sesión larga (👤, la puede dejar corriendo)

- **Pasos:**
  - 4 h en el Creador con la build de 3.1, la repetición a 3:00 y la consola en una pantalla quieta (o jugando);
  - `--log-stats measurements/caza-4h.csv`;
  - guardar un clip en la hora 1 y otro en la hora 4;
  - comprobar la memoria por hora con `stats_summary.py` y `tools/mp4_times.py` sobre los dos `juego.mp4`, comparados con la duración de `audio-juego.wav`.
- **Hecho cuando:** los dos presupuestos de sesión larga se cumplen y está en «Estado». Si la memoria crece, es un bloqueo, con la curva.

#### 3.3 Documentos

- **Pasos:**
  - En `README.md`, una sección «Cazar con la repetición»: los ajustes de S1, el atajo, qué deja un clip, `clip.mp4` y «Grabar desde el búfer».
  - En `CREATOR_PLAN.md`, «Estado»: la PAUSA D queda hecha con 0.3 y 3.1, y D18 dice lo que el autor decidió en S4.
  - En `REPLAY_PLAN.md`: R-1.8 queda en parte hecha (S3 y S8).
- **Hecho cuando:** está escrito.

**PAUSA FINAL (👤).** El autor caza con la build de uso, y lo que vea va a «Estado».

## Después (no es de esta semana; se detalla cuando el autor lo pida)

| # | Qué | Por qué |
|---|---|---|
| C-1 | **Sonda de VBR:** 10 min de juego real en CBR 40 y en VBR con techo (media 20, pico 40), comparando el tamaño y la imagen | En las partes tranquilas de Pokémon, el CBR gasta bits de relleno. Si el VBR ahorra un 40 % con la misma imagen, la RAM del búfer y el disco de las tomas bajan a la mitad |
| C-2 | La cámara a 10 Mbit/s en lugar de 20 (D15) | En un vídeo corto, la cámara es un recuadro pequeño. Ahorraría 0,23 GB de RAM en 3 min |
| C-3 | E-3 con la opción (a) | La necesitan `DICTIFEX_PLAN` y Motifex (P7) |
| C-4 | Contenido largo: tomas de horas (`WAV_MAX_BYTES` da unas 5,8 h por WAV), con el espacio y el aviso que ya existen | Medir una toma de 2 h antes de depender de ella |

## Orden

0.1 → 0.2 (🖥) → 0.3 (👤) → **PAUSA 0** → 1.1 → 1.2 → 1.3 → 2.1 → 2.2 (si S4) → 2.3 (si S5) → 3.1 (👤) → 3.2 (👤) → 3.3 → **PAUSA FINAL**.

**Si hay prisa:** con 1.1 y 1.2 ya se puede hacer la build de uso (3.1). Lo demás entra después, en una build nueva que pase 3.1 otra vez.

## Riesgos

| Riesgo | Qué se hace |
|---|---|
| El cambio a `Arc` toca a muchos escritores | Los tipos cambian, pero lo que comprueban las pruebas no. Las 🖥 del grabador se corren en serie antes del commit |
| La consola cambia de formato al entrar en reposo y vacía el búfer | S6 lo dice con un aviso, y 3.1 lo comprueba con la consola real. Si pasa siempre, el planificador decide entre mantener el codificador o convertir la imagen |
| Un clip de 3:00 con `clip.mp4` ocupa unos 2,3 GB con la cámara | Lo dice el README, y el aviso de poco espacio ya existe (DISK_WARN de 5 GB). S4 se puede apagar |
| La interfaz del kit (`fx-kit`) se mezcla con estos arreglos | S7: la build de la semana sale de `migration/rust`. Después se lleva a `fx-kit` con un merge normal |

## Estado

- 2026-12-07 (planificador): plan escrito. Esperan al autor **S1** (los ajustes de caza), **S4** (`clip.mp4`), **S5** (grabar desde el búfer) y **S7** (la rama de la build). **Siguiente: 0.1**, que no depende de nada de eso. **Mientras tanto**, el autor ya puede cazar con 3:00: funciona, pero guardar puede dar un tirón hasta que esté 1.1.
- 2026-12-08: el autor pide ejecutar todo sin pausas y ajustar al final. Se toman las propuestas de **S4** (`clip.mp4`, encendido) y **S5** (grabar desde el búfer, apagado) y se corren las pruebas 🖥. Las 👤 (0.3, 3.1, 3.2) quedan para el autor. **S7 ya no aplica:** `migration/rust` y `fx-kit` no existen; todo, kit incluido, está en `luminifex`.
- ✅ **0.1 Inventario** (2026-12-08):
  - `ReplayRing::clear` se llama solo en `recorder/runner.rs` (codificador nuevo: primer fotograma, o cambia ancho, alto, fps o bitrate del grabador), `camera_video.rs` (la cámara cambia de tamaño) y `camera_feed.rs` (`forget`: otra cámara, o ninguna al salir del Creador). `PcmRing::clear` solo al apagar el micrófono (`clear_mic`). El búfer entero se recrea al cambiar la calidad (`restart_recorder`) y al pasar por el Visor.
  - **Imagen que se va y vuelve igual: el búfer de vídeo ya se conserva** (el codificador no se toca). Pero `PcmRing::push` **sí** borra el sonido ante un hueco de más de 5 s: tras un corte, el clip tendría imagen de antes y silencio. Lo arregla 2.1.
  - `save_take` se llama desde el hilo de la interfaz (`Core` → `ReplayService::save_clip`), y ahí mismo copia imágenes y sonidos.
  - S5: una toma empieza en la primera imagen clave tras la petición; `ActiveTake::begin` y `TakeAudio` ya aceptan un `origin` del pasado, y la cámara ya usa `window(origin, ..)`. Falta escribir lo atrasado **por trozos**, para no parar el codificador.
  - S4: `write_clip` sirve tal cual sobre la misma ventana.
- ✅ **0.2 Antes** (2026-12-08; RTX/3600X de este PC, `save_probe` en release, 180 s a 40 Mbit/s más cámara a 20, imágenes de ruido; 1363 MB en el búfer). Tres guardados: la llamada tarda **723-883 ms**; otros esperan por el búfer **446-563 ms**; pico de memoria **+1462 a +1798 MB**; **25-36 imágenes perdidas**; escrito en 7,6-12,7 s; 1,41 GB en disco.
- ✅ **1.1** (2026-12-08). El anillo comparte las imágenes; los sonidos los copia el hilo que escribe, y `PcmRing::extract` copia en bloques. Pruebas nuevas: `a_window_shares_the_pictures_instead_of_copying_them`, `only_the_first_picture_of_a_window_is_copied` (las demás solo cambian de tipo). 🖥 del grabador en serie: 45 de 45. **Después** (misma sonda): llamada 0,6-1,7 ms (antes ~800); espera por el búfer 1,0-1,7 ms (antes ~500; incluye el reparto de hilos); **0 imágenes perdidas**; escrito en 5,2-7,3 s. **No se cumple el pico de memoria:** +122 a +181 MB (límite +100, antes +1500). Son los dos sonidos (70 MB) y las imágenes que el búfer suelta mientras el clip aún las usa.
- ✅ **1.2** (2026-12-08). Línea `clip saved: …` o `clip not saved: …` en el log. `SavedClip` gana `snapshot_us`, `write_ms`, `camera` y `mic`. Pruebas nuevas: `a_saved_clip_says_how_long_and_how_big`, `a_failed_clip_says_why` (en `domain`, sobre la función pura que usa el servicio).
- ✅ **1.3** (2026-12-08). La línea bajo «Guardar clip» cuenta la repetición y luego dice «3:00 listos». `buffered_seconds` cuenta solo lo que un clip por partes traería. Pruebas nuevas: `the_strip_counts_the_replay_until_it_is_full`, `a_full_replay_says_it_is_ready`, `the_replay_line_fits_the_smallest_window_in_both_languages`, `what_is_held_can_be_counted_from_a_moment_on`. **Pendiente de ver.**
- ✅ **2.1** (2026-12-08). El vídeo ya se conservaba; el sonido no (hueco > 5 s lo borraba): ahora un hueco más corto que lo guardado se rellena con silencio. Tras 1 s sin imagen se pide un keyframe, y un formato distinto avisa. Pruebas nuevas: `a_signal_gap_inside_the_window_keeps_what_came_before`, `the_user_is_told_once_when_the_replay_starts_over` y 🖥 (3 de 3) `a_signal_that_comes_back_the_same_keeps_the_buffer`, `a_new_format_empties_the_buffer_and_says_so`, `a_clip_across_a_gap_lasts_what_the_clock_says`. **Pendiente 👤:** qué hace la consola real al entrar en reposo.
- ✅ **2.2** (2026-12-08). `clip.mp4` en la carpeta del clip, con su fila en Ajustes › Repetición (encendida). Pruebas nuevas: `a_failed_ready_mp4_keeps_the_parts`, `the_ready_clip_follows_the_setting` y 🖥 `a_creator_clip_also_leaves_a_ready_mp4`, `turning_it_off_leaves_only_the_parts` (13 de 13 de `clip_take`). Cambiada: la página de Ajustes ofrece 14 cosas, no 13. **Medido:** con el escritor de Media Foundation sin freno, el primer guardado subía **+815 MB** y tardaba 17,7 s; los clips ahora frenan a quien los escribe (la grabación en vivo no): +165 a +212 MB, 9,8-11,2 s, 2,3 GB en disco, 0 imágenes perdidas. El tiempo cumple (≤ 15 s); el pico de memoria sigue sobre +100 MB. **Pendiente de ver:** la fila.
- ✅ **2.3** (2026-12-08). «Grabar desde la repetición» en Ajustes › Repetición (apagado). Lo atrasado del vídeo y de la cámara se escribe de 4 ms en 4 ms, y el sonido de 5 s en 5 s; la carpeta y `started` dicen cuándo empieza de verdad. `save()` pasa a `recorder/clip.rs` (límite de líneas). Pruebas nuevas: `a_take_is_named_for_when_its_footage_begins` y 🖥 `a_take_from_the_replay_starts_with_what_it_had`, `its_sounds_start_at_the_same_instant`, `with_the_option_off_a_take_starts_now`, `the_folder_and_started_say_the_real_start`. Cambiada: la página de Ajustes ofrece 15 cosas. Gate en verde y 🖥 `recorder`, `take_audio` y `encode` en serie: 70 de 70. **Medido** (180 s más cámara): al grabar, el contador sale ya en 3:00, pico +117 a +122 MB, cierre en 0,1 s; imágenes perdidas en tres pasadas: 20, 0 y 0 (la de 20 no se repitió ni se sabe su causa: mirar en 3.1). **Pendiente de ver:** la fila.
- ✅ **3.3** (2026-12-08). README («Hunting with the replay», en inglés como el resto), `ARCHITECTURE.md`, D18 y «Estado» de `CREATOR_PLAN.md`, y R-1.8 en parte.
- **3.1, paso 1** (2026-12-08): build de uso en release desde `luminifex`, etiqueta local `uso-2026-12-08`. **Pendiente 👤:** 3.1 (pasos 2 y 3, que incluye 0.3), 3.2 y la PAUSA FINAL. No hay `caza-antes.csv`: las cifras de «antes» son las de la sonda (0.2). Presupuestos que **no** se cumplen en la sonda: pico de memoria al guardar (+122 a +212 MB; límite +100). Sin medir: CPU, codificador de la GPU y memoria a las 4 h.
- Límite conocido de 2.3: si una toma desde la repetición se detiene en sus primeros segundos, antes de escribir todo lo atrasado, el grabador lo termina de golpe y la repetición queda congelada ese rato. No se ha medido.
