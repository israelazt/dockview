# Modo Estudio — diseño y plan (2026-11-12)

## Por qué

La píldora y sus popovers ya no alcanzan: micrófono, replay, grabación, fuentes, escenas, estadísticas y ajustes compiten por el mismo espacio, y el editor de escenas (E-3c) necesita mucho más que un popover. Hay pantalla de sobra: se separan las funciones en un panel propio.

## Diseño

Dos modos con la misma base:

- **Ver** (el actual). El video ocupa toda la ventana; la píldora flotante aparece al mover el ratón y se oculta sola. Solo lleva lo esencial.
- **Estudio** (nuevo). Un **panel lateral acoplado a la derecha** (320 px lógicos). El video se reduce al espacio restante manteniendo su proporción (no se tapa). El panel tiene secciones, cada una con su espacio.

```
Modo Ver                         Modo Estudio
┌──────────────────────────┐     ┌────────────────────┬─────────────┐
│                          │     │                    │ ▸ Fuentes   │
│          VIDEO           │     │       VIDEO        │ ▸ Escenas   │
│                          │     │   (se reduce)      │ ▸ Audio     │
│   ( píldora flotante )   │     │                    │ ▸ Grabación │
└──────────────────────────┘     │  ( píldora )       │ ▸ Ajustes   │
                                 │                    │ ▸ Stats     │
                                 └────────────────────┴─────────────┘
```

**Píldora (modo Ver y Estudio):** estado, resolución/fps, volumen, sincronía, grabar, guardar clip, **botón Estudio**, pantalla completa. Los botones de fuentes, escenas, replay y ajustes pasan a abrir su sección del panel (bloque D).

**Cambiar de modo:** botón en la píldora **y** tecla **Tab** (hoy libre). Esc cierra el panel si está abierto. El estado se guarda en `settings.json` (`studioOpen`).

**Reglas**
- El modo Ver debe verse **idéntico** al actual hasta el bloque D (capturas píxel a píxel).
- El panel respeta «Mostrar animaciones» de Windows: se abre con fundido y deslizamiento de ~180 ms, o al instante.
- Pantalla completa oculta el panel (se ve solo el video); al salir, vuelve el modo que había.
- La latencia del visor (~1,8 ms sin grabar) no puede empeorar; se mide en el bloque E.
- Dónde vive cada cosa: reglas y estado en `luminifex-domain` (con tests), el panel y sus widgets en `luminifex-ui`, el rectángulo del video en `luminifex-platform` (renderer), el cableado en `shell/`. Las guardas de tamaño (400 líneas) y de dependencias siguen vigentes.

## Cómo se trabaja

Cada tarea es atómica: un cambio pequeño, con sus tests, que deja el repositorio compilando y con `fmt`, `clippy` sin avisos y `cargo test --workspace` en verde. **Una tarea = un commit + push.** Al terminar un **bloque** completo se hace una **pausa para revisar** lo hecho (capturas, app real, decisiones) antes de empezar el siguiente.

Verificación estándar de cada bloque: `ui_shots.ps1` + `ui_compare.py` contra la línea base, y una ejecución real (`--video C7 --record`).

## Bloque A — Cimientos (sin cambio visible)

| Tarea | Qué | Listo cuando |
|---|---|---|
| A-1 ✅ | `domain`: `Model.studio: bool`, `Action::ToggleStudio` y `Model::studio_visible()` (pantalla completa lo oculta); `Core` ya lo alterna (sin guardarlo aún) | Tests de la regla de pantalla completa |
| A-2 ✅ | `domain/layout.rs`: `studio_layout(ventana, escala, apertura 0..1) -> {video, panel}`; el panel mide 320 px lógicos y nunca más del 45 % de la ventana | Tests: ventana pequeña, grande, HiDPI, cerrado = todo el video |
| A-3 ✅ | `platform`: `letterbox_in(rect, video)` y `Renderer::set_video_area(Option<Rect>)`; sin rectángulo = igual que hoy | Tests de `letterbox_in`; capturas idénticas |
| A-4 ✅ | `settings`: campo `studioOpen` opcional, compatible con archivos viejos | Test de cargar un `settings.json` anterior |
| A-5 ✅ | `app`: el modo vive en `settings.studio_open`; `ToggleStudio` lo alterna y lo guarda | Probado con el `Rig` de `Core` (`toggling_the_studio_mode_flips_it_and_saves_it`); falta confirmarlo con la app real en B-4 |

**Pausa A:** revisar que nada cambió a la vista y que el diseño de A-2 sirve.

## Bloque B — Armazón del panel

| Tarea | Qué | Listo cuando |
|---|---|---|
| B-1 ✅ | `ui`: widget `Panel` (fondo, borde, cabecera, lista de secciones plegables, desplazamiento con rueda) | Tests de plegar/desplegar y de desplazamiento; captura del panel vacío |
| B-2 ✅ | `ui`: animación de abrir/cerrar (ancho + fundido), instantánea sin animaciones | Tests de la curva y del caso sin animaciones |
| B-3 ✅ | `ui`: botón Estudio en la píldora (icono + tooltip) y textos i18n en/es | Captura de la píldora; guarda de i18n verde |
| B-4 ✅ | `shell`: Tab alterna el modo; Esc cierra el panel; se guarda en ajustes | Prueba con ventana real (Tab abre y cierra) |
| B-5 ✅ | `shell`: calcula `studio_layout` cada fotograma y llama a `set_video_rect` | El video se reduce sin deformarse; captura con el panel abierto. El área también se reaplica cuando la ventana reconstruye el renderer tras perder la GPU (`recreate_graphics`) |
| B-6 ✅ | `ui`: el puntero sobre el panel no cuenta como puntero sobre el video; el cursor y el auto-ocultado de la píldora lo respetan | Tests de ruteo del puntero |

**Estado (2026-11-13), sin commit:** B-1 a B-6 hechos y con tests (ui 161, app 138, workspace en verde, clippy limpio). Capturas en la vista previa: el vídeo se encoge sin deformarse y el panel sale bien. **Arreglado:** la píldora se hace compacta cuando no cabe en el área del vídeo (quita la resolución y, si hace falta, el bloque de sincronía) y se centra en esa área. **Pendiente antes de la pausa:** la prueba con ventana real (Tab/Esc, latencia) y las capturas de ui_shots. Límite conocido: con el panel abierto en ventanas muy estrechas (< ~700 px de vídeo) la píldora sigue sin caber del todo; lo resuelve el bloque D.

**Pausa B:** abrir y cerrar el panel en la app real, medir latencia, revisar el aspecto.

## Bloque C — Secciones dentro del panel

Cada sección se construye en el panel **sin quitar** todavía su popover.

| Tarea | Sección | Contenido |
|---|---|---|
| C-1 ✅ | Ajustes | Tema, idioma, calidad de render |
| C-2 ✅ | Fuentes | Capturadoras, pantallas y ventanas (hoy en el popover de fuentes) |
| C-3 ✅ | Grabación y replay | Calidad, carpeta, última grabación, repetición instantánea |
| C-4 ✅ | Audio | Volumen, sincronía, micrófono y su nivel |
| C-5 ✅ | Escenas | Lista, activar, crear, borrar, añadir fuente |
| C-6 ✅ | Estadísticas | FPS, latencia, CPU/GPU (hoy un panel flotante aparte) |

Por tarea: la sección usa las mismas `Action` que el popover (no se duplica lógica), tiene tests con el `Rig` de `controls/tests.rs` y una captura.

**Estado (2026-11-13):** C-1 a C-6 hechos, cada uno con sus tests y una captura en la vista previa (`--ui-preview --studio-section NOMBRE`; sin hardware). `ui` pasó de 163 a 208 tests y el workspace está en verde. Cómo quedó:
- El panel tiene widgets propios (selector segmentado, lista, deslizador arrastrable, interruptor, botón) y cada uno pide la misma `Action` que el popover o la píldora: no se duplicó lógica. Los popovers siguen intactos hasta el bloque D.
- **Ajustes** añade el modo de vídeo (auto o comprimido), que el plan no nombraba, para que no desaparezca al quitar el popover. **Escenas** lista todo en línea (sin la vista «añadir fuente» del popover): escenas, nueva, borrar, capas con ojo y quitar, y las fuentes que se pueden añadir. **Grabación** lleva el interruptor de la repetición, su longitud, la calidad, guardar clip, grabar y la carpeta; el micrófono está en **Audio**. **Estadísticas** reutiliza las mismas filas y frases que el panel flotante (que sigue existiendo).
- Las alturas de los cuerpos son dinámicas (dependen de lo que hay que listar y de cómo se ajusta el texto) y solo se miden las secciones abiertas o en movimiento.
- Pendiente de la pausa: probarlo con la app real (clics, arrastrar el volumen, rueda con varias secciones abiertas) y decidir qué popovers sobran.

**Dónde nos quedamos (2026-11-13):** el bloque C está hecho, commiteado y subido; el usuario hace una pausa y lo probará con la app real (clics, arrastrar el volumen, rueda con varias secciones abiertas). Siguiente paso al volver: revisar eso, decidir qué popovers sobran y empezar el bloque D. Propuesta para D: quitar los popovers de Ajustes, Fuentes, Replay y Escenas y dejar la píldora corta (estado, volumen, sincronía, guardar clip, grabar, Estudio, pantalla completa); D-3 y D-4 (confirmar al borrar una escena y renombrarla) también.

**Pausa C:** revisar las seis secciones juntas; decidir qué popovers sobran.

## Bloque D — Limpieza de la píldora

| Tarea | Qué | Listo cuando |
|---|---|---|
| D-1 ✅ | Los botones de la píldora abren el panel en su sección (en vez del popover) | Test: clic en «escenas» abre Estudio en Escenas. Hecho con `Action::OpenStudio` (abre una vez y sale de pantalla completa) y `Controls::set_opens_panel`; los popovers siguen en el código, sin usarse, hasta D-2. El panel pide refrescar las listas de fuentes cuando Fuentes o Escenas están desplegadas |
| D-2 ✅ | Quitar los popovers migrados y su código muerto | Archivos más pequeños; tests actualizados. Se borraron los 4 popovers (ajustes, replay, fuentes, escenas: ~1.500 líneas), los flags `--open-settings/-replay/-sources/-scenes` (ahora `--studio-section NOMBRE`), 25 textos de i18n sin uso y los ~25 tests de popover; `ui_shots.ps1` usa las secciones del panel. Los botones de la píldora ya no se marcan como «abiertos» |
| D-3 ✅ | Borrar confirmación al eliminar una escena (límite conocido de E-3b) | Test del diálogo. El botón de borrar solo pregunta; la fila pasa a «¿Borrarla? [Cancelar] [Borrar]» y solo «Borrar» pide la acción. La pregunta se olvida al responder o al cambiar de escena |
| D-4 ✅ | Renombrar una escena desde la interfaz (límite conocido de E-3b) | Tests del editor de texto, del panel y del Core. Fila «Renombrar esta escena» (lápiz) que se convierte en un campo con cursor: Enter acepta, Esc o un clic fuera cancelan; máx. 30 caracteres y sin salirse del campo. Mientras se escribe, las teclas no activan atajos (F, Tab, flechas). `Action::RenameScene`, `clean_scene_name`, `TextKey`; la vista previa lleva dos escenas de ejemplo |

**Pausa D:** el modo Ver cambia de aspecto aquí (píldora más corta). Revisar con capturas nuevas y fijar la línea base.

## Bloque E — Calidad y cierre

| Tarea | Qué | Listo cuando |
|---|---|---|
| E-1 ✅ | Medir latencia con el panel abierto y cerrado (`--show-stats`, sin y con grabación) | Release, patrón de prueba, 4 tandas de 25 s alternando (`--log-stats` + `stats_summary.py`): latencia mediana 1,04–1,12 ms con el panel cerrado y 1,10 ms abierto; 0 frames saltados; GPU 0,12 ms/frame en ambos; CPU de un núcleo 9–12 % en todos (ruido entre tandas). Sin empeorar. **Pendiente con hardware:** repetir con la capturadora y grabando |
| E-2 ✅ | Ventana de 720p, 1080p y pantalla completa; escala 100 %, 125 %, 150 % | 18 capturas (6 secciones × 3 escalas, español, tema oscuro, con micrófono). Los textos caben en todas; solo se recorta «Modo del dis…» en Estadísticas a 150 % (queda como mejora menor). Pantalla completa no se captura con `--screenshot`: ahí el panel se oculta por regla y está cubierto por tests |
| E-3 ✅ (parcial) | Grabar con el panel abierto: el archivo no contiene el panel | `--test-pattern --record --open-studio` 12 s: el MP4 se crea (160 KB) y un fotograma extraído solo tiene el patrón, sin panel ni píldora. **No revisado:** las 3 pistas de audio (no hay ffmpeg en este equipo) ni la prueba con capturadora |
| E-4 ✅ | Actualizar `ARCHITECTURE.md`, `UI_PLAN.md` y este plan; guardar el estado en memoria | `UI_PLAN.md` y este plan al día; `ARCHITECTURE.md` no nombra popovers ni el panel, no hizo falta tocarlo; memoria actualizada |

**Pausa E:** revisión final del modo Estudio.

## Después

Con el panel hecho se retoma `CAPTURE_PLAN.md`: la prueba del morph con clics reales, **E-3c** (editor libre: mover y redimensionar capas sobre el video, lista de capas en la sección Escenas) y E-3d.

**Nuevo (2026-11-14):** la app también debe ser un capturador de pantallazos al nivel de la Herramienta Recortes de Microsoft. Plan aparte en `SNIP_PLAN.md`; su sección «Capturas» vivirá en este panel.

## Riesgos

1. **Rectángulo del video.** Hoy el renderer calcula el letterbox con la ventana entera; A-3 lo generaliza. Hay que cuidar que las capturas de pantalla (`--screenshot`) y el compositor no asuman la ventana completa.
2. **Texto y espacio.** 320 px con Inter 13 px obliga a revisar el largo de los textos en español (suele ser más largo que en inglés); B-1 y C-* lo comprueban con capturas.
3. **Dos caminos de código a la vez.** Entre los bloques C y D conviven popover y sección. Se acepta para poder comparar y revertir; D limpia.
