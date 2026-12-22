# StackPass: desarrollo

Aquí se sigue el desarrollo **fase a fase**: qué hay que hacer, qué está hecho y qué se decidió por el camino.

Documentos hermanos: [funcionalidades.md](funcionalidades.md) (qué hace; de ahí salen los códigos F1 a F12), [estructura.md](estructura.md) (cómo se construye) y [decisiones.md](decisiones.md) (decisiones generales, previas al desarrollo).

## Estado

**Fase actual:** 1, en curso desde el 22/12/2026.

| Fase | Funcionalidades | Se da por terminada cuando | Estado |
|---|---|---|---|
| [0. Preparación](#fase-0-preparación) | - | Las pantallas de prueba convencen, y las pruebas, `clippy` y `fmt` pasan | Terminada (22/12/2026) |
| [1. Núcleo cifrado](#fase-1-núcleo-cifrado) | Base de F1, F2, F7 y F8 | Una bóveda se crea, guarda y reabre; se rechazan contraseñas erróneas y archivos alterados | En curso |
| [2. Primera versión usable](#fase-2-primera-versión-usable) | F1, F2 (parcial), F3, F12 | Se puede completar el ciclo entero desde la interfaz | Pendiente |
| [3. Uso diario](#fase-3-uso-diario) | F2, F4, F5, F6 | Se encuentra y copia una contraseña solo con teclado | Pendiente |
| [4. Mantenimiento](#fase-4-mantenimiento) | F7, F8, F9, F11 | Se restaura una copia correctamente y el CSV exportado contiene todas las entradas | Pendiente |
| [5. Publicación 1.0](#fase-5-publicación-10) | F10 | Instala, funciona y desinstala en un Windows limpio sin conexión | Pendiente |

No se empieza una fase hasta cumplir el criterio de la anterior.

Hasta terminar la fase 5, no guardes en StackPass contraseñas que no tengas también en otro sitio.

## Cómo se usa este documento

- **Al empezar una fase** se cambia su estado a «En curso» y se repasan sus decisiones por tomar.
- **Durante la fase** se marcan las tareas y se anota cada decisión cuando se toma.
- **Al terminarla** se comprueba su criterio, se escribe la fecha y se apunta lo que quede pendiente.

### Dónde va cada decisión

| Tipo | Ejemplo | Dónde se explica |
|---|---|---|
| Cambia qué hace la aplicación, la seguridad o el formato, o corrige una decisión general | Cambiar la librería de la interfaz | `decisiones.md`, con un enlace desde la fase |
| Afecta solo a cómo se programa | Qué librería mide la fortaleza | Aquí, en su fase |

Las decisiones de este documento se numeran por fase: D0.1, D0.2, D1.1... Así no se confunden con las decisiones 1 a 10 de `decisiones.md`. Si una se cambia más tarde, no se borra: se marca como sustituida y se enlaza la nueva.

Plantilla:

```markdown
#### D0.1. Título (dd/mm/aaaa)

- **Decisión:** qué se hace.
- **Motivo:** por qué.
- **Alternativas:** qué se descartó.
- **Consecuencias:** a qué obliga o qué cambia.
```

### Cómo se desarrolla cada funcionalidad

1. Concretar su comportamiento en `funcionalidades.md`.
2. Escribir las pruebas del núcleo y después el código.
3. Construir la pantalla en egui.
4. Conectarla con el núcleo.
5. Probarla en la aplicación real, revisar y unir a `main` desde una rama propia (`feature/f4-busqueda`).

---

## Fase 0. Preparación

**Objetivo:** tener el entorno listo y comprobar pronto que Slint sirve, antes de construir nada encima.

**Punto de partida (21/12/2026):** el repositorio solo contiene la documentación y la licencia. En el equipo no se han encontrado Rust ni las Build Tools de C++.

### Tareas

- [x] Instalar las Build Tools de C++ y Rust.
- [x] Crear el workspace con `stackpass-core` y `app`.
- [x] Crear el `README` con la descripción, la autoría y la licencia.
- [x] Hacer una prueba de las pantallas de desbloqueo y lista, con datos falsos.
- [x] Probar esas pantallas con teclado y con lector de pantalla, incluido el campo de contraseña. Teclado y árbol de accesibilidad comprobados el 22/12/2026 ([D0.6](#d06-accesibilidad-de-la-lista-con-egui-22122026)). Escucharlo con Narrador pasa a la fase 2.
- [x] Configurar la integración continua en GitHub Actions: pruebas, `clippy`, `fmt`, `cargo audit` y `cargo deny`. Pasa con egui; unido a `main` en el pull request #1 (22/12/2026).
- [x] Preguntar a SignPath si admite Slint. Respondieron el 22/12/2026 sin evaluarlo: no revisan nada antes de la solicitud ([decisión 8](decisiones.md#8-instalador-firma-y-actualizaciones)).
- [x] Decidir entre Slint y egui con la prueba de la rama `spike/egui`: egui ([D0.5](#d05-prueba-de-las-mismas-pantallas-con-egui-22122026) y [decisión 2](decisiones.md#2-todo-en-rust-o-rust-y-typescript)).

### Decisiones por tomar

Ninguna.

### Decisiones tomadas

#### D0.1. Rust 1.100.1, fijado en el repositorio (21/12/2026)

- **Decisión:** `rust-toolchain.toml` fija la versión exacta.
- **Motivo:** el equipo y GitHub Actions compilan con la misma, y `clippy` no cambia de criterio por sorpresa.
- **Alternativas:** usar siempre la última estable.
- **Consecuencias:** hay que subir la versión a mano de vez en cuando.

#### D0.2. Slint 1.19 con el estilo `fluent` (21/12/2026)

- **Decisión:** la última 1.x estable, con el estilo `fluent`. Se desactivan las funciones que no se usan.
- **Motivo:** es el estilo que más se parece a Windows 11.
- **Alternativas:** los demás estilos incluidos en Slint, o uno propio.
- **Consecuencias:** se revisa si las pantallas de prueba no convencen.
- **Sustituida** el 22/12/2026 por el cambio a egui ([D0.5](#d05-prueba-de-las-mismas-pantallas-con-egui-22122026)).

#### D0.3. Las pantallas de prueba son desechables (21/12/2026)

- **Decisión:** se rehacen en la fase 2.
- **Motivo:** la prueba es más rápida y no condiciona el diseño. Además, la respuesta de SignPath aún podría obligar a cambiar Slint por egui.
- **Alternativas:** conservarlas como base de la interfaz definitiva.
- **Consecuencias:** no se les escriben pruebas automáticas ni se conectan al núcleo.

#### D0.4. Prueba de disposición y animaciones en la lista (22/12/2026)

- **Decisión:** el listado empieza centrado y se desliza a la izquierda al abrir una entrada; la ficha entra con un fundido. También se suavizan el hover, la selección y el aviso de «copiada».
- **Motivo:** comprobar qué cuesta animar en Slint, como parte de ver si sirve.
- **Alternativas:** dejar las animaciones para la fase 2.
- **Consecuencias:** como el resto de la prueba ([D0.3](#d03-las-pantallas-de-prueba-son-desechables-21122026)), no condiciona el diseño final. Slint no anima los cambios de alineación de un layout: la columna se coloca a mano y se anima un valor de progreso.

#### D0.5. Prueba de las mismas pantallas con egui (22/12/2026)

- **Decisión:** repetir las pantallas de prueba con egui 0.38 en el crate `app-egui` (rama `spike/egui`), con el mismo comportamiento y animaciones, y comparar antes de la fase 2.
- **Motivo:** SignPath pide que ningún componente tenga doble licencia comercial, y Slint la tiene. Además, no aprueba proyectos nuevos sin comunidad, así que la firma no llegará pronto con ninguna de las dos.
- **Alternativas:** pasar a egui sin probarlo, o mantener Slint y renunciar a SignPath.
- **Consecuencias:** las dos versiones convivieron en la rama para compararlas.
- **Resultado (22/12/2026):** se sigue con egui ([decisión 2](decisiones.md#2-todo-en-rust-o-rust-y-typescript)). La app de egui pasa a `app` (`cargo run -p stackpass`) y la de Slint se conserva en `app-slint` (`cargo run -p stackpass-slint`), sin distribuirse. egui se fija en la versión exacta `=0.38.1`.

#### D0.6. Accesibilidad de la lista con egui (22/12/2026)

- **Decisión:** las filas de la lista son enfocables y el foco sigue a la selección. Cada fila expone en el árbol de accesibilidad que está seleccionada y su posición («2 de 4»). El buscador tiene nombre accesible y el aviso de «copiada» es una región activa.
- **Motivo:** al leer el árbol de UI Automation (lo que recibe Narrador) se vio que el buscador no tenía nombre y que la selección no se exponía. Con las flechas, el foco se quedaba en la ventana, así que un lector de pantalla no sabía en qué entrada se estaba.
- **Alternativas:** dejarlo para la fase 2, pero eso habría escondido si egui servía en este punto.
- **Consecuencias:**
  - Comprobado de forma automática: flechas, Intro, Ctrl+C, Esc, Tab, Mayús+Tab y Ctrl+L. Los campos de contraseña solo exponen `•••`, nunca el texto.
  - Detalles de egui 0.38 que conviene recordar. `egui_wants_keyboard_input` es verdadero con *cualquier* widget enfocado, no solo con un campo de texto: para no quitarle teclas a un campo se usa `text_edit_focused`. Con un widget enfocado, egui usa las flechas para mover el foco, salvo que el widget las reserve con `set_focus_lock_filter`. `WidgetInfo::selected` marca el widget como casilla; para una fila de lista hay que poner `selected` en el nodo de AccessKit.
  - Cada fila y cada botón de copiar es una parada de Tab. Para listas largas se revisa en la fase 2.

#### D0.7. Fuentes de Windows en lugar de las de egui (22/12/2026)

- **Decisión:** se desactiva la función `default_fonts` de eframe. La aplicación carga Segoe UI, Consolas y Segoe UI Symbol desde `%WINDIR%\Fonts`. Si falta Segoe UI, no arranca y devuelve un error.
- **Motivo:** `cargo deny` rechazaba `epaint_default_fonts`, porque sus fuentes usan la Ubuntu Font Licence y la OFL, que no están en la lista de `deny.toml`. Además, Segoe UI es la fuente del sistema y ya se usaba.
- **Alternativas:** admitir esas dos licencias en `deny.toml`. Se descarta porque son licencias de fuentes y su compatibilidad con la GPLv3 no está clara. También se descarta `egui_system_font_provider`, que añade dependencias que no hacen falta.
- **Consecuencias:** sin consola (versión publicada), el error por falta de fuente no se ve. Se resuelve con los mensajes de error de la fase 2. Al añadir otros sistemas operativos habrá que elegir sus fuentes.

### Cierre (22/12/2026)

**Criterio cumplido:** las pantallas de prueba convencen, ya con egui en lugar de Slint. Las pruebas, `clippy`, `fmt`, `cargo audit` y `cargo deny` pasan en GitHub Actions.

**Queda pendiente:**

- Escuchar las pantallas con Narrador. Se hará con las pantallas reales de la fase 2, sobre todo el aviso de «copiada».
- El historial de deshacer de egui y las paradas de Tab de la lista, anotados como decisiones por tomar de la fase 2.
- `cargo audit` avisa de 7 dependencias sin mantenimiento, ninguna con fallos de seguridad. Se revisan al actualizar egui.
- La CI compila también `app-slint`. Si se vuelve lenta, se saca del workspace.

---

## Fase 1. Núcleo cifrado

**Objetivo:** crear, guardar y abrir bóvedas de forma segura, todavía sin interfaz.

### Tareas

- [x] Escribir la especificación exacta en `formato-boveda.md`. Aprobada el 22/12/2026.
- [ ] Definir el modelo: bóveda y entrada.
- [ ] Derivar la clave con Argon2id y repetir la medida de tiempo en Rust. Medida el 22/12/2026 con `cargo run --release -p stackpass-core --example medir_argon2`: 256 MiB, 3 pasadas y 4 hilos tardan 0,61 s en un hilo y 0,28 s en paralelo.
- [ ] Cifrar y descifrar con XChaCha20-Poly1305, y probarlo con vectores oficiales.
- [ ] Leer y escribir el formato, rechazando archivos truncados, alterados o con parámetros excesivos.
- [ ] Guardar de forma segura: archivo temporal, `.bak`, sustitución y aviso si el archivo cambió por fuera.
- [ ] Simular fallos en cada paso del guardado.
- [ ] Crear el archivo de ejemplo que las versiones futuras deberán seguir abriendo.

### Decisiones por tomar

Ninguna.

### Decisiones tomadas

#### D1.1. Argon2id con 256 MiB, calculado en paralelo (22/12/2026)

- **Decisión:** se mantienen 256 MiB, 3 pasadas y 4 hilos, y los 4 carriles se calculan en paralelo (función `parallel` de `argon2`, que añade `rayon`).
- **Motivo:** en Rust tarda 0,61 s en un hilo y 0,28 s en paralelo, muy por debajo del límite de 1,5 s de la [decisión 4](decisiones.md#4-cifrado-y-contraseña-maestra). En paralelo, abrir la bóveda es casi inmediato.
- **Alternativas:** un solo hilo, sin dependencia extra (0,61 s); o 512 MiB en paralelo (0,63 s), que duplica el coste para un atacante pero pesa más en equipos con poca memoria.
- **Consecuencias:** `rayon` entra como dependencia del núcleo. Argon2 y BLAKE2 se compilan optimizados también en modo desarrollo, porque sin optimizar las pruebas serían muy lentas.

#### D1.2. Cabecera de 64 bytes con tamaños fijos (22/12/2026)

- **Decisión:** marca `STCKPASS`, versión, identificadores de derivación y de cifrado, parámetros de Argon2id, sal y nonce, en *little-endian* y con posiciones fijas ([formato-boveda.md, sección 2](formato-boveda.md#2-cabecera)).
- **Motivo:** con tamaños fijos, el lector no interpreta longitudes, que es donde suelen aparecer los fallos con archivos manipulados. Los identificadores permiten cambiar de algoritmo sin perder bóvedas.
- **Alternativas:** una cabecera en JSON o con campos de longitud variable, más flexible pero más delicada de leer.
- **Consecuencias:** añadir un campo obliga a subir la versión del formato.

#### D1.3. Límites de Argon2id al abrir: 1 GiB, 10 pasadas y 16 hilos (22/12/2026)

- **Decisión:** se rechaza antes de derivar cualquier archivo que pida más de 1 GiB, más de 10 pasadas o más de 16 hilos.
- **Motivo:** un archivo manipulado no puede agotar la memoria. Los límites dejan margen para subir los parámetros en el futuro. Con los máximos, abrir tarda unos 4 s en paralelo.
- **Alternativas:** 512 MiB, 6 pasadas y 8 hilos, más estrictos pero con menos margen.
- **Consecuencias:** si algún día se suben los parámetros por encima de estos límites, habrá que subir también los límites, y las versiones antiguas de StackPass no abrirán esas bóvedas.

#### D1.4. La contraseña maestra se normaliza a NFC (22/12/2026)

- **Decisión:** antes de derivar la clave, la contraseña se convierte a la forma Unicode NFC ([formato-boveda.md, sección 3.1](formato-boveda.md#31-tildes-y-ñ)).
- **Motivo:** una `é` o una `ñ` pueden codificarse de dos formas que se ven igual. Sin normalizar, una contraseña pegada desde otro sistema podría no abrir la bóveda. NFC es la normalización del RFC 8265 para contraseñas.
- **Alternativas:** usar los bytes tal cual.
- **Consecuencias:** se añade la dependencia `unicode-normalization`. El mínimo de 16 caracteres se cuenta tras normalizar.

---

## Fase 2. Primera versión usable

**Objetivo:** completar el ciclo de crear una bóveda, añadir entradas, bloquear y volver a abrir desde la interfaz.

**Antes de empezar:** tener terminada la fase 1.

### Tareas

- [ ] F1: crear la bóveda, con indicador de fortaleza y avisos.
- [ ] F2 (parcial): abrir, proponer la última bóveda usada y bloquear con el botón o `Ctrl+L`.
- [ ] F3: crear, ver, editar y eliminar entradas, con categorías, favoritos y papelera.
- [ ] F12: guardar, consultar y borrar contraseñas anteriores. Copiarlas llega en la fase 3, con el portapapeles.
- [ ] Escuchar las pantallas con Narrador, incluidos el campo de la contraseña maestra y el aviso de «copiada» (pendiente de la fase 0).
- [ ] Permitir una sola instancia de la aplicación.
- [ ] Mostrar los errores de guardado sin perder el cambio en pantalla.

### Decisiones por tomar

- Cómo evitar que el historial de deshacer de egui guarde la contraseña maestra y las demás contraseñas ([decisión 2](decisiones.md#2-todo-en-rust-o-rust-y-typescript)).
- Cómo se mide la fortaleza de la contraseña maestra.
- Dónde y en qué formato se recuerda la última bóveda. Los ajustes completos llegan en la fase 4, pero esto hace falta ya.
- Si la lista debe tener una sola parada de Tab y moverse dentro con las flechas, en lugar de una por fila y botón ([D0.6](#d06-accesibilidad-de-la-lista-con-egui-22122026)).

### Decisiones tomadas

Ninguna todavía.

---

## Fase 3. Uso diario

**Objetivo:** que buscar y copiar una contraseña sea rápido, y que la bóveda se proteja sola.

### Tareas

- [ ] F4: búsqueda instantánea y filtros.
- [ ] F5: copiar y mostrar, con cuenta atrás, borrado del portapapeles y exclusión del historial de Windows.
- [ ] F12: copiar contraseñas anteriores.
- [ ] F6: generador de contraseñas.
- [ ] F2: bloqueo por inactividad con aviso previo, y bloqueo inmediato con la sesión de Windows o la suspensión.
- [ ] Recorrer la búsqueda y la copia usando solo el teclado.

Los tiempos son fijos en esta fase (15 minutos y 30 segundos). Se podrán cambiar en la fase 4.

### Decisiones por tomar

- Atajos de teclado, además de `Ctrl+L`.
- Qué símbolos usa el generador.
- Cómo se reciben los avisos de Windows de bloqueo de sesión y suspensión.

### Decisiones tomadas

Ninguna todavía.

---

## Fase 4. Mantenimiento

**Objetivo:** cuidar la bóveda a largo plazo y poder sacar los datos.

### Tareas

- [ ] F7: cambiar la contraseña maestra.
- [ ] F8: guardar una copia donde se elija, y comprobar que tanto esa copia como el `.bak` se restauran.
- [ ] F9: ajustes de tiempos y tema.
- [ ] F11: exportar a CSV, con aviso y contraseña maestra.

### Decisiones por tomar

- Cómo se restaura una copia: con un botón propio o abriéndola como otra bóveda.
- Columnas del CSV, para que otros gestores lo importen sin retoques.
- Cómo tratar en el CSV los textos que una hoja de cálculo interpretaría como fórmula.

### Decisiones tomadas

Ninguna todavía.

---

## Fase 5. Publicación 1.0

**Objetivo:** que cualquiera pueda instalar StackPass y confiar en lo que instala.

### Tareas

- [ ] F10: instalador con `cargo-packager` y NSIS, compilado en GitHub Actions.
- [ ] Icono, y nombre y versión en los datos del ejecutable.
- [ ] «Acerca de», con versión y licencia.
- [ ] Revisión de seguridad.
- [ ] Guía de uso.
- [ ] Sección «Code signing policy» en la página del proyecto y verificación en dos pasos en GitHub y SignPath.
- [ ] Publicar una versión preliminar sin firma, con su huella SHA-256.
- [ ] Solicitar la firma a SignPath.
- [ ] Probar la instalación, el uso y la desinstalación en un Windows limpio sin conexión. Las bóvedas deben seguir ahí.
- [ ] Publicar la 1.0, firmada si la aprueban.

### Decisiones por tomar

- Quién hace la revisión de seguridad y con qué alcance.
- Cuánto se espera a SignPath antes de publicar la 1.0 sin firma.

### Decisiones tomadas

Ninguna todavía.
