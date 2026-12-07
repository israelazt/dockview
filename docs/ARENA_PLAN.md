# Luminifex · Rediseño «Arena» (plan, 2026-12-06)

> Estado: **solo plan.** Lo escribe Opus a partir de `design/guia-de-rediseño.md` y las imágenes «Arena · …» de `design/`; lo ejecuta Sonnet. Las decisiones marcadas **(D)** esperan la confirmación del autor en la PAUSA 0 (sección 8); las demás están cerradas.
>
> Este plan **sustituye** a `docs/REDESIGN_PLAN.md` en todo lo visual (grises neutros, radios, sombras, Inter, barra lateral, franja de atajos). Lo que aquel plan hizo en la ventana (sin decoraciones, arrastre, redimensionado, menú del sistema) se conserva.

---

## 1. Resumen

**Qué cambia.** Toda la interfaz de Luminifex pasa al estilo Arena: rectángulos rectos sin radios ni sombras, la paleta de la sección 5.1 de la guía, tipografía Saira Condensed, iconos Lucide, medidas en rem (1rem = 16 px lógicos), una cabecera única con los cuatro modos marcados con una barra de 4 px, avisos invertidos, aviso de fallo ámbar, ocultación por desplazamiento, foco de teclado visible y tema claro completo. Las cuatro pantallas se recomponen como en las imágenes: Visor (juego a toda la ventana), Creador (fuentes separadas y pantalla completa), Estudio (escenas, imagen, capas y pie) y Ajustes.

**Cuántas fases.** 13: la 0 (preparación, sin cambios visibles) y las 12 que propone la guía. Cada fase son 1 a 4 bloques; cada bloque es un commit; cada fase acaba en una **pausa** en la que Sonnet enseña la pantalla al autor.

**Qué queda fuera.** Cualquier función nueva o cambio en captura, codificación, grabación, replay, emisión, formatos, archivos, ajustes guardados, valores predeterminados o atajos existentes. Las ideas no aprobadas de la sección 7 de la guía. Exponer los nombres accesibles a Narrador (necesitaría `accesskit`, una dependencia nueva: ver sección 8). El logo definitivo.

---

## 2. Cómo se trabaja (Sonnet: léelo entero antes del primer bloque)

1. Lee la skill `fexarium-rust`, `ARCHITECTURE.md`, `design/guia-de-rediseño.md` entera y este plan entero. Mira las imágenes **«Arena · …»** de `design/` (no las «A · Sala», «B · Instrumento» ni «C · Arena»: son exploraciones antiguas con diagonales).
2. Al empezar cada sesión: `git status`, `git log --oneline -15` y la sección **Estado** (al final). El siguiente bloque es el primero sin ✅.
3. **Un bloque = un commit + push** a `migration/rust`, en orden. Mensajes en inglés con el estilo de `git log` (`feat(ui): …`, `refactor: …`) y la línea `Co-Authored-By` que te dé el sistema. Los archivos se añaden por su nombre, nunca `git add -A`.
4. **Comprobación base (CB)**, en verde antes de cada commit, con `LUMINIFEX_NO_HARDWARE=1`:
   ```
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -j 4 -- -D warnings
   cargo test --workspace -j 4
   ```
5. **Capturas (CAP)**, en cada bloque que cambie algo visible: `cargo build -p luminifex` y `tools\ui_shots.ps1 -Out design\shots\<bloque>` (el guion lo deja preparado el bloque 0.1). Solo usa el patrón de prueba (`--test-pattern --ui-preview`), **nunca las capturadoras**. Compara a ojo con la imagen Arena de esa pantalla y escribe en «Estado» qué difiere y por qué.
6. **Las decisiones están tomadas: no las cambies.** No elijas colores, medidas, textos ni sitios: están aquí. Si un paso es imposible, contradice el código, necesita una decisión que el plan no da, o algo falla dos veces igual: **para**, escribe en «Estado» `Bloqueo (fecha, bloque): qué se intentó, qué salió, opciones` y avisa al autor. No improvises.
7. **Regla de alcance** (guía, §1): conecta la interfaz nueva con lo que ya existe; **no reescribas** servicios, `Core::apply` ni el grabador. Si la app y la guía difieren en una función, **manda la app**: adapta el texto o el control y anótalo en «Estado». Si el diseño enseña algo que la app no hace, **no se desarrolla**: se anota. Si la app hace algo que el diseño no enseña, **no se quita**: va al sitio que da el inventario (§3.6). Un error que no es de la interfaz se anota, no se arregla.
8. **Si un dato no está en el `Model`**, se añade con una función `*_view` en `luminifex-core/src/core/` que lo lea de un servicio que ya lo tenga (es conectar, no desarrollar). Si ningún servicio lo tiene, **no se muestra** y se anota: nunca se inventa.
9. **No relajes ni borres una prueba para que pase.** Las únicas pruebas que pueden cambiar son las que cada bloque nombra en «Pruebas que cambian»; si otra falla, es un bloqueo.
10. Sin dependencias nuevas de Cargo. Textos nuevos en `i18n` (inglés y español, de tú). Nada de lógica en el binario. Límite de 400 líneas por archivo (guarda de `architecture.rs`): lo nuevo va en archivos nuevos.
11. **🖥 / 👤**: lo que necesita capturadoras, GPU o la app real lo hace el autor (👤). Apúntalo en «Estado» como `pendiente 👤: …` y sigue.
12. Al terminar un bloque, en el mismo commit: márcalo ✅ aquí y escribe en «Estado» las pruebas nuevas y lo que queda `pendiente de ver`. Al terminar una fase: **para**, enseña las capturas al autor y resume en 5 líneas qué cambió y qué debe mirar.

---

## 3. Estado actual (lo averiguado, 2026-12-06)

### 3.1 El framework y cómo dibuja

- **Interfaz propia en modo inmediato** (`crates/luminifex-ui`, `Ui` en `lib.rs`): cada fotograma se construye desde el `Model` y devuelve `Action`s y una lista de vértices (`domain::draw::Vertex`) que el binario manda a Direct3D 11 (`luminifex-platform/src/render`, `ui_gpu`). No hay retained mode ni DOM.
- **Formas:** un solo primitivo, el rectángulo con radio por SDF: `Ui::rect(r, radius, color)`, `Ui::panel(r, radius, fill, border, border_width)`, `Ui::outline(r, width, color)` y `Ui::shadow(r, radius, blur, color)`. Todo eje-alineado: **no existe ninguna forma inclinada**. Con `radius = 0.0` sale un rectángulo recto. Un círculo es un rect con `radius = lado/2`.
- **Borde de un solo lado (la barra de 4 px):** no existe; se dibuja como **un rectángulo de 4 px de alto pegado al borde inferior** de la pieza (decisión F3).
- **Texto:** cosmic-text (`text.rs`) con fuentes incluidas con `include_bytes!` y un atlas de glifos. `TextStyle { size, weight, tabular }` (`tabular` activa `tnum`). Pesos hoy: `Regular`, `Medium`, `SemiBold` de **Inter**.
- **Iconos:** Lucide como fuente (`assets/fonts/lucide.ttf`, cortada por `tools/subset_fonts.py`), dibujados con `Ui::icon(glyph, cx, cy, size, color)`. Las constantes están **repartidas** en 11 archivos (`controls/consts.rs`, `rail.rs`, `studio/*.rs`, `hud.rs`, `snip.rs`, `source_picker.rs`), lo que incumple la regla de un solo `icons.rs`.
- **Imágenes:** la interfaz **no puede pintar imágenes** (solo quads y glifos). El vídeo y la vista de la cámara los pinta el renderizador **debajo** de la interfaz, en el rectángulo que le da el binario (`shell/present.rs`, `shell/camera_view.rs`, `platform/render/inset.rs`), y por eso no entran en grabaciones ni emisión.
- **Animación:** `motion.rs` (`smooth`, `ease_out_cubic`, `lerp_color`); el binario sabe si Windows tiene las animaciones activadas (`os::system_animations_enabled`, `Shell.animations`). La barra se oculta a los 3 s (`controls/consts.rs: IDLE_HIDE_SECS`) **desvaneciéndose**, y el cursor se oculta con ella (`shell/pointer.rs`).
- **Foco de teclado:** **no existe.** Ningún control recibe foco ni se activa con el teclado.

### 3.2 Dónde viven colores, fuentes y textos

| Qué | Dónde | Cómo cambia de tema |
|---|---|---|
| Colores | `luminifex-domain/src/theme.rs`: `Theme` con 22 campos (`surface`, `text`, `accent`, `brand`…) y grises neutros `G0`–`G5` | `ThemeMode::{Auto,Dark,Light}` (guardado) → `resolve(system)` → `Theme::for_appearance` |
| Medidas | `luminifex-domain/src/design.rs` (radios 16/10/8, ventana mínima 960 × 540), `window_chrome.rs` (barra 34, fila 44, franja 30, barra lateral 52), y constantes sueltas en cada archivo de `ui` | — |
| Fuentes | `luminifex-ui/assets/fonts/` (Inter ×3, Lucide), cortadas en la raíz, completas en `full/` | — |
| Textos | `luminifex-domain/src/i18n.rs`, macro `strings!` (≈290 claves, inglés y español en la misma línea) | `LangMode::{Auto,En,Es}` |
| Marca | `luminifex-domain/src/brand.rs`: `APP_NAME`, `VERSION`, `version_label("D3D11")` | — |

### 3.3 Código común con otras apps Fexarium

No hay crates compartidos: `FEXARIUM_PLAN.md` (fexarium-kit / fexarium-ui) está **en pausa** desde 2026-11-16. **Decidido por el autor (2026-12-06):** los tokens y componentes Arena viven en Luminifex, **listos para mover** (ver F14).

### 3.4 Convenciones

- Capas `domain` ← `platform` / `core` / `ui` ← binario; guardas en `crates/luminifex-domain/tests/architecture.rs` (dependencias, 400 líneas, `println!`, y `a_mode_of_the_interface_never_reaches_into_another` con `MODE_MODULES`).
- Pruebas con nombre de frase; `Rig` de `luminifex-core/src/testing/` para lo que cambia `Core`.
- Capturas deterministas: `--test-pattern --ui-preview --theme … --lang … --scale … --screenshot <png>`; `tools/ui_shots.ps1` y `tools/ui_compare.py` (píxel a píxel, hoy a 1280 × 720).
- Medida de latencia (de `CREATOR_PLAN.md`, D-7): `target/release/luminifex.exe --video UGREEN --log-stats measurements/<n>.csv --stats` y `python tools/stats_summary.py measurements/<n>.csv 15 105`.
- Planes en español con bloques atómicos, «Estado» fechado y pausas (`CREATOR_PLAN.md` es el modelo de este).

### 3.5 Lo que se resolvió mirando la app (guía §10.6)

| # | Pregunta | Respuesta (código, 2026-12-06) | Consecuencia en el diseño |
|---|---|---|---|
| 1 | ¿El audio del juego va aparte? | **Sí.** Una toma es una carpeta: `juego.mp4` (vídeo sin audio), `audio-juego.wav`, `camara.mp4`, `audio-mic.wav` y `toma.json` (`CREATOR_PLAN.md`). Con un monitor como fuente no hay `audio-juego.wav` (D11) | Con las tres fuentes son **4 archivos**, no 3. El resumen y los avisos cuentan los archivos multimedia reales (F20) |
| 2 | Resolución, fps y formato | Juego: la de la fuente, como mucho 60 fps (D19), H.264 en MP4 fragmentado. Cámara: entera, NV12 → H.264 a 20 Mbps (D15). WAV para los sonidos | No se muestra: no está en el diseño. No cambia |
| 3 | Nombre del micrófono y dónde se elige cada dispositivo | `MicView` no lleva el nombre (solo `state` y `level`); se elige con `Action::SelectMic(usize)` en la sección Audio del Estudio. La cámara, con `SelectCamera(Option<usize>)` en la lista de fuentes del Creador. La consola, con la lista de fuentes (capturadoras, pantallas, ventanas) | El nombre del micrófono se añade al modelo (regla 8). Cada ficha del Creador abre su propia lista (F22) |
| 4 | Paneles Grabación y Emisión del Estudio | Grabación: replay (encendido, duración, memoria, calidad, carpeta), guardar y grabar. Emisión: servidor, clave, fps, kbps, estado, salud | No están en el diseño: van a «Más del Estudio» (F23) |
| 5 | Barra de iconos izquierda del Estudio (`rail.rs`) | Atajos a las secciones Fuentes, Audio, Estadísticas y Escenas del panel, y «Abrir registro» | La barra desaparece; cada destino tiene sitio nuevo (inventario B) |
| 6 | Cambiar de modo o cerrar mientras se graba/emite | R3: cambiar de modo **no** para nada. Cerrar con «Seguir en la bandeja» oculta la ventana y todo sigue | No cambia. El header avisa «en directo» fuera del Estudio (F18) |
| 7 | Fuente desconectada que vuelve a media toma | D10/D14: la toma sigue; el vídeo queda congelado y se reanuda; la cámara se graba desde que vuelve y `toma.json` lo dice | El aviso de fallo desaparece al volver (E-1: «un fallo cuenta tras 1 s y se va al momento») |
| 8 | ¿El vídeo llena recortando o con bandas? | Se ve **entero, con bandas** (el renderizador ajusta la imagen dentro del rectángulo) | Se conserva. Las bandas son `tras-video` (#05090D) |
| 9 | Errores de disco o guardado | `TakeTrouble::{Game, Mic, Camera, GameSound, Disk}` (`take_trouble.rs`) y la insignia ámbar de `rec.rs` (E-2) | Se muestran como **aviso de fallo** (F21). No se crean detecciones nuevas |

Otros hechos que el plan usa:
- `rec::clock_label` ya escribe `MM:SS` y `H:MM:SS` desde una hora: **las duraciones largas se muestran `1:15:30`** (pregunta 4 de la guía, cerrada).
- `RecView` no tiene «tiempo que queda» para la grabación del Estudio; la toma sí (`Key::TakeTimeLeft`). En el Estudio no se muestra (regla 8).
- No hay acción de volumen del micrófono: en el pie del Estudio el micrófono es un **interruptor**, no un deslizador.
- Borrar escena ya pide confirmación (`Key::SceneDeleteAsk`, «¿Borrarla?»).
- `--studio-section settings` ya no abre Ajustes; no hay forma de abrir un modo desde la línea de órdenes (lo añade 0.1).

### 3.6 Inventario (para la PAUSA 0)

**A. Funciones que encajan en el diseño y dónde van**

| Función (código) | Sitio Arena |
|---|---|
| Modos `AppMode::ALL` y `Action::GoTo` | Cabecera, enlaces de modo |
| Minimizar / maximizar-restaurar / cerrar, arrastre, doble clic, menú del sistema (`window_chrome.rs`) | Pieza derecha y zona libre de la cabecera |
| Estado del codificador, pérdidas/s (`NavView`), fps/ms del Estudio (`studio_status.rs`) | Estado técnico de la pieza derecha |
| Pantalla completa (`ToggleFullscreen`, `F`, `F11`, `Esc`) | Visor: pieza principal. Creador: botón sobre la consola, «Jugar y grabar», «Salir [F]» |
| Volumen (`SetVolume`, rueda, `↑` `↓`) | Visor, pieza derecha; Estudio, pie (Juego) |
| Foto (`C`) | Visor, «Foto [C]» |
| Grabar toma (`ToggleRecord` en el Creador) | «Solo grabar», «Jugar y grabar», «Grabar todo», «Detener» |
| Guardar clip (`SaveReplay`, global `Ctrl+Alt+S`) | Creador y Estudio, «Guardar clip» |
| Micrófono (`ToggleMic`) | Ficha Micrófono del Creador; pie del Estudio |
| Cámara (`SelectCamera`, `ToggleCameraView`, `CameraDelay`, guía 9:16) | Ficha Cámara del Creador y monitor en pantalla completa |
| Medidor del micrófono (`MicView.level`) | Barras de la ficha Micrófono |
| Fallos de la toma (`TakeTrouble`) | Aviso de fallo |
| Escenas: lista, crear, renombrar, borrar con confirmación, atajos | Columna Escenas |
| Capas: visibilidad, candado, elegir, subir/bajar/quitar, arrastrar | Columna Capas |
| Añadir fuente a una escena | «+ Añadir fuente» |
| Transición Suave/Corte y 0,2/0,4/0,8 s (`canvas_bar.rs`) | Barra bajo la imagen |
| Editor de capas, Imán, Cuadrícula, Ajustar, `Ctrl+Z` | «Mover capas» → barra «Colocar» |
| Grabar (MP4 del Estudio), Emitir (`ToggleStream`) | Pie del Estudio |
| Calidad, modo de vídeo, tema, idioma, bandeja (`SettingsAction`) | Ajustes |
| Lista de atajos reales (`strip.rs`) y versión (`brand::version_label`) | Panel Atajos de Ajustes |

**B. Funciones que el diseño no muestra, con su sitio propuesto** (D: el autor confirma en la PAUSA 0)

| # | Función | Propuesta |
|---|---|---|
| B1 | Lecturas del HUD (`H`, ajuste guardado `hud`): fuente, latencia, fps, pérdidas, RAM, CPU, GPU | Se quedan en Visor y Creador como una fila de piezas `panel-visor` de 3rem bajo la cabecera, a 2rem del borde izquierdo, texto 1rem 600; se ocultan con los controles. `H` y el ajuste no cambian |
| B2 | Elegir la fuente principal desde la tarjeta de fuente del HUD (`source_picker.rs`) | Se queda en esa pieza del HUD (B1), con la lista restilizada (filas de 3rem, la elegida con fondo `panel2` y barra de 4 px) |
| B3 | Panel «Salud del pipeline» y estadísticas (`I`) | Sección **Datos** de «Más del Estudio» (F23); `I` abre el Estudio en Datos (como pedía `MODES_PLAN.md`) |
| B4 | Selector de duración del clip (chip − / + del Creador) | Sección **Grabación** de «Más del Estudio», junto a la duración del replay. El Creador muestra la duración real en «Guardar clip» |
| B5 | Retraso de la cámara (− / +) y guía 9:16 | Lista de la ficha Cámara (F22): bajo las cámaras, «Retraso» con `minus` / `plus` y «Guía 9:16» como interruptor «Sí / No» |
| B6 | Ocultar la vista de la cámara (`ToggleCameraView`) | En pantalla completa, el elemento «Cámara» de la pieza de estado es un botón que muestra u oculta el monitor (nombre: «Mostrar/Ocultar monitor de cámara») |
| B7 | Medidor del sonido del juego (franja del Creador) | Barra de 0.5rem de alto en `acento-texto` al pie de la vista de la consola, ancho proporcional al nivel real |
| B8 | Tiempo que queda de toma y aviso de poco espacio (E-2) | Ayuda de «Solo grabar» en reposo: «Quedan {t}, Ctrl+Alt+R» (en `alerta-texto` si es poco). Poco espacio a media toma: aviso de fallo «Queda poco espacio» |
| B9 | Indicador pequeño de grabación con todo oculto (`rec.rs`) | **(D)** Se conserva: pieza `panel-visor` de 3rem arriba a la izquierda (2rem del borde superior) con el punto `punto-grabar` de 1rem y el reloj 1rem tabular. Si hay un fallo, lo sustituye el aviso de fallo |
| B10 | Sincronía de audio (`SetSync`, `←` `→`), dispositivos de entrada y de micrófono | Sección **Audio** de «Más del Estudio» |
| B11 | Fuente principal en el Estudio (sección Fuentes) | Sección **Fuente principal** de «Más del Estudio» |
| B12 | Configuración de la grabación y del replay | Sección **Grabación** de «Más del Estudio» |
| B13 | Configuración de la emisión (servidor, clave, fps, kbps, salud) | Sección **Emisión** de «Más del Estudio». Sin clave, «Emitir» dice «Configura la emisión» y al pulsarlo abre esa sección |
| B14 | Subir, bajar y quitar capa; asa de arrastre | Solo con «Mover capas» activo: en cada fila, botones de 3 × 3rem `chevron-up`, `chevron-down`, `x` («Subir/Bajar/Quitar [capa]») y el asa `grip-vertical` |
| B15 | Abrir el registro (`rail.rs`, `terminal`) | Ajustes, grupo Aplicación: fila «Registro de la app» con botón «Abrir» |
| B16 | Escena activa y estado de la emisión (franja `studio_status.rs`, «Sin emitir / En directo» de la fila) | La escena se ve en la lista. «En directo» se añade al estado técnico de la cabecera en todos los modos mientras se emite |
| B17 | Tiradores de los lados en el editor (8, no 4) | **Se conservan los 8** (redimensionar en un eje es una función); todos cuadrados de 1rem en `acento` |
| B18 | Herramienta de pantallazos (`snip.rs`) y tooltips (`tooltip.rs`) | Se restilizan en la fase 12 con los tokens (sin cambiar su comportamiento) |
| B19 | Avisos de error que no son fallos de toma (`ToastKind::Error`) | Aviso breve, igual que los demás (el texto dice qué pasa) |

**C. Elementos del diseño sin función detrás**

| # | Elemento | Qué se hace |
|---|---|---|
| C1 | «No se graba» en la ficha **Consola** | **(D)** El vídeo del juego siempre se graba en una toma. La ficha no lleva interruptor: pieza fija de 10 × 3rem, fondo `panel2-creador`, texto «Siempre se graba», sin foco ni clic |
| C2 | «No se graba» en la ficha **Cámara** | **(D)** Se hace con lo que existe: «No se graba» = elegir «Sin cámara» (`SelectCamera(None)`); con «Sin cámara», «No se graba» abre la lista de cámaras de la ficha |
| C3 | Volumen del micrófono (deslizador del pie del Estudio) | No existe: el micrófono es un interruptor «Activo / Apagado» |
| C4 | «Quedan 11 min» en Grabar del Estudio | No hay dato: la ayuda dice «Ctrl+Alt+R» (el atajo real) |
| C5 | «Nueva escena abre directamente la elección de fuente» | Si hoy no lo hace: es navegación de interfaz (tras crear, la columna derecha muestra la lista de «Añadir fuente»). Se hace en 7.2 |
| C6 | «Necesitas al menos una escena» | Si la app deja borrar la última, **manda la app** y se anota. Si no, el botón Borrar dice ese texto como aviso breve |
| C7 | Contenido de muestra (paisaje, retrato, nombres, `[TU MICRÓFONO]`, «120 fps, 2.6 ms», «Quedan 11 min», «0 pérdidas/s») | No llega a la app: todo sale del `Model` |

---

## 4. Decisiones (cerradas)

| # | Decisión | Motivo |
|---|---|---|
| F1 | **Tokens Arena en `Theme`** (domain): un campo por token de la guía, nombres en inglés (tabla de §5.1). Los campos antiguos se mantienen **mientras dure la migración**, cada uno apuntando a un token Arena (tabla de §5.1), y se borran en 12.3 | Toda la app cambia de color en un bloque y compila; cada fase deja de usar los nombres viejos; al borrarlos, el compilador prueba que no queda ninguno |
| F2 | **Radios a cero y sin sombras desde la fase 1**: `RADIUS_*` = 0.0 y `Ui::shadow` no dibuja nada. En 12.3, `Ui::rect` y `Ui::panel` pierden el parámetro de radio y `Ui::shadow` desaparece | Se ve recto enseguida; al final la firma impide volver a redondear |
| F3 | **Barra de 4 px = rectángulo de 4 px** pegado al borde inferior de la pieza, dentro de su alto (el alto no cambia). Inactiva: no se dibuja (equivale a transparente) | No existe borde de un lado; así la altura nunca salta |
| F4 | **Un único círculo permitido**: `Ui::disc(cx, cy, diameter, color)` (rect con radio = diámetro/2), usado **solo** por el icono de grabar en reposo (`circle` relleno). Una guarda lo comprueba (12.3) | La guía pide `circle` relleno; la fuente solo trae el trazo |
| F5 | **Saira Condensed** 500, 600, 700 y 800 (estáticas, OFL) de `google/fonts` (`ofl/sairacondensed/`), apuntando el commit en `THIRD_PARTY.md`, cortadas con `subset_fonts.py`. `Weight` pasa a `Medium`, `SemiBold`, `Bold`, `ExtraBold`. **Inter Regular cortada se queda solo como respaldo** de los caracteres que Saira no tiene (griego, cirílico en títulos de ventana). Arial Narrow no se incluye (no se puede redistribuir) | Fuente incluida, no descargada; los títulos de ventana en otros alfabetos siguen leyéndose |
| F6 | **Cifras de ancho fijo**: `tabular` sigue pidiendo `tnum`. Si Saira Condensed no tiene `tnum` (lo comprueba 1.2), los textos tabulares se dibujan cifra a cifra en celdas del ancho de «0» (`Ui::text` con `tabular`) | La guía lo exige para relojes y porcentajes |
| F7 | **Iconos Lucide** desde la fuente ya incluida; todos los códigos en **`luminifex-ui/src/icons.rs`** (equivalencias en §5.6). El `square` relleno de grabar en marcha es un `Ui::rect` blanco de 32 px con el glifo `square` encima; el `circle` relleno, `Ui::disc` + glifo | Regla 13 de la skill; colorear y rellenar sin SVG |
| F8 | **Logo: «L» recta** (autor, 2026-12-06): dos rectángulos `acento` en un cuadro de 32 × 32 px: trazo vertical 8 × 32 px a la izquierda y trazo horizontal 32 × 8 px abajo. En `arena/logo.rs` | El renderizador no pinta imágenes; se sustituye cuando haya logo definitivo |
| F9 | **Medidas**: `design::rem(n) = n * 16.0` lógicos; el binario ya multiplica por la escala de Windows. Escalas como constantes (§5.2). Trazos con nombre: `BAR = 4.0`, `FOCUS = 4.0`, `EDIT_FRAME = 3.0`, `FIELD_BORDER = 2.0`, `LIFT = 4.0`, `NUDGE = 6.0` | Una sola fuente de medidas; respeta 125 % y 150 % |
| F10 | **Ocultación** (`arena/autohide.rs`, una sola para Visor, Creador a pantalla completa y cabecera): 3 s sin movimiento; se mantiene visible mientras se arrastra un deslizador, el foco de teclado está dentro o (Visor) no hay señal. Se oculta **desplazándose** fuera de la ventana hacia su borde más cercano en 220 ms con `cubic-bezier(.2,.9,.2,1)`; sin opacidad. Oculto: sin clics ni foco; el cursor se oculta (como hoy) | Guía §5.4 y §5.5 |
| F11 | **Aviso breve** (`arena/toast.rs`, sustituye `toast.rs`): pieza centrada a 6rem del borde superior, alto mínimo 4rem, padding `1rem 2rem`, fondo `texto`, texto `fondo` 2rem 800 (sin mayúsculas). Dura **2,6 s si el modo base es el Creador y 2,2 s en los demás**. Aparece y se va **sin animación** (sin transparencias). Uno nuevo sustituye al anterior. No recibe clics ni foco | Guía §5.4 |
| F12 | **Aviso de fallo** (`arena/fault.rs`): pieza `fallo` (#FFB45C) pegada al borde izquierdo, a 2rem bajo la cabecera (o del borde superior si la cabecera está oculta), padding `1rem 2rem`, título 2rem 800 y línea 1.25rem 600, ambos `#2B1600`. Visible aunque los controles estén ocultos. Mientras dure el fallo (lo dice `TakeTrouble`) | Guía §6.2 |
| F13 | **Foco de teclado** (`arena/focus.rs`): cada control enfocable se registra en el fotograma (orden de dibujo) con su rectángulo y su nombre accesible. **`F6` entra y sale** del foco de la interfaz; con foco dentro, `→`/`↓` van al siguiente y `←`/`↑` al anterior; sobre un deslizador, `←`/`→` cambian su valor con el paso de la rueda y `↑`/`↓` mueven el foco; `Enter` y `Espacio` pulsan; `Esc` sale. **Fuera del foco, todas las teclas hacen lo de hoy.** **`Tab` sigue abriendo el Estudio** (autor, 2026-12-06). El foco se dibuja como contorno **interior** de 4 px del color del texto del propio control | Todo usable con teclado sin cambiar un atajo |
| F14 | **Dónde viven** (autor, 2026-12-06): tokens en `luminifex-domain` (`theme.rs`, `design.rs`), componentes en `luminifex-ui/src/arena/`. **`arena/` no puede importar nada de los modos ni nombrar «Luminifex»**: recibe textos ya traducidos y datos neutros. Una guarda lo comprueba (1.3) | Se moverá tal cual a `fexarium-ui` cuando se retome `FEXARIUM_PLAN.md` |
| F15 | **Movimiento**: `motion::cubic_bezier(0.2, 0.9, 0.2, 1.0, t)` exacta (Newton + bisección). Botón grande con el cursor encima: sube 4 px en 120 ms; la pieza principal del Visor avanza 6 px a la derecha; al pulsar vuelve a su sitio. Control pequeño con el cursor encima: opacidad 75 % (`Ui::set_opacity`). Con las animaciones de Windows apagadas, todo inmediato | Guía §5.5. Solo se redibuja mientras algo se mueve: no toca la latencia |
| F16 | **Opciones contiguas**: elegido = fondo `acento`, texto `tinta-acento` **800**; no elegido = fondo `panel2` del modo, texto `texto` **600**. El peso es la «forma» que acompaña al color | «El color nunca informa solo» |
| F17 | **Deshabilitado**: mismo fondo, texto `texto-sec`, sin hover, sin clic, sin foco | La guía no lo define; es lo mínimo legible |
| F18 | **Estado técnico de la cabecera**, en 1rem `texto-sec`, con datos reales: Visor, Creador y Ajustes: «{codificador} listo / activo, {n} pérdidas/s» (o «Sin codificador»); Estudio: «{fps} fps, {ms} ms, {n} pérdidas/s». Visor sin señal: «Esperando señal». Mientras se emite, se añade «, en directo». Un dato desconocido se omite | Guía §5.4; reutiliza `NavView` y `studio_status.rs` |
| F19 | **Cabecera**: la barra de título (34 px) y la fila de pestañas (44 px) se funden en una cabecera de **4rem**; desaparecen la barra lateral (52 px) y la franja de atajos (30 px). La zona de arrastre es toda la franja superior de 4rem salvo enlaces y botones | Guía §5.4 |
| F20 | **Cuenta de archivos** (función pura `take::media_files(&plan) -> u8` o la que ya exista en `take.rs`): vídeo del juego (siempre) + sonido del juego (si la fuente lo da) + cámara (si hay una elegida) + micrófono (si está encendido). `toma.json` no cuenta. Textos: «1 archivo», «{n} archivos separados» | Regla de la guía: el número real |
| F21 | **Textos del fallo** (`luminifex-domain/src/take_words.rs`, nuevo): título por fuente con concordancia («Consola desconectada», «Cámara desconectada», «Micrófono desconectado», «Sonido del juego perdido», «Queda poco espacio») y línea con **solo las fuentes que siguen grabando de verdad**: «La consola y la cámara siguen grabando», «La consola sigue grabando», «No queda nada grabando»; para Disco, «Libera espacio: la grabación sigue» | Guía §6.2 |
| F22 | **Elegir dispositivo en el Creador**: pulsar el nombre de origen de una ficha (botón de texto) sustituye la vista previa de **esa ficha** por la lista de sus dispositivos (filas de 3rem; la elegida con `panel2-creador` y barra de 4 px) y «Volver». Consola: capturadoras, pantallas y ventanas. Cámara: cámaras y «Sin cámara», más retraso y guía 9:16 (B5). Micrófono: micrófonos | Mismo patrón que «+ Añadir fuente» del Estudio |
| F23 | **«Más del Estudio»**: junto al título CAPAS, un botón de 3 × 3rem con `sliders-horizontal` (nombre «Más opciones del Estudio») sustituye la lista de capas por cinco filas de 4rem: Fuente principal, Audio, Grabación, Emisión, Datos. Elegir una muestra su contenido actual restilizado en la columna, con «Volver a las capas» arriba | Mismo patrón que «+ Añadir fuente»; nada ocupa sitio fijo |
| F24 | **Deslizador**: pista de 0.5rem de alto (llena: `acento-texto`; vacía: `panel2` del modo), mando rectangular de 1rem × 2rem en `acento-texto`; área pulsable de 3rem de alto. Valor en 1.25rem 600 tabular | Sin redondeos; la imagen lo dibuja redondo |
| F25 | **Cadenas**: el contenido de `strings!` pasa a `luminifex-domain/src/i18n/strings.rs` (solo la tabla), con una excepción con motivo en la guarda de tamaño («es una tabla de datos») | Arena añade ≈120 textos y `i18n.rs` ya va cerca del límite |
| F26 | **Capturas de referencia** a 1440 × 810 (Ajustes 1440 × 900), en oscuro y claro, español e inglés, escala 1, 1.25 y 1.5, en `design/shots/`, solo en local (`design/` está en `.gitignore`; `ui-previews/` queda como histórico) | Guía §9 |

---

## 5. Tokens y componentes

### 5.1 Colores (`theme.rs`)

`Theme` gana estos campos. Valores exactos de la guía; ninguno más.

| Campo | Token | Oscuro | Claro |
|---|---|---|---|
| `bg` | `fondo` | `#0A121A` | `#D5E0E6` |
| `panel` | `panel` | `#142230` | `#FFFFFF` |
| `panel_viewer` | `panel-visor` | `#0D1822` | `#FFFFFF` |
| `panel2_creator` | `panel2-creador` | `#0E1923` | `#E6EDF1` |
| `panel2_studio` | `panel2-estudio` | `#22364A` | `#BFCFD8` |
| `stripe` | `franja` | `#101C27` | `#C6D4DC` |
| `ink` | `texto` | `#F2F8FB` | `#0D1A24` |
| `ink_dim` | `texto-sec` | `#A3B4C0` | `#465663` |
| `accent_ink` | `acento-texto` | `#00E5A8` | `#00583F` |
| `field_border` | `borde` | `#7C90A0` | `#5C6E7B` |
| `alert_ink` | `alerta-texto` | `#FFB45C` | `#8A3B00` |
| `accent` | `acento` | `#00E5A8` | `#00E5A8` |
| `on_accent` | `tinta-acento` | `#04231A` | `#04231A` |
| `rec` | `grabar` | `#C9302A` | `#C9302A` |
| `rec_dot` | `punto-grabar` | `#F0473C` | `#F0473C` |
| `fault` | `fallo` | `#FFB45C` | `#FFB45C` |
| `on_fault` | texto del fallo | `#2B1600` | `#2B1600` |
| `dot_off` | `punto-desconectado` | `#E08A1E` | `#E08A1E` |
| `dot_ready` | `punto-listo` | `#00A87B` | `#00A87B` |
| `behind_video` | `tras-video` | `#05090D` | `#05090D` |
| `on_rec` | texto sobre `grabar` | `#FFFFFF` | `#FFFFFF` |

Método `Theme::panel2(mode: AppMode) -> Color`: `panel2_creator` en Creador, `panel2_studio` en los demás.

**Campos antiguos durante la migración** (se borran en 12.3): `surface`, `surface_solid`, `chrome`, `chip` → `panel`; `backdrop` → `bg`; `border` → `field_border`; `text` → `ink`; `text_dim` → `ink_dim`; `accent` (viejo) se renombra: el campo `accent` pasa a ser el token `acento` y los usos de «acento como texto» se cambian a `accent_ink` en el mismo bloque (lista en 1.1); `brand` → `accent`; `on_brand` → `on_accent`; `live` → `dot_ready`; `error` → `alert_ink`; `warn` → `alert_ink`; `track` → `panel2_studio`; `segment_track` → `panel2_studio`; `segment_active` → `accent`; `hover` → `ink` con alfa 0.0 (no se dibuja); `shadow`, `chrome_line`, `chip_line` → alfa 0.0. Se borran `grey::G0`–`G5` y `BRAND_DARK`.

**Pruebas de contraste** (sustituyen a las de los grises): en ambos temas, ≥ 4,5:1 para `ink` y `ink_dim` sobre `bg`, `panel`, `panel_viewer` y el `panel2` de cada modo; `accent_ink` sobre `bg` y `panel`; `alert_ink` sobre `panel`; `on_accent` sobre `accent`; `on_rec` sobre `rec`; `on_fault` sobre `fault`; `bg` sobre `ink` (aviso breve). Si alguna no llega, **no se cambia ningún valor**: es un bloqueo para el autor.

### 5.2 Escala (`design.rs`)

```rust
pub const REM: f32 = 16.0;
pub const fn rem(n: f32) -> f32 { n * REM }
pub const SPACE: [f32; 5] = [0.5, 1.0, 2.0, 3.0, 4.0];      // padding, margin, gap
pub const SHIFT: [f32; 2] = [6.0, 8.0];                       // desplazamientos grandes
pub const CONTROL_COMPACT: f32 = 3.0; pub const CONTROL_MEDIUM: f32 = 4.0; pub const CONTROL_MAIN: f32 = 6.0;
pub const TEXT: [f32; 6] = [1.0, 1.25, 1.5, 2.0, 3.0, 6.0];
pub const ICON: f32 = 24.0; pub const ICON_LARGE: f32 = 32.0; // px lógicos
pub const DOT: f32 = 1.0;                                     // rem
pub const BAR: f32 = 4.0; pub const FOCUS: f32 = 4.0; pub const EDIT_FRAME: f32 = 3.0;
pub const FIELD_BORDER: f32 = 2.0; pub const LIFT: f32 = 4.0; pub const NUDGE: f32 = 6.0;
pub const MOTION_SHOW_MS: u32 = 220; pub const MOTION_HOVER_MS: u32 = 120;
pub const IDLE_HIDE_SECS: f32 = 3.0;
pub const TOAST_CREATOR_SECS: f32 = 2.6; pub const TOAST_SECS: f32 = 2.2;
```

`MIN_WINDOW` se recalcula en 12.2 (la prueba que lo comprueba se reescribe con la cabecera de 4rem y sin barra lateral ni franja). Los radios `RADIUS_*` valen 0.0 desde 1.1 y se borran en 12.3.

### 5.3 Tipografía (`arena/type_scale.rs`)

Constantes `TextStyle` con nombre; ninguna otra en el código Arena.

| Constante | Uso | Tamaño | Peso | Forma |
|---|---|---|---|---|
| `DISPLAY` | Titular de Ajustes, «SIN SEÑAL» | 6rem, interlineado 0.9, espaciado −0.01em | ExtraBold | Mayúsculas |
| `PRIMARY` | Acción principal | 3rem | ExtraBold | Mayúsculas, una línea |
| `SECTION` | Títulos de sección y acciones grandes | 2rem | ExtraBold | Mayúsculas |
| `NOTICE` | Aviso breve y título del fallo | 2rem | ExtraBold | Normal |
| `BRAND` | «LUMINIFEX» | 1.5rem | ExtraBold | Mayúsculas |
| `ROW` / `ROW_STRONG` | Filas de Ajustes / nombres de escena y capa | 1.5rem | SemiBold / Bold | Normal |
| `BODY` / `BODY_ACTIVE` | Texto, controles y modos / modo activo y opción elegida | 1.25rem | SemiBold / ExtraBold | Normal |
| `DATA` | Datos secundarios | 1rem | SemiBold | Normal |

Mayúsculas: el texto se pasa por `to_uppercase()` al dibujar (las claves de `i18n` se escriben normal). El interlineado 0.9 y el espaciado −0.01em: si `TextSystem` no los admite, `DISPLAY` usa el interlineado por defecto y se anota en «Estado» (no se toca el motor de texto).

### 5.4 Componentes (`luminifex-ui/src/arena/`)

Cada componente es una función o un tipo pequeño que recibe `&mut Ui`, `&Theme`, un `Rect` o un origen, textos ya traducidos y su estado, y devuelve si se pulsó (o una `Action` genérica del llamador). Cada uno con pruebas de medidas y de estados.

| Archivo | Componente | Estados y medidas |
|---|---|---|
| `icons.rs` (en `src/`, no en `arena/`) | Constantes Lucide | §5.6 |
| `arena/logo.rs` | Logo | F8 |
| `arena/header.rs` | Cabecera con modos | Pieza izquierda: alto 4rem, fondo `panel` (Visor: `panel_viewer`), padding `0 2rem`, gap `0.5rem 2rem`; logo, «LUMINIFEX» (`BRAND`), enlaces. Enlace: alto 4rem, padding `0 2rem`, sin fondo; activo `BODY_ACTIVE` `ink` + barra 4 px `accent_ink`; inactivo `BODY` `ink_dim`. Pieza derecha: alto 3rem, fondo igual, padding izquierdo 2rem, gap 1rem; estado (`DATA`, `ink_dim`) y tres botones de 3 × 3rem con `minus`, `square`, `x` en `ink`, 24 px. Las piezas no se tocan: si no caben, el estado se acorta con «…» y después desaparece; los enlaces nunca |
| `arena/button.rs` | Acción principal | Fondo `accent`, texto `on_accent`, alto 6rem, padding `0 2rem`, título `PRIMARY`, ayuda `DATA`. Hover: sube 4 px (F15) |
| 〃 | Botón secundario del pie | Fondo `panel`, alto 6rem, padding `0 2rem`, título `SECTION`, ayuda `DATA` `ink_dim`. Hover: sube 4 px |
| 〃 | Grabando | Fondo `rec`, textos `on_rec` |
| 〃 | Botón de texto | Alto 3rem, padding `0 2rem`, fondo `panel` o ninguno, `BODY` |
| 〃 | Botón de icono | 3 × 3rem, icono 24 px, color del texto; hover opacidad 75 % |
| `arena/segmented.rs` | Opciones contiguas | Alto 3rem, botones pegados, F16 |
| `arena/switch.rs` | Interruptor con texto | Un botón de 3rem de alto: encendido fondo `accent`, texto `on_accent` 800; apagado fondo `panel2`, texto `ink` 600. Textos del llamador («Sí/No», «Se graba/No se graba», «Activo/Apagado») |
| `arena/list_row.rs` | Fila de lista activa | Alto 4rem (o el del llamador), ancho 100 %, padding `0 2rem`; activa fondo `panel2_studio` (o el `panel2` del modo) + barra 4 px `accent_ink`; inactiva fondo `panel` |
| `arena/status_dot.rs` | Punto de estado | Cuadrado macizo 1 × 1rem; colores del estado (§6.2 de la guía) **siempre con texto al lado** |
| `arena/autohide.rs` | Capa ocultable | F10 |
| `arena/toast.rs` | Aviso breve | F11 |
| `arena/fault.rs` | Aviso de fallo | F12 |
| `arena/slider.rs` | Deslizador | F24; arrastre y rueda como hoy (`controls/interaction.rs`) |
| `arena/record_icon.rs` | Icono de grabar | Reposo: `Ui::disc` 32 px `rec_dot` + glifo `circle` 32 px `rec_dot`. En marcha: rect 32 × 32 px `on_rec` + glifo `square` 32 px `on_rec` |
| `arena/field.rs` | Campo de texto (renombrar, clave) | Alto 3rem, fondo `panel2`, borde 2 px `field_border`, padding `0 1rem`, `BODY` |
| `arena/focus.rs` | Foco | F13 |
| `arena/type_scale.rs` | Estilos de texto | §5.3 |

### 5.5 Textos nuevos o cambiados (`i18n/strings.rs`)

Español (inglés entre paréntesis; el inglés también va de tú y corto). Las llaves `{n}`, `{t}`, `{name}` las rellena el llamador.

| Uso | Texto |
|---|---|
| Modos | Visor (Viewer) · Creador (Creator) · Estudio (Studio) · Ajustes (Settings) |
| Ventana | Minimizar (Minimize) · Restaurar (Restore) · Maximizar (Maximize) · Cerrar (Close) |
| Estado técnico | «{enc} listo» ({enc} ready) · «{enc} activo» ({enc} active) · «Sin codificador» (No encoder) · «{n} pérdidas/s» ({n} drops/s) · «{fps} fps» · «{ms} ms» · «en directo» (live) · «Esperando señal» (Waiting for signal) |
| Visor | «Pantalla completa» (Full screen) · «Juego» (Game) · «Foto» (Photo) · «Foto guardada» (Photo saved) · «No hay imagen todavía» (No picture yet) · «No hay imagen que guardar» (No picture to save) |
| Sin señal | «Sin señal» (No signal) · «Enciende la consola o revisa el cable HDMI» (Turn the console on or check the HDMI cable) · «{name} conectada» ({name} connected) |
| Creador, fichas | «Consola» (Console) · «Cámara» (Camera) · «Micrófono» (Microphone) · «Vídeo y audio del juego» (Game video and sound) · «Solo vídeo» (Video only) · «Solo tu voz» (Only your voice) · «Se graba» (Recorded) · «No se graba» (Not recorded) · «Grabando» (Recording) · «Siempre se graba» (Always recorded) · «Detén la grabación para cambiar las fuentes» (Stop recording to change the sources) · «Volver» (Back) · «Retraso» (Delay) · «Guía 9:16» (9:16 guide) |
| Creador, pie | «1 archivo» (1 file) · «{n} archivos separados» ({n} separate files) · «Sin mezclar y con el mismo inicio» (Unmixed, all starting together) · «Elige al menos una fuente» (Pick at least one source) · «Guardar clip» (Save clip) · «Últimos {t}, {key}» (Last {t}, {key}) · «Solo grabar» (Just record) · «Quedan {t}, {key}» ({t} left, {key}) · «Detener, {key}» (Stop, {key}) · «Jugar y grabar» (Play and record) · «Pantalla completa, todo por separado» (Full screen, everything separate) · «Volver al juego» (Back to the game) · «La grabación sigue en marcha» (Still recording) |
| Creador, pantalla completa | «Solo la ves tú: no sale en el vídeo del juego» (Only you see it: it's not in the game video) · «Salir» (Exit) · «Detener» (Stop) · «Grabar todo» (Record all) · «Consola apagada / desconectada» · «Cámara apagada / desconectada» · «Micrófono apagado / desconectado» (Console/Camera/Microphone off / disconnected) · «Mostrar/Ocultar monitor de cámara» |
| Creador, avisos | «Grabando {n} archivos separados» (Recording {n} separate files) · «Guardado en {n} archivos separados» (Saved as {n} separate files) · «Clip guardado en {n} archivos separados» (Clip saved as {n} separate files); con n = 1, «… 1 archivo» |
| Fallos (F21) | Los de F21, en inglés: «Console disconnected», «Camera disconnected», «Microphone disconnected», «Game sound lost», «Running out of space», «The console and the camera keep recording», «Nothing is recording», «Free up space: still recording» |
| Estudio | «Escenas» (Scenes) · «Nueva escena» (New scene) · «{n} capa / capas» ({n} layer/layers) · «Renombrar» (Rename) · «Listo» (Done) · «Borrar» (Delete) · «¿Borrar {name}?» (Delete {name}?) · «Necesitas al menos una escena» (You need at least one scene) · «Transición» (Transition) · «Suave» (Smooth) · «Corte» (Cut) · «Mover capas» (Move layers) · «Terminar» (Done) · «Colocar» (Place) · «Imán» (Snap) · «Cuadrícula» (Grid) · «Ajustar» (Fit) · «Capas» (Layers) · «Ventana no disponible» (Window not available) · «Añadir fuente» (Add source) · «Volver a las capas» (Back to layers) · «Más opciones del Estudio» (More Studio options) · «Fuente principal» (Main source) · «Audio» · «Grabación» (Recording) · «Emisión» (Streaming) · «Datos» (Stats) · «Mostrar/Ocultar {name}» · «Bloquear/Desbloquear {name}» · «Subir/Bajar/Quitar {name}» |
| Estudio, pie | «Juego» (Game) · «Micrófono» (Microphone) · «Activo» (On) · «Apagado» (Off) · «Grabar» (Record) · «Grabación guardada» (Recording saved) · «Clip guardado: {t}» (Clip saved: {t}) · «Emitir» (Go live) · «Sin emitir» (Not live) · «En directo. Pulsa para terminar» (Live. Press to end) · «Configura la emisión» (Set up streaming) |
| Ajustes | «Ajustes» · «Imagen» (Picture) · «Calidad de imagen» (Picture quality) · «Rendimiento / Equilibrado / Alta» (Performance / Balanced / High) · «Modo de vídeo» (Video mode) · «Automático / Comprimido» (Automatic / Compressed) · «Apariencia» (Appearance) · «Tema» (Theme) · «Automático / Oscuro / Claro» (Automatic / Dark / Light) · «Idioma» (Language) · «Automático / English / Español» · «Aplicación» (App) · «Seguir en la bandeja» (Keep running in the tray) · «La ventana se cierra, pero el replay y los atajos siguen activos.» (The window closes, but the replay and the shortcuts stay on.) · «Sí / No» (Yes / No) · «Registro de la app» (App log) · «Abrir» (Open) · «Atajos» (Shortcuts) · «Cambiar de escena» (Switch scene) · «Abrir Estudio» (Open Studio) |

Los textos que ya existen con el mismo sentido se **reutilizan o se cambian** (no se duplican claves). Si una clave existente cambia de texto, se anota en «Estado».

### 5.6 Iconos (`luminifex-ui/src/icons.rs`)

Lucide de la fuente ya incluida (códigos leídos de `assets/fonts/full/lucide.ttf` el 2026-12-06).

| Constante | Lucide | Código | Uso |
|---|---|---|---|
| `MINUS` | `minus` | E11C | Minimizar; retraso − |
| `SQUARE` | `square` | E167 | Restaurar; grabar en marcha (relleno) |
| `CLOSE` | `x` | E1B2 | Cerrar; quitar capa |
| `PLUS` | `plus` | E13D | Nueva escena; añadir fuente; retraso + |
| `EYE` / `EYE_OFF` | `eye` / `eye-off` | E0BA / E0BB | Capa visible / oculta; monitor de cámara |
| `LOCK` / `LOCK_OPEN` | `lock` / `lock-open` | E10B / E10C | Capa bloqueada / desbloqueada |
| `CIRCLE` | `circle` | E076 | Grabar en reposo (relleno) |
| `CHEVRON_UP` / `CHEVRON_DOWN` | `chevron-up` / `chevron-down` | E070 / E06D | Subir / bajar capa; abrir lista |
| `GRIP` | `grip-vertical` | E0EB | Asa de arrastre (solo con «Mover capas») |
| `CHECK` | `check` | E06C | Elegido en listas |
| `SLIDERS` | `sliders-horizontal` | E29A | «Más opciones del Estudio» |
| `VOLUME_HIGH` / `VOLUME_LOW` / `VOLUME_MUTE` | `volume-2` / `volume-1` / `volume-x` | E1AB / E1AA / E1AC | Se mantienen donde ya están (lecturas) |
| `MIC` / `MIC_OFF` | `mic` / `mic-off` | E118 / E119 | Se mantienen donde ya están |
| `MONITOR` / `APP_WINDOW` / `CAMERA` | `monitor` / `app-window` / `camera` | E11D / E426 / E064 | Tipo de fuente en las listas |
| `FOLDER` | `folder` | E0D7 | Carpeta de grabación (sección Grabación) |
| `ACTIVITY` | `activity` | E038 | Lecturas/salud (B1, B3) |

**Se dejan de usar** (con la barra lateral, la píldora y los acordeones): `history` (E1F5), `save` (E14D), `pencil` (E1F9), `trash-2` (E18D), `move` (E121), `terminal` (E181), `layers-2` (E52A), `maximize` / `minimize` (E112 / E11A), `chevron-right` (E06F) y el `webcam` actual (E1A5). Los de `snip.rs` (E0AB, E426, E534, E1CE, E1B2) se mantienen. **La lista completa se confirma en la PAUSA 0** (pregunta 7 de la guía). Tras cada cambio de iconos: `python tools/subset_fonts.py`.

---

## 6. Fases y bloques

Formato de cada bloque: **Objetivo · Archivos · Toca · Pasos · Valores · Comprobación · No hacer · Si algo falla**. «CB» y «CAP» son las comprobaciones de §2. «Si algo falla» dice solo lo propio del bloque; lo general es la regla 6.

### Fase 0 · Preparación (sin cambios visibles)

#### 0.1 Capturas de cualquier pantalla y estado ✅
- **Objetivo:** poder sacar capturas deterministas de los cuatro modos y de los estados de la guía, a 1440 × 810 y 1440 × 900.
- **Archivos:** `crates/luminifex-core/src/cli.rs`; nuevo `crates/luminifex-core/src/core/preview.rs`; `crates/luminifex-core/src/core/mod.rs` (solo `mod preview;` y la llamada); `apps/luminifex/src/shell/events.rs` (tamaño inicial de ventana); `tools/ui_shots.ps1`; `tools/ui_compare.py`.
- **Toca:** el arranque con `--ui-preview`. Sin `--ui-preview` nada cambia (las pruebas de `cli.rs` existentes siguen pasando sin tocarse).
- **Pasos:**
  1. Lee cómo usa `Core` `cli.ui_preview` hoy (`core/actions.rs`, `follow_mode.rs`, `overlays.rs`, `replay.rs`, `resident.rs`, `camera.rs`).
  2. Añade a `cli.rs`: `--mode <viewer|creator|studio|settings>` (`cli.mode: Option<AppMode>`), `--window-size <WxH>` (`cli.window_size: Option<(u32,u32)>`) y `--demo <estado>` (`cli.demo: Option<Demo>`, enum en `preview.rs`: `NoSignal`, `Recording`, `MicFault`, `Fullscreen`, `MoveLayers`, `Live`). `--demo` y `--mode` **solo valen con `--ui-preview`**; sin él, error de uso. Pruebas de análisis en `cli.rs` con nombre de frase.
  3. `preview.rs`: `pub(crate) fn apply_demo(model: &mut Model, demo: Demo)` que fija en el `Model` ya compuesto los campos del estado pedido (por ejemplo `RecView { state: Recording, seconds: 573.0 }` y la toma con un fallo `Mic`). **Solo** se llama desde `Core::model()` si `cli.ui_preview`. `--mode` hace `GoTo(mode)` al arrancar.
  4. `--window-size` fija el tamaño interior inicial de la ventana en píxeles lógicos.
  5. `ui_shots.ps1`: recorre modos (`viewer`, `creator`, `studio`, `settings`) × temas (`dark`, `light`) × idiomas (`es`, `en`) × escalas (`1`, `1.25`, `1.5`), con `--window-size 1440x810` (Ajustes `1440x900`), y además los estados: `viewer+no-signal`, `creator+recording`, `creator+fullscreen`, `creator+mic-fault`, `studio+move-layers`. Nombre: `<modo>[-<estado>]-<tema>-<idioma>-<escala>.png`.
  6. `ui_compare.py`: el tamaño y la máscara del texto de resolución ya no aplican; que compare solo imágenes del mismo nombre y tamaño y salte las de `stats` y `sources` como hoy.
- **Comprobación:** CB. `cargo build -p luminifex` y `tools\ui_shots.ps1 -Out design\shots\antes` producen todas las capturas sin «MISSING». Se guardan como **línea base «antes»** (en local: `design/` está en `.gitignore`, no se suben). Con `--demo` sin `--ui-preview`, el programa sale con el mensaje de uso.
- **No hacer:** cambiar nada visible; usar capturadoras.
- **Si algo falla:** si un estado no se puede fijar en el `Model` sin tocar un servicio, deja ese estado fuera, anótalo y sigue.

#### 0.2 Comparar tomas y medir latencia (👤 con el autor) ✅
- **Objetivo:** tener la línea base funcional y de rendimiento antes de tocar nada visible.
- **Archivos:** nuevo `tools/take_compare.py`.
- **Toca:** nada del programa.
- **Pasos:**
  1. `take_compare.py ANTES DESPUÉS`: lee `toma.json` de dos carpetas de toma y compara, por pista: tipo, nombre de archivo, presencia, `offset_ms`, duración (de `toma.json` y, para MP4, con `tools/mp4_times.py`; para WAV, de su cabecera), resolución y fps declarados. Sale con 0 si coinciden (duraciones con ±50 ms de margen, porque las tomas no duran exactamente igual) y 1 si no, diciendo qué difiere. Pruebas con dos `toma.json` de ejemplo en `tools/data/` (crea la carpeta).
  2. Escribe en «Estado» las órdenes que el autor corre:
     - **Toma de referencia:** `cargo build --release -p luminifex`; abrir `target\release\luminifex.exe`, Creador, consola + cámara (si está el cable) + micrófono, grabar 60 s, parar. Copiar la carpeta a `measurements\arena-antes-toma\`.
     - **Latencia:** `target\release\luminifex.exe --video UGREEN --log-stats measurements\arena-antes.csv --stats`, Visor 2 minutos, y `python tools\stats_summary.py measurements\arena-antes.csv 15 105`.
- **Comprobación:** CB; `python tools/take_compare.py tools/data/a tools/data/a` sale con 0 y con `tools/data/b` (una pista distinta) sale con 1.
- **No hacer:** correr la app tú.
- **Si algo falla:** si `mp4_times.py` no da la duración, compara solo `toma.json` y anótalo.

#### 0.3 Iconos en un solo sitio ✅
- **Objetivo:** todas las constantes Lucide en `luminifex-ui/src/icons.rs`, sin cambiar un píxel.
- **Archivos:** nuevo `crates/luminifex-ui/src/icons.rs`; `lib.rs` (`pub mod icons;`); los 11 archivos con `const ICON_*: char` (lista en §3.1).
- **Toca:** todo lo que dibuja iconos. Se comprueba con `ui_compare.py` (antes/después idénticos).
- **Pasos:** 1. Crea `icons.rs` con una constante por icono (nombre de §5.6 y, para los que ya existían, el que tenían), comentario con el nombre Lucide. 2. Sustituye cada constante local por `crate::icons::X`. 3. Mueve la prueba «cada icono está en la fuente cortada» para que recorra `icons.rs`. 4. `ICON_SIZE` (17.0) se queda donde está hasta la fase de su pantalla.
- **Comprobación:** CB; `tools\ui_shots.ps1 -Out design\shots\0.3` y `python tools\ui_compare.py design\shots\antes design\shots\0.3` sale con 0.
- **No hacer:** cambiar un icono o su tamaño.
- **Si algo falla:** una diferencia de píxeles es un bloqueo.

#### 0.4 La tabla de textos aparte ✅
- **Objetivo:** que quepan los textos de Arena (F25).
- **Archivos:** `crates/luminifex-domain/src/i18n.rs` → `i18n/mod.rs` + `i18n/strings.rs`; `crates/luminifex-domain/tests/architecture.rs`.
- **Pasos:** 1. Mueve la invocación `strings! { … }` (solo la tabla) a `i18n/strings.rs`; la macro y el resto quedan en `mod.rs`. 2. En `no_source_file_is_too_big`, añade la excepción `crates/luminifex-domain/src/i18n/strings.rs` con el motivo «tabla de textos: datos, no código».
- **Comprobación:** CB sin ninguna prueba cambiada; `ui_compare.py` sale con 0.
- **No hacer:** cambiar ningún texto.

**PAUSA 0.** ✅ Enseña al autor el inventario (§3.6), las decisiones (D) de la sección 8 y la lista de iconos (§5.6). Apunta sus respuestas en «Estado» y, si cambian algo, **para** hasta que Opus actualice el plan.

### Fase 1 · Base: tokens, tipografía, iconos y temas

#### 1.1 Tokens Arena ✅
- **Objetivo:** la app entera con la paleta Arena, recta y sin sombras.
- **Archivos:** `crates/luminifex-domain/src/theme.rs`, `design.rs`; `crates/luminifex-ui/src/lib.rs` (`shadow` no dibuja); los usos de `theme.accent` como color de texto o de marca en `luminifex-ui` (búscalos con `rg "\.accent\b" crates/luminifex-ui/src`).
- **Toca:** todo lo que se dibuja (solo color y radios). Las pruebas de `theme.rs` de los grises se sustituyen.
- **Pasos:**
  1. Añade los campos de §5.1 a `Theme` con sus valores en `dark()` y `light()`, y `panel2(mode)`.
  2. Reasigna los campos antiguos según §5.1. `accent` pasa a ser el token `acento`; cada uso que era «texto o línea en acento» pasa a `accent_ink` (en el tema claro, el menta no se usa como texto).
  3. Borra `grey`, `BRAND_DARK` y sus pruebas; escribe las pruebas de contraste de §5.1 y `the_tokens_are_the_guides_values` (cada campo, su hex).
  4. `design.rs`: §5.2 entero; `RADIUS_*` a 0.0.
  5. `Ui::shadow` vuelve sin dibujar (comentario: «Arena no tiene sombras; se borra en 12.3»).
- **Comprobación:** CB; CAP: todo recto, sin sombras, con los colores Arena (las composiciones aún son las viejas).
- **Pruebas que cambian:** `the_dark_greys_are_one_neutral_family_built_on_202020`, `the_accent_is_the_brand_in_the_dark_theme_and_readable_in_the_light`, `the_title_bar_text_is_readable_in_both_themes`, `both_themes_meet_wcag_contrast` (sustituidas por las nuevas), `the_radii_get_smaller_from_cards_to_chips` (borrada).
- **No hacer:** cambiar composiciones, tamaños o textos.
- **Si algo falla:** un contraste que no llega es un bloqueo (no se toca el valor).

#### 1.2 Saira Condensed ✅
- **Objetivo:** toda la interfaz en Saira Condensed 500–800.
- **Archivos:** `crates/luminifex-ui/assets/fonts/full/SairaCondensed-{Medium,SemiBold,Bold,ExtraBold}.ttf` y los cortados; `SairaCondensed-OFL.txt`; `THIRD_PARTY.md` (créalo si no existe: Saira Condensed, OFL 1.1, commit de `google/fonts`; Lucide, ISC, versión; Inter, OFL); `tools/subset_fonts.py`; `crates/luminifex-ui/src/text.rs`; los `Weight::Regular` y `Weight::Medium` de toda la interfaz.
- **Toca:** todo el texto. Las pruebas de `text.rs` que nombran Inter.
- **Pasos:**
  1. `gh api repos/google/fonts/commits/main --jq .sha` → apunta el commit. Descarga de `https://raw.githubusercontent.com/google/fonts/<sha>/ofl/sairacondensed/` los cuatro TTF y `OFL.txt` a `assets/fonts/full/` (el OFL como `SairaCondensed-OFL.txt` junto a las cortadas).
  2. Comprueba con fontTools si tienen `tnum` (`'tnum' in [f.FeatureTag for f in font['GSUB'].table.FeatureList.FeatureRecord]`) y anota el resultado en «Estado». Si no: F6.
  3. `subset_fonts.py`: corta Saira con los rangos de Inter de hoy; Inter se corta **solo** a griego (0370–03FF) y cirílico (0400–04FF), en Regular (Medium y SemiBold de Inter se borran del repositorio y de `full/`).
  4. `text.rs`: `Weight::{Medium, SemiBold, Bold, ExtraBold}` → 500, 600, 700, 800; familia `"Saira Condensed"`; carga Inter Regular como segunda familia (cosmic-text cae en ella para lo que Saira no tenga).
  5. Sustituye `Weight::Regular` → `Medium` y `Weight::Medium` → `SemiBold` en toda la interfaz (mismo peso visual relativo; los tamaños los cambia cada fase).
  6. Si F6 aplica, implementa las celdas de cifra en `Ui::text` con `tabular`, con prueba `tabular_digits_take_the_same_width`.
- **Comprobación:** CB; `python tools/subset_fonts.py` sin errores; prueba existente de glifos en la fuente cortada en verde; CAP en español e inglés: ningún «tofu» (cuadro vacío), tildes y ñ correctas.
- **Pruebas que cambian:** las de `text.rs` que comparan anchos entre pesos de Inter (pasan a Saira, misma comprobación).
- **No hacer:** cambiar tamaños de texto.
- **Si algo falla:** si la descarga falla o el archivo no está en esa ruta, bloqueo (no busques otra fuente).

#### 1.3 Componentes base y guarda de `arena/` ✅
- **Objetivo:** los componentes de §5.4 existen, probados, aún sin usarse.
- **Archivos:** nuevos en `crates/luminifex-ui/src/arena/`: `mod.rs`, `type_scale.rs`, `logo.rs`, `button.rs`, `segmented.rs`, `switch.rs`, `list_row.rs`, `status_dot.rs`, `slider.rs`, `record_icon.rs`, `field.rs`; `motion.rs` (`cubic_bezier`, `Hover` con su tiempo); `lib.rs` (`Ui::disc`); `crates/luminifex-domain/tests/architecture.rs`.
- **Pasos:**
  1. Cada componente con §5.3, §5.4 y F15–F17, F24. Cada uno con pruebas: medidas (en rem), colores por estado, que la barra de 4 px está dentro del alto, que un texto que no cabe se acorta con «…» (`fit_text`) y nunca se sale.
  2. `motion::cubic_bezier`: pruebas `the_curve_starts_at_zero_and_ends_at_one`, `the_curve_is_monotonic`, `the_curve_matches_known_points` (t = 0.5 → 0.9 ± 0.02 para (.2,.9,.2,1); compruébalo con un cálculo de referencia en la prueba).
  3. Guarda nueva `the_arena_components_know_nothing_of_luminifex`: ningún archivo de `luminifex-ui/src/arena/` nombra `crate::controls`, `crate::studio`, `crate::settings`, `crate::hud`, `crate::rec`, `crate::viewer`, `crate::creator`, `luminifex_domain::view` ni el texto `Luminifex`.
- **Comprobación:** CB.
- **No hacer:** usarlos en pantallas.

#### 1.4 Foco de teclado ✅
- **Objetivo:** F13 funcionando para cualquier control que se registre.
- **Archivos:** nuevo `crates/luminifex-ui/src/arena/focus.rs`; `crates/luminifex-ui/src/input.rs` (teclas que llegan a la interfaz); `apps/luminifex/src/shell/keys.rs` (solo enrutar: si la interfaz tiene el foco, la tecla va a la interfaz antes que a `Core::on_key`).
- **Toca:** el teclado. Prueba: todas las pruebas de teclas de `core` siguen en verde sin cambios (fuera del foco nada cambia).
- **Pasos:**
  1. `FocusRing`: lista de `(id, rect, name)` que se rellena al dibujar; índice enfocado; `F6` entra (primer control visible) y sale; flechas; `Enter`/`Espacio` devuelven «activar id»; `Esc` sale. Si el control enfocado deja de existir, el foco pasa al primero.
  2. Cada componente de 1.3 acepta `focus: &mut FocusRing` y se registra; dibuja el contorno interior de 4 px con su color de texto si está enfocado.
  3. Al entrar el foco en una capa ocultable, esta se muestra (lo usará `autohide` en 3.3).
- **Comprobación:** CB; pruebas de `focus.rs`: `f6_enters_and_leaves`, `arrows_move_in_drawing_order`, `enter_and_space_press_the_focused_control`, `escape_leaves_the_focus`, `keys_outside_the_focus_are_not_taken`, `a_focused_slider_takes_left_and_right`.
- **No hacer:** cambiar `Tab`, `F`, `C`, `Esc` fuera del foco.

**PAUSA 1:** capturas de 1.1–1.2 en oscuro y claro.

### Fase 2 · Cabecera y modos

#### 2.1 Geometría de la cabecera
- **Objetivo:** una cabecera de 4rem; sin barra lateral ni franja (F19).
- **Archivos:** `crates/luminifex-domain/src/window_chrome.rs` (y `chrome_input.rs` si guarda zonas); `layout.rs` (área de contenido); `design.rs` (`MIN_WINDOW` provisional).
- **Toca:** arrastre, doble clic, redimensionado, menú del sistema, botones de ventana. Sus pruebas siguen en verde con las medidas nuevas.
- **Pasos:** 1. Zonas: `Header { left_piece, right_piece, drag }`, links, botones. `TITLE_BAR_HEIGHT` y `NAV_HEIGHT` → `HEADER_HEIGHT = rem(4)`; `RAIL_WIDTH` y `STRIP_HEIGHT` se borran. 2. En Visor y en el Creador a pantalla completa la cabecera **flota** sobre el vídeo (el vídeo ocupa toda la ventana); en Creador, Estudio y Ajustes el contenido empieza bajo ella. 3. Pantalla completa: sin cabecera.
- **Comprobación:** CB; pruebas: `the_header_is_four_rem_high`, `the_free_part_of_the_header_drags_the_window`, `links_and_buttons_do_not_drag`, `in_the_viewer_the_video_fills_the_window`.
- **Pruebas que cambian:** las de `window_chrome.rs` que usan las alturas viejas (solo los números) y `the_minimum_window_fits_the_frame_and_the_panel_with_room_for_a_picture` (sin barra lateral ni franja).

#### 2.2 Dibujo de la cabecera
- **Archivos:** nuevo `arena/header.rs` (ya listado), nuevo `crates/luminifex-ui/src/shell/header.rs` (lee `NavView`, `AppMode`, `studio_status` y compone los textos de F18); se borran `titlebar.rs` y `navbar.rs` (sus pruebas útiles pasan a `shell/header.rs`); `apps/luminifex/src/shell/frame.rs` (llamada).
- **Toca:** cambiar de modo, botones de ventana. Prueba: `GoTo` y las acciones de ventana se emiten igual.
- **Valores:** §5.4 (cabecera), F18.
- **Comprobación:** CB; CAP de los cuatro modos: cabecera como en las imágenes (logo, «LUMINIFEX», modos, barra bajo el activo, estado real, tres botones). Pruebas: `the_four_modes_fit_at_960_in_both_languages_and_scales`, `the_active_mode_has_the_bar_and_the_others_keep_their_height`, `the_status_says_what_the_model_says_and_omits_what_is_unknown`, `the_window_buttons_have_their_names`.
- **No hacer:** el estado de «Sin señal» (es de 4.2).

#### 2.3 Lo de la barra lateral y la franja, a Ajustes
- **Objetivo:** ninguna función se pierde al quitar `rail.rs` y `strip.rs`.
- **Archivos:** se borran `rail.rs`, `strip.rs` y sus llamadas; `settings/mod.rs` gana, provisionalmente con componentes Arena, la lista de atajos reales (lo que mostraba `strip.rs`, con sus mismas fuentes de datos) y la fila «Registro de la app — Abrir» (misma acción que el botón `terminal` de `rail.rs`); `architecture.rs` (`MODE_MODULES` sin `rail`/`strip`).
- **Toca:** abrir el registro; la lista de atajos. Prueba: `it_lists_the_real_shortcuts_with_the_machines_own_hotkeys` y `a_hotkey_the_machine_did_not_give_is_not_listed` pasan a Ajustes con las mismas comprobaciones.
- **Comprobación:** CB; CAP de Ajustes con atajos y registro.
- **No hacer:** el diseño final de Ajustes (fase 10).

**PAUSA 2:** la cabecera en los cuatro modos, ambos temas, 100/125/150 %.

### Fase 3 · Avisos, fallo y ocultación

#### 3.1 Aviso breve
- **Archivos:** `arena/toast.rs` (nuevo, F11); se borra `toast.rs` y se cambian sus llamadas (binario: `shell/frame.rs`); el modo base para la duración sale del `Model`.
- **Toca:** todos los avisos (`AppEvent` → texto): mismos textos, distinta forma y duración.
- **Comprobación:** CB; pruebas: `a_notice_lasts_2_6_s_in_the_creator_and_2_2_s_elsewhere`, `a_new_notice_replaces_the_old_one`, `a_notice_takes_no_clicks`, `a_long_notice_wraps_and_never_leaves_the_window`.

#### 3.2 Aviso de fallo
- **Archivos:** `arena/fault.rs`; nuevo `crates/luminifex-domain/src/take_words.rs` (F21, con pruebas de concordancia y de «solo las que siguen grabando»); `rec.rs` (la insignia ámbar con fallo deja paso al aviso; sin fallo sigue igual hasta 6.1); llamada en el binario.
- **Toca:** E-2 (insignia ámbar). Pruebas `a_trouble_widens_the_badge_to_the_left_and_turns_it_amber` y `several_troubles_show_the_first_and_how_many_more` pasan a comprobar el aviso de fallo con lo mismo (el primero y cuántos más: «+{n}» en la línea, 1.25rem).
- **Comprobación:** CB; CAP `creator-mic-fault`: pieza ámbar arriba a la izquierda como en la imagen.

#### 3.3 Capa ocultable
- **Archivos:** `arena/autohide.rs`; `controls.rs` (deja de desvanecer y usa `autohide`); `shell/pointer.rs` solo si hace falta para el cursor (ya lo oculta).
- **Toca:** la ocultación de Visor y Creador. Prueba: `both_bars_hide_after_the_same_time` sigue en verde.
- **Valores:** F10.
- **Comprobación:** CB; pruebas: `controls_slide_out_after_3_s`, `a_drag_keeps_them`, `keyboard_focus_keeps_them`, `hidden_controls_take_no_clicks_or_focus`, `without_animations_they_go_at_once`.

**PAUSA 3.**

### Fase 4 · Visor

#### 4.1 Composición del Visor
- **Objetivo:** la imagen «Arena · Visor directo».
- **Archivos:** nueva carpeta `crates/luminifex-ui/src/viewer/` (`mod.rs`, `layout.rs`); `controls.rs`, `controls/pill.rs`, `controls/buttons.rs` (la parte del Visor pasa a `viewer/`; la del Creador se queda hasta la fase 5); `hud.rs`, `hud_cards.rs`, `source_picker.rs` (B1, B2: restilo); `architecture.rs` (`viewer` en `MODE_MODULES` del jugador).
- **Toca:** pantalla completa, volumen (rueda, arrastre, `↑` `↓`), foto, `H`, lista de fuentes. Prueba: `the_viewers_bar_only_has_what_playing_needs` se reescribe con las piezas nuevas y comprueba las mismas acciones.
- **Valores:** pieza principal `accent`, 36 × 6rem, pegada al borde izquierdo, a 2rem del inferior: «PANTALLA COMPLETA» `PRIMARY` a la izquierda (padding `0 2rem`) y «[F]» `SECTION` a la derecha; hover avanza 6 px a la derecha. Pieza derecha: `panel_viewer`, alto 4rem, pegada al borde derecho, a 2rem del inferior, padding `0 2rem`, gap 2rem: «Juego» `BODY`, deslizador de 10rem, «{n} %» `BODY` tabular, «Foto [C]» (botón de texto). Cabecera con `panel_viewer`. Lecturas (B1): fila a 2rem bajo la cabecera.
- **Comprobación:** CB; CAP `viewer`: como la imagen (salvo el paisaje). Ventana de 960: las piezas no se solapan (si no caben en una fila, la derecha sube encima de la principal, con 0.5rem).

#### 4.2 Sin señal
- **Archivos:** `viewer/no_signal.rs`; el nombre de la capturadora y si está conectada en el `Model` si no están (regla 8: `sources_view`).
- **Toca:** F y C sin señal: no envían su acción; muestran el aviso breve.
- **Valores:** fondo `bg` con franjas verticales `stripe` de 4rem de ancho cada 8rem (autor, 2026-12-06), de borde a borde; centro: «SIN SEÑAL» `DISPLAY` `ink`; «Enciende la consola o revisa el cable HDMI» `ROW` `ink`; «{name} conectada» `BODY` `ink_dim` solo si es cierto. Estado de la cabecera «Esperando señal». Los controles no se ocultan. F → «No hay imagen todavía»; C → «No hay imagen que guardar». Al volver la señal, la imagen aparece sola (sin acción).
- **Comprobación:** CB; CAP `viewer-no-signal`; pruebas: `without_signal_the_controls_stay`, `f_and_c_say_why_they_do_nothing`, `connected_is_only_said_when_true`.

**PAUSA 4** (👤 además: latencia en el Visor con la orden de 0.2 → `arena-visor.csv`; puerta: fps mostrados (mediana) iguales, saltados/s (mediana) 0, latencia p95 como mucho 0,3 ms o un 10 % por encima de `arena-antes`, lo que sea mayor. Si no pasa, para).

### Fase 5 · Creador: fuentes y pie

#### 5.1 Las tres fichas
- **Objetivo:** «Arena · Creador, fuentes separadas».
- **Archivos:** nueva carpeta `crates/luminifex-ui/src/creator/` (`mod.rs`, `tiles.rs`, `mic_bars.rs`); `controls/camera.rs` (la vista de la cámara se coloca en el rectángulo de su ficha); binario `shell/present.rs` y `shell/camera_view.rs` (solo reciben el rectángulo del vídeo y de la cámara desde la interfaz/`layout`); `architecture.rs` (`creator` en `MODE_MODULES`).
- **Toca:** el dibujo del juego y de la cámara en el Creador (mismo camino, otro rectángulo); `ToggleCameraView`. Prueba: `the_view_is_placed_in_window_pixels` con los rectángulos nuevos.
- **Valores:** margen 2rem, separación 1rem. Columna derecha 33rem; consola, el resto. Consola: vista hasta 6rem del pie de la ficha; barra de info de 6rem fondo `panel`, padding `0 2rem` (título `SECTION`, origen `BODY` `ink_dim`). Cámara arriba (vista + info de 6rem); micrófono abajo (área de barras de 6rem fondo `panel2_creator` + info de 6rem); el alto sobrante se lo queda la vista de la cámara. El vídeo se ve entero con bandas `behind_video`. «Pantalla completa [F]» sobre la consola, arriba a la derecha, pegado a sus bordes: fondo `panel`, alto 3rem, padding `0 2rem`, `BODY`. Barras del micrófono: barras de 0.5rem de ancho separadas 0.5rem, alto proporcional al nivel real (historial de los últimos niveles de `MicView.level`, un valor por fotograma de interfaz, centradas en vertical, mínimo 0.5rem), color `accent_ink`; micrófono apagado: todas a 0.5rem. Medidor del juego (B7). Vista excluida: rect `behind_video` con alfa 0.65 encima (vídeo al 35 %).
- **Comprobación:** CB; CAP `creator`; pruebas: `the_tiles_keep_their_margins_at_1440_and_960`, `the_preview_is_never_stretched`, `the_bars_follow_the_level_and_rest_when_off`.

#### 5.2 Botones y listas de cada ficha
- **Archivos:** `creator/tiles.rs`, nuevo `creator/device_list.rs` (F22); el nombre del micrófono en el `Model` (regla 8).
- **Toca:** `SelectCamera`, `SelectMic`, elegir la fuente principal, `ToggleMic`, `CameraDelay`, guía 9:16. Pruebas existentes del Creador sobre la cámara y la lista de fuentes pasan a las fichas con las mismas acciones (`only_the_creator_offers_a_camera`, `picking_a_camera_asks_for_the_card_at_its_own_place_in_the_list`, `the_delay_buttons_ask_for_a_step`).
- **Valores:** botón 10 × 3rem pegado al borde derecho de la ficha, centrado en la barra de info: «Se graba» (`accent`/`on_accent`), «No se graba» (`panel2_creator`/`ink`), «Grabando» (`rec`/`on_rec`). Consola: C1. Cámara: C2. Micrófono: «Se graba» = encendido. Con una toma en marcha, pulsar → «Detén la grabación para cambiar las fuentes». Origen: «{dispositivo}. Solo vídeo» (cámara), «{dispositivo}. Vídeo y audio del juego» (consola; con un monitor como fuente, «{monitor}. Solo vídeo»), «{micrófono}. Solo tu voz».
- **Comprobación:** CB; pruebas: `sources_cannot_change_while_recording`, `each_tile_lists_its_own_devices`, `the_console_is_always_recorded`.

#### 5.3 El pie
- **Archivos:** nuevo `creator/footer.rs`; `take.rs` (F20 si no existe); quita del Creador `controls/pill.rs` y `controls/take_strip.rs` (lo que hacían está en el pie, las fichas y B4/B8).
- **Toca:** `ToggleRecord`, `SaveReplay`, `ToggleFullscreen`. Pruebas: `the_creators_bar_has_everything_to_record`, las de `take_strip.rs` (`the_strip_shows_in_the_creator_and_not_in_the_viewer`, `little_time_left_turns_amber`…) pasan a `footer.rs` comprobando lo mismo donde vive ahora.
- **Valores:** fila de 6rem a 2rem del borde inferior, 0.5rem entre piezas, pegada a los bordes laterales. Anchos: «Jugar y grabar» 28rem, «Solo grabar» 22rem, «Guardar clip» 18rem, «Resumen» el resto (mínimo 16rem). Resumen: fondo `panel`, padding `0.5rem 2rem`, «{n} archivos separados» `ROW_STRONG`, «Sin mezclar y con el mismo inicio» `DATA` `ink_dim`; sin fuentes: «Elige al menos una fuente». Guardar clip: secundario, «GUARDAR CLIP», «Últimos {t}, {key}» con la duración real (`keep_seconds`: «30 s», «2 min», «1 min 30 s») y el atajo real. Solo grabar: secundario con `record_icon` a la izquierda (gap 2rem), «SOLO GRABAR», ayuda «Quedan {t}, {key}» (B8; sin dato, solo «{key}»); en marcha fondo `rec`, icono `square`, título el reloj `clock_label`, ayuda «Detener, {key}». Jugar y grabar: principal, «JUGAR Y GRABAR», «Pantalla completa, todo por separado»: emite `ToggleRecord` y `ToggleFullscreen` en el mismo fotograma; grabando: «VOLVER AL JUEGO», «La grabación sigue en marcha», emite solo `ToggleFullscreen`. Ventana estrecha (< 90rem): dos filas de dos piezas, sin reducir texto.
- **Comprobación:** CB; CAP `creator` y `creator-recording`; pruebas: `play_and_record_starts_and_goes_full_screen_in_one_step`, `back_to_the_game_does_not_restart_anything`, `the_summary_counts_the_real_files`, `the_footer_wraps_and_never_cuts_an_action`.

**PAUSA 5** (👤: toma de 60 s con las tres fuentes → `python tools\take_compare.py measurements\arena-antes-toma <nueva>` sale con 0; abrir `juego.mp4` y comprobar que no sale la interfaz ni la cámara).

### Fase 6 · Creador: pantalla completa y fallos

#### 6.1 Controles sobre el juego
- **Archivos:** nuevo `creator/fullscreen.rs`; `controls/camera.rs` (monitor de 19rem); `rec.rs` (B9).
- **Toca:** `ToggleFullscreen`, `SaveReplay`, `ToggleRecord`, `ToggleCameraView`. Prueba: `the_camera_shows_in_the_creator_and_hides_with_the_bar` con el monitor nuevo.
- **Valores:** todo dentro de una capa ocultable (F10). Monitor: arriba a la derecha, pegado al borde derecho, a 2rem del superior, 19rem de ancho, vista 16:9 y debajo pieza `panel` con «Solo la ves tú: no sale en el vídeo del juego» `BODY` (padding `1rem 2rem`). Abajo a la izquierda, pegadas al borde: pieza de estado (alto 3rem, `panel`, padding `0 2rem`, gap 2rem; cada fuente: punto 1rem + texto `BODY` con gap 0.5rem, estados de la tabla de la guía §6.2 con F21 para los textos) y, 0.5rem debajo, «SALIR [F]» (alto 4rem, `panel`, `SECTION`); a 2rem del borde inferior. Abajo a la derecha, pegadas al borde y a 2rem del inferior, 0.5rem entre ellas: «GUARDAR CLIP» (alto 4rem, `panel`, `SECTION`) y «DETENER {reloj}» (alto 4rem, `rec`/`on_rec`, `SECTION`, ancho 15rem); sin grabar: «GRABAR TODO» en `accent`/`on_accent`.
- **Comprobación:** CB; CAP `creator-fullscreen`; pruebas: `exiting_full_screen_does_not_stop_the_take`, `record_all_appears_when_not_recording`, `the_monitor_is_never_in_the_video_rect`.

#### 6.2 Avisos de la toma
- **Archivos:** donde el binario convierte `AppEvent` en texto (búscalo: `toast_for`); `take_words.rs`.
- **Toca:** los textos de empezar, guardar y clip. Prueba: la de `toast_for` gana los tres casos con número.
- **Valores:** «Grabando {n} archivos separados», «Guardado en {n} archivos separados» (solo con el evento de guardada: «a salvo»), «Clip guardado en {n} archivos separados»; n = el de F20 **de esa toma** (el manifiesto o el plan con que empezó), no el de ahora.
- **Comprobación:** CB; pruebas: `saved_is_only_said_when_the_files_are_safe`, `the_count_is_the_takes_not_the_current_one`.

**PAUSA 6** (👤: prueba manual 3, 4 y 5 de §9).

### Fase 7 · Estudio: escenas

#### 7.1 Columnas del Estudio y lista de escenas
- **Objetivo:** el armazón de tres columnas y la columna izquierda de «Arena · Modo Estudio».
- **Archivos:** `crates/luminifex-ui/src/studio/` (`mod.rs`, `scene_list.rs`, `scenes.rs`, `sections.rs` deja de ser acordeón), `studio_status.rs` (sus datos van al estado de la cabecera, F18), `luminifex-domain/src/layout.rs` (`studio_layout`).
- **Toca:** elegir escena, atajos de escena. Pruebas de `studio/tests/side.rs` sobre la columna izquierda: mismas acciones con las medidas nuevas.
- **Valores:** contenido a 1rem bajo la cabecera. Columnas: izquierda 18rem pegada al borde, 1rem, imagen (resto), 1rem, derecha 18rem pegada al borde. «ESCENAS» `SECTION` con padding izquierdo 2rem y botón `plus` 3 × 3rem («Nueva escena»). Filas 4rem, 100 %, padding `0 2rem`, 0.5rem entre filas: nombre `ROW_STRONG`, «{n} capas» `DATA`, tecla `BODY` a la derecha (la real: Fuente simple F12; escenas `Ctrl+Alt+F{n}` se escribe «F{n}» como hoy); activa con `list_row`. Bajo la lista, «Renombrar» y «Borrar» como botones de texto sin fondo, gap 2rem. La columna se desplaza si no cabe; el pie (fase 9) queda fijo.
- **Comprobación:** CB; CAP `studio`.

#### 7.2 Crear, renombrar y borrar
- **Archivos:** `studio/scenes.rs`, `studio/typing.rs`, `arena/field.rs`.
- **Toca:** `SceneAction` de crear, renombrar y borrar. Pruebas existentes de renombrar y borrar con las mismas acciones.
- **Valores:** Nueva escena → crea y la columna derecha muestra la lista de «Añadir fuente» (C5). Renombrar → la fila activa se vuelve campo (F de §5.4) y «Renombrar» pasa a «Listo»; `Enter` confirma, `Esc` cancela. Borrar → el botón dice «¿Borrar {name}?»; otro clic borra, un clic fuera cancela. Última escena: C6.
- **Comprobación:** CB; pruebas: `a_new_scene_opens_the_source_list`, `rename_happens_in_place`, `delete_asks_in_the_button`.

**PAUSA 7.**

### Fase 8 · Estudio: imagen, colocación, capas y «Más»

#### 8.1 Barra bajo la imagen y «Mover capas»
- **Archivos:** `canvas_bar.rs`, `scene_editor.rs`.
- **Toca:** `SetTransitionMs`, Suave/Corte, editor, Imán, Cuadrícula, Ajustar, `Ctrl+Z`. Pruebas de `canvas_bar.rs` y `scene_editor/tests.rs` con las mismas acciones.
- **Valores:** barra de 3rem a 1rem bajo la imagen. Normal: «Transición» `BODY` `ink_dim`, gap 1rem, [Suave|Corte] contiguas, 1rem, [0,2 s|0,4 s|0,8 s] contiguas (desaparecen con Corte), y «Mover capas» (botón de texto, fondo `panel`) alineado a la derecha. Elegido: F16 (`accent`, aunque la imagen lo pinta invertido: manda la guía, ver sección 8). Mover capas: «Colocar», [Imán|Cuadrícula] como interruptores contiguos (encendido `accent` 800, apagado `panel2_studio` 600), «Ajustar» (botón; F17 si no se puede) y «Terminar». Marco de 3 px `accent` alrededor de la capa elegida, tiradores cuadrados de 1rem `accent` (B17: los 8). Si la barra no cabe: «Transición» y «Colocar» se ocultan primero; después los tiempos pasan a una segunda fila.
- **Comprobación:** CB; CAP `studio` y `studio-move-layers`; prueba `the_bar_fits_at_125_and_150_in_english`.

#### 8.2 Capas y añadir fuente
- **Archivos:** `studio/layers_card.rs`, `studio/scene_layers.rs`, `studio/sources.rs`.
- **Toca:** `ToggleLock`, visibilidad, elegir, subir/bajar/quitar, arrastrar, añadir. Pruebas existentes con las mismas acciones.
- **Valores:** «CAPAS» `SECTION` + botón `sliders-horizontal` (F23). Filas de 5rem, 0.5rem entre ellas, padding `0 2rem`, fondo `panel`: nombre `ROW_STRONG` (`ink_dim` si oculta), tipo `BODY` `ink_dim` («Capturadora», «Ventana», «Pantalla»…) o «Ventana no disponible» `alert_ink`; a la derecha `eye`/`eye-off` y `lock`/`lock-open` (cerrado `accent_ink`, abierto `ink_dim`), botones 3 × 3rem con nombres accesibles. Con «Mover capas»: B14. La capa elegida usa `list_row`. «+ Añadir fuente»: fila de 3rem fondo `panel2_studio`, `BODY`; sustituye la lista por las fuentes (filas 3rem) y «Volver a las capas»; elegir una vuelve y la nueva queda la primera.
- **Comprobación:** CB; pruebas: `a_hidden_layer_is_dimmed_and_says_so`, `a_missing_window_stays_listed`, `move_tools_only_appear_while_moving`, `a_new_source_goes_first`.

#### 8.3 «Más del Estudio»
- **Archivos:** nuevo `studio/more.rs`; `studio/audio.rs`, `studio/recording.rs`, `studio/stream.rs`, `studio/stream_status.rs`, `studio/stats.rs`, `studio/sources.rs` (solo restilo: tokens, `type_scale`, componentes Arena, sin radios; mismas acciones).
- **Toca:** todo lo de esas secciones. Sus pruebas (`studio/tests/*.rs`) pasan sin cambiar acciones; solo cambian medidas.
- **Valores:** F23; secciones B3, B4, B10–B13. Los selectores de esas secciones pasan a opciones contiguas o a listas de filas de 3rem; los campos (servidor, clave), a `field`. La sección Datos conserva el diagnóstico en lenguaje llano.
- **Comprobación:** CB; CAP de cada sección (añade a `ui_shots.ps1` `--studio-section` para cada una si sigue funcionando; si no, anótalo).

**PAUSA 8.**

### Fase 9 · Estudio: pie

#### 9.1 Audio, Guardar clip, Grabar y Emitir
- **Archivos:** nuevo `studio/footer.rs`.
- **Toca:** `SetVolume`, `ToggleMic`, `SaveReplay`, `ToggleRecord` (MP4 del Estudio), `ToggleStream`. Pruebas: grabar y emitir a la vez y por separado siguen en verde en `core`.
- **Valores:** fila de 6rem a 2rem del borde inferior, 0.5rem entre piezas. Anchos: Emitir 20rem, Grabar 16rem, Guardar clip 18rem, Audio el resto (mínimo 24rem). Audio: `panel`, padding `0.5rem 2rem`, dos filas: «Juego» + deslizador + «{n} %»; «Micrófono» + interruptor «Activo/Apagado» (C3). Guardar clip: «GUARDAR CLIP», «{key}»; aviso «Clip guardado: {t}» con la duración real del clip. Grabar: `record_icon`, «GRABAR», «{key}» (C4); en marcha `rec`, `square`, reloj y «Detener»; al acabar, «Grabación guardada». Emitir: principal, «EMITIR», «Sin emitir»; en directo: reloj y «En directo. Pulsa para terminar»; sin clave: «Configura la emisión» y abre la sección Emisión (B13).
- **Comprobación:** CB; CAP `studio`, `studio-live`; pruebas: `record_and_stream_are_independent`, `go_live_without_a_key_opens_streaming`.

**PAUSA 9** (👤: prueba manual 6 de §9).

### Fase 10 · Ajustes y atajos

#### 10.1 Pantalla de Ajustes
- **Archivos:** `settings/mod.rs` (y un `settings/shortcuts.rs` nuevo si pasa de 400 líneas).
- **Toca:** `SettingsAction` (calidad, modo de vídeo, tema, idioma, bandeja), abrir registro, lista de atajos. Pruebas de `settings/tests.rs`: mismas acciones; cambian medidas.
- **Valores:** contenido centrado, máximo 80rem. «AJUSTES» `DISPLAY` a 2rem bajo la cabecera. Columna de opciones: etiqueta 22rem (`ROW`), control 30rem; grupos con título `SECTION` («IMAGEN», «APARIENCIA», «APLICACIÓN»), 4rem entre grupos, 2rem entre filas. Opciones contiguas de 3rem (§5.4) repartidas a partes iguales en los 30rem. «Seguir en la bandeja»: interruptor «Sí/No» de 7 × 3rem alineado a la derecha, con la frase de la guía debajo en `DATA` `ink_dim`. «Registro de la app»: botón «Abrir». A 4rem a la derecha, panel Atajos de 22rem, fondo `panel`, padding 2rem: «ATAJOS» `SECTION`; filas acción `BODY` `ink` + atajo `BODY` `accent_ink`, con los atajos **reales** de la máquina (los seis de la guía §6.5 si existen; uno no registrado no se muestra); al pie, «Luminifex v{versión}, D3D11» `BODY` `ink_dim` (`brand::version_label`). Ventana estrecha: el panel Atajos baja debajo de las opciones.
- **Comprobación:** CB; CAP `settings` a 1440 × 900; pruebas: `changes_apply_at_once_without_save`, `the_saved_values_are_shown_not_the_pictures`, `the_shortcuts_are_the_machines`. 👤: cambiar el tema, cerrar y abrir: se conserva; «Automático» sigue a Windows.

**PAUSA 10.**

### Fase 11 · Tema claro completo

#### 11.1 Recorrido en claro
- **Objetivo:** cada pantalla y estado en claro igual de completo que en oscuro.
- **Archivos:** los que haga falta para quitar colores fijos que no vengan del `Theme`.
- **Pasos:** 1. CAP de todo en claro. 2. Compara con «Arena · … claro». 3. Cualquier color que no cambie con el tema es un defecto: se corrige usando su token. 4. Comprueba la regla «en claro, el menta no es texto ni barra»: `accent_ink` (#00583F) en barras, textos en acento, deslizadores y barras del micrófono.
- **Comprobación:** CB; CAP; prueba nueva: `the_interface_takes_every_colour_from_the_theme` (guarda: en `luminifex-ui/src`, fuera de pruebas, no hay `Color::hex(` ni `Color {`).

**PAUSA 11.**

### Fase 12 · Pulido, accesibilidad y escalas

#### 12.1 Teclado y nombres accesibles
- **Pasos:** recorre con `F6` y flechas cada pantalla; todo control se alcanza y se pulsa; los de solo icono tienen su nombre (guía §5.5) y se muestra como tooltip al enfocarlos. Tooltips (`controls/tooltip.rs`) y pantallazos (`snip.rs`) restilizados (B18).
- **Comprobación:** CB; prueba por pantalla `every_control_is_reachable_with_the_keyboard`; CAP con foco sobre `accent`, `panel` claro y `rec`: el contorno se ve.

#### 12.2 Escalas, inglés y ventanas estrechas
- **Pasos:** CAP a 100/125/150 % en español e inglés de todo; ningún texto cortado (salvo nombres largos de capa/escena con «…»); ventana mínima: recalcula `MIN_WINDOW` para que el Estudio quepa con su pie en dos filas y la imagen ≥ 480 × 270; reescribe su prueba.
- **Comprobación:** CB; pruebas de cada pie y de la barra de transición a 960 de ancho, escala 1.5, inglés.

#### 12.3 Guardas finales y limpieza
- **Pasos:** 1. Borra los campos antiguos de `Theme` y `RADIUS_*`. 2. `Ui::rect(r, color)`, `Ui::panel(r, fill, border, width)` sin radio; borra `Ui::shadow`. 3. Guarda `only_the_record_icon_draws_a_disc` (`disc(` solo en `arena/record_icon.rs`). 4. Busca medidas fuera de escala: `rg "[^0-9a-z_.][0-9]+\.[0-9]+" crates/luminifex-ui/src --glob '!**/tests*'` y revisa cada una: o es `rem(x)` con x de §5.2, o un trazo de F9, o un factor (0.5 de mitad, alfa), o es un defecto. 5. Borra iconos sin uso y `python tools/subset_fonts.py`. 6. Actualiza `ARCHITECTURE.md` (tabla de modos y «Dónde va cada cosa»: `arena/`, `viewer/`, `creator/`), y pon en `REDESIGN_PLAN.md` una nota de que lo sustituye este.
- **Comprobación:** CB (el compilador encuentra cualquier uso viejo); CAP final de todo en `design/shots/final`.

**PAUSA FINAL** (👤: §9 entera y latencia `arena-final.csv` con la puerta de la fase 4; toma final con `take_compare.py`).

---

## 7. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Regresión funcional (archivos, calidad, sincronía, atajos, ajustes) | Ningún bloque toca servicios ni el grabador (regla 7); cada bloque dice qué acciones toca y qué pruebas lo cubren; tomas comparadas con `take_compare.py` en PAUSA 5, 6 y final |
| Latencia y fotogramas | La interfaz solo se redibuja mientras algo se mueve (220/120 ms); el vídeo va por el mismo camino; medida con `stats_summary.py` en PAUSA 4 y final, con puerta |
| La interfaz o la cámara en un vídeo | El vídeo y la cámara siguen dibujándose bajo la interfaz y solo en la ventana; 6.1 prueba que el monitor nunca cae en el rectángulo grabado; 👤 lo mira en `juego.mp4` |
| Textos cortados a 125/150 % o en inglés | Medidas en rem × escala; cada componente acorta con «…» y prueba que no se sale; 12.2 recorre todo; reglas de salto de fila de los pies |
| Saira sin `tnum` o sin algún carácter | F6 (celdas de cifra) y Inter como respaldo (F5); prueba de glifos de la fuente cortada |
| Foco que se pierde o roba teclas | F13: fuera del foco nada cambia; pruebas de `core` de teclas sin tocar |
| Archivos que superan 400 líneas | Carpetas nuevas por modo (`viewer/`, `creator/`) y archivos por pieza; tabla de textos aparte (F25) |
| Decisiones nuevas a mitad | Regla 6: bloqueo y aviso; nada se improvisa |

---

## 8. Preguntas pendientes

**Respondidas por el autor (2026-12-06):** `Tab` sigue abriendo el Estudio (F13); logo «L» recta con rectángulos (F8); «Sin señal» con franjas verticales rectas (4.2); tokens y componentes solo en Luminifex, listos para mover (F14). **Resuelta mirando el código:** duraciones `1:15:30` (§3.5).

**Para la PAUSA 0** (cada una con su recomendación; ninguna frena la fase 0):

| # | Pregunta | Recomendación | Frena |
|---|---|---|---|
| P1 | ¿Los sitios del inventario B (B1–B19)? | Los de la tabla | Fases 4, 5, 8, 10 |
| P2 | Ficha Consola sin interruptor (C1) y «No se graba» de la cámara = «Sin cámara» (C2) | Así | 5.2 |
| P3 | Con todo oculto y grabando, ¿se conserva el indicador pequeño (B9)? La imagen solo enseña el fallo | Conservarlo: es una función de hoy | 6.1 |
| P4 | Opciones contiguas del Estudio: la imagen pinta la elegida invertida (`texto`), la guía dice `acento` | `acento`, como dice la guía (manda en colores) y como Ajustes | 8.1 |
| P5 | El resumen del Creador contará **4** archivos con las tres fuentes (el sonido del juego va aparte), no 3 como la imagen | Contar los reales (lo pide la guía) | 5.3, 6.2 |
| P6 | Lista de iconos de §5.6 | La de la tabla | 0.3, 12.3 |
| P7 | Nombres accesibles: hoy se muestran como tooltip al enfocar. ¿Exponerlos a Narrador? Necesita `accesskit` (dependencia nueva) | No en este plan; plan aparte si se quiere | — |
| P8 | Mando del deslizador rectangular (F24) en vez del redondo de la imagen | Rectangular (la guía prohíbe redondeos) | 1.3 |

---

## 9. Prueba manual (👤 con Sonnet, en las pausas indicadas)

1. **Visor:** no mover el ratón 3 s → los controles y la cabecera salen deslizándose y el cursor se oculta. Mover el ratón → vuelven. `F6` → vuelven y el primer control tiene el contorno de foco.
2. **Sin señal:** desconectar la capturadora → «SIN SEÑAL», «Enciende la consola o revisa el cable HDMI», estado «Esperando señal», los controles no se ocultan; `F` → «No hay imagen todavía». Reconectar → la imagen vuelve sola.
3. **Creador:** las tres fuentes en «Se graba»; el resumen dice «4 archivos separados» (o los reales). «Jugar y grabar» → graba y entra a pantalla completa a la vez, aviso «Grabando 4 archivos separados». Mover el ratón → monitor, estado y botones. `F` → sale; el botón dice «Volver al juego»; pulsarlo → vuelve a pantalla completa y el reloj **no** vuelve a cero.
4. **Fallo:** desconectar el micrófono grabando → pieza ámbar «Micrófono desconectado / La consola y la cámara siguen grabando», visible con los controles ocultos. Reconectar → desaparece.
5. **Archivos:** detener → «Guardado en 4 archivos separados» cuando ya están a salvo. En disco, la carpeta de la toma tiene esos archivos; `python tools\take_compare.py measurements\arena-antes-toma <toma>` sale con 0 (salvo la pista del micrófono si se desconectó: se anota).
6. **Estudio:** crear una escena (se abre la lista de fuentes), renombrarla en el sitio, borrarla con «¿Borrar …?»; «Mover capas», mover una capa, «Terminar»; grabar y emitir a la vez, parar cada uno por separado.
7. **Ajustes:** cambiar el tema a Claro, cerrar la app y abrirla → sigue en Claro. Poner «Automático» y cambiar el tema de Windows → la app lo sigue.

---

## 10. Lista de aceptación final

**General**
- [ ] Las pantallas coinciden con las imágenes Arena en ambos temas (capturas en `design/shots/final`).
- [ ] No hay diagonales, polígonos, octógonos ni formas recortadas; el elemento activo usa la barra de 4 px.
- [ ] Todos los iconos de la interfaz son de Lucide y están en `icons.rs`.
- [ ] Todas las medidas pertenecen a la escala de 1rem, salvo los trazos de F9.
- [ ] Colores, escala y tipografía viven en `theme.rs`, `design.rs` y `arena/type_scale.rs`; la guarda de colores pasa.
- [ ] No queda contenido de muestra ni datos inventados.
- [ ] Todas las funciones anteriores siguen disponibles (inventario A y B) y dan el mismo resultado.
- [ ] No se han añadido funciones ni cambiado formatos, configuración o atajos sin aprobación.
- [ ] Ningún texto se corta al 100, 125 y 150 %, en español e inglés.
- [ ] Todo funciona con teclado (`F6`, flechas, `Enter`, `Esc`) y el foco se ve sobre cualquier fondo.
- [ ] La latencia y las pérdidas no empeoran (puerta de la fase 4, en `arena-final.csv`).

**Visor**
- [ ] Los controles se ocultan a los 3 s y vuelven al mover el ratón.
- [ ] Sin señal, los controles permanecen y el mensaje dice qué hacer.

**Creador**
- [ ] «Jugar y grabar» inicia la grabación y la pantalla completa en un solo paso.
- [ ] Los archivos son los mismos que antes (`take_compare.py` en verde), sin interfaz superpuesta.
- [ ] El resumen y los avisos dicen el número real de archivos.
- [ ] Salir y volver al juego no detiene ni reinicia la grabación.
- [ ] Desconectar una fuente muestra el aviso y las otras continúan.
- [ ] No se pueden cambiar las fuentes mientras se graba.

**Estudio**
- [ ] Crear, renombrar y borrar escenas funciona sin ventanas emergentes.
- [ ] La escena activa se distingue por fondo y barra.
- [ ] Las herramientas de colocación solo aparecen al mover capas.
- [ ] Grabar y emitir funcionan a la vez y por separado.

**Ajustes**
- [ ] Los cambios se aplican al momento y se conservan al reiniciar.
- [ ] El tema Automático sigue a Windows.

---

## Estado

- 2026-12-06 (planificador): plan escrito. Respondidas por el autor: Tab, logo, «Sin señal», dónde viven los tokens. Capturas del estado actual (patrón de prueba) tomadas para estudiar la app, no guardadas en el repositorio. **Siguiente: 0.1.**
- 2026-12-06 (Sonnet, 0.1): hecho. `--mode`, `--window-size` y `--demo` (no-signal, recording, mic-fault, fullscreen, move-layers, live; solo con `--ui-preview`) y `ui_shots.ps1` nuevo: 92 capturas (4 modos × 2 temas × 2 idiomas × 3 escalas + estados y secciones del Estudio a escala 1) en `design/shots/antes`, sin MISSING. Pruebas nuevas: `the_preview_can_pick_a_mode_a_size_and_a_state`, `mode_and_demo_need_the_preview`, `every_demo_name_is_known`. `ui_compare.py` ya no enmascara la etiqueta de resolución. Pendiente de ver: las lecturas del HUD (latencia, fps, RAM, CPU) y el estado numérico del Estudio se miden en vivo, así que `ui_compare.py` marca diferencias ahí aunque nada haya cambiado; se miran por zonas. `--demo move-layers` equivale a `--edit-layers`; `--demo fullscreen` pone solo `model.fullscreen`, no la ventana. Con estas capturas debug cada toma tarda ~8 s.
- 2026-12-06 (Sonnet, 0.2): hecho. `tools/take_compare.py ANTES DESPUES` con datos en `tools/data/{a,b}`: `a a` sale con 0, `a b` con 1 (pista distinta). Mide `mp4_times` y la cabecera WAV. **Pendiente 👤:** (1) Toma de referencia: `cargo build --release -p luminifex`; abrir `target\release\luminifex.exe`, Creador, consola + cámara (si está el cable) + micrófono, grabar 60 s, parar, copiar la carpeta a `measurements\arena-antes-toma\`. (2) Latencia: `target\release\luminifex.exe --video UGREEN --log-stats measurements\arena-antes.csv --stats`, Visor 2 minutos, y `python tools\stats_summary.py measurements\arena-antes.csv 15 105`.
- 2026-12-06 (Sonnet, 0.3): hecho. `luminifex-ui/src/icons.rs` con 38 constantes (nombre Lucide en el comentario); desaparecieron las 43 `ICON_*` repartidas en 16 archivos. Sin pruebas nuevas: `every_icon_the_interface_uses_is_in_the_icon_font` ya recorría todo `src`, así que cubre `icons.rs`. Verificado con `ui_compare.py` (84 capturas): sin diferencias fuera de las lecturas en vivo; una franja de 50 px en `studio-*-es-1` ya estaba en la base y el ejecutable anterior la reproduce igual. **Difiere del plan:** la carpeta actual es `folder-open` (E247, `FOLDER_OPEN`), no `folder` (E0D7) como dice §5.6; se queda para no mover un píxel, y `FOLDER` se añade cuando una fase lo pida. El Restaurar de la barra de título es `copy` (E09e), no `square`.
- 2026-12-06 (Sonnet, 0.4): hecho. `i18n.rs` pasa a `i18n/mod.rs` + `i18n/strings.rs` (la tabla, incluida con `include!` para que `Key`, `en` y `es` sigan en el mismo módulo); la guarda de tamaño ganó la lista `DATA_TABLES` con el motivo «tabla de textos: datos, no código». Ningún texto ni prueba cambió. **Fase 0 terminada salvo lo 👤 de 0.2. Siguiente: PAUSA 0.**
- 2026-12-06 (Sonnet, PAUSA-0): el autor responde «sí a todo»: P1–P8 aprobadas con las recomendaciones del plan, push autorizado y permiso para seguir sin pausas intermedias (las pausas se siguen anotando). Siguiente: 1.1.
- 2026-12-06 (Sonnet, 1.1): hecho. `Theme` con los 21 tokens de §5.1 y `panel2(mode)`; los campos viejos apuntan a tokens; `design.rs` con la escala de §5.2 y radios a 0; `Ui::shadow` no dibuja. Los usos de acento como texto, línea o relleno de deslizador pasaron a `accent_ink`. Pruebas nuevas: `the_tokens_are_the_guides_values`, `each_mode_has_its_second_panel`, `the_text_is_readable_on_every_background_in_both_themes`, `the_accent_and_the_alerts_are_readable_as_text`, `the_text_over_a_fill_is_readable`, `a_rem_is_sixteen_logical_pixels`, `nothing_is_round`; todos los contrastes de §5.1 pasan. **Desviación:** `error` apunta a `punto-grabar` y no a `alerta-texto`, porque con los dos al mismo token fallaban `a_trouble_widens_the_badge…`, `without_trouble_the_badge_is_the_same` y `little_time_left_turns_amber` (rojo y ámbar dejaban de distinguirse); se revisa en 3.2. **Pendiente de ver:** en el tema claro la franja de la cabecera sale negra (capturas en `design/shots/1.1`); parece el color de borrado de la ventana, no un token: mirarlo en la fase 2. Las composiciones siguen siendo las viejas. Siguiente: 1.2.
- 2026-12-06 (Sonnet, 1.2): hecho. Saira Condensed 500/600/700/800 de `google/fonts` (commit 4662aa0, apuntado en `THIRD_PARTY.md`), cortadas con `subset_fonts.py`; Inter Regular queda solo para griego y cirílico (Saira no los tiene); Inter Medium y SemiBold borradas. `Weight` = Medium, SemiBold, Bold, ExtraBold; en la interfaz Regular→Medium y Medium→SemiBold. **Saira no tiene `tnum`** (sus cifras son proporcionales): F6 aplica; `TextSystem::shape` pone cada cifra en una celda del ancho de la más ancha. Pruebas nuevas: `tabular_digits_take_the_same_width` (renombrada; añade el reloj `11:11` vs `08:80`), `greek_and_cyrillic_fall_back_to_the_second_font`, `the_four_weights_of_the_text_font_are_four_different_faces`. `subset_fonts.py` leía `i18n.rs` (movido en 0.4): ahora lee `i18n/`. **Pruebas con anchos cambiados** (la fuente es mucho más estrecha y ya no desborda donde Inter sí): `a_narrow_window_drops_the_version_first…` (700→480), `the_creators_strip_also_drops…` (600→420), `the_strip_fits_the_smallest_window…` (360→260) y `the_texts_wrap_to_the_panel…` (200→110); la aserción es la misma. Pendiente de ver: tamaños de texto sin tocar (los fija cada fase), así que se ve más pequeño de lo que será. Capturas en `design/shots/1.1/saira-*`. Siguiente: 1.3.
- 2026-12-06 (Sonnet, 1.3): hecho. `luminifex-ui/src/arena/`: `type_scale` (10 estilos como `Type`, con mayúsculas al dibujar), `logo`, `button` (principal, secundario, grabando, de texto, de icono, con `lifted`), `segmented`, `switch`, `list_row`, `status_dot`, `slider`, `record_icon`, `field`; `Ui::disc`; `motion::cubic_bezier`, `arena_curve` y `Hover`. Todos reciben un `State {hover, focused, enabled}` y dibujan el contorno de foco ya, así que 1.4 solo tiene que dar el `focused`. Iconos añadidos: `CIRCLE`, `FOLDER`, `SLIDERS`. Guarda `the_arena_components_know_nothing_of_luminifex` en `architecture.rs`. Pruebas: medidas en rem, colores por estado, barra dentro del alto, texto acortado que no se sale, deshabilitado sin hover ni foco, y las de la curva. **Corrección al plan:** el punto de referencia de `cubic-bezier(.2,.9,.2,1)` en t=0,5 es **0,9626**, no 0,9 (se comprueba con una bisección independiente en la prueba). Interlineado 0.9 y espaciado -0.01em de `DISPLAY`: el motor de texto no los admite; se usa el de por defecto. Aún sin usar en pantallas. Siguiente: 1.4.
- 2026-12-06 (Sonnet, 1.4): hecho. `arena/focus.rs` (`FocusRing`, en `Ui.focus`, que `Ui::begin` pone al día) y `shell/keys.rs: focus_key_for` enrutado en `events.rs` **antes** de los atajos y solo si no se está escribiendo en un campo ni hay Ctrl. Fuera del foco solo se toma `F6`; el resto de teclas sigue su camino. `Tab` sigue abriendo el Estudio. Pruebas: `f6_enters_and_leaves`, `arrows_move_in_drawing_order_and_wrap`, `enter_and_space_press_the_focused_control`, `escape_leaves_the_focus`, `keys_outside_the_focus_are_not_taken`, `a_focused_slider_takes_left_and_right`, `a_control_that_goes_away_hands_the_focus_to_the_first`, `a_disabled_control_is_skipped_and_never_focused`, `the_focus_takes_f6_the_arrows_enter_space_and_escape_only`; las pruebas de teclas de `core` pasan sin cambios. **Difiere del plan:** en vez de pasar `focus: &mut FocusRing` a cada componente, los componentes reciben un `State` y la pantalla lo pide con `ui.focus.state(id, rect, nombre, hover, enabled)` (o `slider(...)`), que registra y devuelve el `State` con `focused`; `take_press(id)` y `take_adjust(id)` dan lo que el teclado pidió. Pendiente: que las pantallas lo usen (a partir de la Fase 2) y que `autohide` mire `ui.focus.is_active()` (3.3). **PAUSA 1 (fase terminada):** capturas de 1.1 y 1.2 en `design/shots/1.1` (oscuro y claro, es y en). Qué mirar: toda la app recta y con la paleta Arena y Saira Condensed, aunque las composiciones y los tamaños de texto siguen siendo los viejos hasta la Fase 2. Siguiente: 2.1.
- 2026-12-06 (Sonnet, 2.1+2.2): hecho juntos (la geometría y el dibujo no compilan por separado). `window_chrome.rs`: `HEADER_HEIGHT=64`, botones de 48 px con 16 px entre ellos, `Chrome.links` (rectángulos de los 4 enlaces, que la interfaz mide y el shell guarda del fotograma anterior), `Zone::{Content, Header, Button, Resize, Nav}`; fuera `rail`, `strip`, `nav` y `TitleBar`. `arena/header.rs` (pieza izquierda de 4 rem con logo, marca y enlaces con barra de 4 px en el activo; pieza derecha de 3 rem con estado y los tres botones; el de cerrar se pone en `rec`; el estado se acorta y luego desaparece, los enlaces nunca) y `luminifex-ui/src/shell/header.rs` (compone el texto de estado desde `NavView`/`Stats`: «NVENC listo, 0 pérdidas/s», «Sin codificador», Estudio «60 fps, 3.2 ms, …», «, en directo»; clics y teclado → `GoTo` o botón de ventana). Borrados `titlebar.rs`, `navbar.rs`, `rail.rs`, `strip.rs`. Textos `Nav*` en minúsculas y «Visor/Estudio» como en la guía. Pruebas nuevas en `window_chrome`, `arena::header` y `shell::header`; todo el espacio de trabajo pasa. **Aún no:** el Visor no llena toda la ventana con la cabecera flotando (Fase 4) y el contenido empieza siempre bajo la cabecera.
- 2026-12-06 (Sonnet, 2.3 parcial): la lista de atajos de la tira y la fila «Abrir el registro» de la barra lateral ya no existen; **vuelven en Ajustes con la Fase 9** (la página de Ajustes se rehace entera allí, no vale la pena tocarla dos veces). `os::renderer_name` queda sin uso hasta entonces (la versión «v… · D3D11» irá al pie de Ajustes). **PAUSA 2:** ver `creator`, `studio` y `settings` a 1280×720 y a 960×540: cabecera de dos piezas, enlaces con barra, estado a la derecha. Siguiente: 3.1.
- 2026-12-06 (Sonnet, 3.1–3.3 y 4.1–4.2, sin pausas por orden del autor): **3.1** `arena/toast.rs` sustituye a `toast.rs` (pieza plana `ink`/`bg`, a 6rem, 2,6 s en el Creador y 2,2 s en los demás, sin animación; parte líneas y no sale de la ventana). **3.2** `arena/fault.rs` + `take_words.rs` (títulos con concordancia y línea solo con lo que sigue grabando; «+n» si hay más); `rec::draw` ya no recibe el fallo (la insignia queda roja siempre; `trouble_label` y sus pruebas siguen hasta 6.1 donde se borra la insignia). **3.3** `arena/autohide.rs` (3 s, 220 ms, hacia el borde más cercano, sin opacidad; `Keep{dragging, focus_inside, always}`); **solo el Visor lo usa por ahora**; el Creador lo usará en la Fase 6 y la cabecera no se oculta todavía (anotado). **4.1/4.2** `viewer/` (`layout.rs`, `no_signal.rs`, `mod.rs`): pieza principal `accent` de 36×6rem pegada a la izquierda con hover de +6 px, pieza derecha `panel_viewer` con Juego/deslizador/«n %»/Foto [C] (y «Captura» si `snip`), pasa a apilarse en ventanas estrechas; la imagen del Visor va **bajo** la cabecera flotante y las lecturas bajan 2rem bajo ella; «Sin señal» con franjas de 4rem cada 8rem, título, pista y «{name} conectada» solo si el estado no es problema ni inactivo; cabecera «Esperando señal». F y C sin imagen no se envían y avisan («No hay imagen todavía» / «No hay imagen que guardar»). El botón de lecturas (`H`) ya no tiene botón en el Visor (la tecla sigue). **Pendiente:** mover las lecturas y la lista de fuentes al restilo completo (B1/B2), que siguen con su aspecto viejo; el ✓ de 4.x en el título del plan se pone cuando eso esté. **PAUSA 4 👤:** medir latencia (`arena-visor.csv`).
- 2026-12-06 (Sonnet, 5.1–5.3): `creator/` (`layout.rs`, `tiles.rs`, `footer.rs`): consola, cámara y micrófono con su barra de información de 6rem (se encoge si la ventana es baja), botón de cada ficha («Siempre se graba», «Se graba»/«No se graba», «Grabando» en rojo; con una toma en marcha avisa «Detén la grabación para cambiar las fuentes»), barras del micrófono con el historial del nivel real, listas de dispositivos por ficha (F22: pulsar el origen; la cámara lleva además el retraso con − y +), pie con Resumen, Guardar clip, Solo grabar y Jugar y grabar (una fila a partir de 90rem, dos por debajo); `take::media_files` (F20). La imagen del juego va en el rectángulo de la consola (`picture::creator_area`) y la cámara en el suyo, 16:9 entera con bandas `behind_video`. **Desviaciones:** (1) las lecturas (HUD) no se dibujan en el Creador con fichas (la información de cada fuente está en su ficha); (2) la guía 9:16 no tiene botón (no hay acción para ella; se anota como pendiente); (3) la insignia roja de la toma ya no se dibuja con las fichas (el reloj está en «Solo grabar»); (4) la ficha de cámara sin cámara abre la lista al pulsar «No se graba». El Creador a pantalla completa sigue con la barra vieja hasta 6.1. Pruebas nuevas: `the_tiles_keep_their_margins_at_1440_and_960`, `nothing_overlaps`, `the_preview_is_never_stretched`, `play_and_record_starts_and_goes_full_screen_in_one_step`, `back_to_the_game_does_not_restart_anything`, `the_summary_counts_the_real_files`, `sources_cannot_change_while_recording`, `each_tile_lists_its_own_devices`, `the_bars_follow_the_level_and_rest_when_off`. **Pendiente de ver 👤:** el vídeo del juego no debe llevar nada de la interfaz (toma de 60 s, `take_compare.py`).
- 2026-12-06 (Sonnet, 6.1 y fin de `controls/`): `creator/fullscreen.rs`: capa que se oculta (3 s, 220 ms) con el monitor de la cámara de 19rem arriba a la derecha («Solo la ves tú…»), el estado de cada fuente y «SALIR [F]» abajo a la izquierda, «GUARDAR CLIP» y «DETENER {reloj}» / «GRABAR TODO» abajo a la derecha; el aviso de fallo sigue visible aunque la capa se oculte. Como Visor y Creador ya tienen piezas propias, **se borra `controls/` entero** (la barra vieja, su cámara, su franja y sus pruebas: `the_creators_bar_has_everything_to_record`, `both_bars_hide_after_the_same_time`, `the_camera_shows_in_the_creator_and_hides_with_the_bar`, etc., cuyo contenido ahora cubren `viewer/tests.rs` y `creator/tests.rs`: `exiting_full_screen_does_not_stop_the_take`, `record_all_appears_when_not_recording`, `the_monitor_is_never_in_the_video_rect`, `the_layer_slides_away_and_takes_no_clicks`). Se quita `IDLE_HIDE_SECS` de `design.rs`. **Desviaciones:** los puntos de estado usan `Dot::Off` para «desconectado/apagado» (no hay punto de fallo); falta el botón «Mostrar/Ocultar monitor de cámara» y la guía 9:16 (sin acción propia salvo `ToggleCameraView`, que queda sin botón en pantalla completa: **pendiente**). **6.2 pendiente:** textos «Grabando/Guardado/Clip guardado en {n} archivos separados» (hace falta el número de archivos de esa toma).
- 2026-12-06 (Sonnet, 2.3 y 10.1 y 9.1): **Ajustes** rehecha con componentes Arena (`settings/mod.rs`, `settings/shortcuts.rs`): «AJUSTES» en `DISPLAY`, grupos `SECTION`, filas de etiqueta 22rem y control 30rem (la etiqueta pasa encima si no cabe), opciones contiguas, interruptor Sí/No con la frase debajo, «Registro de la app — Abrir» (pide abrir el registro como hacía el riel) y el panel «ATAJOS» con los atajos reales y «v{versión} · D3D11» al pie; baja bajo las opciones si no cabe; la página se desplaza con la rueda si es más alta que la ventana. Pruebas: `the_shortcuts_are_the_machines`, `a_hotkey_the_machine_did_not_give_is_not_listed`, `the_viewer_lists_only_what_playing_uses`, `the_log_button_asks_for_the_log_and_nothing_else`. **Estudio, pie (9.1):** `studio/footer.rs` (Audio con volumen e interruptor del micrófono, Guardar clip, Grabar con su reloj, Emitir; sin clave abre la sección Emisión; sin reloj de emisión porque el modelo no lo trae: no se inventa) y la columna de 18rem a cada lado, margen de 1rem, sin franja de estado (su texto va a la cabecera); las pruebas de medidas de `layout.rs` y `shell/studio.rs` usan ya las constantes; se borró `the_status_strip_sits_over_all_the_cards_with_one_margin_below`. **Pendiente (Estudio, 7.x y 8.x):** las columnas, la lista de escenas, la barra de transición y las secciones del panel derecho siguen con su composición vieja (ya con los colores, la tipografía y las esquinas rectas de Arena): rehacerlas con `list_row`, `segmented` y `field` queda para la iteración con el autor.
- 2026-12-06 (Sonnet, 12.3 parcial, 7.1, 11): `Ui::rect` y `Ui::panel` sin radio, `Ui::shadow` y `RADIUS_*` borrados; guarda `only_the_record_icon_draws_a_disc`. Filas de escenas con `list_row` (4rem) y texto del Estudio, el HUD, el selector de fuentes, los recortes y la insignia de grabar en la escala Arena (16/20 px). Cabecera: en Estudio y Ajustes se pinta el fondo entre sus piezas. Creador: la barra de cada recuadro usa tipos menores si la ventana es baja. **Sin hacer:** 7.2 (crear/renombrar/borrar con campo en el sitio), 8.x (barra de transición, tarjeta de capas con filas de 5rem, «Más del Estudio»), pasada completa del tema claro (11), 12.1/12.2 (teclado, escalas, ventana mínima: el Creador a 960 × 540 sigue apretado), campos antiguos de `Theme`, claves `Trouble*`/`StripLabel` muertas, `ARCHITECTURE.md` y nota en `REDESIGN_PLAN.md`, 6.2, autohide de la cabecera.
- 2026-12-07 (Sonnet, 7.2 y 8.x): **Estudio rehecho.** Columnas pegadas a los bordes (18rem; 14rem en ventanas estrechas); escenas en filas de 4rem que se renombran en la fila y se borran con el botón que pregunta; capas en filas de 5rem (con asa, subir, bajar y quitar mientras se mueven); a la derecha, capas, «Añadir fuente», «Más» y cada sección con «Volver a las capas»; barra de transición con «Mover capas» y sus herramientas. Se quitan la franja de estado (`studio_status.rs`) y el acordeón (`Scope::Full` queda solo en pruebas). Creador: fondo, botón «Pantalla completa [F]» en la consola y «Sin cámara» cuando no hay ninguna. **Desviación:** no hay «Ventana no disponible» porque `LayerView` no trae ese dato.
- 2026-12-07 (Sonnet, 6.2 y pendientes de 3.3, 4 y 6.1): avisos «Grabando/Guardado/Clip guardado en {n} archivos separados» con el número contado al empezar cada toma o clip (`take_words::TakeCounts`; fuera del Creador se queda el aviso de siempre); «Guardado» solo cuando llega `RecordingSaved`. Pantalla completa del Creador: el estado de la cámara muestra u oculta su monitor, la guía 9:16 vuelve sobre la cámara (siempre, sin botón propio) y queda un reloj pequeño mientras se graba con la capa oculta. La cabecera del Visor se oculta con sus piezas. El pie del Creador llega a los dos bordes.
- 2026-12-07 (Sonnet, B1, B2 y 11): lecturas y lista de fuentes con el estilo Arena (se ocultan con las piezas del Visor, salvo con la lista abierta); controles de las secciones del Estudio de 3rem, con el elegido en `accent`. Ningún color escrito a mano en `luminifex-ui` (guarda `the_interface_takes_every_colour_from_the_theme`) y **fuera los nombres viejos de `Theme`**; queda `wash`, el velo bajo el puntero.
- 2026-12-07 (Sonnet, 12.1–12.3): teclado en las secciones del Estudio, las lecturas y la lista de fuentes. Ventana mínima **960 × 664** (antes 960 × 540): el pie del Estudio pasa a dos filas por debajo de 1272 de ancho y la imagen no baja de 480 × 270 (`the_smallest_window_still_has_a_picture_of_480_by_270`). Borrados los textos e iconos sin uso y recortada la fuente de iconos; `ARCHITECTURE.md` al día y nota en `REDESIGN_PLAN.md`. **Sin hacer:** la prueba por pantalla `every_control_is_reachable_with_the_keyboard`; el nombre como globo al enfocar un botón de solo icono; teclado y restilo del recorte de pantalla (`snip.rs`, solo se corrigieron sus colores); el repaso de medidas fuera de escala (12.3, paso 4).
- **Pendiente 👤 (con capturadoras):** toma de referencia y comparación (`take_compare.py`) y latencia (0.2, PAUSA 4 y PAUSA FINAL); recorrer §9 con la app real, en especial grabar, guardar clip, emitir, mover capas con el ratón y el foco con `F6`.
