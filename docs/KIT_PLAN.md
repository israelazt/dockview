# Fexarium Kit en Luminifex

Rama `fx-kit`, sacada de `migration/rust`. Es la tarea 7.3 del plan del kit.

## Cómo está montado

- `luminifex-ui` depende de `fx-ui` por la etiqueta `v0.1.0` del repositorio público, así que la rama compila en cualquier equipo. Para probar un cambio del kit sin publicarlo, se pone `path` en `Cargo.toml` y no se sube. Cuando esté en crates.io, `fx-ui = "0.1"`.
- Luminifex sigue pintando con su propio renderizador sobre el vídeo. `crates/luminifex-ui/src/kit/` traduce la lista de dibujo del kit a sus vértices y mide el texto con cosmic-text, con las reglas del pintor del kit (línea base, centrado de mayúsculas, corte con «…»).
- Los colores siguen siendo los de Luminifex: `kit::kit_theme` los pone en el tema del kit.
- Pasar a `fx-paint-win` no entra aquí (depende de comparar DirectWrite con cosmic-text).

## Cómo se comprueba

```
cargo build -p luminifex
tools\ui_shots.ps1 -Out design\shots\fx-despues
python tools\ui_compare.py design\shots\fx-antes design\shots\fx-despues
```

`design\shots\fx-antes` se sacó con el programa de antes de tocar nada.

## Pasos

1. Puente, medidas, tema e iconos del kit. Ninguna pantalla lo usa todavía: las capturas deben salir idénticas.
2. `switch` pasa a dibujarse con el kit.
3. `autohide` y `focus` pasan a ser los del kit (solo lógica). El del kit corrige un fallo que el de aquí tiene: una barra ya escondida vuelve a asomar en cada fotograma.
4. El resto, cuando se decida la tabla de abajo.

## Lo que no encaja (decide el autor)

El plan del kit pide borrar `arena/` y que las capturas salgan sin diferencias. Las dos cosas a la vez no se pueden en estos casos:

| Pieza | Luminifex hoy | Kit |
|---|---|---|
| Opciones contiguas | Todas del mismo ancho, llenan el área | Cada una del ancho de su texto |
| Deslizador | Solo la pista; la etiqueta y el valor los pone la pantalla | Etiqueta, pista y valor juntos |
| Punto de estado | Solo el cuadrado | Cuadrado y texto; otros colores para «apagado» |
| Fila de lista | Solo el fondo; el contenido lo pone la pantalla | Nombre, detalle e icono dentro |
| Aviso breve | Parte en varias líneas | Una línea de alto fijo |
| Campo de texto | Si no cabe, enseña el final (se está escribiendo); no lo usa ninguna pantalla | Corta el final con «…» |
| Cabecera | Pieza derecha de 3 rem, botones de ventana separados, nombre inclinado | 2 rem, botones pegados, nombre recto |

Para cada una hay dos caminos: **cambiar Luminifex** (gana el diseño del kit, las capturas cambian) o **ampliar el kit** (una opción para lo que Luminifex hace hoy). Mi recomendación: ampliar el kit en deslizador, fila de lista, aviso breve y campo, porque lo de hoy es mejor o más flexible, y cambiar Luminifex en las demás.

Además, el kit centra las mayúsculas y Luminifex centra la caja de la línea: cualquier texto que pase al kit puede moverse 1 px.

## Estado

- 2026-12-07: línea base de capturas en `design\shots\fx-antes` (92).
- 2026-12-07: pasos 1 a 3 hechos. Capturas frente a `fx-antes`: con el puente solo, cambian las lecturas en vivo y el borde de las barras de prueba; con los interruptores, además su texto baja 1 px; con la marca nueva, la cabecera se desplaza 10 px. Nada más.
- 2026-12-07: el fallo del auto-ocultado se reprodujo con una prueba (`once_gone_they_stay_gone`) antes de cambiarlo.
- 2026-12-07: iconos nuevos de `fexarium-brand` (`.ico` y logo de la cabecera), en un commit aparte para poder llevarlo a `migration/rust`. El logo nuevo es 10 px más ancho.
- 2026-12-07: en `luminifex-platform` hay fallos **anteriores** a esta rama, que salen igual en `migration/rust`: pruebas de `recorder::clip_take_tests` y `take_camera_tests` que fallan unas u otras según la pasada, y con `--test-threads=1` una violación de acceso en `secrets::tests::a_secret_round_trips_and_is_not_stored_in_the_clear` (esa prueba sola pasa). Sin tocar: hay que mirarlos aparte.
