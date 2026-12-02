# Purifex: actualizador de drivers gratuito y eficiente (plan, 2026-11-16)

> Estado: **solo plan**. Ningún código escrito. Las decisiones marcadas con **(D)** esperan confirmación del autor.

## Qué es

Una app de Windows que detecta los drivers desactualizados o ausentes, descarga la versión firmada correcta y la instala **con copia de seguridad y vuelta atrás**. Es lo que hace Driver Booster, pero:

- **Gratuita de verdad**: sin versión «Pro», sin límite de velocidad ni de cantidad, sin anuncios, sin instalar programas ajenos, sin telemetría.
- **Eficiente**: un solo ejecutable pequeño, **sin proceso residente**, el análisis local en milisegundos (lo único lento es la red), nada que arranque con Windows.
- **Segura por diseño**: lo que no puede verificar, no lo instala.

No es un «optimizador» de PC ni limpia el registro. Hace una cosa.

## Posicionamiento: por qué Purifex y no otra

Las alternativas fallan en lo mismo: Driver Booster es de pago, con anuncios y empuja instalarlo todo; Snappy Driver Installer es gratis pero tosco y arriesgado; DriverPack ha estado asociado a software no deseado. La diferencia está en la **confianza**, no en tener más botones. Tres pilares y dos extras:

**Pilares (definen la v1)**

1. **Confianza verificable.** Código abierto, sin anuncios, sin telemetría, sin programas ajenos. Cada acción se explica antes de hacerla («voy a instalar X porque Y; firmado por Z; así lo deshaces»). Hay modo de **simulación** que muestra lo que haría sin tocar nada.
2. **Máquina del tiempo de drivers.** Cada instalación guarda una instantánea; el historial permite volver a **cualquier** estado anterior, no solo al último, y por dispositivo o en bloque. Es el miedo número uno de quien actualiza drivers.
3. **Honestidad sobre actualizar.** «Hay una versión nueva» no significa «debes instalarla». Cada candidato lleva un **nivel de riesgo** y un motivo, y la app puede decir «esto funciona, no lo toques». Dos canales: **estable** (por defecto: solo lo que lleva tiempo publicado y sin problemas conocidos) y **última**. Es lo contrario de las apps que viven de las descargas.

**Extras (suben el valor, no bloquean la v1)**

4. **Asesor con IA opcional** (diagnóstico de fallos y notas de versión explicadas), con la clave del propio usuario y también con modelos gratuitos o locales. Detalle más abajo.
5. **Pensada para jugadores y streamers**: conoce la GPU y la capturadora, y puede avisar de regresiones conocidas. Encaja con Luminifex dentro de la familia Fexarium. *Aspiración*: depende de tener datos fiables de regresiones; no se promete en la v1.

**Ventajas de herramienta, casi gratis en la arquitectura**

- Ejecutable **portable**, sin proceso residente, y salida `--json` para scripts y técnicos.
- **Copia completa y restauración** de todos los drivers para un Windows recién instalado.
- **Limpieza segura del almacén de drivers** (`DriverStore`), mostrando los GB recuperados y con la misma copia y vuelta atrás.

**No se hace (a propósito):** informes anónimos de la comunidad («a 1.200 personas les funcionó»). Es valioso, pero choca con «sin telemetría» y exige servidor y moderación. Si algún día se hace, solo con consentimiento explícito.

## Cómo se sabe qué driver es el correcto (el problema difícil)

El valor de Driver Booster es su base de datos. No tenemos una, así que se usan **fuentes oficiales por capas**, de más a menos fiable:

| Capa | Fuente | Cubre | Riesgo |
|---|---|---|---|
| 1 | **Windows Update Agent** (API COM `IUpdateSearcher`, criterio `Type='Driver' AND IsInstalled=0`) | Casi todo el hardware: red, audio, chipset, periféricos | Ninguno: es la API oficial, ya firmada (WHQL) y con el emparejamiento por ID hecho por Microsoft. Va algo retrasada respecto al fabricante |
| 2 | **Fabricantes de GPU** (NVIDIA, AMD, Intel): comprobar su última versión publicada y descargar su instalador/paquete | Donde más importa estar al día (juegos) | Los puntos de consulta no son API pública estable: se aíslan tras un puerto y se pueden romper sin que lo demás falle |
| 3 | **Catálogo de Microsoft Update** buscando por ID de hardware | Lo que la capa 1 no ofrece | Es una web, no una API: frágil. Solo si hace falta |
| 4 | **Índice abierto** propio (ID de hardware → versión, URL oficial, SHA-256) en un repositorio | Lo que ninguna otra capa resuelve | Coste de mantenerlo. Se decide al final, con datos de cuánto falta |

Principio: **la fuente es una pieza intercambiable** (`trait DriverSource`), igual que los puertos de Luminifex. Añadir o perder una fuente no toca el resto.

## Reglas de seguridad (no negociables)

1. **Solo drivers firmados**: se verifica la firma del catálogo (`.cat`) con `WinVerifyTrust` antes de instalar. Sin firma válida, no se instala.
2. **Emparejar bien**: se compara el ID de hardware (`HardwareIds`) antes que los IDs compatibles; nunca se ofrece un driver genérico encima de uno específico mejor.
3. **Ni BIOS ni firmware** en la primera versión: solo drivers de dispositivo.
4. **Antes de instalar**: punto de restauración del sistema (`SRSetRestorePoint`) y exportación del driver actual (`pnputil /export-driver`) a una carpeta de copias.
5. **Vuelta atrás con un clic** por driver: quita el nuevo y reinstala la copia.
6. **Nunca reiniciar sin permiso**: si hace falta, se avisa y se deja elegir.
7. **Mínimo privilegio**: la ventana corre **sin** administrador; instalar lo hace un **ayudante elevado** aparte (UAC al instalar, no al abrir). Analizar no pide permisos.
8. **Nada instalado a escondidas**: cada instalación la elige el usuario; nada se actualiza solo en v1.

## Qué hace la primera versión

- **Analizar**: lista dispositivos con driver actual (proveedor, versión, fecha, INF), y candidatos con motivo («versión más nueva», «fecha más nueva», «sin driver»), **nivel de riesgo** y canal (estable / última). Puede concluir «no tocar».
- **Simulación**: muestra qué se instalaría y cómo se deshace, sin tocar nada.
- **Instalar** los elegidos, con instantánea y punto de restauración; progreso real y resultado por driver.
- **Historial y vuelta atrás** a cualquier estado anterior (máquina del tiempo).
- **Informe** en texto/JSON de lo detectado (`--json` por consola).
- **Dispositivos sin driver** (código de problema 28), copia completa y limpieza del almacén llegan en bloques posteriores (ver tabla).

Fuera de v1: análisis programado, instalación automática, firmware/BIOS, servicio residente, informes de la comunidad.

## Arquitectura

Misma disciplina que Luminifex: núcleo puro y probable, Windows aislado detrás de puertos, `main` solo orquesta, guardas de arquitectura que hacen que romper una regla **no compile ni pase tests**.

```
apps/purifex            ventana (orquesta, sin lógica)
apps/purifex-helper     ayudante elevado: solo instala/deshace lo que se le ordena
crates/
    purifex-domain      QUÉ: dispositivo, driver, candidato, versión y fecha comparables, plan de instalación,
                        políticas de emparejamiento y seguridad, historial. Sin Windows, sin red, sin disco
    purifex-sources     DE DÓNDE: las fuentes (Windows Update, GPU, catálogo, índice) tras el puerto DriverSource
    purifex-win         CÓMO en Windows: inventario (SetupAPI/CfgMgr32), WUA (COM), firma (WinVerifyTrust),
                        instalación (DiInstallDriver/pnputil), punto de restauración, copias
    purifex-core        CUÁNDO: servicios Inventory, Candidates, Installer, Backup; Model/Action como en Luminifex
    purifex-ui          CÓMO SE VE (ver D2)
```

Dependencias solo hacia abajo; `core` trabaja contra puertos (`SystemInventory`, `DriverSource`, `DriverInstaller`, `SignatureVerifier`, `BackupStore`) y por eso se prueba entero con dobles, sin tocar Windows.

**Ayudante elevado**: la app lo lanza con `runas` solo al instalar, hablan por una tubería con nombre y el ayudante **revalida** todo (firma, ruta, hash) en vez de fiarse de la app; así una app comprometida no puede pedirle instalar cualquier cosa. Termina al acabar.

## Pruebas

- Dominio y core: tests con dobles (inventarios sintéticos, fuentes falsas, instalador falso). Aquí vive casi toda la lógica de decisión (¿es más nueva?, ¿está bien emparejado?, ¿qué pasa si falla a mitad?).
- Escaneo real (solo lectura) se puede probar en el PC del autor sin riesgo.
- **Instalar de verdad nunca se prueba en el PC principal**: solo en una máquina virtual o con una orden explícita. Los tests que tocan el sistema van `#[ignore]` y se piden a mano.
- Reglas de seguridad como tests con nombre propio (instalar sin firma = rechazado; ID genérico sobre específico = no ofrecido; fallo a mitad = vuelta atrás).

## Bloques (pausa de revisión al terminar cada uno)

| Bloque | Contenido | Resultado visible |
|---|---|---|
| **0 Cimientos** | Decidir D1–D7; esqueleto de crates y guardas de arquitectura; `purifex-domain` con tipos, comparación de versiones/fechas, **nivel de riesgo, canal (estable/última) y la decisión «no tocar»** (con tests) | Compila, guardas verdes |
| **1 Inventario** | `purifex-win`: leer dispositivos y drivers con SetupAPI/CfgMgr32; `purifex scan` y `--json` por consola | Lista real de tu PC en milisegundos |
| **2 Candidatos (capa 1)** | Fuente Windows Update; emparejamiento por ID; riesgo y canal aplicados; `purifex scan --updates` | Qué ofrece Microsoft y qué conviene |
| **3 Seguridad y máquina del tiempo** | Verificación de firma, instantánea del driver actual, punto de restauración, **historial y vuelta atrás a cualquier estado**, modo simulación — todo sin instalar aún (se prueba exportando) | Instantánea y restauración demostradas |
| **4 Instalar** | Ayudante elevado + tubería; instalación y deshacer reales; historial alimentado | Primera actualización de un driver real (en VM) |
| **5 GPU (capa 2)** | NVIDIA / AMD / Intel tras el puerto | Versión de GPU al día |
| **6 Interfaz** | Pantallas: análisis (con el «por qué» y el riesgo de cada fila), simulación, progreso, historial/línea de tiempo, ajustes; tema, es/en | La app usable |
| **7 Sin driver y catálogo (capa 3)** | Dispositivos sin driver (problema 28); catálogo si hace falta | Cubre lo que quedaba |
| **8 Herramienta de técnico** | Copia completa y restauración de todos los drivers; limpieza segura del `DriverStore` con GB recuperados; modo portable | Útil para formatear y para mantenimiento |
| **9 Asesor (IA, opcional)** | Puerto `Advisor` y adaptadores (ver más abajo): diagnóstico de fallos y explicación de notas de versión; vista previa y consentimiento; esquema validado contra los candidatos | «Se me cuelga el PC» → driver sospechoso y vuelta atrás |
| **10 Distribución** | Instalador y portable, firma de código, CI, publicación; ayuda con las opciones de IA gratuitas | Primera versión pública |

El motor (bloques 0–5) funciona por consola antes de que exista ninguna ventana: así se puede confiar en él antes de pintarlo. El bloque 9 puede adelantarse o moverse sin tocar el motor, porque el asesor solo explica y nunca decide.

## Asesor con IA (bloque 9)

**Principio:** la IA aconseja y explica; **nunca decide qué se instala**. Firma, emparejamiento, copia y vuelta atrás son código determinista. La salida del modelo son datos estructurados que se **validan contra la lista real de candidatos**: no puede añadir URL, hash ni dispositivo. La app completa funciona igual sin IA, que viene **desactivada por defecto**.

**Usos:** (1) diagnóstico de fallos (volcado de pantalla azul, errores del Visor de eventos → driver sospechoso y si volver atrás); (2) explicar cada actualización a partir de sus notas de versión; (3) fuera de la app, tarea de CI que propone filas del índice abierto (capa 4) para revisión humana. El asistente de chat libre queda fuera de la v1.

**Proveedores (clave propia del usuario):**

| Adaptador | Cubre |
|---|---|
| Anthropic (API de mensajes) | Claude |
| Compatible con OpenAI (URL base, clave y modelo configurables) | OpenAI, OpenRouter, Groq, Gemini (endpoint compatible), y **local** con Ollama o LM Studio |
| Gemini nativo (solo si hace falta) | Gemini |

**Opciones gratuitas** (comprobar condiciones vigentes al implementar): modelo **local** (Ollama/LM Studio: gratis, sin límites, privado; un modelo pequeño sirve para notas de versión y es más flojo para diagnóstico); **planes gratuitos en la nube** (Gemini AI Studio, Groq, OpenRouter `:free`, GitHub Models: con límites, y algunos pueden usar lo enviado para entrenar, lo que la vista previa debe advertir). **No se incluye ninguna clave compartida en la app**: se extrae del ejecutable y se agota.

**Configuración:** sección «Asesor» en Ajustes con perfiles (p. ej. uno barato para explicar y otro capaz para diagnosticar), «Probar conexión» y contador de tokens por consulta. Las claves se guardan con el almacén de secretos de Windows, nunca en `settings.json`.

**Privacidad:** un inventario de hardware identifica un equipo. Se envía solo lo mínimo para la pregunta, con **vista previa de lo que sale y consentimiento explícito cada vez**; nada en segundo plano.

**Código nuevo:** solo un cliente HTTPS pequeño (`dockview-stream` ya trae TLS con `rustls`); sin SDK por proveedor.

## Decisiones abiertas

- **(D1) Fuentes de v1.** Recomiendo capas 1 + 2 (Windows Update + GPU) y dejar 3 y 4 para cuando se vea cuánto falta. Es lo más seguro y se puede entregar rápido.
- **(D2) Interfaz.** Luminifex ya tiene el motor de interfaz (`dockview-ui`), el tema y el dibujo en GPU, pero están mezclados con captura/audio/codificador en `dockview-platform`. Opciones: **(a)** hacer primero la extracción `fexarium-ui`/`fexarium-win` del plan Fexarium (reutilización limpia, retrasa Purifex y es justo el trabajo que querías dejar un rato); **(b)** usar la UI de Luminifex como dependencia directa (rápido pero arrastra todo); **(c)** hacer el motor (bloques 0–5) ahora, que no necesita ventana, y decidir la UI en el bloque 6. Recomiendo **(c)**: cambia de tarea de verdad y no obliga a decidir nada todavía.
- **(D3) Elevación.** Ayudante elevado aparte (recomendado, más seguro) frente a pedir administrador al abrir (más simple).
- **(D4) Dónde vive.** Monorepo actual como `apps/purifex` (comparte la familia, el tema y las guardas; recomendado dado el nombre `-ifex`) frente a repositorio aparte.
- **(D5) Datos.** `%APPDATA%\Fexarium\Purifex\` (ajustes, historial) y copias de drivers en una carpeta elegible (por defecto `Documentos\Purifex\Copias`).
- **(D6) Licencia** del código y, si llega, del índice abierto.
- **(D7) Asesor de IA.** Clave propia del usuario (recomendado) frente a un servicio tuyo más adelante; esto cambia la sección de privacidad. También si el bloque 9 va antes o después de la interfaz.
