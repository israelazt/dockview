# Plan: emitir a varias plataformas a la vez (Twitch, YouTube, Kick y TikTok)

> Estado: **plan escrito, sin empezar** (2026-12-07). Lo escribe Opus y lo ejecuta Sonnet, una tarea cada vez. Las decisiones con **(D)** esperan al autor en la PAUSA 0; las demás están cerradas.

## Qué se quiere

Lo pidió el autor (2026-12-07): planificar con detalle **la emisión y la emisión múltiple** a las plataformas más comunes: **Twitch, Kick, YouTube y TikTok**.

Así queda:

- En el Estudio, la sección **Emisión** deja de tener una sola dirección y una sola clave. Pasa a tener una **lista de destinos**. Cada destino tiene su plataforma, su servidor, su clave y su **formato**: horizontal (16:9) o vertical (9:16). Cada uno se enciende o se apaga con un interruptor.
- **Emitir** arranca todos los destinos encendidos. Durante el directo se puede encender o apagar uno sin cortar los demás.
- Cada destino muestra su propio estado: conectando, en directo, reconectando o fallo. También muestra su salud y lo que envía. Si uno falla, por ejemplo porque la clave de TikTok caducó, **los demás siguen**.
- Para TikTok, y para quien quiera emitir en vertical a YouTube o a Twitch, hay un **lienzo vertical**. Se genera solo a partir de la escena, con un encuadre que se elige de entre unos pocos (M9), y únicamente existe mientras algún destino vertical está emitiendo.
- **Se codifica una sola vez por formato.** Diez destinos horizontales cuestan lo mismo en la GPU que uno. Cada destino de más solo cuesta red.

## Lo que ya hay (comprobado el 2026-12-07)

| Hecho | Dónde |
|---|---|
| Emisión a **un** destino por RTMP y RTMPS, con código propio: FLV, AMF0, chunks, `Publisher` y reconexión con esperas de 1 s a 30 s. TLS con `rustls` y `webpki-roots` | `crates/luminifex-stream` (`output.rs`, `rtmp/`, `tcp.rs`), A-1 de `STREAMER_PLAN.md` |
| **Un solo hilo** (`live-stream`) hace todo: toma la imagen, codifica H.264 por hardware y AAC, y **envía bloqueando** (`write_all`, con `WRITE_TIMEOUT` de 10 s). Conectar también bloquea, hasta 10 s (`PATIENCE`) | `luminifex-platform/src/live_stream.rs` (`run`, `open`), `luminifex-stream/src/tcp.rs` |
| `StreamOutput::push_video` recibe un `EncodedFrame`, lo pasa de Annex B a AVCC y saca el SPS y el PPS **dentro de cada salida** | `output.rs:136`, `annexb.rs`, `flv.rs` |
| `FrameSlot` tiene **una** derivación para emitir (`stream_tap`) | `luminifex-domain/src/frame.rs:206` |
| Puerto `StreamMachine::start_stream(slot, StreamRequest)` y `StreamHandle`. El doble está en `luminifex-core/src/testing/stream.rs` | `luminifex-domain/src/broadcast.rs:194` |
| `StreamService` guarda **una** clave (`"stream-key"`) cifrada con DPAPI (`SecretStore`) y traduce los estados en `StreamEvent` | `luminifex-core/src/stream_service.rs` |
| `StreamSettings { url, fps, video_kbps }`, con los límites `MIN_KBPS = 500` y `MAX_KBPS = 51_000` | `luminifex-domain/src/stream_settings.rs` |
| `Platform { Twitch, YouTube, Kick }` con el bitrate que recomienda cada una (solo consejo) y `of_address` | `luminifex-domain/src/stream_advice.rs` |
| Salud de la emisión (estable, inestable o mala) juzgada en ventanas de 5 s | `luminifex-domain/src/stream_health.rs` |
| Direcciones de serie: Twitch `rtmps://live.twitch.tv:443/app`, YouTube `rtmps://a.rtmps.youtube.com:443/live2` y Kick `rtmps://fa723fc1b171.global-contribute.live-video.net:443/app` | `luminifex-ui/src/studio/stream.rs:39` |
| El compositor de escena se crea con `SceneCompositor::start(layers, out_slot, width, height)` y cambia de capas con `set_layers`. Las capas son `Layer { slot, rect: NormRect, fit, visible, opacity }` | `luminifex-platform/src/compose/scene.rs`, `luminifex-domain/src/sources.rs:109` |
| Acciones `ToggleStream`, `SetStreamUrl`, `SetStreamKey`, `SetStreamFps` y `SetStreamKbps`, y vista `StreamView` | `luminifex-domain/src/view.rs:163, 265-282` |
| **Falta todavía** la prueba contra un servidor público real. Por decisión del autor, se hace al final | A-1, «Estado» de `STREAMER_PLAN.md` |

Lo que no está comprobado lo comprueba la tarea 0.1.

## Las plataformas (lo que se sabe hoy; lo confirma 0.2)

Estos datos cambian sin aviso. En la app son **consejo, nunca un límite**, igual que hoy `stream_advice.rs`. Las direcciones siempre se pueden editar.

| | Twitch | YouTube | Kick | TikTok |
|---|---|---|---|---|
| Protocolo | RTMPS (RTMP también) | RTMPS preferido | **Solo RTMPS** | RTMP/RTMPS, con la dirección que da TikTok |
| Dirección | Fija, la de serie | Fija, la de serie | **Puede ser distinta en cada cuenta**: se copia del panel de Kick | **Cambia en cada directo**: la dan TikTok LIVE Studio o el LIVE Center |
| Clave | Fija hasta que se cambia | Fija por emisión | Fija hasta que se cambia | **Nueva en cada directo** |
| Vídeo que usamos | H.264, CBR, keyframe cada 2 s | H.264 (también admite HEVC y AV1 con Enhanced RTMP), keyframe cada 2 s, nunca más de 4 s | H.264, CBR, keyframe cada 2 s | H.264, keyframe cada 2 s |
| Formato esperado | 16:9 | 16:9, y también acepta vertical | 16:9 | **9:16** |
| Bitrate a 1080p | 3000–6000 | 3000–9000 | 3000–8000 | Por confirmar en 0.2 |
| Audio | AAC 128 kbit/s | AAC 128 kbit/s | AAC | AAC |
| ¿Quién puede emitir con un programa propio? | Todos | Todos (el canal tiene que tener el directo activado) | Todos | **Solo las cuentas a las que TikTok da acceso.** Según fuentes de terceros, exige seguidores, mayoría de edad y, desde 2025, un mínimo de contenido de juegos. Luminifex no puede saltárselo |

**Normas de emisión múltiple.** Cada plataforma tiene sus condiciones, por ejemplo las de Twitch para los socios con contrato. Luminifex no las aplica ni las comprueba: es cosa de la cuenta del autor. 0.2 las apunta y el README avisa.

## Fuera de este plan

| Qué | Por qué |
|---|---|
| **Enhanced Broadcasting y el formato doble de Twitch** (varias calidades codificadas en el PC, `GetClientConfiguration`, multipista) | Necesita un protocolo nuevo (Enhanced RTMP multipista), HEVC y la configuración que dicte Twitch. Es otro plan, el que sigue a este |
| **HEVC y AV1** con Enhanced RTMP (YouTube) | Lo mismo: primero tiene que funcionar H.264 en varios destinos. Los riesgos de A-1 ya lo dejaban para después |
| Calidades distintas en dos destinos del **mismo** formato (por ejemplo, 6000 a Twitch y 9000 a YouTube) | Sería un codificador por destino. Cada formato usa una calidad, y si no le conviene a una plataforma se avisa (M5) |
| Conectar cuentas (OAuth), cambiar el título y la categoría, y pedir la clave de TikTok por API | Es D-2 de `STREAMER_PLAN.md`. La API de TikTok para directos es solo para socios |
| Chat y alertas | Son C-3 y C-4 de `STREAMER_PLAN.md` |
| Medir la velocidad de subida con una prueba de red | Luminifex no usa la red salvo para emitir. Se muestra la subida que hace falta (M11) y la salud de cada destino |
| SRT y WHIP | Ninguna de las cuatro plataformas los pide hoy para emitir |
| El bitrate adaptativo (lo que falta de A-3) | Funciona igual con uno o con varios destinos y va en su propia tarea. Este plan deja preparado el lugar donde irá (riesgo 5) |

## Cómo se trabaja

Valen las 12 reglas de «Cómo se trabaja» de `CREATOR_PLAN.md`:

- un commit con push por tarea;
- la puerta en verde con `LUMINIFEX_NO_HARDWARE=1` y `-j 4`;
- no abrir la app;
- las decisiones no se cambian, y los bloqueos se escriben en «Estado»;
- ninguna prueba se relaja;
- sin dependencias nuevas;
- los textos van en `i18n`, en inglés y en español;
- 400 líneas como máximo por archivo.

La rama es la que diga el autor en la PAUSA 0. Hoy se trabaja en `fx-kit`.

Además:

13. **🖥** marca lo que necesita la GPU y el codificador reales. Se salta solo con `LUMINIFEX_NO_HARDWARE=1`, así que en verde **no corre**. Sonnet lo corre cuando el autor le da permiso en una pausa. Hasta entonces, en «Estado»: `pendiente 🖥: <prueba>`.
14. **👤** marca lo que solo puede hacer el autor: claves reales, cuentas y mirar la pantalla. Sonnet **nunca** pide ni escribe una clave real, ni en las pruebas, ni en los ejemplos, ni en los logs.
15. **Una clave nunca aparece** en `Debug`, en el log, en un error ni en una prueba que la imprima. Ya es así en `StreamRequest`. Lo nuevo sigue igual, y lo prueba 1.2.
16. **Los refactors van antes que lo nuevo, y se prueban:** las pruebas que había pasan **sin tocarlas** (regla 11 de la skill). Son las tareas 2.1 y 3.1.
17. Antes de tocar un archivo, cuenta sus líneas. Van justos `output.rs` (476 con pruebas), `stream.rs` del dominio (419), `settings.rs` (781 con pruebas) y `broadcast.rs` (295). **Lo nuevo va en archivos nuevos**, con los nombres que da cada tarea.
18. Cada número de «Presupuestos» se mide con lo que dice su tarea y se apunta en «Estado», con la máquina en la que se midió.

## Decisiones

| # | Decisión | Por qué |
|---|---|---|
| M1 | **Se codifica una vez por formato y se envía muchas veces.** Hay como mucho **dos codificadores de vídeo**, uno horizontal y uno vertical, y **un solo AAC**, compartido por todos los destinos. Un destino no codifica nada | Es lo que hace que la emisión múltiple sea ligera. El coste en la GPU no crece con el número de destinos |
| M2 | **Un hilo por destino para enviar.** El hilo que codifica nunca espera a la red: deja cada paquete en el buzón de cada destino y sigue. Conectar, reconectar y enviar bloqueando pasa en el hilo de cada destino | Hoy, un envío lento detiene la codificación. Con cuatro destinos, uno malo estropearía los otros tres |
| M3 | **Cada paquete se prepara una sola vez** (`Packet`): la carga FLV (AVCC, o AAC en bruto), la marca de tiempo y si es keyframe, en un `Arc<[u8]>`. Cada destino solo escribe las cabeceras de los chunks. Las cabeceras de secuencia (SPS, PPS y `AudioSpecificConfig`) viajan aparte, en un `Arc<Headers>` por formato. **Ninguna copia de la carga por destino** | El trabajo por destino se queda en escribir en el socket y cifrar con TLS. Lo prueba 2.3 |
| M4 | **El buzón de cada destino tiene límite** (`Backlog`): como mucho 2 s de material o 4 MB, lo que llegue antes. Si se llena, se tira el vídeo **hasta el siguiente keyframe**, nunca una imagen suelta de en medio, y se cuenta en `dropped_frames`. El audio se conserva hasta 1 s; lo que pase de eso se tira empezando por lo más antiguo. Al perder la conexión, el buzón se vacía | Tirar una imagen suelta rompe la decodificación hasta el siguiente keyframe. Tirar desde ahí es lo que hacen los servidores. La memoria por destino tiene un tope conocido |
| M5 | **Una calidad por formato.** El horizontal usa `fps` y `video_kbps` de siempre. El vertical tiene los suyos (por defecto, 30 fps y 4500 kbit/s). Si un destino recibe más bitrate del que recomienda su plataforma, la fila lo dice con `stream_advice`; nada se impide | Lo más simple que respeta M1 |
| M6 | **El destino como dato:** `Destination { id, platform: Option<Platform>, label, url, canvas: Canvas, enabled }`. `None` es «Personalizado». Hay **8 destinos guardados como mucho**, y se pueden repetir plataformas (dos canales de YouTube, por ejemplo). Cada clave se guarda aparte, en `SecretStore` con el nombre `stream-key/<id>`. Al borrar el destino, se borra su clave | Las plataformas y los formatos son datos, no `if`. Las claves nunca van en el archivo de ajustes |
| M7 | **(D) Plataformas que ofrece la lista:** Twitch, YouTube, Kick, **TikTok** y Personalizado. TikTok es vertical por defecto; las demás, horizontales. Twitch y YouTube rellenan la dirección de serie. Kick también la rellena, con la ayuda «Si tu panel de Kick da otra dirección, pégala aquí». TikTok la deja vacía, con la ayuda «TikTok cambia la dirección y la clave en cada directo: cópialas de TikTok LIVE Studio antes de emitir» | Lo que dice la tabla de plataformas. Lo que caduca, se avisa |
| M8 | **Emitir** arranca todos los destinos encendidos y deja de estar disponible si no hay ninguno listo. En directo, encender un destino lo conecta y apagarlo lo cierra, sin tocar los demás. Si un destino de un formato que no se estaba codificando se enciende en pleno directo, ese formato arranca entonces y se para cuando su último destino se apaga | Es lo que espera quien emite a varios sitios, y ningún formato cuesta si nadie lo usa |
| M9 | **(D) El lienzo vertical** es un **segundo `SceneCompositor`** de 1080×1920 que la emisión crea solo mientras algún destino vertical está activo. Sus capas salen de una función pura, `vertical_layers(scene, layout)`, que recibe la escena actual y el encuadre elegido: **Juego al centro** (el juego recortado al centro y la cámara arriba, si la hay), **Juego entero** (el juego con bandas y la cámara debajo) o **Solo cámara**. Cada vez que cambia la escena, se recalcula | Reusa el compositor que ya hay. No hace falta un editor de escenas vertical para empezar. Y si no hay destino vertical, cuesta 0 |
| M10 | **El estado de conjunto:** «en directo» si al menos un destino lo está. «Fallo» solo si **todos** fallaron. Mientras tanto, la cabecera dice «en directo 2/3» | Un destino caído no es un directo caído |
| M11 | **La subida necesaria** se muestra bajo la lista: la suma, para cada destino encendido, de su vídeo más 128 kbit/s de audio, por 1,1 de margen de protocolo. Por ejemplo, «Hacen falta 14,6 Mbit/s de subida» | El usuario sabe si su conexión da para tanto antes de emitir, sin que Luminifex haga una prueba de red |
| M12 | **Los avisos nombran la plataforma.** `AppEvent::Destination { platform: Option<Platform>, what: DestinationEvent }`, donde `DestinationEvent` es `WentLive`, `Reconnecting`, `BackLive` o `Failed`. Todo es `Copy`, como el resto de `AppEvent`. El motivo de un fallo va en la fila del destino, no en el aviso | Los avisos siguen sin datos dinámicos, y la fila tiene sitio para el porqué |
| M13 | **Los ajustes y la clave antiguos se migran** a un primer destino creado a partir de `url` (la plataforma sale de `of_address`). La clave `"stream-key"` se copia a `stream-key/1`, se lee de vuelta y, **solo si coincide**, se borra la antigua | La regla 9 de la skill: no se pierde nada al actualizar |
| M14 | **Un solo hilo codifica toda la emisión.** Lee las dos derivaciones (la horizontal y la vertical), usa una sola `MfSession` y un solo reloj, y el audio se codifica una vez para los dos formatos. Si 0.3 mide que no llega a tiempo con los dos formatos a la vez, se parte en un hilo por formato (riesgo 2) | Un reloj común hace que el audio y los dos vídeos compartan marcas de tiempo sin tener que sincronizar hilos. Es lo más simple que puede funcionar |
| M15 | **Pedir un keyframe** cuando un destino conecta o reconecta: se marca un aviso por formato (`AtomicBool`) que el hilo de codificación atiende **como mucho una vez por segundo**, como hoy. Mientras no llega el keyframe, ese destino espera, como ya hace `StreamOutput` | Un destino nuevo empieza en menos de 1 s y no fuerza un keyframe por cada reconexión de otro |
| M16 | **Sin logos de marca.** Las plataformas se nombran con texto. El icono genérico es `radio` de Lucide | La regla 13 de la skill: solo Lucide. Además, los iconos de marca de Lucide están en desuso, y los logos ajenos son marcas registradas |
| M17 | **Parar todo tarda como mucho 3 s:** los hilos de los destinos se paran a la vez, no uno detrás de otro | Hoy son 3 s con un destino. Con cuatro, no pueden ser 12 |
| M18 | **Sin dependencias nuevas.** Los buzones son `Mutex` y `Condvar` de `std` | La regla 8. Con lo que ya hay basta |

## La forma

```
 escena ─► compositor H ─► slot H ─┐
        └► compositor V ─► slot V ─┤  (V solo si hay un destino vertical activo)
 audio ─────────────────────────────┤
                                    ▼
             hilo de codificación (uno: M14)
             H.264 H · H.264 V · AAC · reloj común
                                    │  Packet { carga: Arc<[u8]>, ts, keyframe, formato }
                                    ▼
                         Fanout ── por formato, Arc::clone ──┐
                  ┌──────────────┬──────────────┬────────────┘
                  ▼              ▼              ▼
             buzón Twitch   buzón YouTube   buzón TikTok      (Backlog: M4)
                  ▼              ▼              ▼
             hilo envío     hilo envío      hilo envío        (M2)
             StreamOutput   StreamOutput    StreamOutput
             RTMPS ─► Twitch RTMPS ─► YT     RTMPS ─► TikTok
```

Qué va en cada capa:

- **`luminifex-domain`** (reglas puras): las plataformas, los destinos, la migración, `vertical_layers`, la subida necesaria, el estado de conjunto y el puerto nuevo.
- **`luminifex-stream`** (portátil, sin hilos propios): `Packet`, `Backlog`, `Fanout`, `Sender` y `StreamOutput` aceptando paquetes.
- **`luminifex-platform`**: el hilo de codificación, los hilos de envío y el segundo compositor.
- **`luminifex-core`**: `BroadcastService` (las claves, arrancar, encender y apagar destinos, los avisos), las acciones y la vista.
- **`luminifex-ui`**: la sección Emisión con la lista de destinos.

## Presupuestos (se miden; si no se cumplen, es un bloqueo)

| Qué | Límite | Se mide en |
|---|---|---|
| Trabajo del hilo de codificación por imagen, de 1 a 4 destinos | Crece ≤ 0,1 ms en p99 | 2.3 (con buzones de prueba), 3.2 🖥 |
| Copias de la carga por destino | 0 (`Arc::ptr_eq` en la prueba) | 2.3 |
| Reservas de memoria por paquete y destino, con la emisión estable | 0 (las cabeceras de chunk se escriben en un búfer que se reutiliza) | 2.5 |
| Memoria por destino | ≤ 4 MB de buzón, más los búferes de TLS | 2.2 (prueba), 3.3 🖥 |
| CPU por destino de más a 6000 kbit/s con RTMPS | ≤ 1 % del total en el PC del autor | 0.4 🖥 |
| Un destino lento (con red limitada a la mitad del bitrate) | 0 imágenes perdidas en los demás | 2.4 (prueba), 3.5 🖥 |
| Formato vertical encendido: GPU con grabación, repetición, H y V a la vez | ≤ +15 puntos de uso de GPU y 0 imágenes perdidas en 1080p60 H + 1080×1920 a 30 V, en la GTX 1660 Ti | 0.3 🖥, 6.3 👤 |
| Con la emisión apagada | 0 hilos, 0 derivaciones y 0 compositores de más (como hoy) | 4.1 (prueba) |
| Con un solo destino horizontal | Lo mismo que hoy: 1 codificador y 1 compositor, ≤ +1 hilo | 3.2 🖥 |
| Parar todo con 4 destinos | ≤ 3 s | 3.3 (prueba con transporte bloqueado) |
| Lo que crece `luminifex.exe` | ≤ 60 KB | 6.2 |

## Bloques

### Bloque 0 — Inventario y sondas

#### 0.1 Inventario (solo lectura)

- **Pasos:** confirmar cada fila de «Lo que ya hay» y apuntar lo que falte:
  - quién crea el `SceneCompositor` principal (`source_machine.rs`) y cómo llega la escena al núcleo;
  - qué variantes tiene `Fit` (¿existe `Cover`?);
  - qué sesiones de NVENC están abiertas a la vez (repetición, grabación y emisión) y cuántas permite el controlador de la GTX 1660 Ti;
  - dónde se usan `StreamService`, `StreamView` y las acciones de emisión (`grep`);
  - las líneas de cada archivo que se va a tocar;
  - qué componentes del kit hay ya en `luminifex-ui` (`ListRow`, `Switch`, `SegmentedControl`, `Field`, `Select`, `StatusDot`).
- **Hecho cuando:** está en «Estado». Lo que contradiga una decisión **no se arregla**: se apunta como bloqueo.

#### 0.2 Las plataformas, comprobadas (👤 si la sesión no tiene web)

- **Pasos:** con la ayuda **oficial** de cada plataforma, confirmar o corregir la tabla «Las plataformas»: dirección, protocolo, bitrate máximo, resolución, keyframe, audio, quién tiene acceso y las normas de emisión múltiple. Cada dato va con su enlace y la fecha. Si una fuente es de terceros, se marca así.
- **Hecho cuando:** la tabla está al día y cada celda tiene su fuente. Lo que cambie las recomendaciones va a 1.1 como dato, no como decisión nueva.

#### 0.3 Sonda: el segundo formato en la GPU (🖥)

- **Archivo:** nuevo `luminifex-platform/examples/vertical_probe.rs`.
- **Pasos:** a partir de `compose_probe.rs`, abrir dos `SceneCompositor` (1920×1080 a 60 y 1080×1920 a 30) y dos `LiveVideoEncoder` sobre la fuente de prueba (`testsrc`), con la repetición encendida como en la app. Durante 120 s, medir:
  - el tiempo por imagen de cada codificador (p50 y p99);
  - el uso de la GPU (`perf.rs`);
  - las imágenes perdidas;
  - cuánto tarda **un solo hilo** en atender las dos derivaciones y el AAC (M14).
- **Hecho cuando:** los números están en «Estado». Si se pasa del presupuesto, es un bloqueo, con las dos salidas propuestas: un hilo por formato, o el vertical a 720×1280.

#### 0.4 Sonda: el coste de cada destino (🖥)

- **Archivo:** nuevo `luminifex-stream/examples/fanout_probe.rs`, que usa el servidor TLS local de las pruebas con `rcgen` (ya está en las dependencias de desarrollo).
- **Pasos:** enviar 6000 kbit/s de carga sintética durante 60 s a 1, 2 y 4 sumideros RTMPS locales, con la versión de hoy de `StreamOutput`, y medir la CPU del proceso (`perf.rs` o `GetProcessTimes`).
- **Hecho cuando:** está en «Estado» el coste por destino.

**PAUSA 0.** El autor:

- confirma M7 (las plataformas) y M9 (el lienzo vertical y sus tres encuadres);
- dice en qué rama se trabaja;
- mira 0.1, 0.2, 0.3 y 0.4.

Sin M9, se hace todo menos el bloque 3.4 y las tareas marcadas «V».

### Bloque 1 — Las reglas (`luminifex-domain`)

#### 1.1 Las plataformas como datos

- **Archivo:** `stream_advice.rs`. Si pasa de 400 líneas, se crea uno nuevo, `stream_platforms.rs`, reexportado.
- **Pasos:**
  1. `Platform` gana `TikTok`, y `ALL` pasa a ser 4.
  2. Una tabla `const` por plataforma, `PlatformInfo { name, default_url: Option<&str>, url_help: Key, canvas: Canvas, key_per_session: bool, kbps: [(fps_max, min, max)] }`, con los datos de 0.2. Las direcciones de serie **salen de aquí**: se quita `SERVICES` de la UI en 5.2.
  3. `of_address` reconoce TikTok. Para saber qué cadena reconocer, se mira la dirección que da TikTok en 0.2.
  4. `fit` recibe también el formato.
- **Pruebas nuevas:**
  - `every_platform_has_one_row`;
  - `tiktok_is_vertical_and_its_key_lasts_one_stream`;
  - `kick_and_tiktok_addresses_are_recognised`;
  - `a_vertical_bitrate_is_judged_with_the_vertical_numbers`.
  
  Las que había siguen pasando sin tocarlas.
- **Hecho cuando:** pasan.

#### 1.2 El destino

- **Archivo:** nuevo `destination.rs`.
- **Pasos:**
  1. `DestinationId(u32)`, que es estable y nunca se reutiliza, y `Canvas { Horizontal, Vertical }`.
  2. `Destination` según M6, con `MAX_DESTINATIONS = 8`.
  3. `fn new_destination(platform, existing) -> Destination`, que da el siguiente id y rellena la dirección, el formato y la etiqueta de `PlatformInfo`.
  4. `fn check(&Destination, has_key: bool) -> Result<(), DestinationIssue>`, donde `DestinationIssue` es `NoAddress`, `BadAddress` o `NoKey`.
  5. `fn key_name(id) -> String`, que da `"stream-key/<id>"`.
  6. `DestinationRequest { id, url, key, canvas }`, cuyo `Debug` **no** muestra la clave.
- **Pruebas nuevas:**
  - `ids_are_never_reused_after_a_delete`;
  - `the_ninth_destination_is_refused`;
  - `a_tiktok_destination_starts_vertical_with_no_address`;
  - `a_request_never_shows_its_key_in_debug`;
  - `an_address_that_is_not_rtmp_is_refused`.
- **Hecho cuando:** pasan.

#### 1.3 Las reglas de la emisión múltiple

- **Archivo:** nuevo `multistream.rs`.
- **Pasos:**
  - `fn canvases(&[Destination]) -> CanvasSet { horizontal: bool, vertical: bool }`, solo con los destinos encendidos;
  - `fn upload_kbps(&[Destination], &CanvasSettings × 2) -> u32`, con la fórmula de M11;
  - `fn overall(&[StreamState]) -> (StreamState, live: usize, total: usize)`, con la regla de M10;
  - `fn advice(&Destination, &CanvasSettings) -> Option<Advice>`, que avisa si el formato no es el que espera la plataforma o si el bitrate no le encaja.
- **Pruebas nuevas:** una por regla, con nombre de frase. Entre ellas:
  - `one_failed_destination_does_not_end_the_stream`;
  - `tiktok_on_the_horizontal_canvas_gets_a_warning`;
  - `the_upload_counts_audio_and_margin`;
  - `no_vertical_destination_means_no_vertical_canvas`.
- **Hecho cuando:** pasan.

#### 1.4 Los ajustes y su migración

- **Archivos:** `stream_settings.rs`, y uno nuevo, `stream_migrate.rs`, si hace falta. En `settings.rs` no se toca nada si `StreamSettings` ya va dentro.
- **Pasos:**
  - `StreamSettings` gana `destinations: Vec<Destination>`, `next_id: u32` y `vertical: CanvasSettings { fps, video_kbps, layout: VerticalLayout }`, todos con `#[serde(default)]`.
  - `url` se queda **solo para leer** (`skip_serializing`).
  - `fn migrated(self) -> Self`: si hay `url` y no hay destinos, crea el destino 1 (M13).
  - `sanitized` también limita los destinos a 8 y los ids a valores únicos.
- **Pruebas nuevas:**
  - `an_old_file_becomes_one_destination`;
  - `a_file_without_url_has_no_destinations`;
  - `migrating_twice_changes_nothing`;
  - `the_new_settings_survive_a_round_trip`;
  - `duplicate_ids_in_a_hand_edited_file_are_fixed`.
- **Hecho cuando:** pasan, y las de los ajustes siguen en verde sin tocarlas.

#### 1.5 El encuadre vertical (V)

- **Archivo:** nuevo `vertical_layout.rs`.
- **Pasos:**
  - `VerticalLayout { GameCenter, GameWhole, CameraOnly }`, por defecto `GameCenter`;
  - `fn vertical_layers(scene: &[Layer], camera: Option<usize>, layout) -> Vec<Layer>`, una función pura que reparte los `NormRect` y elige `Fit` (con 0.1 se sabe si `Cover` existe; si no existe, el recorte va en `NormRect` y es un bloqueo pequeño, apuntado). Los tres encuadres:
    - `GameCenter`: el juego llena 9:16 recortado al centro, y la cámara ocupa el 30 % de arriba;
    - `GameWhole`: el juego ocupa el ancho en 16:9, centrado, con la cámara debajo;
    - `CameraOnly`: la cámara llena el lienzo.
  - Las capas que no son ni el juego ni la cámara se conservan encima, en su sitio relativo.
- **Pruebas nuevas:**
  - `game_center_crops_the_sides_and_puts_the_camera_on_top`;
  - `without_a_camera_the_game_fills_the_picture`;
  - `camera_only_without_a_camera_falls_back_to_game_whole`;
  - `the_rects_never_leave_the_picture`.
- **Hecho cuando:** pasan.

#### 1.6 El puerto nuevo y su doble

- **Archivos:** nuevo `ports_broadcast.rs`, reexportado desde `broadcast.rs` con una línea. El doble va en `luminifex-core/src/testing/stream.rs`.
- **Pasos:**
  - `StreamMachine::start_stream` se sustituye por `start_broadcast(inputs: BroadcastInputs, request: BroadcastRequest) -> Result<Box<dyn BroadcastHandle>, String>`:
    - `BroadcastInputs { horizontal: Arc<FrameSlot>, vertical_layers: Option<Vec<Layer>> }`;
    - `BroadcastRequest { horizontal: CanvasSettings, vertical: CanvasSettings, destinations: Vec<DestinationRequest> }`.
  - `BroadcastHandle` tiene:
    - `fn add(&mut self, DestinationRequest) -> Result<(), String>`;
    - `fn remove(&mut self, DestinationId)`;
    - `fn set_vertical_layers(&self, Option<Vec<Layer>>)`;
    - `fn stats(&self) -> Vec<DestinationStats { id, stats: StreamStats, error: Option<String> }>`;
    - `audio_tap` y `mic_tap`, como hoy.
  - El doble apunta cada llamada y deja que la prueba diga el estado de cada destino.
  - Lo que usaba `start_stream` se cambia en la misma tarea.
- **Hecho cuando:** compila, las guardas siguen en verde y las pruebas de `stream_service` pasan con el doble adaptado. Ese cambio va en el diff y se explica en el commit.

### Bloque 2 — Enviar a muchos (`luminifex-stream`, portátil)

#### 2.1 Refactor: `StreamOutput` acepta paquetes ya preparados (prueba antes y después)

- **Archivos:** nuevo `packet.rs`; `output.rs`, y si pasa de 400 líneas, sus pruebas van a `output_tests.rs`.
- **Pasos:**
  1. `Packet { kind: Video { keyframe } | Audio, ts: i64, payload: Arc<[u8]> }` y `Headers { video: Option<(sps, pps)>, audio: Option<AudioConfig> }`.
  2. `fn video_packet(&EncodedFrame) -> Option<(Packet, Option<(sps,pps)>)>` hace aquí, **una sola vez**, lo que hoy hace `push_video` dentro (Annex B a AVCC y la extracción de los parámetros). Lo mismo para el audio.
  3. `StreamOutput` gana `push_packet(&Packet, &Headers, now)`. `push_video` y `push_audio` pasan a ser envoltorios de una línea sobre `push_packet`, para que **las pruebas de hoy no cambien**.
- **Pruebas:**
  - las de `output.rs` pasan **sin tocarlas**;
  - nueva `the_same_frame_sends_the_same_bytes_as_before`, que compara byte a byte, con el servidor falso, lo que envía `push_video` antes del cambio (guardado como dato de la prueba) con lo que envía después.
- **Hecho cuando:** pasan, y el commit dice «refactor» y explica la prueba.

#### 2.2 El buzón con límite (`Backlog`)

- **Archivo:** nuevo `backlog.rs`. Es lógica pura, sin cerrojos ni reloj.
- **Pasos:**
  - `Backlog::new(max_bytes, max_span)`;
  - `push(Packet) -> Pushed { kept, dropped_video, dropped_audio }`, con las reglas de M4;
  - `pop() -> Option<Packet>`;
  - `clear()`;
  - `waiting_for_keyframe()`.
- **Pruebas nuevas:**
  - `overflow_drops_video_up_to_the_next_keyframe`;
  - `audio_survives_a_video_overflow_up_to_one_second`;
  - `a_keyframe_after_a_drop_opens_the_gate_again`;
  - `bytes_and_span_limits_both_apply`;
  - `clear_empties_and_waits_for_a_keyframe`;
  - `four_megabytes_is_the_most_it_holds`.
- **Hecho cuando:** pasan.

#### 2.3 El reparto (`Fanout`)

- **Archivo:** nuevo `fanout.rs`.
- **Pasos:**
  - `Mailbox`: un `Mutex<Backlog>` con un `Condvar`, `put` y `take(timeout)`, y las cuentas de lo que se tiró.
  - `Fanout`:
    - `add(id, canvas) -> Arc<Mailbox>` y `remove(id)`;
    - `publish(canvas, Packet)`, que mete un `Arc::clone` en cada buzón de ese formato, y el audio en todos;
    - `headers(canvas) -> Arc<Headers>`, que se actualizan cuando llega un keyframe con parámetros nuevos;
    - `wish_keyframe(canvas)` y `take_keyframe_wish(canvas, now) -> bool`, con un máximo de 1 por segundo (M15).
- **Pruebas nuevas:**
  - `every_mailbox_gets_the_same_bytes_without_a_copy`, con `Arc::ptr_eq`;
  - `a_full_mailbox_does_not_slow_the_others`;
  - `audio_goes_to_both_canvases`;
  - `keyframe_wishes_are_merged_to_one_per_second`;
  - `a_removed_destination_gets_nothing_more`.
  - Además, una medida dentro de una prueba con `#[ignore]` y su motivo: publicar 10 000 paquetes a 1 y a 4 buzones, con el tiempo por paquete. Va a «Estado».
- **Hecho cuando:** pasan, y el número está apuntado.

#### 2.4 El que envía (`Sender`)

- **Archivo:** nuevo `sender.rs`.
- **Pasos:**
  - `Sender { output: StreamOutput, mailbox, canvas, fanout }`;
  - `fn step(&mut self, now) -> StreamStats`, que el hilo de la plataforma llama en bucle. Hace esto:
    1. toma un paquete del buzón, esperando como mucho 15 ms;
    2. lo pasa con `push_packet`;
    3. hace `tick`;
    4. al conectar o reconectar, vacía el buzón y pide un keyframe;
    5. suma a `dropped_frames` lo que tiró el buzón.
  - Sin hilos: los pone la plataforma.
- **Pruebas nuevas** (con el servidor falso y un transporte de prueba que va lento a propósito):
  - `a_slow_destination_drops_whole_gops_and_reports_them`;
  - `a_reconnection_asks_for_a_keyframe_and_waits_for_it`;
  - `a_refused_key_ends_only_this_sender`.
- **Hecho cuando:** pasan.

#### 2.5 Cero reservas en marcha

- **Archivos:** `rtmp/chunk.rs` y `rtmp/publisher.rs`, que escriben los chunks en un `Vec` reutilizado del `Publisher`, y una prueba nueva, `luminifex-stream/tests/alloc.rs`, con un `#[global_allocator]` que cuenta reservas. Va en su propio binario de prueba, así que no afecta a los demás.
- **Pasos:** con la emisión estable, enviar 1000 paquetes de vídeo y 1000 de audio a 4 `Sender` sobre el transporte falso. Las reservas en `step` deben ser 0.
- **Hecho cuando:** pasa y las de `rtmp/` siguen sin tocarse.

### Bloque 3 — La emisión en Windows (`luminifex-platform`)

#### 3.1 Refactor: partir `live_stream.rs` (sin cambiar nada de lo que hace)

- **Archivos:** `live_stream.rs` pasa a ser una carpeta, `live_stream/{mod.rs, encode.rs, sender.rs}`.
- **Pasos:** mover sin cambiar el comportamiento: el bucle de codificación a `encode.rs`, el envío a `sender.rs`, y la API a `mod.rs`.
- **Pruebas:** las que había, sin tocarlas. La de extremo a extremo con la GPU (🖥) se corre antes y después, y se apunta el resultado.
- **Hecho cuando:** pasan y el diff solo mueve código.

#### 3.2 El hilo de codificación (M14)

- **Archivo:** `live_stream/encode.rs`.
- **Pasos:** un hilo (`Worker`) con una `MfSession`, un `AacEncoder` y un `LiveVideoEncoder` por formato activo, que se abre con la primera imagen de su derivación. Por vuelta:
  1. toma de la derivación H y de la V, si la hay, sin esperar a la segunda;
  2. codifica, prepara `Packet` y publica en el `Fanout`;
  3. hace lo mismo con el audio;
  4. atiende los deseos de keyframe.
  
  Cuando un formato se queda sin destinos, se libera su codificador y su derivación.
- **Pruebas:** 🖥 contra un servidor local con un destino, la misma que había, y la medida «un solo destino» de «Presupuestos».
- **Hecho cuando:** pasan, o queda `pendiente 🖥` en «Estado».

#### 3.3 Un hilo por destino

- **Archivo:** `live_stream/sender.rs`.
- **Pasos:**
  - Cada destino es un `Worker` llamado `live-send-<id>` que llama a `Sender::step` hasta que lo paran. Su estado va a un `Shared` propio.
  - `add` y `remove` en marcha (M8).
  - `Drop` del handle: avisa primero a todos los hilos y después espera a cada uno, para que paren a la vez (M17).
- **Pruebas nuevas:**
  - `stopping_four_destinations_takes_under_three_seconds`, con un transporte que se queda bloqueado (sin GPU: el codificador es el doble de la plataforma o se salta);
  - `adding_a_destination_while_live_does_not_touch_the_others`.
- **Hecho cuando:** pasan.

#### 3.4 El lienzo vertical (V)

- **Archivo:** nuevo `live_stream/vertical.rs`.
- **Pasos:** si `vertical_layers` es `Some`, se crea un `SceneCompositor::start(layers, slot_v, 1080, 1920)` con su derivación. `set_vertical_layers` lo actualiza (`set_layers`), o lo crea y lo destruye cuando pasa a `Some` o a `None`. Debe vivir lo mismo que el formato V del hilo de codificación.
- **Pruebas:** 🖥, una emisión de 30 s con un destino V a un servidor local que guarda en un archivo FLV, y comprobar que la imagen es de 1080×1920. `ffprobe`, si está, o el propio analizador FLV de las pruebas.
- **Hecho cuando:** pasa, o queda `pendiente 🖥`.

#### 3.5 Prueba de extremo a extremo con varios destinos (🖥)

- **Archivo:** nuevo `luminifex-platform/tests/multistream_local.rs`.
- **Pasos:** tres servidores RTMP locales de prueba (uno con TLS y uno con la red limitada a la mitad), dos destinos H y uno V, durante 60 s, con la GPU real.
- **Hecho cuando:** los rápidos tienen 0 pérdidas, el lento informa de sus pérdidas, y el tiempo por imagen del codificador no cambia. Los números van a «Estado».

### Bloque 4 — El servicio y el núcleo (`luminifex-core`)

#### 4.1 `BroadcastService`

- **Archivo:** `stream_service.rs` pasa a ser `broadcast_service/{mod.rs, keys.rs, tests.rs}`.
- **Pasos:**
  - Las claves por destino (`key_name`), con la migración de M13 en `keys.rs`: copiar, leer de vuelta y solo entonces borrar.
  - `start(slot, layers, settings)` arranca los destinos encendidos que pasan `check`; los que no, se quedan en la vista con su motivo.
  - `set_enabled(id, on)` funciona en marcha.
  - `remove(id)` borra también la clave.
  - `poll()` da `DestinationEvent` por destino y el estado de conjunto (M10).
  - `set_scene(layers)` llama a `set_vertical_layers`.
- **Pruebas nuevas** (con los dobles):
  - `start_opens_only_the_enabled_ready_destinations`;
  - `a_destination_without_a_key_is_shown_but_not_started`;
  - `turning_one_off_while_live_keeps_the_rest`;
  - `the_old_key_is_moved_and_only_then_removed`;
  - `a_failed_read_back_keeps_the_old_key`;
  - `deleting_a_destination_deletes_its_key`;
  - `with_nothing_streaming_there_are_no_handles`.
- **Hecho cuando:** pasan.

#### 4.2 Acciones, vista y avisos

- **Archivos:** `view.rs` y uno nuevo, `view_broadcast.rs`, si `view.rs` se pasa de líneas; `core/stream.rs`; `i18n/strings.rs`.
- **Pasos:**
  - Acciones nuevas: `AddDestination(Option<Platform>)`, `RemoveDestination(id)`, `SetDestinationUrl(id, String)`, `SetDestinationKey(id, String)`, `SetDestinationCanvas(id, Canvas)`, `SetDestinationEnabled(id, bool)`, `SetVerticalLayout(VerticalLayout)`, `SetVerticalFps(u32)` y `SetVerticalKbps(u32)`.
  - `SetStreamUrl` y `SetStreamKey` desaparecen. `ToggleStream` sigue siendo «todo».
  - `StreamView` gana:
    - `destinations: Vec<DestinationView { id, platform, label, url, canvas, enabled, has_key, state, health, kbps, dropped, issue, advice, error }>`;
    - `upload_kbps`;
    - `live` y `total`.
  - Los avisos van como en M12, con los textos en español y en inglés.
- **Pruebas nuevas** (con el `Rig`):
  - `adding_twitch_fills_its_address`;
  - `the_header_counts_live_destinations`;
  - `a_tiktok_failure_names_tiktok_and_the_rest_stay_live`;
  - `changing_the_scene_reaches_the_vertical_canvas`.
- **Hecho cuando:** pasan y la vista de prueba (`test_model.rs`) tiene destinos de ejemplo.

### Bloque 5 — Lo que se ve (`luminifex-ui`, sección Emisión del Estudio)

Se usan los componentes del kit que ya están en `luminifex-ui`. Si falta alguno, se apunta en «Estado» y se usa el control más cercano que haya, **sin inventar un estilo** (regla del kit).

#### 5.1 La lista de destinos

- **Archivos:** `studio/stream.rs`, y uno nuevo, `studio/stream_destinations.rs`.
- **Pasos:**
  - Una fila por destino: el punto de estado, el nombre (de la plataforma o la etiqueta), el formato («Horizontal» o «Vertical»), lo que envía o el motivo del fallo, y el interruptor de encendido.
  - Debajo, «Añadir destino», un selector con las cinco opciones, y la línea de la subida (M11).
  - El botón **Emitir** o **Dejar de emitir**, desactivado si no hay ningún destino listo, con el motivo.
- **Pruebas nuevas:**
  - `each_destination_is_a_row_with_its_state`;
  - `the_switch_sends_set_destination_enabled`;
  - `no_ready_destination_disables_go_live_and_says_why`;
  - `the_upload_line_shows_the_total`.
- **Hecho cuando:** pasan. Se apunta «pendiente de ver: la lista en claro y oscuro».

#### 5.2 Editar un destino

- **Archivo:** nuevo `studio/stream_edit.rs`.
- **Pasos:**
  - Al pulsar una fila se despliega su edición: la dirección (con la ayuda de `PlatformInfo.url_help`), la clave (oculta, solo para escribir, como hoy), el formato (Horizontal · Vertical), los consejos de `advice` y «Quitar destino».
  - Se borra `SERVICES`: las direcciones salen de 1.1.
- **Pruebas nuevas:**
  - `the_key_is_never_drawn`;
  - `tiktok_shows_the_key_changes_every_stream`;
  - `removing_asks_once_and_sends_remove_destination`.
- **Hecho cuando:** pasan.

#### 5.3 El formato vertical (V)

- **Archivo:** nuevo `studio/stream_vertical.rs`.
- **Pasos:** solo aparece si hay algún destino vertical. Tiene el encuadre (Juego al centro · Juego entero · Solo cámara) y los FPS y el bitrate del vertical, con su consejo.
- **Pruebas nuevas:**
  - `the_vertical_block_appears_only_with_a_vertical_destination`;
  - `choosing_a_layout_sends_set_vertical_layout`.
- **Hecho cuando:** pasan.

#### 5.4 La cabecera

- **Archivo:** `shell/header.rs`.
- **Pasos:** el estado dice «en directo» con un destino y «en directo 2/3» con varios. Si alguno reconecta: «reconectando 1».
- **Pruebas nuevas:** `one_destination_says_live`, `several_say_how_many_are_live`.
- **Hecho cuando:** pasan.

### Bloque 6 — Documentos y uso real

#### 6.1 Documentos

- **Pasos:**
  - En `STREAMER_PLAN.md`: A-1 dice «varios destinos (MULTISTREAM_PLAN)», y se añade una fila «A-6 Emisión múltiple y vertical ✅».
  - En `ARCHITECTURE.md`: la forma de «La forma» y los crates.
  - En el `README`, una sección «Emitir»:
    - cómo añadir destinos;
    - que TikTok pide la dirección y la clave en cada directo, y que su acceso lo decide TikTok;
    - la subida que hace falta;
    - que las normas de emisión múltiple de cada plataforma son cosa de la cuenta de cada uno.
- **Hecho cuando:** está escrito, sin datos personales.

#### 6.2 Lo que pesa

- **Pasos:** comparar el tamaño de `luminifex.exe` en release antes y después de este plan.
- **Hecho cuando:** está en «Estado» y queda dentro del presupuesto.

#### 6.3 Medida real (👤 y 🖥)

- **Pasos:** el autor, con sus claves:
  1. emite 10 min a cada plataforma por separado;
  2. emite a Twitch, YouTube y Kick a la vez durante 30 min, grabando y con la repetición encendida;
  3. añade TikTok en vertical a mitad del directo y después lo quita;
  4. desconecta la red 10 s y comprueba que todos vuelven;
  5. pone una clave falsa en uno y comprueba que solo cae ese.
  
  Sonnet apunta lo que el autor le dicte (GPU, imágenes perdidas por destino, reconexiones, CPU). **Nunca las claves.**
- **Hecho cuando:** los números están en «Estado».

**PAUSA FINAL (👤).** El autor da por buena la emisión múltiple, o apunta lo que falla.

## Orden

0.1 → 0.2 → 0.3 (🖥) → 0.4 (🖥) → **PAUSA 0** → 1.1 → 1.2 → 1.3 → 1.4 → 1.5 (V) → 1.6 → 2.1 → 2.2 → 2.3 → 2.4 → 2.5 → 3.1 → 3.2 → 3.3 → 3.4 (V) → 3.5 (🖥) → 4.1 → 4.2 → 5.1 → 5.2 → 5.3 (V) → 5.4 → 6.1 → 6.2 → 6.3 (👤) → **PAUSA FINAL**.

El bloque 2 no depende del 1 salvo en `Canvas`. Si hace falta, se puede empezar por 1.2 y seguir con 2.1.

## Riesgos

| # | Riesgo | Qué se hace |
|---|---|---|
| 1 | **El límite de sesiones de NVENC** en las GeForce. Repetición, grabación, H y V pueden ser 4 a la vez | 0.1 cuenta las sesiones y apunta el límite del controlador. Si no caben, el vertical se ofrece solo cuando no se graba aparte, y se avisa |
| 2 | Un solo hilo no llega a codificar los dos formatos y el audio a 60 fps | 0.3 lo mide antes. La salida ya está escrita en M14: un hilo por formato con el mismo reloj (`Instant` común) |
| 3 | **TikTok cambia el acceso o la forma de dar la clave** | Es un destino como los demás, con datos en una tabla (1.1). Si TikTok deja de dar RTMP, se quita de la lista sin tocar el resto. Nada en el código depende de TikTok salvo su fila |
| 4 | Kick o Twitch cambian de dirección | Las direcciones son de serie pero editables, y el fallo se ve en la fila del destino. 0.2 se puede repetir |
| 5 | Al bitrate adaptativo (A-3) le estorba que el codificador sea compartido: un destino malo bajaría la calidad de todos | Cuando se haga A-3, se adapta **por formato** según el **mejor** destino, y los lentos tiran GOP enteros (M4). Se apunta en `STREAMER_PLAN.md` en 6.1 |
| 6 | Un servidor cierra si recibe un hueco de vídeo grande después de tirar GOP | `Sender` vuelve a enviar las cabeceras de secuencia y espera un keyframe. Si 6.3 ve cortes, se reconecta en lugar de seguir con el hueco |
| 7 | Las normas de cada plataforma sobre la emisión múltiple | Fuera del código: 0.2 las apunta y el README avisa (6.1) |
| 8 | Se rompe lo que ya funcionaba con un destino | Los refactors 2.1 y 3.1 van primero, con las pruebas de antes sin tocar y la comparación byte a byte |

## Estado

- 2026-12-07 (planificador): plan escrito. Esperan al autor **M7** (las plataformas que ofrece la lista) y **M9** (el lienzo vertical y sus encuadres), y la rama de trabajo. **Siguiente: 0.1**, que no depende de nada de eso.
