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
- Con un **monitor** no usa el sonido de todo el PC: pide elegir el programa del juego y graba solo ese (loopback del proceso). Si no se elige, la toma va sin sonido del juego y lo dice, en vez de grabar el podcast.
- El **micrófono** no puede distinguir: si el podcast suena por altavoces, lo oye. El Creador avisa (una vez) de usar auriculares cuando hay micrófono y la salida no lo es, si Windows lo sabe decir.

## Decisiones (cerradas el 2026-11-25)

| | Pregunta | Propuesta |
|---|---|---|
| D1 ✅ | ¿La foto del juego se queda en el visor? | Sí: es para compartir mientras se juega |
| D2 ✅ | ¿Guardar clip sale del visor? Consecuencia: un shiny en el visor no se puede rescatar en vídeo | Sí, y el replay no corre en el visor (no graba de fondo) |
| D3 ✅ | ¿Qué cámara? | **Canon M50 Mark II por HDMI limpio a la segunda capturadora** (`pacoxi-budget`, hasta 1080p50). Se abre como cualquier capturadora; el retraso se mide con el ajuste de C-4 |
| D4 ✅ | ¿Qué editor? | **Uno propio: Motifex**, con un MVP para vídeos cortos (plan aparte). La toma es su contrato de entrada: `toma.json` describe los archivos y su sincronía. Los WAV se quedan: el editor no tiene que descomprimir el audio para cortarlo o dibujar su onda, y otros editores los abren igual |
| D5 ✅ | ¿Se llama «Creador»? | Sí |
| D6 ✅ | ¿La grabación del Estudio se queda? | Sí: graba la imagen compuesta, como hoy |
| D7 ✅ | ¿El Creador muestra las escenas del Estudio? | No: muestra la fuente principal limpia; las escenas son del Estudio |
| D8 ✅ (2026-12-02) | ¿Emitir en directo y guardar la toma por partes a la vez? | **Sí, pero más adelante (bloque F).** Ahora el autor solo hará vídeo corto vertical. Los bloques A-D no lo construyen, pero tampoco pueden impedirlo: ver la sección siguiente |

## Preparado para emitir y grabar a la vez (D8)

El caso: en un directo sale un buen momento y el autor lo quiere ya en partes (juego, cámara, audios), sin recortar el vídeo compuesto. Para no rehacer nada al llegar al bloque F, desde el principio:

1. **La toma es un servicio de `Core`, no del modo.** El Creador la empieza y la muestra; cambiar de modo no la para. En el bloque F se podrá pedir también desde el Estudio.
2. **La toma lee de las fuentes, nunca de la salida.** `juego.mp4` sale de un tap propio del slot de entrada (B-2), aunque en la primera versión la salida también esté limpia.
3. **Una fuente se abre una vez y la leen varios.** La cámara puede ser capa de una escena y fuente de la toma a la vez: una capturadora no se abre dos veces (C-1).
4. **El audio se reparte a varios destinos** (replay, emisión, toma). El micrófono deja de depender del búfer del replay (B-4).

Hasta el bloque F, **mientras se emite el Creador no empieza una toma** y lo dice. Tampoco toca la escena que está saliendo.

## Reglas al cambiar de modo (R1-R10)

Salen de contrastar el plan con el código el 2026-12-02. Las tareas las citan por número.

- **R1 · Modo de juego.** El visor y el Creador son los dos *modos de juego* (`AppMode::is_player`). Comparten barra, lecturas, lista de fuentes y pantalla completa: es el mismo código, no una copia.
- **R2 · Modo base.** En Ajustes mandan las reglas del modo del que se vino (`before_settings`); en los demás, las del propio modo.
- **R3 · Salida en uso.** Hay una emisión activa, una grabación en marcha o esperando para empezar, o un clip guardándose. Mientras la salida está en uso, **cambiar de modo no apaga el búfer ni cambia la imagen**. Al quedar libre, se aplican las reglas del modo base.
- **R4 · Replay.** Corre en el Creador y en el Estudio si `replay_enabled`; en el visor no, salvo R3. `replay_enabled` es la elección del autor y cambiar de modo no la toca.
- **R5 · Micrófono.** Va montado en el búfer. Si el modo apaga el búfer con el micrófono abierto, se reabre cuando el modo lo vuelve a encender. El visor no tiene botón de micrófono; si se entra en él y sigue abierto por R3, un aviso lo dice.
- **R6 · Imagen limpia.** En el Creador, la escena activa se para y se ve la fuente principal. Al volver al visor o al Estudio se restaura **sin reiniciar la fuente principal**. Con la salida en uso no se toca (R3); si al entrar hay una escena corriendo por eso, un aviso dice que se ve lo que se emite o graba.
- **R7 · Atajos globales.** En el visor (modo base), Grabar para la grabación en marcha (o cancela la que espera) y, si no hay, avisa de que se graba en el Creador. Guardar clip funciona si el búfer sigue vivo; si no, el mismo aviso. En el Creador, el atajo de escenas no hace nada salvo con una emisión activa.
- **R8 · Creador en directo.** Hasta el bloque F, con una emisión activa Grabar no empieza desde el Creador y avisa; parar una grabación sí se puede.
- **R9 · Pantalla completa.** Se conserva al pasar entre modos de juego, con el **siempre encima** (autor: funciona de maravilla; juega mientras trabaja en otras cosas). Se mantiene sin el foco.
- **R10 · Entrar y salir.** `Esc` en el Creador sale de la pantalla completa y nada más, como en el visor: no cambia de modo. `Tab` abre el Estudio; `Tab` o `Esc` en el Estudio vuelven al **último modo de juego**. Al abrir la app se recuerda el Estudio como hoy, pero nunca el Creador: se abre en el visor.

## Cómo se trabaja

**Opus planifica, Sonnet programa** (autor, 2026-12-02). Este plan es la orden de trabajo.

### Para quien programa (léelo entero antes de la primera tarea)

1. Lee la skill `fexarium-rust`, `ARCHITECTURE.md` y las reglas R1-R10. Para Rust idiomático, `rust-best-practices`; si chocan, gana `fexarium-rust`.
2. Al empezar cada sesión: `git status`, `git log --oneline -15` y la sección «Estado». La siguiente tarea es la primera sin marcar. **Solo están listos 0-1 y el bloque A.** 0-2 y los bloques B-F no se empiezan: los detalla antes el planificador.
3. **Una tarea = un commit + push** a `migration/rust`, en orden. Mensajes en inglés, con el estilo de `git log`, y la línea `Co-Authored-By` que te dé el sistema. Al commit se añaden los archivos por su nombre, nunca `git add -A`. Purifex tiene su propio repositorio: aquí no se planifica nada suyo.
4. Antes de cada commit, en verde: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` y `cargo test --workspace`. Siempre con `DOCKVIEW_NO_HARDWARE=1` y `-j 4` en `clippy` y `test`: el autor suele estar jugando.
5. **No abras la app, ni `ui_shots.ps1`, ni las capturadoras.** Lo que haya que ver lo mira el autor en la pausa; se apunta en «Estado» como `pendiente de ver`.
6. **Las decisiones están tomadas: no las cambies.** Si un paso es imposible, contradice el código o falla dos veces igual, para y escribe en «Estado» `Bloqueo (fecha, tarea): qué se intentó, qué salió, opciones`. Avisa al autor.
7. **No relajes ni borres una prueba para que pase.** La única excepción es la que escribe cada tarea en «Pruebas que cambian».
8. Sin dependencias nuevas. Textos en `i18n.rs`, en inglés y español. Nada de lógica en `main.rs`.
9. Límite de 400 líneas de código por archivo (lo vigila `architecture.rs`). Van justos `core/actions.rs`, `shell/mod.rs`, `shell/window.rs` e `i18n.rs`: lo nuevo va en archivos nuevos, no ahí.
10. Los nombres de archivo y función de las tareas se comprobaron el 2026-12-02. Si uno se movió, búscalo; si ya no existe, es un bloqueo.
11. Al terminar una tarea, en el mismo commit: márcala ✅ y anota en «Estado» las pruebas nuevas. Al terminar el bloque, **para** y resume en 5 líneas qué se hizo y qué tiene que mirar el autor.

### Estado

- 2026-12-02: plan listo para el bloque A. Siguiente: 0-1.
- 2026-12-02: 0-1 hecho (prueba nueva: `nv12_chroma_sits_on_the_first_pixel_of_each_pair`). Pendiente de ver: el color NV12 alineado, en la imagen y en la foto. Siguiente: A-1.
- 2026-12-02: A-1 hecho. Pruebas nuevas: `the_viewer_and_the_creator_are_the_modes_to_play_in`, `the_four_tabs_fit_in_the_smallest_window_in_both_languages`, `full_screen_stays_between_the_viewer_and_the_creator`, `escape_does_not_leave_the_creator`, `the_studio_goes_back_to_the_creator_it_was_opened_from`, `settings_go_back_to_the_creator`, `the_creator_is_not_remembered`. Cambiadas: la lista de pestañas de `navbar.rs` (cuatro), `the_volume_keys_work_in_every_mode` (recorre `AppMode::ALL`). Pendiente de ver: las cuatro pestañas. Siguiente: A-2.
- **Bloqueo (2026-12-02, A-2):** el «Hecho cuando» no se cumple. La guarda de modos corta cada archivo en el primer `#[cfg(test)]` seguido de `mod tests`, también si es la declaración `mod tests;`. En `controls.rs` está en la línea 17, así que casi todo su código queda sin mirar. Qué se intentó: `use crate::studio;` debajo de los `mod` → la guarda sigue en verde; encima del `#[cfg(test)]` → falla como debe. Con la guarda cortando solo en `mod tests {` (prueba temporal, deshecha): la de modos y la de `println!` siguen en verde; la de tamaño falla en `dockview-app/src/replay_service/mod.rs` (431 líneas) y `dockview-platform/src/recorder/mod.rs` (406). Opciones: (a) corregir la guarda y partir esos dos archivos en una tarea previa a A-2 (recomendada: A-3 y A-4 tocan el replay); (b) corregir solo la guarda de modos y dejar la de tamaño para otra tarea; (c) aceptar A-2 así y anotar el hueco. Los cambios de A-2 (nombre en `MODE_MODULES` y comentarios) están hechos, en verde y subidos; la tarea sigue sin marcar hasta decidir.
- 2026-12-02: bloqueo resuelto con la opción (a). A-2a hecho (prueba nueva: `a_declared_tests_module_does_not_end_the_production_code`; las existentes pasan sin tocarse). A-2 hecho: comprobado a mano que la guarda falla con `use crate::studio;` en `controls.rs`, y deshecho. El micrófono del replay vive ahora en `replay_service/mic.rs`. Siguiente: A-3.
- 2026-12-02: A-3 hecho. Pruebas nuevas (`core/follow_mode_tests.rs`): `the_creator_shows_the_main_source_and_leaving_it_brings_the_scene_back`, `pausing_and_restoring_a_scene_does_not_reopen_the_main_card`, `settings_opened_from_the_creator_keep_the_clean_picture`, `a_live_scene_is_left_alone_until_the_stream_ends`, `a_recording_made_in_the_creator_stays_clean_in_the_studio`, `the_scene_hotkey_does_nothing_in_the_creator`, `an_empty_scene_gives_way_to_the_main_source_in_the_creator`. Además de `activate_scene`, `run_scene` quita `scene_paused` (una escena que corre no está parada). `CreatorShowsOutput` sale al cambiar el modo base al Creador: volver de Ajustes no lo repite. Pendiente de ver: la imagen limpia con la capturadora real. Siguiente: A-4.
- 2026-12-02: A-4 hecho. Pruebas nuevas: la tabla de `replay_should_run` (`the_replay_runs_when_wanted_and_in_the_viewer_only_while_in_use`), `the_viewer_does_not_run_the_replay_and_the_creator_does`, `going_to_the_viewer_keeps_the_choice_of_the_replay`, `a_recording_survives_the_change_to_the_viewer_and_the_buffer_stops_after_it`, `the_streams_microphone_survives_the_change_to_the_viewer`, `the_microphone_comes_back_with_the_creator`, `the_record_hotkey_in_the_viewer_starts_nothing_but_stops_a_recording`, `the_clip_hotkey_in_the_viewer_says_where_clips_are_made`, `no_recording_starts_in_the_creator_while_live`, `between_the_creator_and_the_studio_the_buffer_is_not_restarted` y, además, `a_new_encoder_while_live_keeps_the_buffer_and_opens_the_microphone_once` (`restart_recorder` decide con el búfer que había antes de apagarlo: si no, cambiar la calidad en el visor mientras se emite lo dejaba apagado). Cambiadas, solo con el paso al Creador al principio: `the_encoder_is_unknown_until_the_machine_says_and_then_ready`, `no_encoder_or_a_replay_that_cannot_record_says_so`, `the_sound_goes_to_the_replay_and_also_to_the_stream`, `an_unchosen_microphone_moves_to_the_new_default_input`, `capturing_a_monitor_listens_to_the_sound_of_the_pc`, `lost_sound_is_started_again_after_a_pause_and_the_user_is_told`, `the_replay_cannot_be_turned_off_while_recording`. Para el planificador: el grabador pone `Idle` justo antes de entregar el resultado (`recorder/session.rs`); en el visor, si el tick cae en ese hueco, el búfer se apaga y se pierde el aviso de «guardada» (no el archivo). Pendiente de ver: micrófono y búfer reales al cambiar de modo. Siguiente: A-5.
- 2026-12-02: A-5 hecho. Pruebas nuevas: `the_viewers_bar_only_has_what_playing_needs`, `the_creators_bar_has_everything_to_record`, `both_bars_hide_after_the_same_time`, `going_to_the_viewer_closes_the_length_selector`, `the_viewers_readouts_say_nothing_of_the_replay`, `each_mode_lists_the_keys_it_uses`. Cambiadas al Creador, sin tocar comprobaciones (con `Rig::creator`): `the_record_button_emits_its_action_in_every_state`, `the_pill_save_button_emits_a_save_even_when_the_buffer_is_off`, `the_record_button_blinks_while_starting_and_is_steady_while_recording`, `the_capture_the_microphone_and_the_readouts_buttons_emit_their_actions`, `the_bar_has_the_clip_first_and_full_screen_last_inside_the_bar`, `a_bar_that_does_not_fit_the_video_area_drops_the_hotkeys_and_shrinks_the_buttons`, `the_chip_sits_between_the_save_and_record_buttons_and_opens_the_selector`, `the_selector_buttons_ask_for_a_step_shorter_or_longer_and_stay_open`, `a_press_anywhere_else_closes_the_selector_and_asks_for_nothing`, `hiding_the_controls_closes_the_selector` y `the_cards_say_what_the_app_measures`. Desvío: las dos pruebas de la tira que miran las seis teclas (`it_lists_the_real_shortcuts_with_the_machines_own_hotkeys`, `a_narrow_window_drops_the_version_first_and_then_the_last_shortcuts`) pasan al **Estudio**, no al Creador: la tira del Creador no tiene escenas y habría que cambiar lo que comprueban. Pendiente de ver: las dos barras, las lecturas y la tira. Siguiente: A-6.
- 2026-12-02: A-6 hecho, sin pruebas nuevas. **Bloque A completo: en la PAUSA A, esperando la revisión del autor.** Los bloques B-F y 0-2 no se empiezan.

## Bloque 0 — Antes de empezar

### 0-1 ✅ Cerrar lo que está sin commit

Tres commits, en este orden. Revisa cada diff antes; si hay algo más que lo descrito, es un bloqueo.

1. `docs/CREATOR_PLAN.md` (este plan).
2. Siempre encima en pantalla completa: `apps/luminifex/src/os/other.rs`, `os/windows.rs`, `shell/events.rs`, `shell/mod.rs`. El autor ya lo probó y funciona.
3. Alineación horizontal de la crominancia NV12: `crates/dockview-domain/src/frame_image.rs` y `crates/dockview-platform/src/render.hlsl`.

**Hecho cuando:** `git status` solo muestra `docs/PURIFEX_PLAN.md` y los tres commits están subidos.

### 0-2 Medir los codificadores (por detallar, no empezar)

Sonda desechable en `examples/`, con el juego en marcha y el autor presente: uno, dos (juego y cámara) y tres codificadores (además la emisión, por D8). Fps mostrados, pérdidas y GPU. No bloquea A; **bloquea B**.

## Bloque A — El modo existe y el visor se aligera

Hasta el bloque B, Grabar en el Creador usa el grabador de hoy: un solo MP4, con el juego limpio. Con un monitor como fuente sigue entrando el sonido de todo el PC: lo arregla B-4b.

### A-1 ✅ El modo Creador y la navegación

**Archivos:** `dockview-domain/src/navigation.rs`, `i18n.rs`; `dockview-app/src/core/{nav,mod,startup}.rs`; `dockview-ui/src/navbar.rs`; `apps/luminifex/src/shell/window.rs`.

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

**Archivos:** `crates/dockview-domain/tests/architecture.rs`; comentarios de cabecera de `controls.rs`, `controls/pill.rs` y `hud.rs`.

- En `MODE_MODULES`, `"the viewer"` pasa a llamarse `"the player (viewer and Creator)"`, con los mismos módulos. No se crea `creator/` todavía: lo propio del Creador (cámara, medidores) nace en los bloques B y C.
- Los comentarios dicen que los usan los dos modos. Sin cambios de comportamiento.

**Hecho cuando:** la guarda sigue en verde y sigue fallando si `controls` nombra `studio` (compruébalo a mano y deshazlo).

### A-3 ✅ La imagen limpia en el Creador (R2, R3, R6)

**Archivos:** nuevo `dockview-app/src/core/follow_mode.rs` y `core/follow_mode_tests.rs`; `core/{mod,nav,api,startup,scene_runtime,replay}.rs`; `dockview-domain/src/{events,i18n}.rs`; `shell/present.rs` (`toast_for`).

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

**Archivos:** `dockview-ui/src/controls/{pill,buttons,tooltip}.rs`, `controls.rs`, `hud.rs` o `hud_cards.rs`, `strip.rs`, y sus pruebas.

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

> **Los bloques B-F son el esquema, no órdenes de trabajo.** El planificador los detalla como el bloque A antes de que se empiecen.

## Bloque B — La toma por separado: juego y audios

| Tarea | Qué | Listo cuando |
|---|---|---|
| B-1 | `domain`: `Take` (carpeta, nombres, `toma.json`) y sus reglas: nombre de la carpeta, archivos según lo que hay, partes si cambia la resolución | Tests puros |
| B-2 | Un tap del **vídeo limpio**: los frames de la fuente principal antes de componerla. Hoy `FrameSlot::publish` reenvía (`forward`) antes de dar a los taps, así que el slot de entrada no los ve: hay que darle un tap propio que funcione con el reenvío. Se hace aunque el Creador pare las escenas: es lo que permite D8 | Test: con una escena activa, el tap ve el frame de la fuente y no el compuesto |
| B-3 | `platform`: grabar `juego.mp4` desde ese tap (reutiliza el codificador y el MP4 fragmentado de `recording.rs`) | Test con el patrón de prueba: el archivo dura lo grabado y es legible |
| B-4 | El audio llega a varios destinos a la vez y el micrófono se abre sin el búfer del replay. `platform`: `audio-juego.wav` y `audio-mic.wav` del mismo reloj que el vídeo; el WAV se cierra bien aunque la app se cierre (cabecera reescrita al final y cada pocos segundos) | Tests: duraciones iguales a ±1 frame; parar el replay no corta el micrófono de la toma ni el de la emisión |
| B-4b | La regla del sonido: con un monitor, el sonido del juego sale de un programa elegido y nunca del loopback del sistema; sin programa elegido, sin sonido del juego y con aviso | Tests del arnés: con un monitor, el Creador no abre `Loopback::System` |
| B-5 | `Core` (servicio de la toma, sin modo) + Creador: Grabar empieza y para la toma; cambiar de modo no la corta; mientras se emite no empieza y lo dice (hasta F); el estado de la toma (tiempo, archivos, espacio) y los avisos | Tests del arnés con la máquina falsa |

Pausa: el autor graba una toma y la abre en su editor.

## Bloque C — La cámara

| Tarea | Qué | Listo cuando |
|---|---|---|
| C-1 | La cámara como **fuente propia del Creador** (no una capa de escena): elegirla y abrirla, según D3. Si una escena usa la misma capturadora, se comparte la que ya está abierta | Tests de elección, de reconexión y de que no se abre dos veces |
| C-2 | La vista pequeña de control, que se oculta, nunca entra en `juego.mp4` | Tests de la vista; la guarda lo comprueba |
| C-3 | `camara.mp4`: un segundo codificador. Repetir la medición de 0-2 con el código real | Medición escrita en este plan |
| C-4 | Ajuste de sincronía de la cámara (ms, como el del audio), guardado en `toma.json` | Tests puros del ajuste |

Pausa: el autor revisa la cámara y la sincronía.

## Bloque D — Guardar clip por separado

| Tarea | Qué | Listo cuando |
|---|---|---|
| D-1 | Un búfer de repetición por fuente (juego, cámara) y el audio de cada una | Tests: la memoria sigue el límite de RAM que ya existe |
| D-2 | Guardar clip escribe una carpeta como la de la toma con los últimos segundos de todo | Test: los archivos del clip empiezan en el mismo instante |

Pausa: el autor prueba un clip de un momento inesperado.

## Bloque E — Calidad

| Tarea | Qué | Listo cuando |
|---|---|---|
| E-1 | Avisos claros: una fuente que se cae a media toma, poco disco, la cámara sin señal | Tests de cada aviso |
| E-2 | Documentar el formato de la toma (`toma.json`) como contrato de Motifex, con su versión | Sección en `FEXARIUM_PLAN.md` y un test que lee una toma de ejemplo |
| E-3 | Capturas finales y revisión del autor | Visto bueno |

## Bloque F — Emitir y grabar por partes a la vez (D8, más adelante)

No se empieza hasta que el autor lo pida. Depende de B y C (y de D para los clips) y de la medición con tres codificadores.

| Tarea | Qué | Listo cuando |
|---|---|---|
| F-1 | Empezar y parar una toma mientras se emite, desde el Creador y el Estudio | Tests del arnés: la emisión sigue igual y la toma tiene el juego limpio |
| F-2 | El Creador muestra el juego limpio aunque la salida sea la escena que se emite | Tests del arnés; captura |
| F-3 | Guardar clip por partes durante el directo. El replay compuesto se puede apagar para ahorrar un codificador | Medición con todo en marcha escrita aquí |
| F-4 | Si el PC no da para todo, la emisión manda: la toma se degrada o se para con aviso | Tests de la regla |

Pausa: el autor hace un directo de prueba con toma.

## Pendientes menores (se deciden en su bloque)

- **B, C y D se detallan al llegar a cada uno.** En B, antes de B-1: los campos de `toma.json` y qué pasa con el audio si la fuente se cae a media toma.
- **Audio de la cámara** (bloque C): la M50 manda el sonido de su micrófono por HDMI. ¿Pista propia (`audio-camara.wav`) o se descarta? ¿Qué micrófono es el de la voz?
- **Guías 9:16** (bloque A o C): un recuadro sobre el juego y la cámara que solo se ve, para saber qué cabrá en vertical.
- **Calidad de la cámara** (bloque C): propuesta, lo que mande la capturadora a unos 12 Mbps.

## Costes que hay que vigilar

- **Rendimiento:** la cámara es un segundo vídeo que comprimir (0-2 lo mide antes del bloque B y C-3 lo repite); con D8 son tres o más. El bloque D además guarda en memoria los segundos de dos vídeos.
- **Disco:** a 40 Mbps el juego son unos 18 GB por hora; una cámara a 12 Mbps unos 5 GB más; cada WAV unos 0,7 GB por hora.
