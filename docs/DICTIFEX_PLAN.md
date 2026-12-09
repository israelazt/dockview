# Plan: la voz del Creador, limpia con Dictifex

> Estado: **plan escrito, sin empezar** (2026-12-07). Lo escribe Opus y lo ejecuta Sonnet, una tarea cada vez. Las decisiones con **(D)** esperan al autor en la PAUSA 0; las demás están cerradas.

## Qué se quiere

Lo pidió el autor (2026-12-07): «que cuando se le dé click al botón guardar clip, grabar, etcétera, tengamos la opción de usar la entrada de micrófono directa o usar Dictifex». Y la limpieza se elige **a mano**: no hay nada automático que no haya pedido.

Así queda:

- En la barra del Creador, junto a **Grabar** y **Guardar clip**, un selector **Micrófono: Directo · Dictifex**.
- Con **Directo**, todo sigue como hoy.
- Con **Dictifex**, la toma o el clip se guarda igual que hoy y, al cerrarse, Luminifex le pide a Dictifex que limpie el micrófono en segundo plano. Junto a `audio-mic.wav` aparece `audio-mic-limpio.wav`, y `toma.json` lo apunta. **El original no se toca.**
- Las dos apps siguen separadas. Luminifex no lleva código de Dictifex: llama a `dictifex process` como un programa más.

## Por qué no en directo

Dictifex aprende el ruido del primer silencio de la toma y mide la sonoridad de la toma **entera** (LUFS integrados, D14 de Dictifex). Las dos cosas necesitan el audio completo, así que la limpieza solo puede hacerse **después** de guardar.

Limpiar el micrófono en directo, para emitir o para el mezclador, es otro proyecto (ver «Fuera de este plan»).

## Lo que ya hay (comprobado el 2026-12-07)

| Hecho | Dónde |
|---|---|
| `dictifex process <carpeta-de-toma>` lee `audio-mic.wav` y escribe `audio-mic-limpio.wav` en la misma carpeta, con `--noise`, `--echo`, `--voice` y `--target` | Dictifex, commit `134a619`, `crates/dictifex-app/src/command.rs` (`TAKE_MIC`, `TAKE_CLEAN`, `process_files`) |
| Dictifex lee WAV de cualquier número de canales y se queda con el canal 0. Escribe WAV PCM de 48 kHz, 24 bits, mono | `dictifex-platform/src/take_files.rs` (`read`, `to_i24`) |
| La STFT de Dictifex usa ventana de 2048 y salto de 512. **No está comprobado** que la salida quede alineada muestra a muestra con la entrada | `dictifex-dsp/src/stft.rs`, que se prueba en 0.1 |
| Las tomas y los clips por partes de Luminifex son carpetas con `toma.json`. Los sonidos son WAV de 48 kHz, estéreo, 16 bits | `luminifex-domain/src/take.rs` (`MIC_AUDIO`, `TakeManifest`, `TrackKind`) |
| `toma.json` se escribe en `toma.json.tmp` y luego se renombra | `luminifex-platform/src/recorder/take.rs:104` |
| Un clip se da por guardado en `ReplayService::collect_clip`, y una toma en `collect_outcomes` | `luminifex-core/src/replay_service/clips.rs`, `recording.rs:110` |
| `TakeManifest::from_json` **rechaza el manifiesto entero** si aparece un `kind` desconocido. Es el bloqueo de E-3 en `CREATOR_PLAN.md`, aún sin decidir | `CREATOR_PLAN.md`, «Estado», 2026-12-02 |
| Fexarium instala las apps en `%LOCALAPPDATA%\Fexarium\apps\<app>\current\`. `current` es un enlace a la versión activa | `..\fexarium\README.md` |
| La versión de Dictifex es 0.1.0, y no tiene etiquetas en git | `dictifex/Cargo.toml` |

## Fuera de este plan

| Qué | Por qué |
|---|---|
| Limpiar en directo (emisión, mezclador, el sonido que oyes) | Necesita otro algoritmo y compartir `dictifex-dsp` como crate. Es otro plan |
| El Estudio y el Visor (un solo MP4 con la mezcla) | Habría que sacar el sonido del MP4 y volver a meterlo. El selector solo aparece en el Creador |
| Limpiar después una toma ya guardada desde Luminifex | Se hace a mano con `dictifex process <carpeta>`. El README lo explica (6.1) |
| Instalar Dictifex desde Luminifex | Luminifex no usa la red. Si Dictifex falta, el selector dice cómo instalarlo |
| Abrir la toma en la ventana de Dictifex para ajustarla a mano | Puede venir después. Dictifex necesitaría poder abrir un archivo de fuera de su proyecto |
| Tocar `fexarium-kit` | Luminifex entra en el kit en su tarea 7.3, no antes |

## Cómo se trabaja

Valen las 12 reglas de «Cómo se trabaja» de `CREATOR_PLAN.md`: un commit con push por tarea en `migration/rust`, la puerta en verde con `LUMINIFEX_NO_HARDWARE=1` y `-j 4`, no abrir la app, las decisiones no se cambian, los bloqueos se escriben en «Estado», ninguna prueba se relaja, sin dependencias nuevas, textos en `i18n` en inglés y español, y 400 líneas por archivo.

Además:

13. **Hay tareas en dos repositorios.** Las del bloque 1 se hacen en `..\dictifex`, en su rama de trabajo (hoy `main`), con su propia puerta (`tools\check.ps1`) y sus reglas (su `docs/PLAN.md`, «Cómo se trabaja»). Las demás, aquí. En «Estado» de este plan se apunta cada tarea con su repositorio y su commit.
14. **Las pruebas no tocan las tomas del autor** ni `%LOCALAPPDATA%\Fexarium`. Usan carpetas temporales que crea la propia prueba, y el Dictifex que indica `LUMINIFEX_DICTIFEX` (L5).
15. **🎙** marca las pruebas que lanzan el `dictifex.exe` de verdad. Se saltan solas si `LUMINIFEX_DICTIFEX` no está definida, así que en verde **no se ejecutan**. En la pausa, con permiso del autor, se corren con `LUMINIFEX_DICTIFEX=..\dictifex\target\release\dictifex.exe`. Hasta entonces, en «Estado»: `pendiente 🎙: <prueba>`.
16. Antes de tocar un archivo, cuenta sus líneas. Los que van justos: `ports.rs` tiene 356 líneas sin contar las vacías, y `settings.rs` pasa de 400 contando sus pruebas, así que su parte de código va justa. `command.rs` de Dictifex tiene 405 con las pruebas. **Lo nuevo va en archivos nuevos** (los nombres están en cada tarea).

## Decisiones

| # | Decisión | Por qué |
|---|---|---|
| L1 | **Se limpia después de guardar, nunca en directo.** La carpeta guarda los dos sonidos: `audio-mic.wav`, que es el original intacto, y `audio-mic-limpio.wav` | Regla 9 de la skill y D7 de Dictifex: el original no se toca. Así, en el editor se puede elegir cuál usar |
| L2 | **El selector «Micrófono: Directo · Dictifex»** va en la barra del Creador, junto a Grabar y Guardar clip. Se recuerda en los ajustes, y el valor por defecto es **Directo**. Cuenta el valor que tenga **en el momento de pulsar** Grabar o Guardar clip: si se cambia durante una toma, afecta a la siguiente | Es lo que pidió el autor. Y la toma no cambia a medias |
| L3 | Solo en el **Creador** (tomas y clips por partes). En el Estudio y en el Visor el selector no aparece | El micrófono suelto solo existe en las carpetas del Creador |
| L4 | **(D) Opciones de la limpieza** en Ajustes › Audio › «Limpieza con Dictifex», con los mismos valores que Dictifex. Ruido: No, Suave, **Medio**, Fuerte. Eco: **No**, Suave, Medio, Fuerte. Voz: **Natural**, Cálida, Radio. Volumen: Voz en off (−16), **Vídeo (−14)**, Emisión (−23). En negrita, el valor por defecto | Un clip del Creador acaba en un vídeo, así que el objetivo es «Vídeo». El resto son los valores por defecto de Dictifex |
| L5 | **Dónde está Dictifex:** si la variable `LUMINIFEX_DICTIFEX` está definida, es la ruta exacta del `.exe` (para pruebas y desarrollo). Si no, `%LOCALAPPDATA%\Fexarium\apps\dictifex\current\dictifex.exe`. No se busca en el `Path` | La ruta que garantiza Fexarium. Se llama al `.exe` directamente, no al lanzador de `bin\`, para no abrir una consola. Con `fexarium-dev link` (DEV_PLAN de Fexarium), `current` apunta a la build de desarrollo sin cambiar nada aquí |
| L6 | **Versión mínima: Dictifex 0.2.0** (la del bloque 1), leída con `dictifex --version`. Se lee al arrancar y otra vez cuando se elige «Dictifex» en el selector. Hay tres estados: **Listo**, **Antiguo** («Actualiza Dictifex: `fexarium update dictifex`») y **Falta** («Instala Dictifex: `fexarium install israelazt/dictifex`»). En los dos últimos, «Dictifex» se ve en el selector pero desactivado, con ese texto debajo | Las versiones anteriores a 0.2.0 no tienen `--json` (1.2). El usuario sabe en cada momento por qué no puede elegirlo |
| L7 | **Cómo se lanza:** `std::process::Command` con `creation_flags(CREATE_NO_WINDOW \| BELOW_NORMAL_PRIORITY_CLASS)` y la salida estándar capturada. El proceso entra en un *job object* con `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, así que nunca sigue vivo después de Luminifex | Sin ventana negra. No le quita CPU al juego ni al grabador. Y no quedan procesos huérfanos |
| L8 | **Una limpieza a la vez**, en una cola por orden de llegada. Sigue mientras se graba otra toma | Es lo más simple, y la prioridad baja evita que moleste. Si 0.2 mide que estorba, se apunta como bloqueo |
| L9 | **El contrato de `toma.json`:** se añade `TrackKind::MicClean` (`"mic_clean"`). La pista lleva los mismos `start_ms`, `offset_ms` y `duration_ms` que la del micrófono, `sample_rate: 48000` y `channels: 1`. Además, el campo opcional nuevo `made_with`, por ejemplo `"dictifex 0.2.0 noise=medio echo=no voice=natural target=video"`. **Solo Luminifex escribe `toma.json`**, en `.tmp` y luego renombrando, como hace hoy. Dictifex no lo toca. `VERSION` sigue en 1 | Una sola app es dueña del contrato. La pista del micrófono limpio no puede usar el `kind` del micrófono, porque la regla 4 de E-3 dice que dos pistas del mismo `kind` son partes de un mismo sonido |
| L10 | **(D) Antes de L9 se resuelve el bloqueo de E-3 con la opción (a):** `from_json` ignora las pistas de `kind` desconocido y rechaza con un mensaje una `version` mayor que `VERSION`. Es la tarea 2.0 | Sin eso, un lector anterior (Motifex, por ejemplo) dejaría de leer **toda** la toma en cuanto apareciera `mic_clean` |
| L11 | **La alineación es obligatoria:** el WAV limpio debe tener **el mismo número de muestras** que el original y quedar **sin desplazamiento**, como mucho ±1 muestra. Lo prueba la tarea 0.1 en Dictifex. Si no se cumple, es un bloqueo y lo arregla Dictifex en el bloque 1 | El editor coloca cada archivo en `start_ms + offset_ms`. Una voz desplazada no coincide con los labios |
| L12 | **Dictifex escribe en `<salida>.part` y luego renombra.** Si la salida ya existe, se niega con un error, salvo que se pase `--replace`. Luminifex nunca pasa `--replace`. Si la salida es igual que la entrada, se niega siempre | Un corte nunca deja un WAV a medias. Y nada se pisa sin pedirlo |
| L13 | **Al cerrar Luminifex** con limpiezas pendientes, la que está en marcha se cancela (el *job* cierra Dictifex) y Luminifex borra solo su `audio-mic-limpio.wav.part`: el nombre es conocido y lo creó la limpieza que Luminifex lanzó. Las que esperaban en la cola se descartan, y cada una se apunta con `log_info!`. Esas tomas quedan con el original | Cerrar tarda menos de 10 s (contrato de Fexarium). Y nada queda a medias en la carpeta |
| L14 | Si la toma no tiene micrófono (estaba apagado), no se limpia nada y no sale aviso | No hay nada que limpiar |
| L15 | **Avisos** (eventos nuevos de `AppEvent`, que siguen siendo `Copy` y sin datos). «Limpiando la voz…» al empezar cada limpieza. «Voz limpia» al terminar. «Voz limpia, pero baja: no llegó al volumen pedido» si Dictifex dice `below_target`. «No se pudo limpiar la voz. El original está intacto» si falla. En la barra, mientras hay limpiezas, una insignia pequeña: «Dictifex 1/3» | Los avisos existentes no llevan datos. La insignia dice que hay trabajo en curso sin mirar la carpeta |
| L16 | **Sin dependencias nuevas** en ninguno de los dos repositorios. `windows` ya está en `luminifex-platform` | Regla 8 |

## El contrato entre las dos apps: `dictifex process --json`

Luminifex llama a Dictifex así (las opciones salen de L4):

```
dictifex process "<carpeta-de-toma>" --noise medio --echo no --voice natural --target video --json
```

Si todo va bien, termina con código 0 y escribe **una línea** en la salida estándar:

```json
{"format":"dictifex-process","version":1,"dictifex":"0.2.0",
 "input":"audio-mic.wav","output":"audio-mic-limpio.wav",
 "samples":2880000,"sample_rate":48000,"channels":1,
 "noise":"medio","echo":"no","voice":"natural","target":"video",
 "lufs":-14.0,"true_peak_db":-1.3,"noise_drop_db":11.8,
 "below_target":false,"no_silence":false}
```

Si falla, termina con código 1 y escribe `{"format":"dictifex-process","version":1,"error":"<motivo en español>"}`.

- `input` y `output` son relativos a la carpeta cuando se pasa una carpeta. Si no, son las rutas tal como se dieron.
- `no_silence` vale `true` cuando la toma no tiene un silencio del que aprender el ruido (el texto D11 de Dictifex). Luminifex lo apunta en el log; no sale aviso.
- Un `version` mayor que 1 o un `format` distinto hacen que Luminifex lo trate como un fallo, con el motivo en el log.
- El analizador de esta línea vive **en Luminifex** (`domain`), con sus pruebas. La forma de la línea la fijan las pruebas de los dos lados, con el mismo ejemplo copiado en `tests/data/dictifex-process.json` de cada repositorio.

## Presupuestos (se miden; si no se cumplen, es un bloqueo)

| Qué | Límite | Se mide en |
|---|---|---|
| Limpiar 10 min de micrófono | ≤ 5 s (meta de Dictifex 1.5) | 0.2 |
| Limpiar 60 min | ≤ 30 s, y la memoria máxima apuntada | 0.2 |
| Alineación del limpio | el mismo número de muestras, desplazamiento ≤ 1 muestra | 0.1 |
| Lo que crece `luminifex.exe` | ≤ 30 KB | 6.2 |
| Coste en Luminifex con el selector en Directo | 0 procesos, 0 lecturas de disco por toma | 3.2 (prueba) |
| Imágenes perdidas por el grabador mientras se limpian 10 min durante otra toma | 0 | 6.3 (👤) |

## Bloques

### Bloque 0 — Sondas (en Dictifex)

#### 0.1 La salida queda alineada con la entrada

- **Repo:** dictifex. **Archivo:** nuevo `crates/dictifex-dsp/tests/alignment.rs`.
- **Pasos:** genera 10 s de ruido rosa a −50 dBFS, con un primer segundo solo de ruido y un clic (una muestra a 0,9) en la muestra 240 000. Pásalo por `chain::run` con cada combinación de ruido (4) × eco (4) × voz (3), con el volumen en «Vídeo». En cada una, comprueba que la salida tiene el mismo número de muestras y que el máximo de la correlación cruzada con la entrada, en ±2048 muestras alrededor del clic, cae a 0 o ±1 muestra.
- **Hecho cuando:** la prueba existe. Si pasa, se apunta en «Estado». Si falla, **no se arregla aquí**: es un bloqueo con los desplazamientos medidos, y la corrección se planifica en el bloque 1.

#### 0.2 Tiempo y memoria

- **Repo:** dictifex. **Archivo:** nuevo `tools/measure_process.ps1`.
- **Pasos:** el script crea en `%TEMP%` tres carpetas de toma falsas, de 1, 10 y 60 minutos. Cada una tiene un `audio-mic.wav` estéreo de 16 bits y 48 kHz, con voz sintética (tonos modulados) sobre ruido. Corre `dictifex process <carpeta>` en release tres veces por carpeta y apunta la mediana del tiempo y el `PeakWorkingSet64` del proceso. Al final borra las carpetas que creó.
- **Hecho cuando:** los números están en «Estado» de este plan. Si se pasa de los límites de «Presupuestos», es un bloqueo.

#### 0.3 Una toma real (👤)

- El autor graba una toma de 30 s en el Creador con el micrófono, hablando después de un segundo de silencio, y dice en qué carpeta quedó. Sonnet, **sin escribir en esa carpeta**, la copia a `%TEMP%` y corre allí `dictifex process`. Apunta si los dos canales de `audio-mic.wav` son iguales (comparando muestra a muestra) y el resumen que da Dictifex.
- **Hecho cuando:** está apuntado en «Estado». Si los canales son distintos, se apunta el dato: Dictifex usa el canal 0 (lo que ya hace) y no se cambia nada.

**PAUSA 0.** El autor confirma L4 y L10, y mira lo que midieron 0.1, 0.2 y 0.3.

### Bloque 1 — Dictifex 0.2.0 (en Dictifex)

#### 1.1 Escribir sin pisar

- **Repo:** dictifex. **Archivos:** el que hoy escribe la salida de `process` (empieza por `process_service` y `exporter.rs`), y `command.rs` solo para `--replace`.
- **Pasos:** L12. `.part` y renombrar. Si la salida existe y no se pasó `--replace`, el error es «Ya existe <archivo>; usa --replace para reemplazarlo». Si la salida es la entrada, el error es «La salida no puede ser el mismo archivo que la entrada», comparando las rutas canónicas.
- **Pruebas nuevas:** `the_output_is_written_whole_or_not_at_all`, `an_existing_output_is_kept_unless_replace_is_given`, `the_input_is_never_the_output`.
- **Hecho cuando:** pasan. Si 0.1 dio bloqueo, antes de esta tarea va la 1.0 que diga el autor.

#### 1.2 `process --json`

- **Repo:** dictifex. **Archivos:** nuevo `crates/dictifex-app/src/process_report.rs`, nuevo `tests/data/dictifex-process.json`, y `command.rs` solo para leer la opción.
- **Pasos:** el contrato de arriba. `ProcessReport` con `to_json()`. El texto normal de `process`, sin `--json`, no cambia. Los nombres de los valores (`medio`, `calida`, `video`…) son los de la línea de órdenes.
- **Pruebas nuevas:** `the_report_has_every_field_of_the_contract` (compara con el ejemplo de `tests/data`), `a_failure_is_one_line_with_the_reason`, `without_json_the_text_does_not_change`.
- **Hecho cuando:** pasan, y la ayuda (`HELP`) menciona `--json` y `--replace`.

#### 1.3 Documentos y versión (👤 la etiqueta)

- **Repo:** dictifex. README («Limpiar la voz de una toma de Luminifex», con la orden y el `--json`), CHANGELOG y `version = "0.2.0"`. El autor crea la etiqueta y el release. Sonnet no lo hace.
- **Hecho cuando:** el commit está subido y el autor ha publicado 0.2.0.

### Bloque 2 — Las reglas (`luminifex-domain`)

#### 2.0 E-3 (a): el lector de `toma.json` tolera lo nuevo (solo si el autor confirmó L10)

- **Archivo:** `take.rs`.
- **Pasos:** `TrackKind` gana `#[serde(other)] Unknown`, y `from_json` quita las pistas `Unknown` después de leer. Una `version` mayor que `VERSION` da el error «toma.json versión N: este programa entiende hasta la 1». Y en `CREATOR_PLAN.md`: el bloqueo de E-3 se apunta como resuelto con (a), con la fecha y «por DICTIFEX_PLAN 2.0». El resto de E-3 sigue pendiente allí.
- **Pruebas nuevas:** `an_unknown_kind_is_skipped_and_the_rest_is_read`, `a_newer_version_is_refused_with_its_number`.
- **Hecho cuando:** pasan y las de `take.rs` siguen en verde sin tocarlas.

#### 2.1 El micrófono limpio en el contrato

- **Archivo:** `take.rs`. Si pasa de 400 líneas, en uno nuevo, `take_clean.rs`.
- **Pasos:** L9. Constante `MIC_CLEAN_AUDIO = "audio-mic-limpio.wav"`, `TrackKind::MicClean`, `TakeTrack::made_with: Option<String>` (con `skip_serializing_if`). Función pura `with_clean_mic(manifest, report, made_with) -> Result<TakeManifest, String>`: copia los tiempos de la pista `MicAudio`. Da error si no la hay, y si ya hay una `MicClean` la sustituye (así repetir es idempotente).
- **Pruebas nuevas:** `the_clean_microphone_lines_up_with_the_microphone`, `without_a_microphone_there_is_nothing_to_clean`, `cleaning_twice_leaves_one_clean_track`, `an_old_manifest_without_made_with_still_reads`.
- **Hecho cuando:** pasan.

#### 2.2 Las opciones, el informe y los argumentos

- **Archivo:** nuevo `luminifex-domain/src/voice_clean.rs`.
- **Pasos:**
  1. `MicChoice { Direct, Dictifex }` y `CleanOptions { noise, echo, voice, target }`, cada una un `enum` con los valores de L4 y su `Default`.
  2. `fn args(folder, &CleanOptions) -> Vec<OsString>`, que da la orden del contrato, con `--json` al final.
  3. `fn parse_report(line: &str) -> Result<CleanReport, String>` sobre el contrato (`format`, `version`, `error`).
  4. `fn readiness(version_output: Option<&str>) -> Readiness { Ready(Version), Old(Version), Missing }` con `MIN_DICTIFEX = 0.2.0`. Lee la salida de `--version` («dictifex 0.2.0»).
  5. `fn made_with(version, &CleanOptions) -> String`.
  6. Copia el ejemplo de 1.2 a `luminifex-domain/tests/data/dictifex-process.json`.
- **Pruebas nuevas:** una por función, con nombre de frase. Entre ellas: `the_contract_example_is_read`, `a_newer_report_is_a_failure`, `a_folder_with_spaces_and_accents_is_one_argument`, `version_0_1_0_is_old`, `no_answer_means_missing`.
- **Hecho cuando:** pasan.

#### 2.3 Los ajustes

- **Archivo:** nuevo `luminifex-domain/src/settings_voice.rs`, y en `settings.rs` **solo** el campo y su `#[serde(default)]`.
- **Pasos:** `AppSettings` gana `voice: VoiceSettings { mic: MicChoice, clean: CleanOptions }`, por defecto `Direct` y los valores de L4. Unos ajustes antiguos sin el campo cargan con los valores por defecto.
- **Pruebas nuevas:** `old_settings_start_with_the_direct_microphone`, `the_voice_settings_survive_a_round_trip`.
- **Hecho cuando:** pasan.

#### 2.4 El puerto y su doble

- **Archivos:** nuevo `luminifex-domain/src/ports_voice.rs`, reexportado desde `ports.rs` con **una línea**. El doble va donde están los demás dobles del núcleo (`luminifex-core/src/testing`).
- **Pasos:**
  - `trait VoiceCleaner: Send` con `fn readiness(&self) -> Readiness`, `fn start(&self, folder: &Path, options: &CleanOptions) -> Result<Box<dyn CleanJob>, String>` y `fn finish(&self, folder: &Path, report: &CleanReport, made_with: &str) -> Result<(), String>`. Este último escribe la pista en `toma.json`.
  - `trait CleanJob: Send` con `fn poll(&mut self) -> Option<Result<CleanReport, String>>` y `fn cancel(&mut self)`.
  - El doble apunta qué carpetas se le pidieron y en qué orden, y responde lo que la prueba le diga.
- **Hecho cuando:** compila y las guardas siguen en verde.

### Bloque 3 — El servicio (`luminifex-core`)

#### 3.1 La cola de limpieza

- **Archivo:** nuevo `luminifex-core/src/voice_service.rs`.
- **Pasos:**
  - `VoiceService` tiene la cola (L8) y el trabajo en curso.
  - `enqueue(folder, options)`. `tick()` hace `poll` del trabajo en curso; al terminar llama a `finish`, emite el aviso de L15 y empieza el siguiente.
  - `pending() -> (usize, usize)` da los números de la insignia.
  - `shutdown()` aplica L13. Borra el `.part` por medio del puerto: añade al puerto `fn discard_part(&self, folder: &Path)`.
  - Eventos nuevos en `events.rs`: `VoiceCleaning`, `VoiceCleaned`, `VoiceCleanedLow` y `VoiceCleanFailed`. Sus textos van en `i18n/strings.rs`, en los dos idiomas, y se conectan en `take_words.rs` si ahí se decide el aviso de cada evento.
- **Pruebas nuevas** (con el doble):
  - `three_takes_are_cleaned_one_after_another_in_order`
  - `a_failure_says_the_original_is_intact_and_the_next_one_goes_on`
  - `a_quiet_take_says_it_did_not_reach_the_level`
  - `closing_cancels_the_running_one_and_drops_the_rest`
  - `the_manifest_is_written_only_after_a_good_report`
- **Hecho cuando:** pasan.

#### 3.2 Grabar y Guardar clip miran el selector (L2, L3, L14)

- **Archivos:** `replay_service/clips.rs` y `recording.rs`. El `MicChoice` y las opciones se guardan **al empezar**, junto a lo que ya se guarda de la toma (`RecordKind::Take`). Al cerrarse bien la toma o el clip, se pasan al `VoiceService` por el `Core`, que es quien tiene los dos servicios. Mira en `core/` cómo llegan hoy los avisos de `ReplayService` y hazlo igual.
- **Pruebas nuevas** (con el `Rig`, en un archivo nuevo `core/voice_tests.rs`):
  - `with_direct_nothing_is_cleaned_and_nothing_is_asked` (cero llamadas al puerto)
  - `a_take_with_dictifex_is_cleaned_when_it_closes`
  - `a_clip_by_parts_with_dictifex_is_cleaned_when_it_is_saved`
  - `changing_the_choice_while_recording_affects_the_next_take`
  - `a_take_without_microphone_is_not_cleaned`
  - `a_movie_in_the_studio_is_never_cleaned`
  - `a_take_that_failed_is_not_cleaned`
- **Pruebas que cambian:** ninguna. Si una existente necesita cambios, es un bloqueo.
- **Hecho cuando:** pasan.

#### 3.3 Elegir en el selector y en Ajustes

- **Archivos:** `core/settings_actions.rs` o uno nuevo, `core/voice_actions.rs`, si no cabe.
- **Pasos:** acciones `SetMicChoice(MicChoice)` y `SetCleanOptions(CleanOptions)`. Con `Dictifex`, se vuelve a leer `readiness()`. Si no es `Ready`, la elección no cambia y la vista muestra el motivo de L6.
- **Pruebas nuevas:** `dictifex_cannot_be_chosen_when_it_is_missing`, `an_old_dictifex_says_how_to_update`, `the_choice_is_saved_in_the_settings`.
- **Hecho cuando:** pasan.

### Bloque 4 — El adaptador (`luminifex-platform`)

#### 4.1 Encontrar y lanzar Dictifex

- **Archivo:** nuevo `luminifex-platform/src/dictifex.rs`.
- **Pasos:**
  - La ruta, según L5. La ruta de Fexarium sale de `SHGetKnownFolderPath(FOLDERID_LocalAppData)`, como ya hace `clips.rs`; no de la variable `LOCALAPPDATA`.
  - `readiness()` corre `--version` con un límite de 3 s.
  - `start()` lanza como dice L7 y lee la salida en un hilo. `poll` mira si terminó; si terminó, analiza con `parse_report`. El *job object* tiene un guardián `Drop` que cierra su `HANDLE`, y cada `unsafe` lleva su `// SAFETY:`.
  - `finish()` lee `toma.json`, aplica `with_clean_mic` y lo escribe en `.tmp` y renombrando. Reutiliza la función de `recorder/take.rs` si se puede sacar sin cambiar su comportamiento; si no, una igual en el adaptador, y lo dices en el commit.
  - `discard_part()` borra **solo** `<carpeta>\audio-mic-limpio.wav.part`.
- **Pruebas nuevas:**
  - Sin 🎙: `the_fexarium_path_is_inside_local_app_data`, `the_variable_wins_over_fexarium` y `a_missing_exe_is_missing`.
  - Con 🎙 (L15): `a_real_take_is_cleaned_and_its_manifest_has_the_clean_track`. Crea en `%TEMP%` una carpeta con un nombre con espacio y acento, `toma.json` y un `audio-mic.wav` de 3 s.
  - Con 🎙: `closing_luminifex_kills_dictifex_and_leaves_no_part`.
- **Hecho cuando:** pasan las que no son 🎙, y en «Estado» está `pendiente 🎙: …`.

#### 4.2 Conectar (binario)

- **Archivo:** donde el binario crea los adaptadores (`apps/luminifex/src/…`). **Solo** el cableado: crear el `Dictifex`, pasarlo al `Core` y llamar a `shutdown()` al cerrar.
- **Hecho cuando:** compila, la puerta está en verde y en `main.rs` no hay lógica nueva.

### Bloque 5 — Lo que se ve (`luminifex-ui`)

#### 5.1 El selector en la barra del Creador

- **Archivos:** nuevo `luminifex-ui/src/creator/mic_choice.rs`, y en `creator/footer.rs` solo dónde va.
- **Pasos:**
  - Es un control de dos opciones con el estilo de los que ya tiene la barra, a la izquierda de Grabar: «Micrófono: Directo · Dictifex» / «Microphone: Direct · Dictifex».
  - En Antiguo o Falta, la opción «Dictifex» se ve desactivada y su ayuda (el texto que sale al pasar el cursor, o el que da el lector de pantalla si la barra ya lo tiene) dice el motivo de L6.
  - La insignia «Dictifex n/m» (L15) va junto a la de la toma (`rec.rs`) mientras hay limpiezas.
  - Con el teclado funciona como los demás controles de la barra (`1bd82b7`, `a05d763`).
  - Iconos de Lucide: `mic` para Directo y `sparkles` para Dictifex. Si no están en la fuente recortada, añádelos como dice la skill.
- **Pruebas nuevas:**
  - `the_microphone_choice_fits_the_smallest_window_in_both_languages`
  - `dictifex_is_shown_disabled_when_it_is_missing`
  - `the_badge_counts_the_cleanings`
  - `the_choice_answers_the_keyboard`
  - `the_studio_has_no_microphone_choice`
- **Hecho cuando:** pasan. Apunta «pendiente de ver: el selector en claro y oscuro».

#### 5.2 Ajustes › Audio › Limpieza con Dictifex

- **Archivo:** nuevo `luminifex-ui/src/settings/voice.rs`.
- **Pasos:** cuatro grupos de opciones (L4), con el estilo de las secciones que ya hay. Debajo, una línea con el estado (L6): «Dictifex 0.2.0 listo», o el motivo.
- **Pruebas nuevas:** `the_four_groups_fit_in_both_languages` y `the_state_line_says_why_it_cannot_be_used`.
- **Hecho cuando:** pasan.

### Bloque 6 — Documentos y uso real

#### 6.1 Documentos

- `ARCHITECTURE.md`: `voice_clean`, `VoiceService`, el adaptador `dictifex.rs` y el contrato.
- `README.md`: cómo se usa el selector, qué archivo aparece, y cómo limpiar a mano una toma antigua con `dictifex process "<carpeta>"`.
- `docs/FEXARIUM_PLAN.md`: en el contrato de `toma.json`, la pista `mic_clean` y `made_with`. `docs/LUMINIFEX.md`: «Limpiar la voz» pasa a ✅, solo en el Creador.

#### 6.2 Tamaño

- Compila en release antes y después del bloque 2 (`git stash` no vale: usa el commit anterior en un *worktree* temporal) y apunta la diferencia de `luminifex.exe`. El límite es ≤ 30 KB.

**PAUSA FINAL (👤).** Con Dictifex 0.2.0 instalado por Fexarium, el autor:

1. Corre las pruebas 🎙 (con permiso, como dice la regla 15).
2. En el Creador, con «Directo», graba una toma: no aparece `audio-mic-limpio.wav`.
3. Con «Dictifex», graba una toma de 1 min y guarda un clip: los dos acaban con «Voz limpia», y su `toma.json` tiene la pista `mic_clean`.
4. Abre las dos voces en un editor: suenan alineadas.
5. Graba una toma de 10 min, y mientras se limpia, otra: el contador de imágenes perdidas sigue en 0 (6.3).
6. Cierra Luminifex mientras se limpia: Dictifex no queda en el Administrador de tareas y no queda ningún `.part`.
7. Desinstala Dictifex (`fexarium uninstall dictifex`): el selector lo muestra desactivado con el texto de instalar.

## Orden

0.1 → 0.2 → 0.3 (👤) → **PAUSA 0** → 1.1 → 1.2 → 1.3 (👤 la versión) → 2.0 → 2.1 → 2.2 → 2.3 → 2.4 → 3.1 → 3.2 → 3.3 → 4.1 → 4.2 → 5.1 → 5.2 → 6.1 → 6.2 → **PAUSA FINAL**.

El bloque 2 puede empezar sin esperar al release 0.2.0: lo que necesita del contrato es el ejemplo de `tests/data`, que existe desde 1.2.

## Riesgos

| Riesgo | Qué se hace |
|---|---|
| La STFT desplaza la voz | 0.1 lo mide antes de escribir nada en Luminifex. Si la desplaza, se corrige en Dictifex (L11) |
| Una toma de 60 min ocupa mucha memoria (en `f32`, original y limpio: unos 1,4 GB) mientras se graba otra | 0.2 lo mide. Si estorba, el autor decide entre un límite de duración o que Dictifex procese por bloques |
| Las tomas sin un silencio al principio limpian peor | `no_silence` va al log, y el README pide dejar un segundo sin hablar al empezar, como dice el de Dictifex |
| Motifex lee `toma.json` con un lector anterior a 2.0 | L10. Si Motifex no usa `luminifex-domain`, se le avisa al autor en la PAUSA 0 |
| Cambio de diseño en la barra del Creador (Arena) | El selector usa los controles que ya hay en la barra; no se inventa un estilo |

## Estado

- 2026-12-07 (planificador): plan escrito. Esperan al autor **L4** (las opciones por defecto) y **L10** (resolver E-3 con la opción a). **Siguiente: 0.1** (en Dictifex), que no depende de esas decisiones.

- 2026-12-08: **plan ejecutado hasta la PAUSA FINAL**, sin las pausas intermedias, por orden del autor. L4 y L10 se toman como se proponían. CI en verde en los dos repos.

| Tareas | Repo | Commit |
|---|---|---|
| 0.1 (48 combinaciones: desplazamiento ≤ 1 muestra, misma duración) | dictifex | `51aadec` |
| 0.2 | dictifex | `dd5c9b9`, `5c82bca` |
| 1.1, 1.2 | dictifex | `1f802ac` |
| 1.3 (README, CHANGELOG, 0.2.0; sin etiqueta ni release) | dictifex | `f72ec59` |
| 2.0 a 4.2 | luminifex | `dc09e0e` |
| 5.1, 5.2 | luminifex | `f8ddfaa` |
| 6.1, 6.2 | luminifex | el commit de este apunte |

**Pruebas 🎙:** pasadas el 2026-12-08 con `dictifex.exe` 0.2.0 compilado (7 de 7 del adaptador), solo en carpetas temporales.

**Bloqueos, para que decida el autor** (ninguno impide probar):

1. **0.2, tiempos:** 10 min tardan 5,16–5,25 s (límite 5) y 60 min unos 31 s (límite 30). 1 min, 0,55 s. La memoria máxima de 60 min bajó de 2646 a 1987 MB (10 min: de 449 a 339 MB). Se propone aceptar los tiempos.
2. **6.2, tamaño:** `luminifex.exe` crece 156 KB (5 102 080 → 5 261 824 bytes), por encima de los 30 KB. Según el mapa del enlazador, lo más grande es lanzar procesos con `std::process` (que antes no se enlazaba), el adaptador y leer los JSON. Se propone aceptarlo (3 %); bajar de ahí pide llamar a `CreateProcessW` a mano.

**En qué se aparta del plan:**

- El puerto gana `readiness_later` (al arrancar no se espera a Dictifex); `finish` y `made_with` reciben el informe, con los valores que Dictifex usó de verdad.
- Cada limpieza espera 2,6 s antes de empezar, para que se lea el aviso de «guardado» (un aviso sustituye al anterior).
- Avisos de más: «Instala Dictifex» y «Actualiza Dictifex» al elegirlo sin poder usarlo. Con la preferencia guardada y sin Dictifex se muestra «Directo» y la preferencia se conserva.
- Con `--json`, una toma sin silencio se limpia sin quitar ruido (`noise: "no"`, `no_silence: true`).
- El selector va en la primera pieza de la barra, junto al resumen, y la insignia «Dictifex n/m» en su rótulo: en la vista del Creador no se dibuja la insignia de `rec.rs`. Con la ventana estrecha o a 1440 px el resumen pierde su segunda línea.
- Ajustes no tenía una sección «Audio»: la nueva es «Limpieza con Dictifex».
- Pruebas que cambian: la de Ajustes cuenta 29 cosas en vez de 15; las de Dictifex, solo el campo y el argumento nuevos.

**Pendiente:**

- `pendiente de ver`: el selector en claro y oscuro, a 960 y 1440 px, y la sección nueva de Ajustes.
- 0.3 (👤): escuchar una toma real limpia.
- Etiqueta y release de Dictifex 0.2.0 (👤), e instalarlo con Fexarium. Sin eso, Luminifex dirá «Instala Dictifex».
- La PAUSA FINAL.
- Motifex no está en este equipo: un lector suyo anterior a 2.0 rechazaría la pista `mic_clean` (L10).

- 2026-12-08: por orden del autor se publican **Dictifex 0.2.0** y **Luminifex 0.1.0** (etiquetas y releases), y los dos entran en el catálogo de Fexarium. Quedan la PAUSA FINAL y lo `pendiente de ver`, ya con las versiones instaladas.
