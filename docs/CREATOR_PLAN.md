# Luminifex: modo Creador (2026-11-25)

## Por qué

El autor quiere hacer clips (también en formato vertical) y montarlos en un editor. Para eso necesita **cada fuente en su propio archivo**: el juego limpio, la cámara, el audio del juego y el micrófono. Hoy el audio ya va en pistas separadas dentro del MP4 (mezcla, juego, micrófono), pero el vídeo es uno solo: la imagen compuesta, con la cámara pegada encima si es una capa.

Decisión del autor (2026-11-25): esto no va en el visor directo. Se crea un **modo nuevo para crear contenido** y el visor pierde toda la responsabilidad de grabar: queda solo para jugar.

## Quién es dueño de qué

| Modo | Para qué | Qué tiene |
|---|---|---|
| **Visor directo** | Jugar | Imagen, pantalla completa, volumen, lecturas, **foto del juego** (D1) |
| **Creador** (nombre provisional, D5) | Grabar material para editar | Grabar por separado, Guardar clip por separado, cámara de control, medidores, estado de la toma |
| **Estudio** | Producir en vivo | Escenas, capas, transiciones, emisión, y su grabación de la imagen compuesta |
| **Ajustes** | Configurar la app | Lo de siempre, más las opciones del Creador (carpeta, calidad, cámara) si no caben en el modo |

La diferencia entre Estudio y Creador: **el Estudio arma la imagen final; el Creador guarda las piezas para armarla después.**

## Cómo será el Creador

**Se siente como el visor directo** (autor, 2026-12-02): es para jugar, pero grabando lo demás. Esto manda sobre el resto de la lista:

- La misma imagen por el mismo camino de dibujo: sin más retraso ni menos fps que en el visor.
- La misma pantalla completa (siempre encima incluido), volumen, lecturas, lista de fuentes, foto (`C`) y teclas.
- Los controles se esconden solos, igual que en el visor. La cámara de control y los medidores se esconden con ellos; con todo escondido solo queda el juego y, si se graba, un indicador pequeño.
- Entrar y salir del Creador no reinicia la captura ni corta el sonido.

- **El juego en grande**, como en el visor, con pantalla completa: se sigue jugando desde aquí.
- **Una vista pequeña de la cámara** para comprobar el encuadre. Se puede ocultar y **nunca** se graba sobre el juego.
- **Medidores** del audio del juego y del micrófono, para saber que suenan antes de grabar.
- **Barra:** Grabar, Guardar clip (con su duración), foto.
- **Estado de la toma:** tiempo, qué fuentes se están grabando, espacio libre y un aviso en cuanto una falla.

Cada toma es una carpeta:

```
2026-11-25 14-30-12 Toma/
  juego.mp4         vídeo limpio de la fuente principal, a su resolución
  camara.mp4        la cámara entera, sin recortar
  audio-juego.wav
  audio-mic.wav
  toma.json         qué hay, cuándo empezó cada archivo y el ajuste de sincronía
```

Todos los archivos empiezan en el mismo instante (mismo reloj), así que en el editor se alinean al principio de la línea de tiempo. El vertical (9:16) se encuadra en el editor; el mismo material sirve para horizontal.

## Regla del sonido: solo el juego

Decidido con el autor (2026-11-25): a veces escucha un podcast o ve un vídeo en el PC mientras juega. **Eso nunca entra en una toma.** Solo se graba lo que viene del juego en directo y el micrófono.

Cómo está hoy el código, según la fuente principal:

| Fuente | De dónde sale el sonido | ¿Entra el podcast? |
|---|---|---|
| Capturadora | La entrada de audio de la capturadora (HDMI) | **No** |
| Ventana | Solo el sonido de ese programa (loopback del proceso) | **No** |
| Monitor | Todo el sonido del PC (loopback del sistema) | **Sí** |
| Micrófono | El micrófono | Solo si suena por altavoces y el micrófono lo oye |

Qué hace el Creador:
- Con una **capturadora o una ventana** graba como hoy.
- Con un **monitor** no usa el sonido de todo el PC: va sin sonido del juego y avisa de que se capture la ventana del juego (D11).
- El **micrófono** no puede distinguir: si el podcast suena por altavoces, lo oye. No hay aviso de usar auriculares (D20).

## Decisiones (cerradas el 2026-11-25)

| | Pregunta | Propuesta |
|---|---|---|
| D1 ✅ | ¿La foto del juego se queda en el visor? | Sí: es para compartir mientras se juega |
| D2 ✅ | ¿Guardar clip sale del visor? Consecuencia: un shiny en el visor no se puede rescatar en vídeo | Sí, y el replay no corre en el visor (no graba de fondo) |
| D3 ✅ | ¿Qué cámara? | **Canon M50 Mark II por HDMI limpio a la segunda capturadora** (`pacoxi-budget`, hasta 1080p50). Se abre como cualquier capturadora; el retraso se mide con el ajuste de C-4 |
| D4 ✅ | ¿Qué editor? | **Uno propio: Motifex**, con un MVP para vídeos cortos (plan aparte). La toma es su contrato de entrada: `toma.json` describe los archivos y su sincronía. Los WAV se quedan: el editor no tiene que descomprimir el audio para cortarlo o dibujar su onda, y otros editores los abren igual |
| D5 ✅ | ¿Se llama «Creador»? | Sí |
| D6 ✅ | ¿La grabación del Estudio se queda? | Sí: graba la imagen compuesta, como hoy |
| D7 ✅ | ¿El Creador muestra las escenas del Estudio? | No: muestra la fuente principal limpia; las escenas son del Estudio. Desde el 2026-12-02, el **visor tampoco** |
| D8 ✅ (2026-12-02) | ¿Emitir en directo y guardar la toma por partes a la vez? | **Sí, pero más adelante (bloque F).** Ahora el autor solo hará vídeo corto vertical. Los bloques A-D no lo construyen, pero tampoco pueden impedirlo: ver la sección siguiente |
| D9 ✅ (2026-12-02) | ¿Grabar en el Creador con el micrófono apagado? | Graba y avisa. Se puede encender a mitad: su archivo sigue sincronizado |
| D10 ✅ (2026-12-02) | ¿Y si la fuente se cae a media toma? | La toma sigue: los audios continúan y el vídeo queda congelado hasta que vuelve la imagen |
| D11 ✅ (2026-12-02) | ¿Sonido con un monitor como fuente? | La toma va sin sonido del juego y un aviso propone capturar la ventana del juego, que ya graba solo ese programa. El selector de programa queda para cuando haga falta |
| D12 ✅ (2026-12-02) | ¿Qué se hace con el sonido que la cámara manda por HDMI? | **Se descarta**: no hay `audio-camara.wav`. La voz es la del micrófono (`audio-mic.wav`) |
| D13 ✅ (2026-12-02) | ¿Cuándo se abre la cámara? | Sola, al entrar en el Creador. Se cierra al salir, salvo con una toma en marcha |
| D14 ✅ (2026-12-02) | ¿Grabar con la cámara elegida pero sin señal? | Graba y avisa. Si vuelve a mitad, se graba desde ahí y `toma.json` dice cuándo empieza |
| D15 ✅ (2026-12-02) | ¿Calidad de `camara.mp4`? | 20 Mbps fijos (unos 9 GB por hora) |
| D16 ✅ (2026-12-02) | ¿Guías 9:16? | Solo en la vista de la cámara, no sobre el juego |
| D17 ✅ (2026-12-02) | ¿Guardar clip lleva la cámara aunque no se esté grabando? | Sí: en el Creador, con cámara elegida y el replay encendido, sus últimos segundos están siempre en memoria (un segundo codificador, unos 75 MB por cada 30 s) |
| D18 ✅ (2026-12-02) | ¿Qué escribe Guardar clip en el Creador? | Solo una carpeta como la de la toma. En el Estudio, el MP4 de siempre. **2026-12-08:** la carpeta lleva además un `clip.mp4` listo, que se puede apagar (`CAZA_PLAN.md`, S4) |
| D19 (planificador, 2026-12-02) | ¿A cuántos fps se graba una fuente de 120? | Como mucho a los fps del grabador (60), que es lo que ya dice `toma.json`. En pantalla se sigue viendo a 120. El autor puede revocarla |
| D20 (planificador, 2026-12-02) | ¿Aviso de usar auriculares con el micrófono abierto? | **No se hace.** El autor usa audífonos inalámbricos, y Windows no siempre los distingue de unos altavoces: solo daría avisos falsos |
| D21 ✅ (2026-12-02) | ¿Cómo se ve que algo se cayó a media toma? | Un aviso breve y una **marca fija**: el indicador de grabación pasa a ámbar y dice qué falta hasta que se arregla. No entra en los archivos |

## Preparado para emitir y grabar a la vez (D8)

El caso: en un directo sale un buen momento y el autor lo quiere ya en partes (juego, cámara, audios), sin recortar el vídeo compuesto. Para no rehacer nada al llegar al bloque F, desde el principio:

1. **La toma es un servicio de `Core`, no del modo.** El Creador la empieza y la muestra; cambiar de modo no la para. En el bloque F se podrá pedir también desde el Estudio.
2. **La toma lee de las fuentes, nunca de la salida.** `juego.mp4` sale de un tap propio del slot de entrada (B-2), aunque la salida también esté limpia.
3. **Una fuente se abre una vez y la leen varios.** Una capturadora no se abre dos veces (C-2). Que la cámara sea a la vez capa de una escena y fuente de la toma solo hace falta al emitir: va en F-0.
4. **Un solo codificador para el juego.** La toma se escribe con los frames que ya comprime el búfer del replay, que en el Creador lee el slot de entrada. El micrófono puede seguir montado en él: que el audio llegue a varios grabadores solo hace falta con dos a la vez, y pasa a F.

Hasta el bloque F, **mientras se emite el Creador no empieza una toma** y lo dice. Tampoco toca la escena que está saliendo.

## Reglas al cambiar de modo (R1-R14)

Salen de contrastar el plan con el código el 2026-12-02. Las tareas las citan por número.

- **R1 · Modo de juego.** El visor y el Creador son los dos *modos de juego* (`AppMode::is_player`). Comparten barra, lecturas, lista de fuentes y pantalla completa: es el mismo código, no una copia.
- **R2 · Modo base.** En Ajustes mandan las reglas del modo del que se vino (`before_settings`); en los demás, las del propio modo.
- **R3 · Salida en uso.** Hay una emisión activa, una grabación en marcha o esperando para empezar, o un clip guardándose. Mientras la salida está en uso, **cambiar de modo no apaga el búfer ni cambia la imagen**. Al quedar libre, se aplican las reglas del modo base.
- **R4 · Replay.** Corre en el Creador y en el Estudio si `replay_enabled`; en el visor no, salvo R3. `replay_enabled` es la elección del autor y cambiar de modo no la toca.
- **R5 · Micrófono.** Va montado en el búfer. Si el modo apaga el búfer con el micrófono abierto, se reabre cuando el modo lo vuelve a encender. El visor no tiene botón de micrófono; si se entra en él y sigue abierto por R3, un aviso lo dice.
- **R6 · Imagen limpia.** En los modos de juego (visor y Creador), la escena activa se para y se ve la fuente principal. En el Estudio se restaura **sin reiniciar la fuente principal**. Abrir la app en el visor no arranca la escena ni avisa de lo que le falte: eso se dice al entrar en el Estudio. Con la salida en uso no se toca (R3); si al entrar en el Creador hay una escena corriendo por eso, un aviso dice que se ve lo que se emite o graba. Una escena pedida con `--pip` se deja como está.
- **R7 · Atajos globales.** En el visor (modo base), Grabar para la grabación en marcha (o cancela la que espera) y, si no hay, avisa de que se graba en el Creador. Guardar clip funciona si el búfer sigue vivo; si no, el mismo aviso. En el visor y el Creador, el atajo de escenas no hace nada salvo con una emisión activa.
- **R8 · Creador en directo.** Hasta el bloque F, con una emisión activa Grabar no empieza desde el Creador y avisa; parar una grabación sí se puede.
- **R9 · Pantalla completa.** Se conserva al pasar entre modos de juego, con el **siempre encima** (autor: funciona de maravilla; juega mientras trabaja en otras cosas). Se mantiene sin el foco.
- **R10 · Entrar y salir.** `Esc` en el Creador sale de la pantalla completa y nada más, como en el visor: no cambia de modo. `Tab` abre el Estudio; `Tab` o `Esc` en el Estudio vuelven al **último modo de juego**. Al abrir la app se recuerda el Estudio como hoy, pero nunca el Creador: se abre en el visor.

- **R11 · Alimentación del búfer.** El búfer lee la **fuente limpia** (slot de entrada) si el modo base es el Creador, y la **salida** en los demás. Se cambia sin reiniciarlo, y nunca con la salida en uso (R3).
- **R12 · Toma y directo.** Como R8 al revés: con una toma en marcha no se empieza a emitir hasta el bloque F, y un aviso lo dice. Grabar en el Creador hace una **toma**; en el Estudio, el MP4 de siempre. Lo que se pidió no cambia al cambiar de modo.
- **R13 · Cámara.** Está abierta si hay una elegida y conectada, y el modo base es el Creador con la ventana a la vista, o hay una toma en marcha. **Nunca se abre dos veces:** la fuente principal y las capas de una escena que ya corre mandan; si una de ellas tiene el dispositivo, la cámara no se abre y lo dice. Con una toma en marcha no se cambia de cámara. Su sonido no se abre nunca (D12).
- **R14 · Clip por partes.** Guardar clip escribe una carpeta si el búfer lee la **fuente limpia** (`view.clean_feed`), sea cual sea el modo; si lee la salida, el MP4 de siempre. Un clip por partes **no lleva nada anterior** al momento en que el búfer pasó a leer la fuente limpia: ni la imagen compuesta del Estudio ni el sonido del PC (D11).

## Cómo se trabaja

**Opus planifica, Sonnet programa** (autor, 2026-12-02). Este plan es la orden de trabajo.

### Para quien programa (léelo entero antes de la primera tarea)

1. Lee la skill `fexarium-rust`, `ARCHITECTURE.md` y las reglas R1-R14. Para Rust idiomático, `rust-best-practices`; si chocan, gana `fexarium-rust`.
2. Al empezar cada sesión: `git status`, `git log --oneline -15` y la sección «Estado». La siguiente tarea es la primera sin marcar, salvo las que hace el autor (👤): C-6b y D-7, que **no frenan** a las demás. **Está listo el bloque E.** El bloque F no se empieza: lo detalla antes el planificador, cuando el autor lo pida.
3. **Una tarea = un commit + push** a `migration/rust`, en orden. Mensajes en inglés, con el estilo de `git log`, y la línea `Co-Authored-By` que te dé el sistema. Al commit se añaden los archivos por su nombre, nunca `git add -A`. Purifex tiene su propio repositorio: aquí no se planifica nada suyo.
4. Antes de cada commit, en verde: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` y `cargo test --workspace`. Siempre con `LUMINIFEX_NO_HARDWARE=1` y `-j 4` en `clippy` y `test`: el autor suele estar jugando.
5. **No abras la app, ni `ui_shots.ps1`, ni las capturadoras.** Lo que haya que ver lo mira el autor en la pausa; se apunta en «Estado» como `pendiente de ver`.
6. **Las decisiones están tomadas: no las cambies.** Si un paso es imposible, contradice el código o falla dos veces igual, para y escribe en «Estado» `Bloqueo (fecha, tarea): qué se intentó, qué salió, opciones`. Avisa al autor.
7. **No relajes ni borres una prueba para que pase.** La única excepción es la que escribe cada tarea en «Pruebas que cambian».
8. Sin dependencias nuevas. Textos en `i18n.rs`, en inglés y español. Nada de lógica en `main.rs`.
9. Límite de 400 líneas de código por archivo (lo vigila `architecture.rs`). Van justos (2026-12-02) `shell/mod.rs` 392, `scenes_service/mod.rs` 390, `core/actions.rs` 386, `core/camera_tests.rs` 374, `settings.rs` 375, `recorder/mod.rs` 377, `shell/window.rs` 371, `i18n.rs` 357, `ports.rs` 356, `core/replay.rs` 354 y `view.rs` 351: lo nuevo va en archivos nuevos, no ahí.
10. Los nombres de archivo y función de las tareas se comprobaron el 2026-12-02. Si uno se movió, búscalo; si ya no existe, es un bloqueo.
11. **🖥** marca las pruebas que usan el codificador de la GPU. Con `LUMINIFEX_NO_HARDWARE=1` se saltan solas, así que en verde **no las prueba**. Pide permiso al autor para correrlas en la pausa sin esa variable y **en serie** (`cargo test -p luminifex-platform -j 4 recorder -- --test-threads=1`): en paralelo abren demasiados codificadores a la vez y fallan por eso. Hasta entonces, en «Estado»: `pendiente 🖥: <prueba>`.
12. Al terminar una tarea, en el mismo commit: márcala ✅ y anota en «Estado» las pruebas nuevas. Al terminar el bloque, **para** y resume en 5 líneas qué se hizo y qué tiene que mirar el autor.

### Estado

- 2026-12-02: plan listo para el bloque A. Siguiente: 0-1.
- 2026-12-02: 0-1 hecho (prueba nueva: `nv12_chroma_sits_on_the_first_pixel_of_each_pair`). Pendiente de ver: el color NV12 alineado, en la imagen y en la foto. Siguiente: A-1.
- 2026-12-02: A-1 hecho. Pruebas nuevas: `the_viewer_and_the_creator_are_the_modes_to_play_in`, `the_four_tabs_fit_in_the_smallest_window_in_both_languages`, `full_screen_stays_between_the_viewer_and_the_creator`, `escape_does_not_leave_the_creator`, `the_studio_goes_back_to_the_creator_it_was_opened_from`, `settings_go_back_to_the_creator`, `the_creator_is_not_remembered`. Cambiadas: la lista de pestañas de `navbar.rs` (cuatro), `the_volume_keys_work_in_every_mode` (recorre `AppMode::ALL`). Pendiente de ver: las cuatro pestañas. Siguiente: A-2.
- **Bloqueo (2026-12-02, A-2):** el «Hecho cuando» no se cumple. La guarda de modos corta cada archivo en el primer `#[cfg(test)]` seguido de `mod tests`, también si es la declaración `mod tests;`. En `controls.rs` está en la línea 17, así que casi todo su código queda sin mirar. Qué se intentó: `use crate::studio;` debajo de los `mod` → la guarda sigue en verde; encima del `#[cfg(test)]` → falla como debe. Con la guarda cortando solo en `mod tests {` (prueba temporal, deshecha): la de modos y la de `println!` siguen en verde; la de tamaño falla en `luminifex-core/src/replay_service/mod.rs` (431 líneas) y `luminifex-platform/src/recorder/mod.rs` (406). Opciones: (a) corregir la guarda y partir esos dos archivos en una tarea previa a A-2 (recomendada: A-3 y A-4 tocan el replay); (b) corregir solo la guarda de modos y dejar la de tamaño para otra tarea; (c) aceptar A-2 así y anotar el hueco. Los cambios de A-2 (nombre en `MODE_MODULES` y comentarios) están hechos, en verde y subidos; la tarea sigue sin marcar hasta decidir.
- 2026-12-02: bloqueo resuelto con la opción (a). A-2a hecho (prueba nueva: `a_declared_tests_module_does_not_end_the_production_code`; las existentes pasan sin tocarse). A-2 hecho: comprobado a mano que la guarda falla con `use crate::studio;` en `controls.rs`, y deshecho. El micrófono del replay vive ahora en `replay_service/mic.rs`. Siguiente: A-3.
- 2026-12-02: A-3 hecho. Pruebas nuevas (`core/follow_mode_tests.rs`): `the_creator_shows_the_main_source_and_leaving_it_brings_the_scene_back`, `pausing_and_restoring_a_scene_does_not_reopen_the_main_card`, `settings_opened_from_the_creator_keep_the_clean_picture`, `a_live_scene_is_left_alone_until_the_stream_ends`, `a_recording_made_in_the_creator_stays_clean_in_the_studio`, `the_scene_hotkey_does_nothing_in_the_creator`, `an_empty_scene_gives_way_to_the_main_source_in_the_creator`. Además de `activate_scene`, `run_scene` quita `scene_paused` (una escena que corre no está parada). `CreatorShowsOutput` sale al cambiar el modo base al Creador: volver de Ajustes no lo repite. Pendiente de ver: la imagen limpia con la capturadora real. Siguiente: A-4.
- 2026-12-02: A-4 hecho. Pruebas nuevas: la tabla de `replay_should_run` (`the_replay_runs_when_wanted_and_in_the_viewer_only_while_in_use`), `the_viewer_does_not_run_the_replay_and_the_creator_does`, `going_to_the_viewer_keeps_the_choice_of_the_replay`, `a_recording_survives_the_change_to_the_viewer_and_the_buffer_stops_after_it`, `the_streams_microphone_survives_the_change_to_the_viewer`, `the_microphone_comes_back_with_the_creator`, `the_record_hotkey_in_the_viewer_starts_nothing_but_stops_a_recording`, `the_clip_hotkey_in_the_viewer_says_where_clips_are_made`, `no_recording_starts_in_the_creator_while_live`, `between_the_creator_and_the_studio_the_buffer_is_not_restarted` y, además, `a_new_encoder_while_live_keeps_the_buffer_and_opens_the_microphone_once` (`restart_recorder` decide con el búfer que había antes de apagarlo: si no, cambiar la calidad en el visor mientras se emite lo dejaba apagado). Cambiadas, solo con el paso al Creador al principio: `the_encoder_is_unknown_until_the_machine_says_and_then_ready`, `no_encoder_or_a_replay_that_cannot_record_says_so`, `the_sound_goes_to_the_replay_and_also_to_the_stream`, `an_unchosen_microphone_moves_to_the_new_default_input`, `capturing_a_monitor_listens_to_the_sound_of_the_pc`, `lost_sound_is_started_again_after_a_pause_and_the_user_is_told`, `the_replay_cannot_be_turned_off_while_recording`. Para el planificador: el grabador pone `Idle` justo antes de entregar el resultado (`recorder/session.rs`); en el visor, si el tick cae en ese hueco, el búfer se apaga y se pierde el aviso de «guardada» (no el archivo). Pendiente de ver: micrófono y búfer reales al cambiar de modo. Siguiente: A-5.
- 2026-12-02: A-5 hecho. Pruebas nuevas: `the_viewers_bar_only_has_what_playing_needs`, `the_creators_bar_has_everything_to_record`, `both_bars_hide_after_the_same_time`, `going_to_the_viewer_closes_the_length_selector`, `the_viewers_readouts_say_nothing_of_the_replay`, `each_mode_lists_the_keys_it_uses`. Cambiadas al Creador, sin tocar comprobaciones (con `Rig::creator`): `the_record_button_emits_its_action_in_every_state`, `the_pill_save_button_emits_a_save_even_when_the_buffer_is_off`, `the_record_button_blinks_while_starting_and_is_steady_while_recording`, `the_capture_the_microphone_and_the_readouts_buttons_emit_their_actions`, `the_bar_has_the_clip_first_and_full_screen_last_inside_the_bar`, `a_bar_that_does_not_fit_the_video_area_drops_the_hotkeys_and_shrinks_the_buttons`, `the_chip_sits_between_the_save_and_record_buttons_and_opens_the_selector`, `the_selector_buttons_ask_for_a_step_shorter_or_longer_and_stay_open`, `a_press_anywhere_else_closes_the_selector_and_asks_for_nothing`, `hiding_the_controls_closes_the_selector` y `the_cards_say_what_the_app_measures`. Desvío: las dos pruebas de la tira que miran las seis teclas (`it_lists_the_real_shortcuts_with_the_machines_own_hotkeys`, `a_narrow_window_drops_the_version_first_and_then_the_last_shortcuts`) pasan al **Estudio**, no al Creador: la tira del Creador no tiene escenas y habría que cambiar lo que comprueban. Pendiente de ver: las dos barras, las lecturas y la tira. Siguiente: A-6.
- 2026-12-02: A-6 hecho, sin pruebas nuevas. **Bloque A completo: en la PAUSA A, esperando la revisión del autor.** Los bloques B-F y 0-2 no se empiezan.
- 2026-12-02 (planificador): **PAUSA A cerrada, el autor lo revisó y todo bien.** El desvío de A-5 se acepta: la lista de seis teclas solo existe en el Estudio; B-0 añade la prueba de ventana estrecha del Creador. El aviso de «guardada» perdido es real, y cambiar solo el orden en `session.rs` no basta: lo arregla B-0. **Siguiente: B-0.** La sonda 0-2a se hace después de B-8.
- 2026-12-02: B-0 hecho. Pruebas nuevas: `stopping_the_buffer_still_reports_the_recording_that_just_ended`, `the_creators_strip_also_drops_what_does_not_fit` (anchos 1400, 600 y 330: la tira del Creador es más corta). Siguiente: B-1.
- 2026-12-02: B-1 hecho. Pruebas nuevas (`take.rs`): `a_take_names_its_files_inside_its_folder`, `the_manifest_is_written_as_the_contract_says`, `a_manifest_is_read_back_the_same`, `fields_that_are_unknown_are_ignored_on_reading`, `the_time_left_counts_video_and_both_sounds_and_never_goes_below_zero`. Siguiente: B-2.
- 2026-12-02: B-2 hecho. Pruebas nuevas: `a_clean_tap_sees_the_source_even_when_the_slot_forwards`, `a_clean_tap_does_not_see_what_the_compositor_draws`, `a_detached_feed_gets_nothing`, `the_creator_records_the_clean_source_and_the_studio_the_output`, `the_feed_does_not_change_while_live_or_recording`. Cambiadas solo en la llamada a `start_buffer` (`replay_service/tests.rs`). Siguiente: B-3.
- 2026-12-02: B-3 hecho. Pruebas nuevas: `a_wav_has_a_valid_header_after_every_sync`, `finishing_pads_or_cuts_to_the_length_asked`, `both_tracks_end_at_the_same_frame`, `a_microphone_turned_on_halfway_keeps_its_place`, `the_sound_goes_on_while_there_is_no_video`, `a_track_that_never_sounded_leaves_no_file`, `an_hour_of_blocks_does_not_drift`. `wav.rs` y `take_audio.rs` no son solo de Windows; la carpeta temporal de las pruebas está en `scratch.rs`. Siguiente: B-4.
- 2026-12-02: B-4 hecho. Pruebas nuevas: `a_takes_folder_is_named_by_its_time_and_the_manifest_writes_it_too`, `the_manifest_says_it_is_open_until_the_take_ends`, `a_take_ends_with_its_video_unless_the_picture_has_been_gone_a_second`. **pendiente 🖥:** `a_take_has_its_video_both_sounds_and_its_manifest`, `a_take_whose_signal_drops_keeps_the_sound_and_the_time`, `a_take_that_changes_resolution_has_two_videos_and_one_sound`, `a_take_is_closed_when_the_recorder_is_dropped` (`recorder/take_tests.rs`), y repetir las de `recorder/tests.rs` porque cambió cómo termina una grabación. En `recorder/tests.rs` solo cuatro ayudas pasan a `pub(super)`; ninguna prueba cambia. Añadido: el tiempo en pantalla de una toma no vuelve a cero al cambiar de resolución, y parar entre sus dos vídeos la cierra bien. Siguiente: B-5.
- 2026-12-02: B-5 hecho. Pruebas nuevas (`core/take_tests.rs`): `recording_in_the_creator_makes_a_take_and_in_the_studio_a_movie`, `a_take_asked_for_stays_a_take_when_the_mode_changes_before_it_starts`, `a_take_goes_on_in_the_studio_and_stops_from_there`, `a_take_without_microphone_starts_and_says_so`, `going_live_waits_for_the_take_to_end`, `a_take_started_while_a_clip_is_saved_reads_the_clean_source`. Cambiadas solo en las llamadas del servicio, que ganan `RecordKind::Movie`; ninguna prueba de emisión necesitó cambiar. Siguiente: B-6.
- 2026-12-02: B-6 hecho. Pruebas nuevas (`core/take_tests.rs`): `the_creator_never_listens_to_the_whole_pc`, `a_window_keeps_its_own_sound_in_the_creator`, `leaving_the_creator_brings_the_sound_of_the_pc_back`, `a_stream_of_a_monitor_keeps_its_sound_when_the_creator_is_entered`, `a_take_of_a_monitor_says_it_has_no_game_sound`. Cambiada: `capturing_a_monitor_listens_to_the_sound_of_the_pc` pasa al Estudio. Siguiente: B-7.
- 2026-12-02: B-7 hecho. Pruebas nuevas: `a_peak_is_read_once_and_then_forgotten`, `the_game_meter_follows_the_sound_and_falls`, `the_strip_shows_in_the_creator_and_not_in_the_viewer`, `the_strip_hides_with_the_bar`, `the_strip_fits_the_smallest_window_in_both_languages`, `the_strip_does_not_change_its_width_with_the_numbers`, `the_open_length_selector_takes_the_place_of_the_strip`, `the_strip_is_not_a_button`. Interpretación: sin sonido del juego o con el micrófono apagado, el aviso sustituye al nombre y al medidor (si no, «Micrófono» se repetía). Pendiente de ver: la franja y los medidores, en claro y oscuro. Siguiente: B-8.
- 2026-12-02: B-8 hecho, sin pruebas nuevas. **Bloque B completo: en la PAUSA B.** Falta el permiso del autor para las pruebas 🖥 (`cargo test -p luminifex-platform -j 4 recorder`, sin `LUMINIFEX_NO_HARDWARE`) y su prueba con la app real. Después va la sonda 0-2a. Los bloques C-F no se empiezan.
- 2026-12-02: **pruebas 🖥 pasadas** por el autor (`cargo test -p luminifex-platform -j 4 recorder`, con GPU): 20 de 20, incluidas las cuatro de la toma y las del grabador que ya había. No queda ninguna pendiente 🖥. Falta su prueba con la app real (PAUSA B).
- 2026-12-02: cambio del autor en la PAUSA B: **el visor no sabe de escenas** (salía «Una parte de la escena no está disponible ahora» al volver del Creador). R6, R7 y D7 actualizadas; la tira de atajos del visor ya no lista las escenas. Pruebas nuevas: `opening_the_app_in_the_viewer_says_nothing_of_the_saved_scene`, `a_scene_whose_main_source_appears_later_gets_it_in_the_studio`. Cambiadas: `the_creator_shows_the_main_source_and_leaving_it_brings_the_scene_back`, `pausing_and_restoring_a_scene_does_not_reopen_the_main_card`, `the_scene_hotkey_does_nothing_in_the_modes_to_play_in` y `an_empty_scene_gives_way_to_the_main_source_outside_the_studio` (renombradas), las demás con escena (arrancan en el Estudio), `the_creator_records_the_clean_source_and_the_studio_the_output`, `the_scene_hotkeys_pick_a_scene_the_plain_source_or_nothing`, `a_scene_hotkey_is_a_scene_change_and_gets_saved`, `each_mode_lists_the_keys_it_uses` y `a_hotkey_the_machine_did_not_give_is_not_listed`.
- 2026-12-02: **PAUSA B cerrada** (autor: «todo funciona bien»).
- 2026-12-02: 0-2a hecho. `load_encoders` compila en release; pruebas nuevas: `an_encoder_is_written_as_size_rate_and_megabits`, `what_is_not_an_encoder_is_refused`, `it_needs_a_duration_and_at_least_one_encoder`, `the_report_says_what_share_was_delivered`. **No se ha ejecutado**, ni el guion (solo se comprobó su sintaxis). Desde B-5, `--record` abre en el Creador: las tres pasadas dejan **tomas**, no MP4 sueltos (si el Estudio quedó abierto, graban un MP4 desde él). **Siguiente: 0-2b (👤 el autor).**
- 2026-12-02: 0-2b, primera pasada (autor): **incompleta**. La sonda caía al cerrar (soltaba la sesión de Media Foundation antes que el codificador) y se perdió lo que entregó cada codificador; arreglado y comprobado tres veces con dos codificadores (100 % entregado, 3 s cada vez, sin la app). El resto, de los segundos 15 a 105 (`uno` / `dos` / `tres`): fps mostrados 120,00 / 120,00 / 119,95; saltados/s mediana 0 / 0 / 0; latencia p95 3,53 / 2,53 / 2,64 ms; uso del codificador de la GPU 28 / 40 / 54 %: esas tres condiciones de la puerta se cumplen. El guion ahora resume solo esos segundos: al cerrar, la app se esconde en la bandeja y el guion la mata, así que sus tomas quedan con `closed: false`. Siguiente: repetir 0-2b.
- 2026-12-02: 0-2b hecho (autor, segunda pasada): **la puerta se pasa en `dos` y en `tres`.** Segundos 15 a 105 (`uno` / `dos` / `tres`): fps mostrados, mediana 120,00 / 120,00 / 120,00; saltados/s, mediana 0 / 0 / 0 (media 0,53 / 0,30 / 0,38); latencia p95 3,77 / 3,72 / 3,84 ms; uso del codificador de la GPU 28 / 40 / 54 %; CPU, mediana 75,5 / 78,1 / 77,1 % de un núcleo. La sonda entregó 99,96 % (1080p50 en `dos`), 100 % y 99,88 % (1080p50 y 1080p60 en `tres`), con 1,5 ms de mediana por imagen y 2,6 ms de p95 como mucho. Medido sin juego en el PC. El bloque C puede detallarse, y F no queda frenado por el codificador. Siguiente: el planificador detalla el bloque C.
- 2026-12-02 (planificador): **bloque C detallado** (D13-D16, R13). Al mirar las tomas de 0-2b, un **fallo real** que no es de la cámara: en la de las 18:24, con la fuente a 120 fps, `juego.mp4` dura 137,46 s y `audio-juego.wav` 133,93 s. El MP4 fragmentado no lleva la hora de cada fragmento (`tfdt`), y la última imagen de cada uno se apunta con la duración nominal (16,67 ms a 60 fps) en vez de la real (8,33 ms): unos 8 ms de más por fragmento, 434 fragmentos. A 60 fps no se nota. Lo arregla C-0. **Siguiente: C-0.**
- 2026-12-02: C-0 hecho. Prueba nueva 🖥, **pasada** con permiso del autor: `a_recording_lasts_what_it_lasted_whatever_the_rate`. Sin el arreglo falla a 120 fps (guardado 7,083 s, el archivo dura 4,753: en esta prueba salía **más corto**, no más largo como en la toma); con él, 7,100 y 7,100 s a 120 fps y 5,777 y 5,777 s a 50. Cambiada: `a_frame_before_a_long_gap_is_stretched_over_it` pasa a `a_frame_lasts_until_the_next_one`. pendiente 🖥: repetir las demás de `cargo test -p luminifex-platform -j 4 recorder` (cambió cómo se escribe cada MP4). Siguiente: C-1.
- 2026-12-02: C-1 hecho. Pruebas nuevas: `the_delay_moves_by_steps_and_stays_in_range`, `the_vertical_guide_is_centred_and_never_wider_than_the_picture`, `the_camera_settings_are_kept_and_put_in_range` (en `camera.rs`), `a_camera_is_always_delivered_as_nv12`. Cambiadas: `the_manifest_is_written_as_the_contract_says` (y las que comparan con el mismo manifiesto) y, solo porque escribe todos los campos, `round_trip_preserves_all_fields` gana los tres de la cámara. Siguiente: C-2.
- 2026-12-02: C-2 hecho. Pruebas nuevas (`core/camera_tests.rs`): las doce de la tarea. Una cámara elegida, conectada y libre que aún no se ha abierto (fuera del Creador) se describe como `Starting`, no como `None`. Pendiente de ver: la cámara real abriéndose y cerrándose al cambiar de modo. Siguiente: C-3.
- 2026-12-02: C-3 hecho. Pruebas nuevas: `only_the_creator_offers_a_camera`, `the_main_card_is_not_offered_as_the_camera`, `picking_a_camera_asks_for_the_card_at_its_own_place_in_the_list`. Pendiente de ver: la lista de fuentes del Creador con el grupo «Cámara». Siguiente: C-4.
- 2026-12-02: C-4 hecho. Pruebas nuevas: `the_camera_goes_after_the_games_videos_with_its_delay_turned_around` (take.rs) y, en `core/camera_tests.rs`, `a_take_carries_the_chosen_camera`, `a_take_without_a_camera_asks_for_none`, `a_camera_without_picture_is_said_and_the_take_starts`, `a_camera_that_fails_is_said_once_and_the_take_goes_on`, `the_time_left_counts_the_camera`. En `take_tests.rs` solo cambia la visibilidad de `manifest` y `tracks`. Pendiente 🖥: las cinco de `recorder/take_camera_tests.rs` (sin correr; con `cargo test -p luminifex-platform -j 4 recorder`). Siguiente: C-5a.
- 2026-12-02: C-5a hecho. Prueba nueva: `the_view_is_placed_in_window_pixels`. En la guarda de arquitectura, la excepción del `println!` de `--screenshot` cambia de ruta (`window.rs` → `screenshot.rs`) porque la función se movió. Pendiente de ver: nada hasta C-5b (la vista todavía no se pide). Siguiente: C-5b.
- 2026-12-02: C-5b hecho. Pruebas nuevas: `the_camera_shows_in_the_creator_and_hides_with_the_bar`, `the_camera_button_is_there_only_with_a_camera`, `a_bar_with_no_room_drops_the_camera_button_after_the_hotkeys`, `the_view_does_not_touch_the_bar_or_the_strip`, `only_a_live_camera_leaves_room_for_the_picture`, `the_delay_buttons_ask_for_a_step` (en `controls/camera.rs`), `hiding_the_view_keeps_the_camera_in_the_take` y `the_delay_chosen_reaches_the_take` (arnés). Para el retraso, además de los archivos de la tarea, cambian `core/{camera,replay}.rs` y `replay_service/take_camera.rs`. Pendiente de ver: la vista, las guías y el botón en claro, oscuro y pantalla completa. Siguiente: C-6a.
- 2026-12-02: C-6a hecho, sin pruebas nuevas; `measure_encoders.ps1` solo se ha analizado, no ejecutado. **Bloque C hasta C-6a: en la PAUSA C.** Falta el permiso del autor para las pruebas 🖥 (`cargo test -p luminifex-platform -j 4 recorder`, sin `LUMINIFEX_NO_HARDWARE`), su lista de la PAUSA C con la app real y C-6b. Los bloques D-F no se empiezan.
- 2026-12-02: el autor usó el visor directo un rato: todo como se espera. Pruebas 🖥 del grabador (GTX 1660 Ti): las cinco de la cámara pasan juntas (`take_camera`) y las demás del grabador pasan en serie. En `a_camera_that_appears_later_says_when` la cámara aparece a los 4 s y no a los 3: la prueba suponía que la toma empieza como mucho 1,5 s después de pedirla, y espera hasta 2 s por una imagen clave del juego; lo exigido no cambia. Con todo `recorder` en paralelo, las pruebas de la cámara fallan al usar su codificador («No se admite el tipo de entrada para un dispositivo D3D»); con solo las suyas, o en serie (`--test-threads=1`), no.
- **Bloqueo (2026-12-02, C-0):** `a_recording_lasts_what_it_lasted_whatever_the_rate` falla a veces: a 120 fps, «saved 7.100 s, the file lasts 4.625 s», las mismas cifras las dos veces. Qué se intentó: pasó al cerrar C-0, en una corrida en paralelo y en una en serie; falló en otra en paralelo (con `--nocapture`) y, sola, 1 de 5 (las otras 4: archivo y guardado difieren en 1 ms o menos). Es una grabación normal, sin toma ni cámara. O sea: el arreglo de C-0 no cubre todos los casos, y una grabación de una fuente a 120 fps puede salir corta. Sin tocar el código. Opciones: (a) investigar en el archivo que falla cuántas muestras tiene y en qué fragmento se pierde la duración, antes de decidir el arreglo; (b) que el MP4 grabado lleve `tfdt` o se vuelva a remuxar al cerrar, para no depender de sumar duraciones; (c) seguir con la PAUSA C a 60 fps o menos y dejar los 120 fps para el planificador.
- 2026-12-02: el autor deja fuera, hasta que llegue el cable HDMI de la M50, las pruebas con la cámara de verdad: de la PAUSA C, la palmada y el retraso, y C-6b. No están hechas ni descartadas. El bloqueo de C-0 sigue abierto y no depende del cable.

- 2026-12-02 (planificador): **bloque D detallado** (D17-D19, R14). **El bloqueo de C-0 se trata en D-0 y no frena nada más:** D-0a deja de grabar a 120 fps (D19), que es donde falla, y prepara el diagnóstico; D-0b lo corre con la GPU cuando el autor dé permiso (hoy lo deja pendiente). La causa **no se conoce**: no se elige `tfdt` ni volver a escribir el archivo sin ver uno que falle. Un clip no usa el MP4 fragmentado, así que D no depende de esto. Lo que necesita la M50 (parte de la PAUSA C, C-6b y D-7) está junto en «Con el cable». **D se empieza sin C-6b:** 0-2b ya pasó la puerta con dos y tres codificadores; el coste real se mide en D-7, con la puerta de C-6b. **Siguiente: D-0a.**
- 2026-12-02: D-0a hecho (D19). Pruebas nuevas (`runner.rs`): `a_120_fps_source_is_recorded_at_60`, `a_60_or_50_fps_source_is_recorded_whole`, `the_first_picture_is_always_recorded`. `tools/mp4_times.py`, probado solo leyendo: en la toma de las 18-24-22 da 16 061 muestras, 434 fragmentos y 137,464 s; la duración más larga, 31,933 ms (fragmento 327), y las últimas de los cinco primeros y cinco últimos fragmentos, 16,667 ms. pendiente 🖥: `a_recording_lasts_what_it_lasted_whatever_the_rate`, diez veces (D-0b). Siguiente: D-1.
- 2026-12-02: D-1 hecho (R14). Pruebas nuevas (`replay.rs`): `a_clip_never_goes_back_before_the_limit`, `a_clip_with_nothing_after_the_limit_is_empty`, `a_window_opens_where_it_is_asked_if_a_keyframe_is_near`, `a_window_whose_first_keyframe_is_late_says_when`, `a_window_ends_before_its_end`, `old_pictures_are_left_out_of_a_window`. Siguiente: D-2.
- 2026-12-02: D-2 hecho. Pruebas nuevas: `a_clips_folder_is_named_by_its_time`, `the_time_ago_crosses_midnight` (`clips.rs`) y, sin GPU (`recorder/clip_take_tests.rs`, con un escritor de vídeo falso), `a_sound_that_was_not_heard_has_no_file`, `a_clip_that_fails_leaves_no_folder_of_its_own`, `a_folder_that_was_there_is_never_removed`. **pendiente 🖥:** `a_clip_by_parts_has_its_video_its_sounds_and_its_manifest`, `a_clip_by_parts_has_nothing_from_before_the_clean_source` (exige 3,04 s como mucho: 3 s y la holgura de 40 ms), `a_clip_by_parts_can_be_saved_during_a_take`. Para el reloj local de hace un tiempo se activó la parte `Win32_System_Time` de `windows` (no es una dependencia nueva). El hilo de guardado es ahora `in_background` (`clip.rs`), el mismo para `save` y `save_take`. En `take_tests.rs` solo cambia la visibilidad de `Sounds` y `wav_ms`. Siguiente: D-3.
- 2026-12-02: D-3 hecho (D18). Primero, los clips pasan a `replay_service/clips.rs` sin cambios. Pruebas nuevas (`core/clip_tests.rs`): `saving_a_clip_in_the_creator_makes_a_folder_and_in_the_studio_a_movie`, `a_clip_saved_from_settings_follows_the_mode_it_came_from`, `a_clip_saved_in_the_studio_during_a_take_is_by_parts`, `while_live_a_clip_from_the_creator_is_the_movie_of_the_output`, `the_sound_of_the_pc_is_cut_before_the_buffer_turns_clean` (el doble gana `at_feed`, que la prueba usa para anotar si se escuchaba el PC al cambiar de imagen). Cambiadas: las llamadas a `save_clip` de `replay_service/tests.rs` ganan `RecordKind::Movie`; ninguna otra guardaba un clip en el Creador. pendiente de ver: el clip real. Siguiente: D-4.
- 2026-12-02: D-4 hecho (D17), sin pruebas que corran sin GPU. El hilo de la cámara está en `recorder/camera_feed.rs`, la compresión y los archivos en `camera_video.rs`. **pendiente 🖥:** las cuatro nuevas (`the_camera_is_kept_without_a_take`, `two_takes_in_a_row_have_their_camera`, `changing_the_camera_forgets_the_last_one`, `the_camera_cannot_be_changed_while_recording`) y repetir las de `take_camera_tests.rs` y `take_tests.rs`, porque cambió quién comprime la cámara. Dos precisiones al programarlo: el primer archivo de una toma empieza con `ReplayRing::window(origin, ..)`, porque la primera clave de la toma puede estar ya en el anillo cuando se sabe `origin`; un segundo archivo (cambio de tamaño) espera a una clave nueva y lleva su hora real. Siguiente: D-5a.
- 2026-12-02: D-5a hecho (D17), sin pruebas que corran sin GPU. **pendiente 🖥:** `a_clip_by_parts_has_the_camera_from_the_same_instant`, `a_camera_that_arrived_late_says_when_in_the_clip`, `a_camera_gone_before_the_clip_is_not_in_it`, `the_clip_carries_the_delay_turned_around`. En `clip_take_tests.rs`, lo que ya había solo gana `camera: None`. Siguiente: D-5b.
- 2026-12-02: D-5b hecho (D17). Pruebas nuevas: `the_buffer_has_the_camera_in_the_creator_and_not_outside`, `the_buffer_is_told_of_the_camera_once_until_it_changes`, `a_buffer_turned_on_again_gets_the_camera`, `the_camera_is_not_taken_from_a_take_by_changing_mode`, `the_real_rate_of_the_camera_reaches_the_buffer`, `the_memory_counts_the_chosen_camera`, `choosing_a_camera_shortens_a_replay_that_no_longer_fits` (en `core/camera_buffer_tests.rs`, archivo nuevo porque `camera_tests.rs` pasaba de 400 líneas), `a_clip_without_the_cameras_picture_says_so`, `a_clip_of_the_studio_says_nothing_of_the_camera` (`clip_tests.rs`). Cambiadas: en `camera_tests.rs`, las que comparaban `cameras` miran la cámara que había al pedir la grabación (el doble gana `camera_at_start`) y varias ayudas pasan a `pub(super)`; la de `toast_for` gana el evento. `CameraFeed::same_as` (domain) es la única comparación de dos feeds. pendiente de ver: la memoria mostrada, el aviso y el clip con una cámara real. **Para el planificador:** `CameraService::fps()` vuelve a 30 en cuanto la cámara deja de dar imagen o se cierra; con una cámara que no va a 30, ese cambio de feed hace que el búfer empiece de nuevo y **olvide lo que tenía de ella** (al caerse la señal, o al esconder la ventana en la bandeja desde el Creador). El plan no dice otra cosa y no se ha tocado; si debe conservarse, una opción es que `fps()` recuerde el último real de esa cámara. Siguiente: D-6.
- 2026-12-02: D-6 hecho, sin pruebas nuevas. `tools/measure_encoders.ps1` **sigue valiendo sin cambios** (comprobado leyendo, sin ejecutarlo): graba siempre desde el arranque, así que con la cámara elegida el hilo permanente comprime lo mismo que antes durante la toma, y con «Sin cámara» no hay hilo. Dos avisos al comparar: para C-6b, las pasadas `dos` y `tres` son con «Sin cámara» (si no, la cámara se cuenta dos veces, como ya pasaba); y desde D-0a un juego a 120 fps se comprime a 60, así que sus cifras no se comparan con las de 0-2b.
- 2026-12-02: **Bloque D completo salvo D-0b: en la PAUSA D.** **pendiente 🖥** (con permiso, en serie: `cargo test -p luminifex-platform -j 4 recorder -- --test-threads=1`): las de D-2 (tres), D-4 (cuatro nuevas y repetir `take_camera_tests.rs` y `take_tests.rs`), D-5a (cuatro) y las demás del grabador; y D-0b (diez veces `a_recording_lasts`). Falta la lista del autor en la PAUSA D con la app real. «Con el cable» y los bloques E y F no se empiezan.
- 2026-12-02: **pruebas 🖥 corridas** con permiso del autor (GTX 1660 Ti, en serie), sobre lo subido: 41 de 44 del grabador. Pasan las siete del clip por partes con y sin cámara que usan la GPU (D-2 y D-5a), las de la toma, las del grabador y las demás de la cámara. Fallan tres de la cámara: ver el bloqueo.
- **Bloqueo (2026-12-02, D-4):** no se cumplen `the_camera_starts_with_the_game_and_lasts_the_same` (existente: juego 3,800 s, cámara 3,860 s; admite 40 ms) ni las nuevas `two_takes_in_a_row_have_their_camera` (1,800 y 1,860 s) y `the_camera_cannot_be_changed_while_recording` (2,800 y 2,862 s). Qué se vio, con trazas temporales ya quitadas: la parada se pide a los 6,0955 s y `juego.mp4` acaba ahí; el hilo de la cámara, esperando la siguiente imagen, mete en la toma una que llega 22 ms **después** y `camara.mp4` acaba a los 6,1509 s. Es un fallo de cómo se programó D-4, no de lo que pide el plan. Qué se intentó, **sin subir**: el enlace apunta cuándo terminó la toma, y una imagen llegada después cierra el archivo de la toma antes de comprimirse y va solo al búfer. Con ese cambio (`recorder/take_camera.rs` y `camera_video.rs`) pasan 44 de 44 con GPU, y en verde sin hardware. Opciones: (a) subir ese cambio (recomendada); (b) otra regla de corte que decida el planificador.
- 2026-12-02: D-0b hecho: `a_recording_lasts_what_it_lasted_whatever_the_rate` **pasa 10 de 10**. A 120 fps, guardado entre 6,083 y 6,100 s y el archivo igual; a 50 fps, entre 5,776 y 5,797 s, con 1 ms de diferencia como mucho. **El bloqueo de C-0 se cierra:** a 60 fps o menos no se ha visto fallar.
- 2026-12-02: bloqueo de D-4 resuelto con la opción (a), por decisión del autor. Con ese cambio, 44 de 44 del grabador con GPU. Ninguna prueba cambia. No queda ninguna pendiente 🖥. Falta la lista del autor en la PAUSA D con la app real.
- 2026-12-02 (planificador): **bloque E detallado** (D20, D21). La nota de D-5b sobre `fps()` se resuelve en E-0. **E-0 a E-3 no necesitan la M50 ni esperan al cable;** la PAUSA D puede revisarse junto con la PAUSA E. El bloque E se cierra cuando estén las dos pausas y «Con el cable». **Siguiente: E-0.**
- 2026-12-02: E-0 hecho. Pruebas nuevas (`core/camera_buffer_tests.rs`): `a_camera_that_drops_keeps_its_rate_and_the_buffer_keeps_its_footage`, `hiding_the_window_does_not_make_the_buffer_forget_the_camera`, `another_camera_does_not_inherit_the_rate`. Cambiada solo la llamada a `fps()` de `camera_tests.rs`. Siguiente: E-1.
- 2026-12-02: E-1 hecho. Pruebas nuevas: en `take_trouble.rs`, `a_trouble_counts_after_a_second_and_goes_at_once`, `a_short_gap_says_nothing`, `low_disk_counts_at_once`, `the_first_trouble_is_the_most_important`; en `core/take_watch_tests.rs`, las nueve del arnés. La de `toast_for` gana los cuatro avisos. Dos detalles de cómo quedó: `audio_is_lost()` solo dice que sí con una capturadora como fuente (si no, un sonido perdido antes de pasar a un monitor seguiría contando); y una toma empezada sin cámara sí avisa «La cámara vuelve a la toma» cuando llega, y a partir de ahí perderla se avisa. `take_strip.rs` solo gana el campo nuevo en su prueba. Siguiente: E-2.
- 2026-12-02: E-2 hecho. Pruebas nuevas: en `rec.rs`, `without_trouble_the_badge_is_the_same`, `a_trouble_widens_the_badge_to_the_left_and_turns_it_amber`, `the_badge_fits_the_smallest_window_in_both_languages`, `several_troubles_show_the_first_and_how_many_more`; en `take_strip.rs`, `little_time_left_turns_amber`. Las llamadas a `rec::draw` ganan el argumento. «Sin sonido del juego» usa el texto que ya tenía la franja. `pendiente de ver`: la insignia ámbar y el tiempo en ámbar. Siguiente: E-3.
- **Bloqueo (2026-12-02, E-3):** al comprobar las reglas del contrato en el código, la 3 («un `kind` desconocido se ignora; una `version` mayor que la conocida se rechaza con un aviso») **no es cierta** del único lector que hay, `TakeManifest::from_json`. Probado con el ejemplo `toma.json` (prueba temporal, ya quitada): con una pista `chat_audio` da error («unknown variant») y el manifiesto entero no se lee; con `"version": 2` lo acepta sin decir nada. Además, el comentario que E-3 pide para `VERSION` («añadir un `kind` no la sube») deja a ese lector sin leer una toma más nueva. Hoy la app no lee manifiestos: solo las pruebas, y quizá Motifex si usa `domain`. Las reglas 1, 2, 4, 5, 6 y 7 se comprobaron y son ciertas (en una toma cortada puede quedar en disco un WAV de un sonido que nunca se oyó, sin pista en el manifiesto: la 2 vale porque manda el manifiesto). De E-3 no se ha escrito nada más. Opciones: (a) que `from_json` cumpla la regla: ignora las pistas de `kind` desconocido y rechaza con un mensaje una `version` mayor que `VERSION`, con sus pruebas (recomendada: pequeña y solo en `take.rs`); (b) dejar el lector como está y escribir la regla 3 solo como obligación del editor, diciendo que el lector de Luminifex no la sigue.
- 2026-12-08: el bloqueo de E-3 queda resuelto con la opción (a), por `DICTIFEX_PLAN.md` 2.0: `from_json` ignora las pistas de `kind` desconocido y rechaza una `version` mayor. El resto de E-3 (los ejemplos `clip.json` y `toma-cortada.json` y la tabla del contrato) sigue pendiente.
- 2026-12-08: `CAZA_PLAN.md` ejecutado (guardar sin copiar, `clip.mp4`, grabar desde el búfer). La PAUSA D **sigue pendiente**: la cubren las tareas 0.3 y 3.1 de ese plan, que son del autor.

## Bloque 0 — Antes de empezar

### 0-1 ✅ Cerrar lo que está sin commit

Tres commits, en este orden. Revisa cada diff antes; si hay algo más que lo descrito, es un bloqueo.

1. `docs/CREATOR_PLAN.md` (este plan).
2. Siempre encima en pantalla completa: `apps/luminifex/src/os/other.rs`, `os/windows.rs`, `shell/events.rs`, `shell/mod.rs`. El autor ya lo probó y funciona.
3. Alineación horizontal de la crominancia NV12: `crates/luminifex-domain/src/frame_image.rs` y `crates/luminifex-platform/src/render.hlsl`.

**Hecho cuando:** `git status` solo muestra `docs/PURIFEX_PLAN.md` y los tres commits están subidos.

### 0-2 Medir los codificadores

El bloque B usa **un** codificador, como hoy: 0-2 **ya no lo bloquea**. Bloquea C (dos) y F (tres). El juego corre en la consola, así que el PC solo carga con el visor, los codificadores y lo que el autor tenga abierto.

#### 0-2a ✅ La sonda y el guion (Sonnet)

**Archivos:** nuevos `crates/luminifex-platform/examples/load_encoders.rs` y `tools/measure_encoders.ps1`.

- `load_encoders <segundos> <ancho>x<alto>@<fps>:<mbps> [otro…]`: un hilo por codificador, cada uno con su `MfSession` y su `H264Encoder::new`, alimentado con `testsrc::nv12_bars` y `overlay_stripe`. No abre capturadoras ni escribe archivos: descarta lo comprimido.
- Cada hilo envía el frame `i` en `inicio + i/fps` (`thread::sleep` hasta esa hora, sin espera activa). Si va más de un periodo tarde, se salta ese frame y lo cuenta.
- Al acabar, una línea por codificador: frames enviados y saltados, % entregado, y ms de `encode` (mediana y p95). Si un codificador no se abre, lo dice y sale con código 1.
- `measure_encoders.ps1 [-Minutes 2] [-Video UGREEN]`: copia la forma de `measure.ps1` (`Invoke-Run`, `stats_summary.py`, carpeta en `measurements\`). Tres pasadas de la app con `--video $Video --record --log-stats <csv>`: `uno` (sola), `dos` (sonda `1920x1080@50:12`) y `tres` (además `1920x1080@60:6`). La sonda empieza 10 s después de la app y acaba antes que ella. Si `nvidia-smi` está en el PATH, `nvidia-smi dmon -s u` a un archivo por pasada; si no, lo dice y sigue.
- La cabecera del guion avisa: abre la app con la capturadora y deja tres grabaciones en la carpeta de clips, que el autor puede borrar.

**Pruebas nuevas:** en el ejemplo, la lectura de `1920x1080@50:12` y sus errores, en un `mod tests` (`cargo test -p luminifex-platform --example load_encoders`).
**Hecho cuando:** compila en release y las pruebas pasan. **No la ejecutes:** eso es 0-2b.

#### 0-2b ✅ La medida (👤 con el autor)

El autor cierra la app, enciende la consola y corre `cargo build --release -p luminifex`, `cargo build --release -p luminifex-platform --example load_encoders` y `tools\measure_encoders.ps1`. Los números van a «Estado».

**Puerta**, comparando `dos` y `tres` con `uno`: mediana de fps mostrados no más de un 1 % por debajo; saltados/s como mucho 0,1 más; latencia p95 como mucho 1 ms más; cada codificador de la sonda entrega al menos el 99 %. Si `dos` no la pasa, C no se empieza y decide el planificador. Si solo falla `tres`, afecta a F.

## Bloque A — El modo existe y el visor se aligera

Hasta el bloque B, Grabar en el Creador usa el grabador de hoy: un solo MP4, con el juego limpio. Con un monitor como fuente sigue entrando el sonido de todo el PC: lo arregla B-6.

### A-1 ✅ El modo Creador y la navegación

**Archivos:** `luminifex-domain/src/navigation.rs`, `i18n.rs`; `luminifex-core/src/core/{nav,mod,startup}.rs`; `luminifex-ui/src/navbar.rs`; `apps/luminifex/src/shell/window.rs`.

- `AppMode::Creator`, entre `Viewer` y `Studio` en `ALL` (que pasa a 4). Texto `NavCreator => "Creator", "Creador"`.
- `AppMode::is_player(self) -> bool`: `Viewer` o `Creator`. `shows_panel` no cambia.
- `ViewState` gana `player: AppMode`, el último modo de juego; empieza en `Viewer` y lo actualiza `set_mode`.
- `nav.rs`: `go_to` sale de la pantalla completa solo si `!mode.is_player()` (R9). `toggle_studio` y `leave_mode` desde el Estudio vuelven a `view.player`; `leave_mode` en el Creador devuelve `false` (R10).
- `startup.rs`: con `cli.mic` o `cli.record`, y sin Estudio, se empieza en el Creador (y `player` también). `studio_open` sigue igual: en el Creador es `false`.
- `window.rs`: la condición `model.mode == AppMode::Viewer` que dibuja `controls` pasa a `model.mode.is_player()`.

**Pruebas nuevas:** en `navigation.rs`, los cuatro modos y `is_player`. En `core/nav_tests.rs`: `full_screen_stays_between_the_viewer_and_the_creator`, `escape_does_not_leave_the_creator`, `the_studio_goes_back_to_the_creator_it_was_opened_from`, `settings_go_back_to_the_creator`, `the_creator_is_not_remembered`. En `navbar.rs`: en `MIN_WINDOW` (960 de ancho), en los dos idiomas, las cuatro pestañas caben enteras en la ventana.
**Pruebas que cambian:** la lista de pestañas de `navbar.rs` y las que recorren todos los modos, que ganan el Creador.

### A-2a ✅ La guarda lee el archivo entero (decidido por el autor, 2026-12-02)

El corte de las guardas es solo `mod tests { … }`, no la declaración `mod tests;`. Los dos archivos que así superaban las 400 líneas se partieron sin cambiar comportamiento: `replay_service/mic.rs` (el micrófono) y `recorder/shared.rs` (lo que comparten el hilo y su manejador).

### A-2 ✅ La barra y las lecturas son del juego, no del visor

**Archivos:** `crates/luminifex-domain/tests/architecture.rs`; comentarios de cabecera de `controls.rs`, `controls/pill.rs` y `hud.rs`.

- En `MODE_MODULES`, `"the viewer"` pasa a llamarse `"the player (viewer and Creator)"`, con los mismos módulos. No se crea `creator/` todavía: lo propio del Creador (cámara, medidores) nace en los bloques B y C.
- Los comentarios dicen que los usan los dos modos. Sin cambios de comportamiento.

**Hecho cuando:** la guarda sigue en verde y sigue fallando si `controls` nombra `studio` (compruébalo a mano y deshazlo).

### A-3 ✅ La imagen limpia en el Creador (R2, R3, R6)

**Archivos:** nuevo `luminifex-core/src/core/follow_mode.rs` y `core/follow_mode_tests.rs`; `core/{mod,nav,api,startup,scene_runtime,replay}.rs`; `luminifex-domain/src/{events,i18n}.rs`; `shell/present.rs` (`toast_for`).

- En `follow_mode.rs`:
  - `fn base_mode(&self) -> AppMode` (R2).
  - `fn output_in_use(&self) -> bool` (R3): `stream.is_active() || replay.recording_active() || replay.waiting_to_record() || replay.saving()`.
  - `fn follow_mode(&mut self)`: no hace nada con `cli.ui_preview`. Llama a `sync_scene_to_mode`; A-4 le añade el replay.
  - `fn sync_scene_to_mode(&mut self)`: si la salida está en uso, nada. Si el modo base es el Creador, hay `settings.active_scene` y la escena no está parada: `finish_transition`, `stop_scene`, `resume_main`, `set_capture_exclusion(self.wants_exclusion())` y `view.scene_paused = true`. Si no es el Creador y está parada: `scene_paused = false` y se restaura.
- Restaurar: si la escena tiene capas, `run_scene(&escena)`, que deja la fuente principal como está. **No uses `activate_scene`**, que la puede reiniciar. Si no tiene capas, `stop_main`. Si `active_scene` ya no existe, nada.
- `activate_scene` pone `scene_paused = false` al empezar. `settings.active_scene` **no cambia** al parar la escena: así se recuerda.
- `follow_mode` se llama al final de `set_mode`, en `finish_startup` justo después de `start_replay_services`, y en `tick_at` justo después de `poll_stream` (para cuando la salida queda libre).
- `poll_replay`: el atajo de escena se ignora si el modo base es el Creador y no hay emisión activa (R7). Hay que leerlo igual, para que no quede pendiente.
- Evento `CreatorShowsOutput`, una vez al entrar en el Creador con una escena activa sin parar. Texto: «You see what is being streamed or recorded» / «Ves lo que se está emitiendo o grabando».

**Pruebas nuevas** (arnés, con una escena de dos capas): `the_creator_shows_the_main_source_and_leaving_it_brings_the_scene_back`; `pausing_and_restoring_a_scene_does_not_reopen_the_main_card` (cuenta las capturas abiertas de la tarjeta principal y las reproducciones de audio); `settings_opened_from_the_creator_keep_the_clean_picture`; `a_live_scene_is_left_alone_until_the_stream_ends`; `a_recording_made_in_the_creator_stays_clean_in_the_studio` (la escena vuelve al parar la grabación); `the_scene_hotkey_does_nothing_in_the_creator`; `an_empty_scene_gives_way_to_the_main_source_in_the_creator`.

### A-4 ✅ El replay, el micrófono y los atajos según el modo (R3-R5, R7, R8)

**Archivos:** `core/{follow_mode,replay,mod}.rs` y sus pruebas; `events.rs`, `i18n.rs`, `shell/present.rs`.

- Función pura en `follow_mode.rs`, con su tabla de pruebas:
  `fn replay_should_run(enabled: bool, base: AppMode, on: bool, in_use: bool) -> bool { enabled && (base != AppMode::Viewer || (on && in_use)) }`
- `sync_replay` compara `is_on()` con esa función, no con `replay_enabled`. `follow_mode` la llama **después** de la escena.
- Micrófono (R5): `Core` gana `mic_paused: bool`. Si `sync_replay` apaga el búfer **por el modo** (`replay_enabled` sigue en `true`) con el micrófono abierto, se pone a `true`; al encenderlo con `mic_paused`, se pone a `false` y se llama a `set_mic(true)`. Si el autor apaga el replay, `mic_paused = false`.
- `restart_recorder` ya reabre el micrófono: comprueba que no lo abre dos veces.
- `toggle_record`: si no hay grabación activa ni esperando, en el visor emite `RecordInCreator` y vuelve; en el Creador con emisión activa emite `NoTakeWhileLive` y vuelve. Va antes de tocar `replay_enabled`.
- `save_replay`: en el visor, con el búfer apagado, emite `RecordInCreator` en vez de `ReplayIsOff`.
- Al entrar en el visor con el micrófono todavía abierto: `MicStillOpen`, una vez por entrada.
- Textos: `RecordInCreator` «Recording and clips are in the Creator» / «Las grabaciones y los clips se hacen en el Creador»; `NoTakeWhileLive` «You cannot start a recording here while live» / «Aquí no se puede empezar a grabar mientras emites»; `MicStillOpen` «The microphone is still open» / «El micrófono sigue abierto».

**Pruebas nuevas:** la tabla de `replay_should_run`; `the_viewer_does_not_run_the_replay_and_the_creator_does`; `going_to_the_viewer_keeps_the_choice_of_the_replay`; `a_recording_survives_the_change_to_the_viewer_and_the_buffer_stops_after_it`; `the_streams_microphone_survives_the_change_to_the_viewer`; `the_microphone_comes_back_with_the_creator`; `the_record_hotkey_in_the_viewer_starts_nothing_but_stops_a_recording`; `the_clip_hotkey_in_the_viewer_says_where_clips_are_made`; `no_recording_starts_in_the_creator_while_live`; `between_the_creator_and_the_studio_the_buffer_is_not_restarted` (`buffers_started`).
**Pruebas que cambian:** las que daban por hecho que el replay corre recién abierta la app. Se les añade **solo** `rig.core.apply(Action::GoTo(AppMode::Creator));` al principio (o `Studio` si la prueba activa escenas o empieza a grabar mientras emite), sin tocar ninguna comprobación. Si una necesita más que eso, es un bloqueo. Lista en «Estado» cuáles fueron.

### A-5 ✅ El visor, solo para jugar

**Archivos:** `luminifex-ui/src/controls/{pill,buttons,tooltip}.rs`, `controls.rs`, `hud.rs` o `hud_cards.rs`, `strip.rs`, y sus pruebas.

- La barra del **Creador** es la de hoy, entera. La del **visor** tiene volumen, foto, lecturas y pantalla completa (y Captura si `m.snip`). Sin Guardar clip, duración, Grabar ni micrófono, y sin divisores sueltos.
- `bar_metrics` calcula el ancho según `m.mode`. Al pasar al visor se cierra el selector de duración.
- Lecturas: en el visor no se muestra el estado del replay. En el Creador, todo como hoy. El indicador de grabación (`rec::draw`) se queda en todos los modos: si se graba, se ve.
- Tira de atajos: en el visor `Tab`, `F`, `C` y escenas; en el Creador `Tab`, `F`, `C`, Guardar clip y Grabar; en el Estudio, como hoy.
- El ocultarse solo, el volumen con la rueda y los tiempos son los mismos: no se tocan.

**Pruebas nuevas:** `the_viewers_bar_only_has_what_playing_needs`, `the_creators_bar_has_everything_to_record`, `both_bars_hide_after_the_same_time`, `going_to_the_viewer_closes_the_length_selector`, las lecturas del visor sin replay y la tira de cada modo.
**Pruebas que cambian:** las de la barra, las lecturas y la tira que usan el modelo con `AppMode::Viewer` y miran botones de grabar pasan a `AppMode::Creator`, sin tocar las comprobaciones.

### A-6 ✅ Documentos

`ARCHITECTURE.md`: «Los tres modos» pasa a cuatro, con R1-R3 resumidas y `follow_mode.rs` en «Dónde va cada cosa». `README.md`: qué hace cada modo y dónde se graba. Nota en `MODES_PLAN.md`: el visor y el Creador los rige este plan.

**PAUSA A.** El autor juega en los dos modos. Que mire:
- el Creador se siente igual que el visor;
- pantalla completa y siempre encima en los dos, trabajando en otra ventana;
- la imagen y el sonido no se cortan al cambiar de modo;
- las cuatro pestañas y las dos barras, en claro y oscuro.

## Bloque B — La toma por separado: juego y audios

**Qué queda al terminar:** Grabar en el Creador escribe una carpeta con `juego.mp4` (sin audio), `audio-juego.wav`, `audio-mic.wav` y `toma.json`. Guardar clip sigue siendo el MP4 de siempre hasta el bloque D. El Estudio no cambia.

**Cómo:** el hilo del grabador ya comprime cada frame y guarda el audio en dos `PcmRing` con el mismo reloj. La toma es otra forma de escribir eso; no hay un segundo codificador.

### B-0 ✅ El aviso de «guardada» no se pierde, y sitio para lo nuevo

Primero, un commit solo con los documentos ya cambiados (`CREATOR_PLAN.md`, `ROADMAP.md` y `FEXARIUM_PLAN.md`). Después, la tarea.

**Archivos:** `recorder/session.rs`; `replay_service/mod.rs` y nuevo `replay_service/recording.rs`; `replay_service/tests.rs`; `core/follow_mode_tests.rs`; `luminifex-ui/src/strip.rs` (solo la prueba).

- **La causa:** en un tick, `poll_replay` recoge los resultados y *después* `follow_mode` mira si la salida está libre. Si el hilo termina justo entre los dos, `follow_mode` ve `Idle`, apaga el búfer y el resultado se va con él. Hacen falta los dos arreglos:
  1. `rec_end` pone el resultado en `rec_result` **antes** de cambiar `rec_state`. Un comentario dice por qué.
  2. `ReplayService::stop_buffer` recoge los resultados pendientes antes de soltar el grabador. Saca ese trozo de `poll` a `fn collect_outcomes(&mut self)` y llámala desde los dos sitios. Los eventos salen en el siguiente `take_events`, aunque el búfer ya esté apagado.
- Mueve a `replay_service/recording.rs` la sección «recording» del servicio y `collect_outcomes`, sin cambiar comportamiento.

**Pruebas nuevas:** `stopping_the_buffer_still_reports_the_recording_that_just_ended` (servicio: `outcomes` con uno y `stop_buffer` sin `poll`; sale `RecordingSaved` y `show_saved` recibe el archivo). `the_creators_strip_also_drops_what_does_not_fit` (`strip.rs`, como la del Estudio, en `AppMode::Creator`).

### B-1 ✅ Las reglas de la toma (`domain`)

**Archivos:** nuevo `luminifex-domain/src/take.rs`; `lib.rs`.

- `enum RecordTarget { Movie(PathBuf), Take(PathBuf) }`: el archivo, o la carpeta de la toma. `fn video_path(&self) -> PathBuf`: el archivo, o `carpeta/juego.mp4`. `fn is_take(&self) -> bool`.
- `enum RecordKind { Movie, Take }` (`Copy`), lo que se pide antes de tener ruta.
- Constantes: `GAME_VIDEO = "juego.mp4"`, `GAME_AUDIO = "audio-juego.wav"`, `MIC_AUDIO = "audio-mic.wav"`, `MANIFEST = "toma.json"`, `FORMAT = "luminifex-take"`, `VERSION = 1`. Las partes de más de un vídeo usan `recording::part_path` (`juego (part 2).mp4`).
- `TakeManifest` y `TakeTrack`, con `serde`, que escriben exactamente esto (claves en inglés, tiempos en ms desde el inicio de la toma):

```json
{
  "format": "luminifex-take",
  "version": 1,
  "app_version": "0.1.0",
  "started": "2026-12-05T14:30:12",
  "closed": true,
  "duration_ms": 61500,
  "tracks": [
    { "kind": "game_video", "file": "juego.mp4", "start_ms": 0, "duration_ms": 61500, "offset_ms": 0, "width": 1920, "height": 1080, "fps": 60, "bitrate_mbps": 40 },
    { "kind": "game_audio", "file": "audio-juego.wav", "start_ms": 0, "duration_ms": 61500, "offset_ms": 0, "sample_rate": 48000, "channels": 2 },
    { "kind": "mic_audio", "file": "audio-mic.wav", "start_ms": 0, "duration_ms": 61500, "offset_ms": 0, "sample_rate": 48000, "channels": 2 }
  ]
}
```

  - `started` es la hora local. `closed` es `false` mientras se graba: si queda así, la app se cerró a mitad. `offset_ms` es el ajuste que el editor debe aplicar; en el bloque B siempre 0 (C-4 lo usa). Los campos que no son de una pista no se escriben (`skip_serializing_if`). `TakeManifest::to_json` y `from_json`.
- `fn minutes_left(free_bytes: u64, video_mbps: u32) -> u64`: `(libre − DISK_STOP_BYTES)`, sin bajar de 0, entre los bytes por minuto del vídeo más dos WAV (48000 × 4 bytes/s cada uno).

**Pruebas nuevas:** `a_take_names_its_files_inside_its_folder`, `the_manifest_is_written_as_the_contract_says` (compara con el JSON de arriba, en un `include_str!` de `crates/luminifex-domain/tests/data/toma.json`), `a_manifest_is_read_back_the_same`, `fields_that_are_unknown_are_ignored_on_reading`, `the_time_left_counts_video_and_both_sounds_and_never_goes_below_zero`.

### B-2 ✅ El búfer puede leer la fuente limpia (R11)

**Archivos:** `luminifex-domain/src/frame.rs`; nuevo `luminifex-domain/src/frame_feed.rs`; `ports.rs`; `recorder/mod.rs`; `replay_machine.rs`; `testing/replay.rs`; `replay_service/mod.rs`; `core/{mod,replay,follow_mode}.rs`.

- `FrameSlot` gana `clean_tap` y `set_clean_tap`. `publish` le ofrece el frame **lo primero, antes de mirar `forward`**, con `arrived` ya puesto. Las escenas y el reenvío no cambian.
- `frame_feed.rs`: `enum FrameFeed { Output(Arc<FrameSlot>), Clean(Arc<FrameSlot>) }`, con `attach(&self, Arc<FrameTap>)` y `detach(&self)`, que usan `set_tap` o `set_clean_tap`.
- `ReplayRecorder::start_on(feed, settings)` hace lo que hoy `start`; `start(slot, settings)` queda como `start_on(FrameFeed::Output(slot), settings)`, para no tocar ejemplos ni pruebas. `set_feed(&self, feed)` suelta el tap del anterior y lo engancha al nuevo. `Drop` suelta el actual.
- Puertos: `ReplayMachine::start_buffer(feed, settings)` y `ReplayBuffer::set_feed(feed)`. El doble guarda en `World` `feeds: Vec<bool>` (`true` = limpia), al empezar y en cada cambio.
- `ViewState` gana `clean_feed: bool` (empieza en `false`). En `follow_mode`, entre la escena y `sync_replay`: `fn sync_feed_to_mode` no hace nada con la salida en uso; si `clean_feed` es distinto de `base_mode() == Creator`, lo cambia, llama a `replay.set_feed` y a `route_audio`. Al encender el búfer se usa la alimentación de `clean_feed`.
- **Cuidado:** al arrancar en el Creador (`--record`, `--mic`), `start_replay_services` corre antes que `follow_mode`. Deja `clean_feed` bien puesto desde `startup.rs`, según el modo inicial.

**Pruebas nuevas:** en `frame_feed.rs`, `a_clean_tap_sees_the_source_even_when_the_slot_forwards`, `a_clean_tap_does_not_see_what_the_compositor_draws`, `a_detached_feed_gets_nothing`. En `follow_mode_tests.rs`, `the_creator_records_the_clean_source_and_the_studio_the_output` (sin reiniciar el búfer: `buffers_started == 1`), `the_feed_does_not_change_while_live_or_recording`.
**Pruebas que cambian:** las llamadas a `start_buffer` de `replay_service/tests.rs` pasan `FrameFeed::Output(...)`. Nada más.

### B-3 ✅ Los WAV de la toma (sin GPU)

**Archivos:** nuevos `luminifex-platform/src/wav.rs` y `luminifex-platform/src/take_audio.rs`; `lib.rs`.

- `WavWriter` (solo `std::fs`): PCM de 16 bits, 48 kHz, estéreo, cabecera de 44 bytes. `create(path)`, `write(&[i16])`, `frames() -> u64`, `sync()` (reescribe los tamaños de la cabecera y vuelve al final), `finish(total_frames)` (rellena con silencio o recorta con `set_len`, reescribe la cabecera y cierra). Entre `BufWriter` y `seek`, vacía el búfer antes.
- `WAV_MAX_BYTES = 4_000_000_000` de datos (unas 5,8 horas): `is_full()`.
- `TakeAudio`: dos pistas (juego y micrófono), cada una con su `WavWriter`, **su propio cursor** y si se ha oído algo. `begin(folder, origin)`, `pump(&game, &mic)`, `sync()`, `finish(end, &game, &mic) -> Result<TakeAudioEnd, String>`, que dice qué pistas quedan y cuánto duran.
- `pump` escribe cada pista **hasta donde llegó su propio audio** (`PcmRing::end_ts`), en bloques de 1024 frames con `extract`. No mira el vídeo ni la otra pista: así el audio sigue si se cae la imagen (D10), y la pista más lenta no se llena de silencio por adelantado. El hueco de un micrófono apagado se rellena solo: `extract` da silencio donde no hay datos. El cursor se calcula desde el número de frames escritos y `origin`, sin sumar ticks redondeados.
- `finish` lleva las dos pistas a la misma duración, `end − origin`. Una pista que nunca sonó se borra y no sale en el resultado.

**Pruebas nuevas** (en una carpeta temporal propia, que se borra): `a_wav_has_a_valid_header_after_every_sync`, `finishing_pads_or_cuts_to_the_length_asked`, `both_tracks_end_at_the_same_frame`, `a_microphone_turned_on_halfway_keeps_its_place` (silencio hasta su instante, ±1 frame), `the_sound_goes_on_while_there_is_no_video`, `a_track_that_never_sounded_leaves_no_file`, `an_hour_of_blocks_does_not_drift` (sin escribir una hora: prueba la cuenta de ticks a frames con números).

### B-4 ✅ El grabador escribe la toma

**Archivos:** nuevo `recorder/take.rs`; `recorder/{mod,session,runner,shared}.rs`; `clips.rs`; `ports.rs`; `replay_machine.rs`; `testing/replay.rs`; `replay_service/recording.rs`.

- `recorder/take.rs`: `ActiveTake { folder, origin, audio: TakeAudio, manifest: TakeManifest, last_sync }`. Guarda las partes de vídeo con su `start_ms`, tamaño, fps y bitrate.
- `RecCommand::Start(RecordTarget)`. `RecCtx` gana `target: Option<RecordTarget>` y `take: Option<ActiveTake>`; `base` es `target.video_path()`.
- Al llegar el primer keyframe de una toma: `ActiveRecording::begin` con **0 pistas de audio** (ya lo admite) y, si `take` es `None`, se crea con `origin` = el timestamp de ese frame. Si la toma ya existía (parte 2), solo se añade la parte.
- En `rec_pump`, **antes** de mirar `rec.active`: si hay toma, `audio.pump`; cada 5 s, `audio.sync()` y `toma.json` (escrito en `toma.json.tmp` y renombrado). Si un WAV está lleno, la toma termina con `EndReason::Stopped` y se anota en el registro.
- **Cerrar:** `rec_end` y `rec_finish` reciben `&mut RecCtx` (o lo que haga falta de él) y, cuando `continues` es `false`, cierran la toma **antes** de poner el resultado: `audio.finish` y `toma.json` con `closed: true`. Vale para todos los finales: parar, disco lleno, sin señal, fallo y cerrar la app. Si cerrar falla, el resultado es `Err` y los archivos se quedan.
- **Fin de la toma:** si el último frame de vídeo tiene menos de 1 s, el fin es el del vídeo; si no, el del audio más largo. En ese caso `duration_ms` de la toma es el del audio y el vídeo dura menos: lo dice su pista.
- El disco se vigila también cuando la imagen está parada (hoy va detrás de `rec.active`, que sigue vivo en ese caso: compruébalo).
- `SavedClip.path` de una toma es `juego.mp4`, para que «Abrir carpeta» lo señale.
- `ReplayRecorder::start_recording(path)` se queda como está por fuera; nuevo `start_take(folder)`. Comparten el código. Puerto: `ReplayBuffer::start_recording(RecordTarget)`. `ReplayMachine::new_take_folder(&Path) -> PathBuf`, con `clips::take_folder_name`: `2026-12-05 14-30-12 Toma`, única con `unique_path`.
- El doble: `World.started` guarda `target.video_path()` y el nuevo `World.targets`, el `RecordTarget`.

**Pruebas nuevas:** en `clips.rs`, el nombre de la carpeta. En `recorder/take.rs`, sin GPU: `the_manifest_says_it_is_open_until_the_take_ends` y la regla del fin. 🖥 en un archivo nuevo, `recorder/take_tests.rs`: `a_take_has_its_video_both_sounds_and_its_manifest` (duraciones iguales a ±1 frame de vídeo), `a_take_whose_signal_drops_keeps_the_sound_and_the_time`, `a_take_that_changes_resolution_has_two_videos_and_one_sound` (`start_ms` de la segunda parte), `a_take_is_closed_when_the_recorder_is_dropped`.
**Pruebas que cambian:** ninguna de `recorder/tests.rs`. Si una necesita cambiar, es un bloqueo.

### B-5 ✅ Grabar en el Creador hace una toma (R8, R12, D9)

**Archivos:** `replay_service/{mod,recording}.rs`; `core/{replay,stream}.rs`; `events.rs`, `i18n.rs`, `shell/present.rs`.

- El servicio recuerda qué se pidió: `record_when_ready` pasa a acompañarse de `record_kind: RecordKind`. `toggle_record(kind)` y `wait_for_buffer(kind)` lo fijan **solo al empezar**; parar no lo cambia. `begin_recording` usa `new_take_folder` o `new_recording_path` según él. `fn take_active(&self) -> bool`: hay grabación activa o esperando y es `Take`.
- `Core::toggle_record`: `Take` si `base_mode()` es el Creador; si no, `Movie`. R7 y R8 siguen igual.
- Al empezar una toma con `clean_feed` en `false` (solo pasa si se entró en el Creador mientras se guardaba un clip), se pone la alimentación limpia en ese momento, aunque la salida esté en uso. Comparte el código con `sync_feed_to_mode`.
- Al empezar una toma con el micrófono cerrado: evento `TakeWithoutMic`. Empieza igual (D9).
- `toggle_stream`: si no se emite y `take_active()`, evento `FinishTakeFirst` y vuelve (R12).
- Textos: `TakeWithoutMic` «Recording without your voice: the microphone is off» / «Grabando sin tu voz: el micrófono está apagado»; `FinishTakeFirst` «Finish the take before going live» / «Termina la toma antes de emitir».
- `--record` en el Creador hace una toma.

**Pruebas nuevas:** `recording_in_the_creator_makes_a_take_and_in_the_studio_a_movie`, `a_take_asked_for_stays_a_take_when_the_mode_changes_before_it_starts`, `a_take_goes_on_in_the_studio_and_stops_from_there`, `a_take_without_microphone_starts_and_says_so`, `going_live_waits_for_the_take_to_end`, `a_take_started_while_a_clip_is_saved_reads_the_clean_source`.
**Pruebas que cambian:** las llamadas a `toggle_record()` y `wait_for_buffer()` del servicio ganan `RecordKind::Movie`. Si una prueba empieza a emitir con una grabación hecha en el Creador, empieza la grabación en el Estudio, sin tocar comprobaciones; apúntala en «Estado».

### B-6 ✅ El sonido del PC no entra en el Creador (D11)

**Archivos:** `sources_service/{mod,audio}.rs`; `core/{sources,replay}.rs`; `events.rs`, `i18n.rs`, `shell/present.rs`.

- `SourcesService` gana `pc_sound: bool` (empieza en `true`). En `route_audio`, con `AudioRoute::System` y `pc_sound` en `false`, no se abre ningún loopback. `Core::route_audio` lo pone a `!view.clean_feed` antes de llamar. Así sigue a R11: no cambia con la salida en uso, y elegir un monitor a mitad de una toma tampoco mete el sonido del PC.
- La capturadora y la ventana no cambian.
- Al empezar una toma con un monitor: evento `TakeWithoutGameSound`. Texto: «No game sound from a whole monitor: capture the game's window instead» / «Un monitor entero va sin sonido del juego: captura la ventana del juego».

**Pruebas nuevas:** `the_creator_never_listens_to_the_whole_pc` (monitor antes de entrar, elegido dentro, y elegido a media toma), `a_window_keeps_its_own_sound_in_the_creator`, `leaving_the_creator_brings_the_sound_of_the_pc_back`, `a_stream_of_a_monitor_keeps_its_sound_when_the_creator_is_entered`, `a_take_of_a_monitor_says_it_has_no_game_sound`.
**Pruebas que cambian:** `capturing_a_monitor_listens_to_the_sound_of_the_pc` pasa de `Creator` a `Studio`, sin tocar comprobaciones.

### B-7 ✅ Los medidores y el espacio, sobre la barra del Creador

**Archivos:** `luminifex-domain/src/{pcm,take,view}.rs`; `replay_service/mic.rs` y nuevo `replay_service/take.rs`; nuevo `core/take_view.rs`; `core/actions.rs` (una línea en `model()`); nuevo `luminifex-ui/src/controls/take_strip.rs`; `controls.rs`, `controls/{pill,interaction,tooltip}.rs`; `test_model.rs` y el modelo de prueba de `view.rs`; `i18n.rs`.

- `AudioTap::take_peak(&self) -> f32`: el pico (0-1) de lo ofrecido desde la última llamada, y lo pone a 0. `offer` lo apunta aunque la cola esté llena. Sin bloqueos nuevos: un `AtomicU32` con los bits del `f32`.
- El servicio suaviza el pico del juego con `smooth_level`, como el del micrófono, en `poll`. Mira el espacio libre de la carpeta cada 2 s y solo con el búfer encendido.
- `TakeView { game_level: f32, game_sound: bool, minutes_left: Option<u64> }` en `take.rs`, con `Default`. `Model` gana `take: TakeView`. `game_sound` es `false` con un monitor y la alimentación limpia. `minutes_left` usa `minutes_left(libre, replay_bitrate_mbps)`.
- `take_strip.rs`: una franja de 30 px de alto, centrada, 8 px por encima de la barra, con el panel de la barra (`surface`, `border`). Solo en el Creador y con `m.replay.is_on()`. Se dibuja dentro de `draw_pill`, así que aparece y se esconde con ella. Con el selector de duración abierto no se dibuja.
  - De izquierda a derecha: «Juego» y su medidor, «Micrófono» y su medidor, y «Quedan 3 h 20 min».
  - Medidor: 72 × 6 px, fondo `track`, relleno `brand`; desde 0,9, `warn`.
  - Sin sonido del juego: «Sin sonido del juego» en `warn` en lugar del medidor. Micrófono apagado: «Micrófono apagado», en `warn` si se está grabando y en `text_dim` si no.
  - Si no cabe en `screen_w − 16`, se quita el tiempo restante. El ancho no cambia con los números: se mide con el texto más largo (`999 h 59 min`).
  - `Hit::TakeStrip` la registra para que el puntero no atraviese; no es un botón (`is_widget` la excluye, `activate` no hace nada, sin tooltip).
- El tiempo grabado ya lo enseña `rec`: no se repite.

**Pruebas nuevas:** `a_peak_is_read_once_and_then_forgotten`, `the_game_meter_follows_the_sound_and_falls` (arnés, con `World.game_tap`), `the_strip_shows_in_the_creator_and_not_in_the_viewer`, `the_strip_hides_with_the_bar`, `the_strip_fits_the_smallest_window_in_both_languages`, `the_strip_does_not_change_its_width_with_the_numbers`, `the_open_length_selector_takes_the_place_of_the_strip`, `the_strip_is_not_a_button`.

### B-8 ✅ Documentos

`ARCHITECTURE.md`: la toma en «Cómo se reparte el trabajo» y los archivos nuevos en «Dónde va cada cosa». `README.md`: qué deja una toma y que el sonido del PC nunca entra. `FEXARIUM_PLAN.md`: una línea en Motifex que apunta a `take.rs` y a B-1 como contrato.

**PAUSA B.** Resume y pide al autor permiso para las pruebas 🖥 pendientes. Después, que el autor:
- grabe una toma de unos 3 minutos con la capturadora y el micrófono, y la abra en un editor: los tres archivos alineados al inicio, la voz y el juego a tiempo también al final;
- encienda el micrófono a mitad de otra toma;
- apague la consola unos segundos a media toma y siga;
- mire los medidores y la franja, en claro y oscuro;
- compruebe que jugar grabando se siente igual que en el visor.

## Bloque C — La cámara

**Qué queda al terminar:** en el Creador se elige una cámara, se ve pequeña junto a la barra, con las guías 9:16, y cada toma lleva además `camara.mp4`. El juego se sigue viendo y grabando igual.

**Cómo:** la cámara tiene su propio `FrameSlot`, que no toca el de entrada ni el de salida. La graba un segundo hilo con su codificador, **solo durante una toma**, con el `epoch` del grabador. Guardar clip no la lleva (bloque D).

### C-0 ✅ El MP4 dura lo que duró (fallo de las tomas a 120 fps)

Primero, un commit solo con este plan. Después, la tarea.

**Archivos:** `encode/remuxer.rs`; `recorder/tests.rs`.

- **La causa** está en «Estado». `Mp4Remuxer::write` ya retiene cada imagen hasta que llega la siguiente: su duración tiene que ser **siempre** el tiempo hasta ella.
- `stretched_duration(duration, gap)` pasa a `duration_until_next(duration, gap)`: `gap` si es mayor que 0; si no, `duration`. La última imagen del archivo conserva la suya. Actualiza los comentarios.

**Pruebas nuevas 🖥** (`recorder/tests.rs`): `a_recording_lasts_what_it_lasted_whatever_the_rate`. Para una fuente de 640×360 a 120 fps y otra a 50, con `ReplaySettings { fps: 60, .. }`: graba unos 8 s y compara `video_samples` con `SavedClip.seconds`, con 40 ms de margen. Pide permiso al autor para correrla **en esta tarea**, sin el arreglo (tiene que fallar a 120) y con él. Sin permiso, anótala `pendiente 🖥` y sigue. La causa sale de leer los archivos, no de probar el arreglo: si con él sigue fallando, es un bloqueo; anota los números y para.
**Pruebas que cambian:** `a_frame_before_a_long_gap_is_stretched_over_it` pasa a `a_frame_lasts_until_the_next_one`: igual al hueco a tiempo, con una variación pequeña, a 120 fps (hueco de 83 333) y en un corte de 3 s; con hueco 0, la suya.

### C-1 ✅ Las reglas de la cámara (`domain`)

**Archivos:** nuevo `luminifex-domain/src/camera.rs`; `lib.rs`; `settings.rs` y nuevo `settings/store.rs`; `sources.rs`; `take.rs`; `tests/data/toma.json`; `platform/src/capture.rs`.

- `camera.rs`:
  - `CAMERA_MBPS: u32 = 20`, `MAX_DELAY_MS: i32 = 500`, `DELAY_STEP_MS: i32 = 10`. `fn step_delay(ms, steps) -> i32`, dentro de ±500.
  - `enum CameraState { None, Absent, Busy, Starting, Live, NoSignal }` (`Default` = `None`): sin elegir, no conectada, en uso por otra fuente, abriéndose, con imagen, abierta pero perdida.
  - `CameraView { state, device: Option<usize>, show: bool, delay_ms: i32 }`, con `Default`; `device` es su posición en `video_devices`. `fn chosen(&self) -> bool`: `state != None`.
  - `#[derive(Clone)] CameraFeed { slot: Arc<FrameSlot>, fps: u32, bitrate_mbps: u32 }`.
  - `fn vertical_guide(w: f32, h: f32) -> (f32, f32)`: `x` y ancho del recuadro 9:16 centrado, con todo el alto. Si la imagen es más estrecha que 9:16, la imagen entera.
- Primero, sitio: `SettingsStore`, `MemoryStore` y su `impl` pasan de `settings.rs` a `settings/store.rs`, sin cambios, con `pub use store::{MemoryStore, SettingsStore};` para que nadie cambie sus `use`. Los tests se quedan.
- `AppSettings` gana `camera_device: Option<String>` (enlace simbólico, se omite si es `None`), `camera_view: bool` (`true`) y `camera_delay_ms: i32` (0). `sanitized` acota el último.
- `CaptureOptions` gana `nv12: bool` (`false`). En `capture.rs`, con `nv12` la salida que se pide es siempre NV12, aunque el modo sea YUY2: el lector ya convierte y el codificador solo acepta NV12.
- `take.rs`: `TrackKind::CameraVideo` (`camera_video`) y `CAMERA_VIDEO = "camara.mp4"`. `VERSION` sigue en 1: aún no hay ningún lector. `minutes_left` no cambia: quien llama suma los Mbps.
- **`offset_ms`**, en el comentario del campo: el editor coloca cada archivo en `start_ms + offset_ms`; negativo lo adelanta. `TakeTrack` de la cámara lleva **menos** el retraso elegido: si la cámara llega 120 ms tarde, `-120`.

`toma.json` de ejemplo gana, tras `game_video`:

```json
{ "kind": "camera_video", "file": "camara.mp4", "start_ms": 0, "duration_ms": 61500, "offset_ms": -120, "width": 1920, "height": 1080, "fps": 50, "bitrate_mbps": 20 },
```

**Pruebas nuevas:** `the_delay_moves_by_steps_and_stays_in_range`, `the_vertical_guide_is_centred_and_never_wider_than_the_picture`, `the_camera_settings_are_kept_and_put_in_range`, `a_camera_is_always_delivered_as_nv12` (`capture.rs`, pura).
**Pruebas que cambian:** `the_manifest_is_written_as_the_contract_says` compara con el ejemplo nuevo. Los `CaptureOptions { .. }` con todos los campos ganan `..Default::default()`.

### C-2 ✅ La cámara se abre y se cierra sola (R13, D13)

**Archivos:** nuevos `app/src/camera_service.rs`, `core/camera.rs` y `core/camera_tests.rs`; `core/{mod,startup,follow_mode,sources,overlays,api,actions}.rs`; `scenes_service/mod.rs`; `view.rs`; `test_model.rs`.

- `CameraService` tiene su `slot: Arc<FrameSlot>` (el mismo siempre) y `running: Option<{ capture, link, reconnect }>`. Métodos: `slot()`, `open(machine, link)` con `CaptureOptions { nv12: true, ..Default::default() }`, `close()` (suelta la captura y después vacía el slot con `take_latest`), `holds(link)`, `status()`, `maintain(now, machine)` (reabre con `Reconnect`, como `SourcesService::maintain`) y `fps()` (la del modo nativo; 30 si no se sabe).
- `core/camera.rs`:
  - `fn camera_wanted(&self) -> Option<String>`: el enlace, si se cumple R13. No, con `ui_preview` o `test_pattern`. «Ventana a la vista» es `!view.window_hidden`. «Otra fuente la tiene» es: la fuente principal es esa capturadora y no está `idle`, o `scenes.uses_capture(link)`.
  - `release_camera()`: cierra si lo abierto no es lo que se quiere. `open_camera()`: abre si hace falta.
  - `camera_view()`: el estado sale de las mismas condiciones y de `CaptureStatus`.
  - `select_camera(Option<usize>)`: con `take_active()`, evento `StopRecordingFirst` y nada más. Si no, guarda el enlace, cierra, abre y `settings_changed`.
- `ScenesService::uses_capture(&self, link) -> bool`: mira `overlays` y los `leaving` de la transición.
- `follow_mode`: **lo primero** `release_camera` (la escena puede necesitarla) y **lo último** `open_camera`. `tick_at`: `maintain_camera(now)` tras `maintain_overlays`.
- `select_video`: si la cámara tiene el dispositivo que se va a abrir, la cierra antes de `open_card`. `start_overlay_source`: si la cámara lo tiene, devuelve `None`, como con la fuente principal.
- `Action::SelectCamera(Option<usize>)`, `ToggleCameraView` y `CameraDelay(i32)` (pasos). En `actions.rs`, **un solo brazo** que las pasa a `fn apply_camera(action)` en `core/camera.rs`. `Model` gana `camera: CameraView`. `Core::camera_slot()` en `api.rs`.
- El micrófono automático ya descarta el audio de las capturadoras (`pick_microphone`): no se toca.

**Pruebas nuevas** (`core/camera_tests.rs`): `the_chosen_camera_opens_in_the_creator_and_closes_outside`, `without_a_chosen_camera_nothing_opens`, `the_main_source_is_never_opened_again_as_the_camera`, `choosing_the_cameras_card_as_the_main_source_takes_it_from_the_camera`, `a_scene_that_runs_keeps_its_card_and_the_camera_says_it_is_busy`, `leaving_the_creator_frees_the_card_before_the_scene_needs_it`, `a_camera_that_drops_out_is_opened_again`, `a_camera_plugged_in_later_opens`, `the_camera_stays_open_while_a_take_goes_on_in_the_studio`, `the_camera_cannot_be_changed_during_a_take`, `hiding_the_window_closes_the_camera_unless_a_take_goes_on`, `the_sound_of_the_camera_is_never_opened`.

### C-3 ✅ Elegir la cámara

**Archivos:** `luminifex-ui/src/source_picker.rs`; `i18n.rs`.

- En el Creador, la lista de fuentes tiene **al principio** el grupo «Cámara»: «Sin cámara» y las capturadoras, menos la que es la fuente principal (`CurrentSource::Capture` y `video_selected`). `Pick::Camera(Option<usize>)` → `Action::SelectCamera`. En el visor el grupo no está.
- Los índices son los de `video_devices`, no los de la lista filtrada. Los títulos de los grupos que ya hay no cambian.
- Textos: `SourceCamera` «Camera» / «Cámara»; `SourceNoCamera` «No camera» / «Sin cámara».

**Pruebas nuevas:** `only_the_creator_offers_a_camera`, `the_main_card_is_not_offered_as_the_camera`, `picking_a_camera_asks_for_the_card_at_its_own_place_in_the_list`.

### C-4 ✅ La toma graba la cámara (D14, D15)

**Archivos:** nuevos `recorder/take_camera.rs` y `recorder/take_camera_tests.rs`; `recorder/{mod,session,take,shared}.rs`; `ports.rs`; `replay_machine.rs`; `testing/replay.rs`; `replay_service/{recording,take}.rs`; `core/{replay,take_view}.rs`; `events.rs`, `i18n.rs`, `shell/present.rs`.

- Puerto `ReplayBuffer`: `set_camera(Option<CameraFeed>)`, para la **próxima** toma; `set_camera_delay_ms(i32)`, que vale también a mitad; y `camera_failed() -> bool`. El doble guarda `cameras: Vec<Option<u32>>` (los fps de cada `set_camera`), `camera_delay` y `camera_failed`.
- `TakeCamera` es un `Worker` propio (`take-camera`) con su `MfSession` y su `FrameTap` de `TAP_CAPACITY`, puesto con `slot.set_tap` y quitado al terminar. Nace al atender `RecCommand::Start(Take)` si hay `CameraFeed`, y vive en `RecCtx.camera`. Recibe `epoch` por copia: **no** crea otro.
- **El inicio común.** El codificador se crea con la primera imagen. Mientras la toma no tiene `origin`, el hilo se queda solo con la imagen más nueva. `ActiveTake::begin` publica `origin` (un `AtomicI64` con `i64::MIN` de «aún no»). Entonces, si la imagen guardada tiene 200 ms o menos, se codifica **con `origin` como marca de tiempo**: `camara.mp4` empieza en 0. Si no hay imagen, empieza con la primera que llegue y `start_ms` lo dice. Nunca se codifica una marca menor o igual que la anterior.
- El archivo se escribe con `ActiveRecording` y 0 pistas de audio, desde la primera imagen clave. Si cambia la resolución, se cierra y sigue en `part_path`, con codificador nuevo. Si se cae la señal no se cierra nada: C-0 alarga la última imagen hasta que vuelve.
- Publica sus `TakeTrack` en un `Mutex<Vec<TakeTrack>>`. `compose` los añade tras los vídeos del juego, con `offset_ms = -retraso`. `duration_ms` de la toma no cambia de regla: la cámara no la alarga.
- **Cerrar:** en `rec_end` sin `continues`, la cámara termina **antes** de `close_take` y **sin** tener cogidos los cerrojos del audio. `TakeCamera::finish()` levanta la parada y espera como mucho 2 s; si no acaba, lo anota en el registro y usa las pistas publicadas. Cancelar antes del `origin` no deja `camara.mp4`.
- Un fallo de la cámara (codificador o disco) **no para la toma**: conserva lo escrito, lo anota en el registro y pone `camera_failed`.
- App: justo antes de `start_recording` de una toma, `set_camera` con el slot, `fps()` y `CAMERA_MBPS` si hay una cámara elegida **en cualquier estado** (si vuelve, se graba), o `None`. `Core` se lo da al servicio en `start_take`, y `begin_recording` lo usa.
- Al empezar con cámara elegida y estado distinto de `Live`: evento `TakeWithoutCamera`. `poll` emite `TakeCameraFailed` una vez por toma. `minutes_left` recibe los Mbps del juego más `CAMERA_MBPS` si hay cámara elegida.
- Textos: `TakeWithoutCamera` «The camera gives no picture yet: recording without it» / «La cámara no da imagen: se graba sin ella»; `TakeCameraFailed` «The camera could not be recorded: the rest of the take goes on» / «No se pudo grabar la cámara: el resto de la toma sigue».

**Pruebas nuevas:** en `take.rs`, `the_camera_goes_after_the_games_videos_with_its_delay_turned_around`. En `core/camera_tests.rs`, `a_take_carries_the_chosen_camera`, `a_take_without_a_camera_asks_for_none`, `a_camera_without_picture_is_said_and_the_take_starts`, `a_camera_that_fails_is_said_once_and_the_take_goes_on`, `the_time_left_counts_the_camera`. 🖥 en `take_camera_tests.rs`, con dos `TestSource`: `the_camera_starts_with_the_game_and_lasts_the_same` (`start_ms` 0, ±40 ms de duración, leída del archivo con `video_samples`), `a_camera_that_appears_later_says_when`, `a_camera_that_drops_and_returns_keeps_the_time`, `a_take_cancelled_before_it_starts_leaves_no_camera`, `closing_the_recorder_closes_the_camera_too`.
**Pruebas que cambian:** ninguna. Si una de `recorder/tests.rs` o `take_tests.rs` lo necesita, es un bloqueo.

### C-5 La vista de la cámara, las guías y el retraso (D16)

#### C-5a ✅ El dibujo

**Archivos:** `presenter.rs` (dominio y plataforma); `render/{mod,draw}.rs`, nuevo `render/inset.rs`; nuevos `shell/camera_view.rs` y `shell/screenshot.rs`; `shell/{window,mod}.rs`.

- Primero, `save_screenshot` pasa de `window.rs` a `shell/screenshot.rs`, sin cambios: hace sitio.
- `Presenter` gana `upload_inset(&Frame)` y `set_inset(Option<Rect>)` (píxeles físicos). `Renderer` guarda unas segundas `VideoTextures`. `draw` la pinta después del vídeo y **antes** de la interfaz, con `letterbox_in`, `ps_nv12` y muestreo lineal, sea cual sea el preset. Saca el dibujo de un vídeo a una función para no repetirlo (en `inset.rs` si `draw.rs` crece).
- `camera_view.rs`: `fn inset_rect(view: Rect, origin: (f32, f32), scale: f32) -> Rect` (pura) y `fn show(...)`, que toma la última imagen del slot de la cámara, la sube, la recicla y pone el rectángulo. Con `None`, quita la vista y **no** sube nada.
- En `window.rs`, una llamada a `show` **después** de dibujar la interfaz y antes de `present`, con `controls.camera_picture()` (C-5b; hasta entonces `None`) y `origin = (rail_l + vl.x, top_l + vl.y)`. En Ajustes y fuera del Creador, `None`.
- La cámara no pide redibujar: se actualiza con los fotogramas del juego y mientras la barra está en pantalla. La foto (`C`), la emisión y las grabaciones leen los slots del juego: la vista no puede entrar en ellas.

**Pruebas nuevas:** `the_view_is_placed_in_window_pixels` (escalas 1 y 1,5, con y sin marco).

#### C-5b ✅ Los controles

**Archivos:** nuevo `controls/camera.rs`; `controls.rs`, `controls/{pill,interaction,tooltip}.rs`; `i18n.rs`.

- **Botón** en la barra del Creador, tras el micrófono, solo con `m.camera.chosen()`: `Hit::CameraView` → `ToggleCameraView`. Icono `'\u{e1a5}'` (el de `ICON_SOURCES`, ya en la fuente): `text` si la vista está puesta y `text_dim` si no. Si la barra no cabe, se quitan antes las teclas y después este botón.
- **Vista**, si `m.camera.show` y hay cámara elegida, dentro de `draw_pill`: así se esconde con la barra.
  - Ancho `clamp(screen_w × 0,22; 176; 320)`, imagen 16:9 y debajo una fila de 28 px. A 16 px del borde derecho; su borde inferior, 8 px por encima de la franja de medidores (46 px sobre la barra, haya franja o no). Si no queda alto para ella con 8 px arriba, no se dibuja.
  - En `Live`: la interfaz **no rellena** la imagen (va debajo): solo un borde de 1 px (`border`) y dos líneas verticales de 1 px (`brand`, opacidad 0,8) según `vertical_guide`. No se ve en espejo: es lo que se graba.
  - En otro estado: fondo `surface_solid` y el texto centrado. `Absent` «Cámara desconectada» / «Camera not connected»; `Busy` «En uso por otra fuente» / «In use by another source»; `Starting` «Abriendo la cámara…» / «Opening the camera…»; `NoSignal` «Cámara sin señal» / «No camera signal». Si no cabe, se corta con puntos suspensivos.
  - Fila: «Retraso 120 ms» / «Delay 120 ms» (tabular) entre `ICON_MINUS` y `ICON_PLUS`: `Hit::CameraLess` y `Hit::CameraMore` → `CameraDelay(-1)` y `CameraDelay(1)`. `Hit::CameraPanel` es el fondo: tapa el puntero y no es un botón. Cambia el retraso en los ajustes y, si hay búfer, llama a `set_camera_delay_ms`; `start_buffer` también lo pone.
  - `pub fn camera_picture(&self) -> Option<Rect>`: el rectángulo de la imagen del último `frame`, solo en `Live` y con `visibility > 0.5`.
- Tooltips: el botón, «Mostrar u ocultar la cámara» / «Show or hide the camera»; los dos del retraso, «Cuánto llega tarde la cámara respecto al juego» / «How late the camera arrives compared to the game».

**Pruebas nuevas:** `the_camera_shows_in_the_creator_and_hides_with_the_bar`, `the_camera_button_is_there_only_with_a_camera`, `a_bar_with_no_room_drops_the_camera_button_after_the_hotkeys`, `the_view_does_not_touch_the_bar_or_the_strip` (ventana más pequeña y 1920×1080, en los dos idiomas), `only_a_live_camera_leaves_room_for_the_picture`, `the_delay_buttons_ask_for_a_step`, `hiding_the_view_keeps_the_camera_in_the_take` (arnés), `the_delay_chosen_reaches_the_take` (arnés).

### C-6 Documentos y medida

#### C-6a ✅ (Sonnet)

- `ARCHITECTURE.md`: la cámara y sus archivos. `README.md`: elegir la cámara, la vista, el retraso y `camara.mp4`. `FEXARIUM_PLAN.md`: en la línea de Motifex, que cada archivo va en `start_ms + offset_ms`.
- `tools/measure_encoders.ps1` gana `-Only uno|dos|tres` (por defecto, las tres). No lo ejecutes.

**PAUSA C.** Resume, pide permiso para las 🖥 pendientes (`cargo test -p luminifex-platform -j 4 recorder`) y para. El autor:
- conecta la Canon a `pacoxi-budget`, la elige y mira la vista y las guías en claro, oscuro y pantalla completa;
- da una palmada ante la cámara y el micrófono, graba 10 s, mide en un editor cuánto llega tarde la imagen, pone ese retraso y comprueba en otra toma que `toma.json` lo lleva en negativo;
- graba unos 5 minutos: juego, cámara y audios alineados al principio **y al final**. Repite con la fuente a 120 fps (C-0);
- apaga la cámara a media toma, la enciende y mira que sigue a tiempo;
- comprueba que jugar se siente igual que antes.

#### C-6b La medida con el código real (👤 con el autor)

Compila en release. Con «Sin cámara», `tools/measure_encoders.ps1 -Only uno`; después, con la cámara elegida, otra vez. Los números van a «Estado». **Puerta:** la de 0-2b, comparando la segunda con la primera. Si no pasa, decide el planificador. **No frena el bloque D**; se hace en «Con el cable».

## Bloque D — Guardar clip por separado

**Qué queda al terminar:** en el Creador, Guardar clip deja una carpeta `… Clip` con `juego.mp4`, `camara.mp4`, los WAV y `toma.json`: los últimos segundos de todo, desde el mismo instante y sin volver a comprimir.

**Cómo:** el juego y los dos sonidos ya están en memoria (`ReplayRing` y dos `PcmRing`). Falta la cámara: su hilo deja de vivir solo en la toma y pasa a comprimir siempre que el búfer tenga cámara, con **un solo codificador** para el clip y la toma.

**Nada de D-0a a D-6 necesita la M50:** se prueba con dobles y con `TestSource`.

### D-0 El bloqueo de C-0

#### D-0a ✅ Grabar como mucho a los fps del grabador, y preparar el diagnóstico (D19)

Primero, un commit solo con este plan. Después, la tarea.

**Archivos:** `recorder/runner.rs`; `recorder/tests.rs`; nuevo `tools/mp4_times.py`.

- `fn run`, justo después de comprobar que la imagen es NV12: se salta (`tap.recycle` y `continue`) si no toca según `render_plan::video_frame_due(desde la última comprimida, Some(settings.fps))`. El tiempo sale de `frame.arrived`, no del reloj. La primera siempre toca, y también la primera tras un cambio de tamaño. Se apunta como última **solo** la que se comprime.
- La emisión no se toca: tiene su propio camino.
- `saved_and_played` (`tests.rs`): si el archivo difiere en más de 40 ms, **no lo borra** y escribe con `eprintln!` su ruta, `saved.frames`, `saved.seconds` y lo que dio `video_samples` (número y final). Lo exigido no cambia.
- `tools/mp4_times.py <archivo.mp4>`: solo la biblioteca estándar. Lee las cabeceras de las cajas, nunca el vídeo entero, y sirve para un MP4 normal (`stts`) y uno fragmentado (`moof`/`traf`/`tfhd`/`trun`, con la duración por defecto de `tfhd` y, si falta, la de `trex`). De la pista de vídeo escribe: muestras, suma de duraciones en segundos, número de fragmentos, la duración más larga y en qué fragmento está, y la última duración de los cinco primeros y cinco últimos fragmentos. Si una caja no cuadra, lo dice y termina con error. Pruébalo, solo leyendo, con las tomas de `Videos/Luminifex` del 2026-12-02 (`juego.mp4`): la de las 18-24-22 tiene 16 061 muestras, 434 fragmentos y 137,46 s.

**Pruebas nuevas:** una función pura `fn due(last: Option<Instant>, arrived: Instant, fps: u32) -> bool` en `runner.rs`, con `a_120_fps_source_is_recorded_at_60`, `a_60_or_50_fps_source_is_recorded_whole` (con 3 ms de variación) y `the_first_picture_is_always_recorded`.
**Pruebas que cambian:** ninguna exigencia.
**pendiente 🖥:** `a_recording_lasts_what_it_lasted_whatever_the_rate`, diez veces (D-0b).

#### D-0b ✅ El diagnóstico (👤 permiso del autor)

Cuando el autor diga que sí, y no antes. Compila y corre diez veces:

`cargo test -p luminifex-platform -j 4 a_recording_lasts -- --test-threads=1 --nocapture`

- **10 de 10:** el bloqueo se cierra en «Estado» con las cifras: a 60 fps o menos no se ha visto fallar.
- **Alguna falla:** `python tools/mp4_times.py` sobre el archivo que quedó. Escribe en «Estado» lo guardado, lo que lee Windows y lo que dicen las cajas, y cuál de estos es: **(1)** las cajas cuadran con lo guardado (se equivoca el lector de Windows, no el archivo); **(2)** hay menos muestras que `saved.frames` (se pierden al escribir); **(3)** están todas, pero la suma es menor (duraciones mal escritas). Guarda el archivo, **no arregles nada** y sigue con la tarea que toque: el planificador decide con esos datos.

### D-1 ✅ Las reglas del clip (`domain`, R14)

**Archivos:** `replay.rs`; `take.rs`.

- `ReplayRing::clip_since(&self, seconds: f64, not_before: i64) -> Vec<&EncodedFrame>`: lo mismo que `clip`, y si empieza antes de `not_before`, recortado a la primera imagen clave con `timestamp >= not_before`. Vacío si no hay ninguna.
- `ReplayRing::window(&self, from: i64, to: i64) -> Vec<EncodedFrame>`: desde la primera imagen clave con `timestamp >= from` hasta la última con `timestamp < to`. Si esa clave está a `OPENING_GAP` o menos de `from`, se copia **con `timestamp = from`**: el archivo empieza en el mismo instante que el juego y su primera imagen dura un poco más (el remuxer ya la alarga). Si está más lejos, conserva su hora.
- `take.rs`: `pub const OPENING_GAP: i64 = 11_000_000;` (1,1 s, en unidades de 100 ns) y `fn opening(from: i64, first: i64) -> i64`: `from` si `first - from` está entre 0 y `OPENING_GAP`; si no, `first`. La usan `window` y D-4.

**Pruebas nuevas:** `a_clip_never_goes_back_before_the_limit`, `a_clip_with_nothing_after_the_limit_is_empty`, `a_window_opens_where_it_is_asked_if_a_keyframe_is_near`, `a_window_whose_first_keyframe_is_late_says_when`, `a_window_ends_before_its_end`, `old_pictures_are_left_out_of_a_window`.

### D-2 ✅ El grabador guarda un clip por partes: juego y sonidos (R14)

**Archivos:** nuevos `recorder/clip_take.rs` y `recorder/clip_take_tests.rs`; `recorder/{mod,shared,clip,take}.rs`; `clips.rs`; `ports.rs`; `replay_machine.rs`; `testing/replay.rs`.

- `Shared.clean_from: AtomicI64`: desde cuándo el búfer lee la fuente limpia. `start_on` pone 0 si el `FrameFeed` es `Clean` e `i64::MAX` si es `Output`. `set_feed`: de `Output` a `Clean`, `shared.now()`; a `Output`, `i64::MAX`; de `Clean` a `Clean` no cambia. Se escribe **antes** de enganchar el nuevo.
- `ReplayRecorder::save_take(&self, seconds: f64, folder: PathBuf) -> SaveHandle`, en `clip_take.rs`:
  - Copia lo necesario en el hilo que llama y escribe en uno nuevo (`replay-save`), como `save`.
  - Vídeo del juego: `clip_since(seconds, clean_from)`. Vacío: error «nothing has been recorded yet», sin crear la carpeta.
  - `from` es la hora de la primera imagen y `to` el final de la última. Cada sonido, si `end_ts() > from`: `extract(from, to)`. El que no, no tiene archivo ni pista.
  - Escribe `juego.mp4` con `write_clip` y **cero** pistas de audio (no fragmentado), los WAV con `WavWriter` y, **lo último**, `toma.json` con `closed: true`. `seconds`, `frames`, `bytes` (de toda la carpeta) y `path` (`juego.mp4`) van en `SavedClip`.
  - Las pistas se hacen con `video_track`, `sound_track`, `compose` y `write_manifest` de `take.rs`, que pasan a `pub(super)`. `duration_ms` es `to - from`.
  - Si algo falla, borra la carpeta **solo si la creó esta llamada** y devuelve el error.
- `clips.rs`: `clip_folder_name(t)` → `2026-11-05 09-04-03 Clip`; `stamp_ago(ago: Duration) -> String`: la hora local de hace ese tiempo, con `GetLocalTime`, `SystemTimeToFileTime`, la resta y `FileTimeToSystemTime`. `started` de un clip es `stamp_ago(to - from)`.
- Puertos: `ReplayBuffer::save_take(seconds, folder) -> SaveHandle` y `ReplayMachine::new_clip_folder(folder) -> PathBuf`. El doble gana `clip_folders: Vec<(f64, PathBuf)>`, devuelve el mismo `save_result` y da `folder.join("clip")`.

**Pruebas nuevas:** `a_clips_folder_is_named_by_its_time`, `the_time_ago_crosses_midnight` (la resta, en una función pura). En `clip_take_tests.rs`, sin GPU, sobre una función que recibe las imágenes y los sonidos ya copiados: `a_sound_that_was_not_heard_has_no_file`, `a_clip_that_fails_leaves_no_folder_of_its_own`, `a_folder_that_was_there_is_never_removed`. 🖥: `a_clip_by_parts_has_its_video_its_sounds_and_its_manifest` (`closed`, `start_ms` 0, y cada archivo dura ±40 ms lo que dice), `a_clip_by_parts_has_nothing_from_before_the_clean_source` (`Output` 4 s, `set_feed` a `Clean` 3 s, clip de 10 s: dura 3 s como mucho), `a_clip_by_parts_can_be_saved_during_a_take`.

### D-3 ✅ Guardar clip en el Creador hace una carpeta (D18, R14)

**Archivos:** `replay_service/mod.rs`, nuevo `replay_service/clips.rs`; `core/{replay,follow_mode}.rs`; nuevo `core/clip_tests.rs`.

- Primero, sitio: la sección «clips» de `replay_service/mod.rs` (`save_clip`, `saving`, `show_saved` y el final de `poll` que recoge el clip, como `fn collect_clip`) pasa a `clips.rs` sin cambios.
- `save_clip(&mut self, folder: &Path, seconds: f64, kind: RecordKind)`: `Movie`, como hoy; `Take`, `new_clip_folder` y `save_take`. Los avisos `ClipSaving`, `ClipSaved` y `ClipFailed` son los mismos.
- `Core::save_replay` pasa `Take` si `view.clean_feed` y `Movie` si no.
- `set_clean_feed`: primero `view.clean_feed`, **después `route_audio` y al final `set_feed`**. Así, cuando el búfer apunta desde cuándo lee limpio, el sonido del PC ya está cortado.
- El botón, el atajo, la duración y la barra no cambian.

**Pruebas nuevas:** `saving_a_clip_in_the_creator_makes_a_folder_and_in_the_studio_a_movie`, `a_clip_saved_from_settings_follows_the_mode_it_came_from`, `a_clip_saved_in_the_studio_during_a_take_is_by_parts`, `while_live_a_clip_from_the_creator_is_the_movie_of_the_output`, `the_sound_of_the_pc_is_cut_before_the_buffer_turns_clean` (el doble apunta el orden de las llamadas).
**Pruebas que cambian:** las llamadas a `save_clip` de `replay_service/tests.rs` ganan `RecordKind::Movie`. Las que guardan un clip en el Creador y miran `saves` pasan a `clip_folders`.

### D-4 ✅ La cámara se comprime siempre que el búfer la tenga (D17)

**Archivos:** `recorder/{take_camera,mod,shared,session}.rs`, nuevos `recorder/camera_feed.rs` y `recorder/camera_video.rs`; `recorder/take_camera_tests.rs`; `ports.rs` (comentarios).

`take_camera.rs` va justo: `CameraControls` y el hilo pasan a `camera_feed.rs`, `CameraVideo` a `camera_video.rs`, y en `take_camera.rs` queda lo de la toma (`CameraLink`, `TakeCamera`, `camera_track`).

- **El hilo** (`camera-recorder`, un `Worker`) vive en `ReplayRecorder.camera: Mutex<Option<CameraWorker>>`, declarado **después** de `_worker`: al soltar el grabador, la toma se cierra antes de que pare la cámara. `Drop` suelta también el tap de la cámara.
- `set_camera(Some(feed))`: si el hilo vive, no ha fallado y el feed es el mismo (`Arc::ptr_eq` del slot, fps y Mbps), nada. Si no, para el anterior, vacía su `ReplayRing`, pone `failed` a falso y empieza otro. `None`: para y vacía. **Con una grabación pedida o en marcha (`rec_state` distinto de `Idle`) no hace nada.**
- Cada imagen se comprime con `epoch` como cero y va al `ReplayRing` de la cámara (en `CameraControls`, con su cabecera y sus `EncodeSettings`), que guarda los mismos segundos que el del juego: `set_keep_seconds` también lo cambia. Codificador: `H264Encoder::with_gop(.., (fps / 2).max(1))`, una imagen clave cada medio segundo. Si cambia el tamaño, codificador nuevo y anillo vacío.
- **Toma:** `RecCommand::Start(Take)` deja un `CameraLink` (con la carpeta) en `CameraControls.take`; sin hilo de cámara, `rec.camera` es `None`. Al conocerse `origin`, el hilo llama **una vez** a `request_keyframe` (si falla, se sigue: hay una clave cada medio segundo). El archivo empieza en la primera clave con hora `>= origin`, escrita con `take::opening(origin, hora)`; el anillo conserva la hora real. Ya no se retiene ninguna imagen: `FRESH` y `held` desaparecen.
- **Fin de la toma:** `TakeCamera::finish` levanta la parada **del enlace**, no la del hilo. El hilo vacía su tap, escribe lo que queda de `encoder.flush()`, cierra el archivo, marca `done` y sigue; tras `flush` el codificador se suelta y la siguiente imagen crea otro, **sin vaciar el anillo** si el tamaño es el mismo. `finish` espera a `done` 2 s como mucho, como hoy.
- Un fallo de disco cierra el archivo de la toma y pone `failed`, pero el hilo sigue para el clip. Un fallo del codificador termina el hilo.
- `buffered_bytes` suma los de la cámara.

**Pruebas nuevas 🖥:** `the_camera_is_kept_without_a_take`, `two_takes_in_a_row_have_their_camera`, `changing_the_camera_forgets_the_last_one`, `the_camera_cannot_be_changed_while_recording`.
**Pruebas que cambian:** ninguna exigencia de `take_camera_tests.rs` ni `take_tests.rs`. Si una no se cumple, es un bloqueo. `setup` puede seguir llamando a `set_camera` igual.

### D-5 La cámara en el clip (D17)

#### D-5a ✅ El archivo

**Archivos:** `recorder/{clip_take,camera_feed}.rs`; `recorder/clip_take_tests.rs`.

- `save_take` copia `window(from, to)` del anillo de la cámara. Con imágenes, escribe `camara.mp4` con `write_clip` (su cabecera, sus ajustes, cero pistas de audio) y su pista: `start_ms` es la primera imagen menos `from`, y `offset_ms` menos el retraso elegido, con el mismo `compose`.
- Sin imágenes, no hay `camara.mp4` ni pista. Si falla **solo** la cámara, el clip se guarda sin ella, se anota en el registro y se pone `failed`.

**Pruebas nuevas 🖥:** `a_clip_by_parts_has_the_camera_from_the_same_instant` (`start_ms` 0 y ±100 ms de duración con el juego), `a_camera_that_arrived_late_says_when_in_the_clip`, `a_camera_gone_before_the_clip_is_not_in_it`, `the_clip_carries_the_delay_turned_around`.

#### D-5b ✅ La app: cuándo la tiene el búfer, la memoria y los avisos

**Archivos:** `replay_service/{take_camera,mod}.rs`; `core/{camera,follow_mode,replay,actions}.rs`; `core/{camera_tests,clip_tests}.rs`; `events.rs`, `i18n.rs`, `shell/present.rs`; `testing/replay.rs`.

- `Core::sync_camera_feed`, lo último de `follow_mode`, tras `open_camera`. Con una grabación en marcha o esperando, no hace nada. Si no, al servicio: la cámara elegida **en cualquier estado** si el modo base es el Creador; `None` en los demás. El feed se construye en una sola función, que usa también `hand_camera_to_take`.
- El servicio recuerda lo último que dio al búfer y llama a `set_camera` solo si cambia (`start_buffer` lo olvida). `hand_over_camera` lo llama siempre: reintenta una cámara que falló. Como los fps reales se saben al abrirse, el cambio de 30 a 50 llega solo.
- **Memoria:** `replay_limit` y `replay_view().memory_bytes` usan `take_video_mbps()` en vez de `replay_bitrate_mbps`: la cámara cuenta siempre que haya una elegida. El cambio de `keep_seconds` que hace `Action::ReplayLength` sale a `fn apply_replay_length` en `core/replay.rs` (acotar y `set_keep_seconds`), y `select_camera` la llama después de elegir.
- `save_replay`, si el clip es por partes y hay cámara elegida que no está `Live`: evento `ClipWithoutCamera`, además de los de siempre. Texto: «The camera gives no picture now: the clip may go without it» / «La cámara no da imagen ahora: el clip puede ir sin ella». Aviso `Info`.
- `TakeCameraFailed` ya puede salir sin toma. Su texto pasa a «The camera could not be recorded: everything else goes on» / «No se pudo grabar la cámara: lo demás sigue». Una vez por cada feed dado al búfer.

**Pruebas nuevas:** `the_buffer_has_the_camera_in_the_creator_and_not_outside`, `the_buffer_is_told_of_the_camera_once_until_it_changes`, `a_buffer_turned_on_again_gets_the_camera`, `the_camera_is_not_taken_from_a_take_by_changing_mode`, `the_real_rate_of_the_camera_reaches_the_buffer`, `the_memory_counts_the_chosen_camera`, `choosing_a_camera_shortens_a_replay_that_no_longer_fits`, `a_clip_without_the_cameras_picture_says_so`, `a_clip_of_the_studio_says_nothing_of_the_camera`.
**Pruebas que cambian:** en `camera_tests.rs`, las que comparan toda la lista `cameras` miran la última entrada antes de `start_recording`. La de `toast_for` gana el evento nuevo.

### D-6 ✅ Documentos

- `ARCHITECTURE.md`: el clip por partes, el hilo de la cámara y R14. `README.md`: qué deja Guardar clip en cada modo, que la cámara va incluida, su memoria, y que se graba a 60 fps como mucho (D19). `FEXARIUM_PLAN.md`, en la línea de Motifex: un clip es una carpeta con el mismo `toma.json`.
- `tools/measure_encoders.ps1`: comprueba leyendo el código que sus pasadas siguen siendo válidas con el hilo permanente. Si no, anótalo en «Estado». No lo ejecutes.

**PAUSA D (sin la M50).** Resume, pide permiso para las 🖥 pendientes (en serie) y para D-0b, y para. El autor, con «Sin cámara»:
- juega en el Creador sin grabar, guarda un clip de un momento inesperado y abre los archivos en un editor: empiezan juntos;
- pasa del Estudio (con una escena y sonido del PC) al Creador y guarda un clip enseguida: no sale nada del Estudio;
- guarda un clip en el Estudio: el MP4 de siempre; y otro durante una toma: la toma sigue igual;
- comprueba que jugar se siente igual que antes.

Si quiere, puede repetir lo primero con otra cámara que ya tenga conectada (la webcam). No sustituye a lo de abajo.

### Con el cable de la M50 (👤 con el autor)

Todo lo que espera al cable, en este orden. **Nada de esto frena otra tarea**, pero el bloque E no se cierra hasta tenerlo.

1. **De la PAUSA C:** la lista entera con la cámara real (vista y guías, palmada y retraso, 5 minutos alineados, apagarla y encenderla a media toma). «Repite con la fuente a 120 fps» sigue valiendo: se graba a 60 y tiene que quedar alineado al final.
2. **C-6b.**
3. **D-7 · El coste de tenerla siempre.** En release, en el Creador, sin grabar y con el replay encendido: dos pasadas de unos 2 minutos: «Sin cámara» y con la M50 elegida. Ningún guion entra en el Creador sin grabar: abre `target/release/luminifex.exe --video UGREEN --log-stats measurements/<nombre>.csv --stats`, el autor entra en el Creador antes del segundo 15, y al acabar `python tools/stats_summary.py <nombre>.csv 15 105`. Con un juego en marcha si el autor lo usa en el PC. Los números, a «Estado». **Puerta:** la de C-6b. Si no pasa, decide el planificador.
4. **El clip con la M50:** el de un momento inesperado lleva `camara.mp4`, alineado con el retraso elegido, y uno guardado justo al encenderla lo dice en `start_ms`.
5. **La cámara apagada con la capturadora conectada (E-1).** Apaga la M50 a media toma sin tocar el USB y anota en «Estado» qué pasa: ¿sale «Sin cámara», o la capturadora sigue mandando imagen (negra o un cartel)? En el segundo caso el programa no puede saberlo hoy: decide el planificador.

## Bloque E — Calidad

**Qué queda al terminar:** si algo se cae a media toma, el autor lo ve sin salir del juego, y sigue viéndolo hasta que se arregla. `toma.json` queda descrito del todo para Motifex.

**No hay capturas de pantalla automáticas:** `--ui-preview` no sabe abrir el Creador y el autor revisa la interfaz a mano.

### E-0 ✅ La cámara recuerda su velocidad

Primero, un commit solo con este plan. Después, la tarea.

**Archivos:** `camera_service.rs`; `core/camera.rs`; `core/camera_buffer_tests.rs`.

- `CameraService` gana `known: Option<(String, u32)>`: el enlace y los fps reales. `maintain` lo apunta en cada paso con `CaptureStatus::Running`; ni `close` ni `open` lo borran.
- `fps()` pasa a `fps(&self, link: &str)`: los del modo en uso si esa cámara está abierta y da imagen; si no, los de `known` si es el mismo enlace; si no, 30. `camera_feed` le da el enlace elegido.
- Así, al caerse la señal o esconder la ventana, el feed no cambia y el búfer **conserva** lo que tenía de ella. Lo viejo no entra en un clip: `window` ya lo deja fuera.

**Pruebas nuevas:** `a_camera_that_drops_keeps_its_rate_and_the_buffer_keeps_its_footage`, `hiding_the_window_does_not_make_the_buffer_forget_the_camera`, `another_camera_does_not_inherit_the_rate`.
**Pruebas que cambian:** solo las llamadas a `fps()`, si las hay.

### E-1 ✅ Saber qué le falta a una toma (D21)

**Archivos:** nuevos `luminifex-domain/src/take_trouble.rs`, `core/take_watch.rs` y `core/take_watch_tests.rs`; `lib.rs`; `take.rs`; `core/{mod,api,take_view}.rs`; `sources_service/{mod,audio}.rs`; `replay_service/{mic,take_camera}.rs`; `events.rs`, `i18n.rs`, `shell/present.rs`; `test_model.rs`.

- `take_trouble.rs` (puro):
  - `enum TakeTrouble { Game, Mic, Camera, GameSound, Disk }`, con `ALL` en ese orden, que es el de importancia.
  - `TakeTroubles` (`Copy`, `Default`, `PartialEq`): un `bool` por problema. `has(t)`, `first() -> Option<TakeTrouble>` y `count() -> usize`.
  - `TroubleWatch`: `fn update(&mut self, now: Instant, seen: TakeTroubles) -> TakeTroubles`. Un problema cuenta cuando lleva **1 s seguido** (reabrir una fuente o cambiar de resolución no avisa) y desaparece en cuanto deja de verse. `Disk` cuenta al instante. `fn reset()`.
- `take_watch.rs`: `Core::watch_take(now)`, en `tick_at` justo después de `poll_replay`. Solo con una **toma** (`take_active()`) en `RecordingState::Recording`; si no, `reset` y nada que mostrar. Lo que se ve:
  - `Game`: `sources.video_state()` distinto de `VideoState::Running`.
  - `Mic`: `replay.mic_lost()` (getter nuevo). Apagado por el autor **no** es un problema: ya lo dice la franja (D9).
  - `Camera`: `camera_without_picture()` o `replay.camera_failed()` (getter nuevo). También si la toma empezó sin ella (D14).
  - `GameSound`: `sources.audio_is_lost()` (getter nuevo de `audio_lost`). Una toma que va sin sonido del juego por D11 **no** cuenta: ya se avisó.
  - `Disk`: `RecordingInfo::low_disk`.
- **Avisos**, uno por cada cambio de lo que ya cuenta y solo durante la toma: `TakeGameLost` / `TakeGameBack` y `TakeCameraLost` / `TakeCameraBack`. Micrófono, sonido y disco ya tienen los suyos (`MicLost`, `AudioLost`, `LowDisk`) y no se repiten. Tampoco `TakeCameraLost` si al empezar ya salió `TakeWithoutCamera`, ni si salió `TakeCameraFailed`. Al terminar la toma no se dice que algo ha vuelto.
- `TakeView` gana `troubles: TakeTroubles`.
- Textos de los avisos: `ToastTakeGameLost` «The game's picture is gone: the take goes on with its sound» / «Se perdió la imagen del juego: la toma sigue con el sonido» (`Error`); `ToastTakeGameBack` «The game's picture is back» / «Volvió la imagen del juego» (`Success`); `ToastTakeCameraLost` «The camera gives no picture: the rest of the take goes on» / «La cámara no da imagen: el resto de la toma sigue» (`Error`); `ToastTakeCameraBack` «The camera is back in the take» / «La cámara vuelve a la toma» (`Success`).

**Pruebas nuevas** (puras): `a_trouble_counts_after_a_second_and_goes_at_once`, `a_short_gap_says_nothing`, `low_disk_counts_at_once`, `the_first_trouble_is_the_most_important`. Arnés (`take_watch_tests.rs`): `a_game_that_drops_in_a_take_is_said_and_so_is_its_return`, `a_camera_that_drops_in_a_take_is_said_and_so_is_its_return`, `a_take_started_without_the_camera_shows_it_without_saying_it_twice`, `a_microphone_turned_off_by_hand_is_not_a_trouble`, `a_microphone_that_goes_away_is`, `a_monitor_without_game_sound_is_not_a_trouble`, `outside_a_take_nothing_is_watched`, `a_movie_of_the_studio_is_not_watched`, `ending_a_take_clears_its_troubles`.
**Pruebas que cambian:** la de `toast_for` gana los cuatro eventos.

### E-2 ✅ La marca fija y el poco espacio (D21)

**Archivos:** `luminifex-ui/src/rec.rs`; `controls/take_strip.rs`; `i18n.rs`; `shell/window.rs` (solo la llamada).

- `rec::draw` gana `trouble: Option<&str>`. Sin problema, se dibuja **igual que hoy, píxel a píxel**. Con él: el texto va tras el reloj, separado por 10 px, en `theme.warn`; el punto y el borde pasan a `theme.warn`; la insignia crece hacia la izquierda y su borde derecho no se mueve. Si no cabe con 18 px a cada lado, el texto se corta con puntos suspensivos.
- `pub fn trouble_label(m: &Model) -> Option<String>`: el texto del primero y, si hay más, ` +N` con los demás. Textos: `Game` «No game picture» / «Sin imagen del juego»; `Mic` «Microphone lost» / «Micrófono perdido»; `Camera` «No camera» / «Sin cámara»; `GameSound` «No game sound» / «Sin sonido del juego»; `Disk` «Low disk space» / «Poco espacio».
- La insignia ya se ve con los controles escondidos, en pantalla completa y en el Estudio durante una toma: eso no cambia. Está solo en la ventana, nunca en los archivos.
- **Franja:** el tiempo que queda pasa a `theme.warn` por debajo de 15 minutos (`LOW_MINUTES`).

**Pruebas nuevas:** `without_trouble_the_badge_is_the_same` (mismo ancho y mismos colores), `a_trouble_widens_the_badge_to_the_left_and_turns_it_amber`, `the_badge_fits_the_smallest_window_in_both_languages`, `several_troubles_show_the_first_and_how_many_more`, `little_time_left_turns_amber`.
**Pruebas que cambian:** las llamadas a `rec::draw` ganan `None`.

### E-3 El contrato de `toma.json`, y los documentos

**Archivos:** nuevos `luminifex-domain/tests/data/clip.json` y `tests/data/toma-cortada.json`; `take.rs`; `docs/FEXARIUM_PLAN.md`; `ARCHITECTURE.md`; `README.md`.

- **`VERSION` sigue en 1:** desde B-1 solo se han añadido pistas y nadie lo lee todavía. Escríbelo en su comentario junto a la regla: añadir un campo opcional o un `kind` no la sube; cambiar lo que significa algo, sí.
- `clip.json`: un clip de 32 s con `closed: true`; juego, cámara con `start_ms: 4200` y `offset_ms: -120`, y los dos sonidos. `toma-cortada.json`: una toma con `closed: false`, `juego.mp4`, `juego (part 2).mp4` con su `start_ms`, la cámara y solo `audio-juego.wav`.
- Sección nueva en `FEXARIUM_PLAN.md`, «Contrato de la toma (`toma.json`, versión 1)», con una tabla de los campos y estas reglas para el editor. Comprueba cada una en el código antes de escribirla; si una no es cierta, es un bloqueo:
  1. Cada archivo va en `start_ms + offset_ms`. Los nombres son relativos a la carpeta.
  2. Un clip y una toma son lo mismo. Las pistas que faltan no existen: no hay que buscar el archivo.
  3. Un `kind` desconocido se ignora; una `version` mayor que la conocida se rechaza con un aviso.
  4. Varios vídeos del mismo `kind` son partes: cambió la resolución. Entre dos puede haber un hueco.
  5. `fps` es nominal: las imágenes llevan su propia duración. Una imagen puede durar segundos (se cayó la señal); la primera de la cámara, hasta 1,1 s más.
  6. `closed: false` es una toma que no terminó bien. Los vídeos se abren hasta el último fragmento escrito; `duration_ms` puede quedarse corto, así que manda la duración de cada archivo.
  7. Los sonidos son WAV de 48 kHz, estéreo, 16 bits, con silencio donde no hubo. Los vídeos no llevan sonido.
- `ARCHITECTURE.md`: `take_trouble`, `take_watch` y la insignia. `README.md`: qué dice la insignia ámbar.

**Pruebas nuevas** (`take.rs`): `a_clip_is_read_like_a_take`, `a_take_cut_short_is_read_with_its_parts`, `reading_and_writing_a_manifest_loses_nothing` (con los tres ejemplos).

**PAUSA E.** Resume en 5 líneas y para. El autor, con la app real:
- la lista de la PAUSA D, si aún no la hizo;
- con una toma en marcha y en pantalla completa, desconecta el USB de la capturadora del juego y vuelve a conectarlo: aviso, insignia ámbar y, al volver, aviso y color normal; la toma queda alineada al final;
- lo mismo con el micrófono;
- enciende y apaga el micrófono a mano: no sale ninguna marca;
- mira la insignia en claro y oscuro.

La misma prueba con la cámara va en «Con el cable». Con las dos pausas y el cable cerrados, **el Creador está terminado**; F espera a que el autor lo pida.

> **El bloque F es el esquema, no órdenes de trabajo.** El planificador lo detalla antes de que se empiece.

## Bloque F — Emitir y grabar por partes a la vez (D8, más adelante)

No se empieza hasta que el autor lo pida. Depende de B y C (y de D para los clips) y de la medición con tres codificadores.

| Tarea | Qué | Listo cuando |
|---|---|---|
| F-0 | El audio del juego y el micrófono llegan a dos grabadores a la vez (hoy `AudioTap` tiene un solo espejo) y el micrófono se abre sin el búfer del replay. Una capa de escena y la cámara comparten una capturadora ya abierta (hasta aquí, R13 solo evita abrirla dos veces). Se quitan R8 y la espera de R12 | Tests del arnés: parar un grabador no corta el micrófono del otro |
| F-1 | Empezar y parar una toma mientras se emite, desde el Creador y el Estudio | Tests del arnés: la emisión sigue igual y la toma tiene el juego limpio |
| F-2 | El Creador muestra el juego limpio aunque la salida sea la escena que se emite | Tests del arnés; captura |
| F-3 | Guardar clip por partes durante el directo. El replay compuesto se puede apagar para ahorrar un codificador | Medición con todo en marcha escrita aquí |
| F-4 | Si el PC no da para todo, la emisión manda: la toma se degrada o se para con aviso | Tests de la regla |

Pausa: el autor hace un directo de prueba con toma.

## Instalación y tamaño

Luminifex se instala con el **CLI de Fexarium** y su paquete tiene que ser muy compacto (autor, 2026-12-02). Las tareas están en «Distribución» de `ROADMAP.md`, en la etapa final: **nada de eso se hace en este plan**. Aquí solo obliga a una cosa: los bloques B-F no añaden dependencias, DLL ni recursos incrustados que el plan no nombre.

## Pendientes menores (se deciden en su bloque)

- **La causa del bloqueo de C-0**, si D-0b vuelve a fallar.

## Costes que hay que vigilar

- **Rendimiento:** la cámara es un segundo vídeo que comprimir (0-2 lo midió antes del bloque C y C-6b lo repite); con D8 son tres o más. El bloque D además guarda en memoria los segundos de dos vídeos y comprime la cámara siempre que se está en el Creador (D-7 lo mide).
- **Disco:** a 40 Mbps el juego son unos 18 GB por hora; la cámara a 20 Mbps unos 9 GB más; cada WAV unos 0,7 GB por hora.
