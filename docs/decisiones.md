# StackPass: decisiones

Aquí se explica **por qué** se toma cada decisión: qué opciones había, qué tiene de bueno y de malo cada una, y qué se eligió. Las decisiones se investigan de una en una.

Documentos hermanos: [funcionalidades.md](funcionalidades.md) (qué hace), [estructura.md](estructura.md) (cómo se construye) y [desarrollo.md](desarrollo.md) (fases, y decisiones que se toman al programar).

## Índice

| # | Decisión | Estado |
|---|---|---|
| 1 | [Sistema operativo inicial](#1-sistema-operativo-inicial) | **Decidida:** Windows |
| 2 | [Todo en Rust, o Rust y TypeScript](#2-todo-en-rust-o-rust-y-typescript) | **Decidida:** todo en Rust, con egui (corregida el 22/12/2026; antes Slint) |
| 3 | [Formato del archivo](#3-formato-del-archivo) | **Decidida:** formato propio |
| 4 | [Cifrado y contraseña maestra](#4-cifrado-y-contraseña-maestra) | **Decidida:** Argon2id, XChaCha20-Poly1305 y mínimo de 16 caracteres |
| 5 | [Organización de las entradas](#5-organización-de-las-entradas) | **Decidida:** una categoría por entrada, revisable |
| 6 | [Alcance de la versión 1.0](#6-alcance-de-la-versión-10) | **Decidida:** F1 a F12, con exportación y contraseñas anteriores |
| 7 | [Bloqueo automático y portapapeles](#7-bloqueo-automático-y-portapapeles) | **Decidida:** 15 minutos y 30 segundos, ajustables |
| 8 | [Instalador, firma y actualizaciones](#8-instalador-firma-y-actualizaciones) | **Decidida:** `.exe`, firma con SignPath cuando el proyecto lo permita, y actualización manual |
| 9 | [Nombre de la aplicación](#9-nombre-de-la-aplicación) | **Decidida:** StackPass |
| 10 | [Licencia del proyecto](#10-licencia-del-proyecto) | **Decidida:** GPLv3 |

---

## 1. Sistema operativo inicial

**Estado:** decidida el 21/12/2026.

**Decisión:** la primera versión será solo para Windows (10 y 11, 64 bits).

| Opción | A favor | En contra |
|---|---|---|
| **Solo Windows** (elegida) | Un único instalador y un único entorno que probar. El portapapeles y el bloqueo de sesión se resuelven una sola vez | Los usuarios de Linux y macOS tienen que esperar |
| Windows, Linux y macOS desde el inicio | Más alcance | Tres instaladores, tres entornos de prueba y diferencias en portapapeles, bloqueo y firma |

**Consecuencia:** lo específico de Windows se mantiene fuera del núcleo, para poder añadir otros sistemas después.

---

## 2. Todo en Rust, o Rust y TypeScript

**Estado:** decidida el 21/12/2026 con Slint. **Corregida el 22/12/2026: se usa egui.** Ver [Corrección](#corrección-22122026-egui-en-lugar-de-slint).

### Qué se decide realmente

El cifrado, el archivo y la lógica van en Rust **en los dos casos**. Solo se decide con qué se hacen las pantallas:

- **Rust y TypeScript (Tauri 2):** las pantallas son una página web mostrada con WebView2, el navegador integrado en Windows.
- **Todo en Rust:** las pantallas las dibuja una librería de Rust, sin navegador. Las candidatas son Slint y egui.

**Qué significa «web» en este apartado.** En ninguna opción StackPass sería una página de internet ni se abriría en Chrome o Edge: las dos son aplicaciones de escritorio con ventana propia y sin conexión. La diferencia es interna. Con Tauri, el contenido de esa ventana se construye con tecnología de páginas web (HTML, CSS y TypeScript) y lo dibuja un motor de navegador integrado en ella. Con Slint o egui no hay ningún navegador, ni siquiera por dentro.

Un matiz: Slint describe las pantallas en un lenguaje propio sencillo (`.slint`), que se compila junto con el programa. No es Rust puro, pero no añade otro entorno de ejecución.

### Punto de vista 1: seguridad

**Contraseñas en memoria.** Rust permite sobrescribir un secreto con ceros al terminar de usarlo. JavaScript no: Bitwarden documenta que no hay un mecanismo fiable y que quedan restos incluso después de que el recolector de basura limpie [1]. Con Tauri, la contraseña maestra se teclea en la página web, así que pasa por ahí.

Aun así, **«todo en Rust» no lo resuelve por sí solo**:

- La librería gráfica guarda sus propias copias del texto escrito. egui, por ejemplo, mantiene un historial de deshacer con el texto de cada campo [2]. En el código del tipo de texto de Slint tampoco he encontrado borrado con ceros [3].
- Un estudio de 2024 analizó 12 gestores de escritorio y 12 extensiones de navegador: solo 3 de los primeros y 2 de las segundas no dejaban contraseñas en claro en memoria [4].
- KeePass, sin interfaz web, tuvo un fallo que permitía recuperar la contraseña maestra de la memoria (CVE-2023-32784) [4].

En Tauri se puede reducir el riesgo cerrando y volviendo a crear la página al bloquear; Bitwarden hace algo parecido en su aplicación de escritorio [1]. Este ataque requiere que alguien ya pueda leer la memoria de tu equipo, caso que hemos declarado [fuera de lo que protegemos](funcionalidades.md#6-contra-qué-protege).

*Ventaja: todo en Rust, moderada.*

**Superficie de ataque.** Con Tauri intervienen un motor de navegador y paquetes de npm, un segundo ecosistema de dependencias que vigilar. También existe el riesgo de que un texto malicioso, como una nota importada, se ejecute como código en la página. Tauri lo mitiga con permisos y política de contenido, pero hay que configurarlos bien. Sin navegador, ese tipo de fallo desaparece.

*Ventaja: todo en Rust, clara.*

### Punto de vista 2: desarrollo y mantenimiento

- **Todo en Rust:** un solo lenguaje principal, un gestor de dependencias y ningún paso intermedio entre la interfaz y la lógica. Los tipos se comprueban de extremo a extremo.
- **Rust y TypeScript:** dos lenguajes, dos juegos de herramientas y una capa de comandos entre ambos. A cambio, hay muchísima más documentación, ejemplos y componentes para HTML y CSS, y los cambios visuales se ven al instante.
- **Estabilidad:** Slint mantiene una API 1.x estable [5]. egui advierte de que sus versiones nuevas incluyen cambios incompatibles [6].

*Ventaja: depende. Todo en Rust es más uniforme; la web tiene más recursos.*

### Punto de vista 3: aspecto y uso

- **Tauri:** es la opción con más libertad visual. Textos, formularios y accesibilidad se apoyan en un navegador maduro.
- **Slint:** separa el diseño de la lógica e incluye controles básicos. Suficiente para una lista, un formulario y unos ajustes; más trabajo si se busca un diseño muy personalizado. Admite lectores de pantalla, pero habría que comprobar cómo se comporta en los campos de contraseña.
- **egui:** el código es muy simple, aunque su propia documentación reconoce que complica la maquetación [6]. Suele tener aspecto de herramienta técnica.

*Ventaja: Tauri.*

### Punto de vista 4: instalador y funcionamiento sin conexión

- **Corrección al primer borrador:** ahí se daba el instalador como una ventaja de Tauri. No lo es tanto. `cargo-packager` genera instaladores de Windows (NSIS y MSI) para programas de Rust en general [7].
- Tauri depende de WebView2. Windows 11 y las versiones de Windows 10 desde abril de 2018 ya lo incluyen, pero garantizar la instalación sin conexión en cualquier equipo añade unos 127 MB [8].
- Una aplicación con Slint o egui no necesita WebView2.

*Ventaja: todo en Rust, ligera.*

### Punto de vista 5: licencias

- **Tauri** (MIT o Apache 2.0) y **egui** (MIT o Apache 2.0): sin condiciones relevantes para nosotros.
- **Slint:** gratuita en escritorio con su licencia *royalty-free*, a cambio de mostrar que se usa Slint, por ejemplo en la pantalla «Acerca de» [9]. Nuestro código puede seguir siendo MIT.

*Ventaja: Tauri y egui, ligera.*

### Qué hacen otros

1Password y Bitwarden combinan un núcleo en Rust con una interfaz web de escritorio. Esto demuestra que el modelo mixto es viable en un gestor serio. Pero ellos comparten la interfaz entre web, extensión y escritorio, y nosotros no tenemos esa necesidad.

### Resumen

| Criterio | Tauri + TypeScript | Slint | egui |
|---|---|---|---|
| Secretos en memoria | Peor | Mejor, no perfecto | Mejor, no perfecto |
| Superficie de ataque | Mayor | Menor | Menor |
| Un solo entorno de desarrollo | No | Sí | Sí |
| Aspecto y componentes | El mejor | Bueno | Limitado |
| Documentación y ejemplos | La que más | Media | Media |
| Estabilidad entre versiones | Buena | Buena | Cambios frecuentes |
| Instalador | Incluido | Con `cargo-packager` | Con `cargo-packager` |
| Necesita WebView2 | Sí | No | No |
| Licencia | Libre | Libre con mención | Libre |

### Recomendación

**Todo en Rust, con Slint.** El primer borrador proponía Tauri por el instalador y el acabado visual. El primer argumento pierde peso, y el segundo importa menos en una aplicación de pocas pantallas. Además, en un gestor de contraseñas sin conexión tiene sentido prescindir del navegador y de npm.

**Cuándo convendría Tauri:** si la prioridad es un diseño muy cuidado y personalizado, si ya dominas el desarrollo web, o si más adelante quieres reutilizar la interfaz en una web o una extensión.

**Riesgo de elegir Slint:** que se quede corto en algún detalle visual o de accesibilidad. Se reduce probando pronto la pantalla de desbloqueo y la lista. Como el núcleo va separado, cambiar de interfaz no obligaría a rehacer el cifrado ni el formato.

### Decisión

**Todo en Rust, con Slint.**

**Motivo:** el objetivo es una aplicación de escritorio con su propia pantalla y que no utilice un navegador, al menos por ahora. Tauri lo incumple, porque lleva uno integrado. Entre las opciones sin navegador se toma Slint por su API estable y porque se adapta mejor que egui a formularios y listas.

**Consecuencias:**

- No se usan TypeScript, npm ni WebView2.
- El instalador se genera con `cargo-packager`.
- La aplicación debe mencionar Slint en la pantalla «Acerca de».
- En la fase 0 se prueban pronto la pantalla de desbloqueo y la lista, incluido el lector de pantalla.

**Sustituida** por la corrección siguiente.

### Corrección (22/12/2026): egui en lugar de Slint

**Decisión:** todo en Rust, con **egui** (MIT o Apache 2.0).

**Motivo:** SignPath, el servicio de firma gratuita elegido en la [decisión 8](#8-instalador-firma-y-actualizaciones), no admite componentes con doble licencia comercial, y Slint la tiene. Se rehicieron con egui las mismas pantallas de prueba, con las animaciones, y quedaron casi al mismo nivel que con Slint ([D0.5](desarrollo.md#d05-prueba-de-las-mismas-pantallas-con-egui-22122026)). Así se mantiene abierta la firma con SignPath.

**Lo que se aprendió en la prueba:**

- egui pinta los campos de solo lectura sin recuadro; hay que dárselo a mano.
- Las filas de la lista se dibujan a mano, y su rol y nombre para el lector de pantalla también se declaran a mano.
- Las animaciones son más sencillas que en Slint.
- La memoria de egui se protege con bloqueos: pedirla dentro de otra petición compila, pero cuelga el programa.

**Consecuencias:**

- Las que siguen valiendo de la decisión anterior: sin TypeScript, npm ni WebView2, e instalador con `cargo-packager`.
- Ya no hace falta mencionar Slint en «Acerca de».
- La versión de egui se fija exacta y se actualiza a mano, porque cada versión nueva cambia su API [6].
- egui guarda un historial de deshacer con el texto de cada campo [2]. Hay que resolverlo antes de que la contraseña maestra pase por un campo real, en la fase 2.
- La prueba con Slint se conserva en `app-slint` para comparar; no se distribuye.

### Fuentes

Consultadas el 21/12/2026.

1. [Bitwarden: Memory Hardening](https://contributing.bitwarden.com/architecture/deep-dives/memory-hardening)
2. [egui: estado del campo de texto (código)](https://github.com/emilk/egui/blob/main/crates/egui/src/widgets/text_edit/state.rs)
3. [Slint: tipo de texto `SharedString` (código)](https://github.com/slint-ui/slint/blob/master/internal/core/string.rs)
4. [Keep your memory dump shut: Unveiling data leaks in password managers](https://arxiv.org/abs/2404.00423v1)
5. [Slint: README](https://github.com/slint-ui/slint)
6. [egui: README](https://github.com/emilk/egui)
7. [cargo-packager](https://github.com/crabnebula-dev/cargo-packager)
8. [Tauri: instalador de Windows](https://v2.tauri.app/distribute/windows-installer/)
9. [Slint: licencia royalty-free 2.0](https://github.com/slint-ui/slint/blob/master/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md)

---

## 3. Formato del archivo

**Estado:** decidida el 21/12/2026.

### Qué se decide

Cómo se guardan las contraseñas en el disco. Es lo más costoso de cambiar después, porque obliga a convertir las bóvedas que ya existan.

### Opciones

| Opción | A favor | En contra |
|---|---|---|
| **Formato propio** (elegida) | Contiene solo lo que necesitamos, es corto de revisar y de probar, y evoluciona a nuestro ritmo | Solo lo abre StackPass. Nadie más lo ha revisado, así que un error de diseño es responsabilidad nuestra |
| KDBX, el de KeePass | Muy probado. Se abre con KeePass y KeePassXC, de modo que los datos no dependen de StackPass | Más complejo, con funciones que no usaremos. En la librería `keepass` de Rust la escritura figura como experimental [1] |
| Base de datos cifrada (SQLCipher) | Madura. Guarda solo lo que cambia, útil con muchos datos | Añade código en C y una librería criptográfica externa como OpenSSL [2]. Excesiva para pocas contraseñas |
| Archivo cifrado con `age` | Formato público y sencillo, se puede abrir con otras herramientas | Para contraseñas usa scrypt [3] en vez de Argon2id, y no podríamos ajustar la estructura |

### Puntos de vista

- **Independencia de los datos.** Es la mayor pega del formato propio: si StackPass dejara de funcionar, ningún otro programa abriría el archivo.
- **Seguridad.** Un formato conocido parte con ventaja. El riesgo se reduce si «propio» se limita a **cómo se ordenan los datos** y el cifrado usa piezas estándar sin modificar.
- **Sencillez.** Con pocas contraseñas, el archivo ocupa muy poco. Se puede cifrar y escribir entero en cada cambio, sin base de datos.

### Decisión

**Formato propio.**

**Motivo:** no hace falta compatibilidad con KeePass. Las contraseñas actuales son pocas y están repartidas en varios gestores, así que se pasarán a mano.

**Cómo será (propuesta):** un único archivo `.stck` con una cabecera legible y el contenido cifrado en JSON. El detalle está en [estructura.md, sección 4](estructura.md#4-la-bóveda).

**Consecuencias:**

- Importar desde KeePass deja de ser prioritario.
- Se publicará la especificación exacta en `formato-boveda.md`, para que cualquiera pueda programar un lector.
- Exportar gana importancia, porque es la única salida hacia otro gestor. Se propone adelantarlo a la 1.0; se tratará en la decisión 6.
- Cada versión nueva debe poder abrir los archivos de las anteriores.

### Fuentes

1. [keepass-rs: README](https://github.com/sseemayer/keepass-rs)
2. [SQLCipher: README](https://github.com/sqlcipher/sqlcipher)
3. [Especificación de age](https://github.com/C2SP/C2SP/blob/main/age.md)

---

## 4. Cifrado y contraseña maestra

**Estado:** decidida el 21/12/2026.

### Qué se decide

Abrir la bóveda tiene dos pasos, y cada uno necesita un algoritmo:

```
contraseña maestra ──(A) derivación, lenta a propósito──► clave ──(B) cifrado──► contenido
```

- **A. Derivación.** Convierte la contraseña maestra en una clave. Debe ser lenta para que quien robe el archivo pueda probar pocas contraseñas por segundo.
- **B. Cifrado.** Protege el contenido con esa clave y detecta si alguien lo ha modificado.

La parte A es la más importante. Nadie va a romper el cifrado; lo realista es que intenten adivinar la contraseña.

### A. Derivación de la clave

| Opción | A favor | En contra |
|---|---|---|
| **Argon2id** (propuesta) | Obliga a gastar memoria además de tiempo, lo que encarece los ataques con tarjetas gráficas. Es la primera recomendación de OWASP [1] y KeePass 2 también lo ofrece [2] | Consume memoria al abrir la bóveda |
| scrypt | También exige memoria. Más antiguo y muy estudiado | OWASP lo deja para cuando Argon2id no está disponible [1] |
| PBKDF2 | Muy extendido. Es la opción por defecto de Bitwarden, con 600.000 repeticiones [3] | Apenas usa memoria: las tarjetas gráficas lo atacan con mucha más eficacia |

**Cuánto debe costar.** El estándar de Argon2 da dos recomendaciones generales: 2 GiB de memoria con 1 pasada o, si hay poca memoria, 64 MiB con 3 pasadas [4]. Medido en este equipo (Intel i5-6500, 8 GiB de RAM):

| Memoria | Pasadas | Hilos | Tiempo al abrir | Valoración |
|---|---|---|---|---|
| 19 MiB | 2 | 1 | 0,09 s | Mínimo de OWASP, pensado para servidores |
| 64 MiB | 3 | 4 | 0,31 s | Segunda recomendación del estándar |
| 128 MiB | 3 | 4 | 0,59 s | Buen margen |
| **256 MiB** | **3** | **4** | **1,12 s** | **Propuesta** |
| 512 MiB | 3 | 4 | 2,13 s | Espera molesta |

Son medianas de 5 repeticiones con la implementación incluida en Node.js. La de Rust puede dar tiempos distintos, así que se repetirá la medida en la fase 1.

**Medida en Rust (22/12/2026):** con 256 MiB, 3 pasadas y 4 hilos tarda 0,61 s en un hilo y 0,28 s en paralelo, que es como se usa ([D1.1](desarrollo.md#d11-argon2id-con-256-mib-calculado-en-paralelo-22122026)). La opción de 2 GiB no llegó a medirse, pero ocuparía la cuarta parte de la memoria de este equipo.

La espera solo ocurre al abrir la bóveda y al cambiar la contraseña maestra. Guardar una entrada reutiliza la clave ya calculada.

### B. Cifrado del contenido

| Opción | A favor | En contra |
|---|---|---|
| **XChaCha20-Poly1305** (propuesta) | Cada guardado necesita un número que no se repita nunca; aquí es tan grande (192 bits) que basta con generarlo al azar [5]. Rápido en cualquier procesador | Menos conocido que AES y sin estandarización formal de esta variante |
| AES-256-GCM | El más extendido y estandarizado. Muy rápido con el soporte de los procesadores actuales | Su número es más corto (96 bits) y repetirlo es grave. Con nuestro uso sería muy improbable, pero hay menos margen |
| AES-256-CBC con HMAC | Muy probado | Hay que combinar dos piezas a mano, y ahí es fácil equivocarse |

Las dos primeras son seguras y detectan modificaciones. Sus librerías de RustCrypto pasaron una auditoría de NCC Group sin hallazgos importantes [6][7]. La diferencia entre ellas es el margen ante errores.

### Contraseña maestra

Ningún algoritmo compensa una contraseña fácil de adivinar. Hay dos enfoques:

- **Exigir mayúsculas, números y símbolos.** Parece estricto, pero lleva a contraseñas previsibles como `Verano2026!`.
- **Exigir longitud y avisar si es débil** (elegida). Un indicador de fortaleza y la sugerencia de usar 5 o 6 palabras elegidas al azar.

La guía actual del NIST, el organismo de estándares de Estados Unidos, va en la segunda línea: pide al menos 15 caracteres cuando la contraseña es la única protección y prohíbe exigir mezclas de tipos de caracteres [8]. Está pensada para servicios en línea, pero el razonamiento sirve aquí.

### Recomendación

- **Derivación:** Argon2id con 256 MiB, 3 pasadas y 4 hilos. Si en Rust tarda más de 1,5 segundos en este equipo, se baja a 128 MiB.
- **Cifrado:** XChaCha20-Poly1305.
- **Contraseña maestra:** longitud mínima con indicador de fortaleza, sin exigir símbolos. La propuesta inicial era de 12 caracteres.

Los parámetros se guardan en la cabecera del archivo, así que se podrán subir en el futuro sin perder bóvedas antiguas.

### Decisión

- **Derivación:** Argon2id con 256 MiB, 3 pasadas y 4 hilos, tal como se recomendaba.
- **Cifrado:** XChaCha20-Poly1305.
- **Contraseña maestra:** mínimo de **16 caracteres**. Si es débil se avisa, pero se permite continuar.

**Motivo:** una espera de alrededor de un segundo no molesta a un usuario normal y frena mucho a quien intente adivinar la contraseña. Se pidió una longitud mayor que los 12 caracteres propuestos; se fija en 16, justo por encima de lo que pide el NIST.

**Consecuencia:** una contraseña larga pero previsible, como `aaaaaaaaaaaaaaaa`, cumple el mínimo. Por eso el aviso debe valorar lo fácil que es de adivinar, además de la longitud.

### Fuentes

1. [OWASP: Password Storage Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html)
2. [KeePass: Security](https://keepass.info/help/base/security.html)
3. [Bitwarden: KDF Algorithms](https://bitwarden.com/help/kdf-algorithms/)
4. [RFC 9106: Argon2](https://www.rfc-editor.org/rfc/rfc9106.html)
5. [libsodium: XChaCha20-Poly1305](https://doc.libsodium.org/secret-key_cryptography/aead/chacha20-poly1305/xchacha20-poly1305_construction)
6. [RustCrypto: chacha20poly1305](https://github.com/RustCrypto/AEADs/tree/master/chacha20poly1305)
7. [RustCrypto: aes-gcm](https://github.com/RustCrypto/AEADs/tree/master/aes-gcm)
8. [NIST SP 800-63B-4](https://pages.nist.gov/800-63-4/sp800-63b.html)

---

## 5. Organización de las entradas

**Estado:** decidida el 21/12/2026. Se revisará con el uso.

### Qué se decide

Cómo se agrupan las contraseñas para encontrarlas. Sea cual sea la opción, habrá buscador y favoritos.

### Opciones

**Una categoría por entrada** (propuesta). Cada contraseña está en un solo grupo, o en ninguno.

```
Todas            12
★ Favoritos       3
──────────────────
Bancos            2
Personal          6
Trabajo           3
Sin categoría     1
```

**Carpetas anidadas.** Un árbol, como los grupos de KeePass.

```
▾ Personal
    ▸ Bancos
    ▾ Compras
        Ropa
▸ Trabajo
```

**Etiquetas.** Cada entrada puede llevar varias.

```
Netflix     [ocio] [familia] [suscripción]
Banco       [dinero] [familia]
```

### Comparación

| Opción | A favor | En contra |
|---|---|---|
| **Una categoría** (propuesta) | Se entiende sin explicación. Cada entrada está en un único sitio y se elige en un desplegable | Una entrada que encaja en dos grupos obliga a elegir. Con cientos de entradas se queda corta |
| Carpetas anidadas | Familiar para quien viene de KeePass. Escala bien con muchas entradas | Hay que decidir dónde va cada cosa, recordar dónde quedó y gestionar el árbol: mover, renombrar y borrar con contenido dentro |
| Etiquetas | Las más flexibles: una entrada puede salir en varios grupos | Exigen constancia. Es fácil acabar con duplicados como «banco» y «bancos» |
| Solo buscador y favoritos | Lo más simple | No permite repasar un grupo completo |

### Qué hacen otros

- **KeePass y KeePassXC:** árbol de grupos y, además, etiquetas [1][2].
- **Bitwarden:** carpetas, que se pueden anidar [3].
- **1Password:** etiquetas, varias por elemento y también anidables [4].

Son programas pensados para colecciones grandes. StackPass parte de unas pocas contraseñas.

### Recomendación

**Una categoría opcional por entrada, más favoritos.** Para pocas contraseñas, el buscador hace casi todo el trabajo y la categoría sirve para repasar un grupo.

Así funcionaría:

- La categoría se elige de las existentes o se escribe una nueva al crear la entrada. No hay pantalla aparte para gestionarlas.
- Se sugieren las existentes al escribir, y «bancos» y «Bancos» cuentan como la misma.
- Renombrar una categoría cambia todas sus entradas.
- Una categoría sin entradas desaparece sola.

**Si se queda corta:** pasar de una categoría a etiquetas es fácil, porque cada categoría se convierte en una etiqueta. El camino contrario obligaría a descartar información, así que empezar por lo simple no cierra puertas.

### Decisión

**Una categoría opcional por entrada, más favoritos.**

**Motivo:** es lo más simple y suficiente para pocas contraseñas. Se toma como punto de partida para probarlo, no como algo definitivo.

**Cuándo revisarla:** si al usar la aplicación hay entradas que encajan a menudo en dos categorías, o si cuesta encontrarlas con el buscador.

### Fuentes

1. [KeePass: entradas y etiquetas](https://keepass.info/help/v2/entry.html)
2. [KeePassXC: guía de usuario](https://keepassxc.org/docs/KeePassXC_UserGuide)
3. [Bitwarden: carpetas](https://bitwarden.com/help/folders/)
4. [1Password: favoritos y etiquetas](https://support.1password.com/favorites-tags/)

---

## 6. Alcance de la versión 1.0

**Estado:** decidida el 21/12/2026.

### Qué se decide

Qué funciones tiene que haber para dar la 1.0 por terminada y cuáles esperan. El criterio propuesto es que la 1.0 permita **dejar de usar los otros gestores sin miedo a perder datos**. Lo que solo aporte comodidad puede esperar.

### Base

Las funciones F1 a F10 de [funcionalidades.md](funcionalidades.md): crear y abrir la bóveda, entradas y papelera, búsqueda, copiar, generador, cambio de contraseña maestra, copias, ajustes e instalador.

### Funciones en duda

| Función | A favor de incluirla ya | En contra | Propuesta |
|---|---|---|---|
| **Exportar a CSV** | Es la única salida hacia otro gestor, porque el formato es propio. Poco trabajo | El archivo exportado queda sin cifrar: hay que avisar y pedir la contraseña maestra | **1.0** |
| **Contraseñas anteriores** | Evita perder una contraseña al sustituirla por error, o si una web rechaza el cambio. Poco trabajo | Se siguen guardando contraseñas viejas, aunque cifradas | **1.0**, solo las 5 últimas |
| Importar (CSV o KeePass) | Ahorra teclear | El traspaso será manual y son pocas. Cada gestor exporta de forma distinta | Después |
| Códigos de dos pasos (TOTP) | Cómodo: contraseña y código en el mismo sitio | Quien abra la bóveda tendría los dos factores. Depende de que la hora del equipo sea correcta | Después |
| Revisión de contraseñas débiles o repetidas | Ayuda a mejorar las existentes | Con pocas contraseñas aporta menos, y el generador ya evita el problema en las nuevas | Después |
| Autoescritura en otras ventanas | Evita el portapapeles | Compleja y propensa a escribir en la ventana equivocada | Descartada por ahora |
| Archivos adjuntos | Guardar documentos junto a la contraseña | El archivo crece, y se reescribe entero en cada cambio | Descartada por ahora |

### Puntos de vista

- **Sacar menos cuanto antes.** Se empieza a usar pronto y se corrige con experiencia real. El riesgo es que falte algo y haya que mantener dos gestores a la vez.
- **Sacar más de una vez.** La primera versión es más completa, pero tarda más y tiene más código que probar en una aplicación donde los fallos salen caros.

El formato lleva número de versión, así que añadir funciones más adelante no obliga a rehacer las bóvedas.

### Recomendación

**F1 a F10, más exportar a CSV y guardar las 5 últimas contraseñas de cada entrada.** Son las dos únicas funciones en duda que protegen frente a una pérdida de datos. El resto se decide después de usar la 1.0.

### Decisión

**Se acepta la recomendación.** La 1.0 incluye F1 a F10 y dos funciones nuevas: exportar a CSV (F11) y contraseñas anteriores (F12).

**Motivo:** son las dos principales de la lista, porque protegen frente a la pérdida de datos. Lo demás se valorará después de usar la 1.0.

---

## 7. Bloqueo automático y portapapeles

**Estado:** decidida el 21/12/2026. Los tiempos se pueden revisar con el uso.

### Qué se decide

Dos momentos en los que una contraseña puede quedar expuesta sin que te des cuenta: cuando dejas la bóveda abierta y te vas, y cuando una contraseña copiada se queda en el portapapeles.

### A. Cuándo se bloquea la bóveda

**Qué cuenta como inactividad:**

| Opción | A favor | En contra |
|---|---|---|
| **Tiempo sin usar StackPass** (propuesta) | La bóveda no se queda abierta mientras trabajas en otra cosa. Bitwarden lo mide así [1] | Pide la contraseña más a menudo |
| Tiempo sin usar el equipo | Menos interrupciones | Si pasas la mañana en otro programa, la bóveda sigue abierta todo ese rato |

**Cuánto tiempo:**

| Opción | A favor | En contra |
|---|---|---|
| 5 minutos | Poco margen para que alguien se siente en tu equipo | Con una contraseña maestra de 16 caracteres o más, teclearla tan a menudo cansa e invita a elegir una más fácil |
| **10 minutos** (propuesta) | Equilibrio entre ambas cosas | Algo más de exposición que con 5 |
| 15 minutos | El valor por defecto de KeePassXC [2]. Más cómodo | Más exposición |

El primer borrador proponía 5 minutos. Se sube a 10 porque el mínimo de la contraseña maestra también ha subido, de 12 a 16 caracteres.

**Bloqueo inmediato**, sin esperar al temporizador:

- Al bloquear la sesión de Windows o cambiar de usuario. KeePassXC también lo hace por defecto [2], y Windows avisa a los programas cuando ocurre [3].
- Al suspender el equipo.
- Con el botón de bloqueo o `Ctrl+L`.

Al **minimizar** no se bloquea: es habitual minimizar para pegar una contraseña y volver. KeePassXC también lo trae desactivado [2]. **Cerrar la ventana** cierra el programa, que no se queda en segundo plano.

**Si hay cambios sin guardar** al bloquearse:

| Opción | A favor | En contra |
|---|---|---|
| **Avisar 30 segundos antes y descartar** (propuesta) | Simple y seguro | Se pierde lo escrito si no estás delante, o si el bloqueo es inmediato |
| Guardar solo | No se pierde nada | Puede sustituir una contraseña buena por una a medio escribir |
| No bloquear mientras se edita | No se pierde nada | Un formulario olvidado deja la bóveda abierta sin límite |

### B. Portapapeles

**Cuándo se borra la contraseña copiada:**

| Tiempo | A favor | En contra |
|---|---|---|
| 10 segundos | Mínima exposición. Es el valor por defecto de KeePassXC [2] | Justo si hay que buscar la ventana donde pegar |
| **20 segundos** (propuesta) | Da tiempo a cambiar de ventana y pegar | Algo más de exposición |
| 90 segundos | El valor de 1Password [4]. Muy cómodo | Fácil de pegar por error en otro sitio |

**Reglas propuestas:**

- Solo se borra si sigue siendo lo copiado desde StackPass. Si has copiado otra cosa, no se toca.
- También se borra al bloquear la bóveda y al cerrar el programa.
- Se marca para que Windows no la guarde en su historial (`Win+V`) ni la sincronice con otros dispositivos. Windows lo permite [5], y la librería `arboard` de Rust ya lo incluye [6].
- Se muestra una cuenta atrás al copiar.
- El usuario también se borra a los 20 segundos, para que el comportamiento sea siempre el mismo.

**Límite:** mientras está en el portapapeles, cualquier programa abierto con tu usuario puede leerla. Además, un gestor de portapapeles de terceros podría ignorar la marca y guardarla.

### Recomendación

| Ajuste | Por defecto | Se puede cambiar |
|---|---|---|
| Bloqueo por inactividad en StackPass | 10 minutos | De 1 a 60 minutos |
| Bloqueo al bloquear Windows, cambiar de usuario o suspender | Siempre | No |
| Borrado del portapapeles | 20 segundos | De 10 a 90 segundos |

No se ofrece la opción «nunca» en ninguno de los dos tiempos.

### Decisión

| Ajuste | Valor inicial | Se puede cambiar |
|---|---|---|
| Bloqueo por inactividad en StackPass | **15 minutos** | De 1 a 60 minutos |
| Borrado del portapapeles | **30 segundos** | De 10 a 90 segundos |

El bloqueo inmediato, los cambios sin guardar y las reglas del portapapeles quedan como se proponían.

**Motivo:** se prefieren valores más cómodos que los recomendados (10 minutos y 20 segundos). 15 minutos es también el valor de KeePassXC, y 30 segundos queda entre los 10 de KeePassXC y los 90 de 1Password.

**Consecuencia:** la exposición es algo mayor que con los valores recomendados. La compensa el bloqueo inmediato al bloquear Windows, así que conviene acostumbrarse a pulsar `Win+L` al levantarse.

### Fuentes

1. [Bitwarden: tiempo de espera de la bóveda](https://bitwarden.com/help/vault-timeout/)
2. [KeePassXC: valores por defecto (código)](https://github.com/keepassxreboot/keepassxc/blob/develop/src/core/Config.cpp)
3. [Windows: avisos de cambio de sesión](https://learn.microsoft.com/en-us/windows/win32/termserv/wm-wtssession-change)
4. [1Password: copiar contraseñas](https://support.1password.com/copy-passwords/)
5. [Windows: formatos del portapapeles](https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-formats)
6. [arboard: soporte de Windows (código)](https://github.com/1Password/arboard/blob/master/src/platform/windows.rs)

---

## 8. Instalador, firma y actualizaciones

**Estado:** decidida el 21/12/2026. El riesgo con Slint se resolvió el 22/12/2026 cambiando a egui (ver «Riesgo resuelto: Slint»).

### A. Tipo de instalador

| Opción | A favor | En contra |
|---|---|---|
| **`.exe` con NSIS** (propuesta) | Asistente habitual. Se instala para el usuario actual sin permisos de administrador [1] | Menos integrado en la gestión de equipos de empresa |
| `.msi` | El preferido por administradores para desplegar en muchos equipos | Aquí no aporta ventajas |
| Portátil, sin instalar | Se puede llevar en un USB | Sin acceso directo ni desinstalador. No cumple el requisito de tener instalador |
| Microsoft Store | Microsoft firma gratis y no hay avisos de seguridad [2] | Exige otro formato (MSIX) y pasar una revisión. La descarga depende de la tienda |

### B. Firma de código

Firmar demuestra quién ha creado el programa y que nadie lo ha modificado. Sin firma, Windows muestra «Windows protegió su PC» al abrir un instalador descargado, y hay que pulsar «Más información» y «Ejecutar de todas formas».

**Pagar no elimina el aviso desde el primer día.** Con un certificado normal, o incluso con uno de validación ampliada (EV), sigue apareciendo hasta que el programa gana reputación [2][3].

| Opción | Coste | A favor | En contra |
|---|---|---|---|
| **Sin firma** (propuesta para empezar) | Gratis | Nada que tramitar | Aviso en cada versión nueva. Algunos equipos de empresa pueden bloquearlo |
| SignPath Foundation | Gratis | Firma real para proyectos de código abierto | Pide licencia abierta, proyecto mantenido y una versión ya publicada [4]. Como autor figura SignPath |
| Azure Artifact Signing | Unos 10 $ al mes [2] | La opción de pago más barata | Los particulares deben residir en Estados Unidos o Canadá [5]. En la UE solo sirve para organizaciones |
| Certificado tradicional (OV) | Entre 150 y 300 $ al año [2] | Tu nombre como autor | Caro para un proyecto personal, y el aviso tarda en desaparecer |

El aviso depende de que el archivo venga de internet. Si compilas el instalador en tu propio equipo, lo normal es que no aparezca.

Además, Windows 11 tiene una función opcional, Smart App Control, que puede impedir que se abran programas sin firma y desconocidos [6]. Hay que tenerlo en cuenta si se reparte a otras personas.

### C. Actualizaciones

| Opción | A favor | En contra |
|---|---|---|
| **Manuales** (propuesta) | StackPass no se conecta nunca, como se fijó en los principios | Hay que acordarse de mirar si hay versión nueva, también si corrige un fallo de seguridad |
| Aviso de versión nueva | Los fallos se corrigen antes | La aplicación tendría que conectarse a internet |
| Automáticas | Lo más cómodo | Conexión, y un mecanismo que, si alguien lo compromete, instala código en todos los equipos |

Instalar una versión nueva encima de la anterior conserva los ajustes y no toca las bóvedas.

### Recomendación

- **Instalador:** `.exe` con NSIS, para el usuario actual.
- **Firma:** la 1.0 sale sin firmar, y junto al instalador se publica su huella SHA-256 para comprobar que la descarga no está dañada ni alterada. Si el proyecto se hace público y lo usan otras personas, se solicita SignPath.
- **Actualizaciones:** manuales. La versión instalada se muestra en «Acerca de».

La huella no sustituye a la firma: si alguien controla la página de descarga, puede cambiar las dos cosas.

### Decisión

- **Instalador:** `.exe` con NSIS, para el usuario actual.
- **Firma:** SignPath Foundation.
- **Actualizaciones:** manuales.

**Motivo:** la aplicación la usarán más personas, y será gratuita y de código abierto, que es justo el caso para el que existe SignPath. Las actualizaciones se dejan sin complicaciones por ahora.

**La primera versión pública saldrá sin firmar.** SignPath exige que el proyecto ya esté publicado [4]. Se publica una versión preliminar con su huella SHA-256, se solicita la firma y la 1.0 sale firmada si la aprueban. Aun firmada, el aviso de Windows puede tardar en desaparecer.

**Requisitos que condicionan el desarrollo** [4]:

- El instalador se compila de forma automática desde el repositorio público (GitHub Actions), no en un equipo personal.
- Verificación en dos pasos en GitHub y en SignPath.
- Una sección «Code signing policy» en la página del proyecto, con los responsables y la política de privacidad.
- Nombre y versión del producto en los datos del ejecutable.
- Aprobación manual de cada versión.

**Riesgo resuelto: Slint.** SignPath pide una licencia de código abierto «sin doble licencia comercial para todos los componentes» [4]. Slint se ofrece con GPLv3 y también con licencia comercial, así que puede interpretarse que no cumple. Hay que preguntárselo a SignPath **antes de la fase 2**, que es cuando empieza la interfaz definitiva. Si no lo admiten, las salidas son:

1. Cambiar Slint por egui, que es MIT o Apache 2.0. El núcleo no cambia.
2. Mantener Slint y publicar sin firma.

**Respuesta de SignPath (22/12/2026).** No evalúan proyectos antes de la solicitud. Repiten que la licencia debe estar aprobada por la OSI, sin doble licencia comercial, y que la regla se aplica también a los componentes incluidos en lo que se firma. Así que, leída al pie de la letra, Slint no la cumple. Además, los proyectos nuevos o poco conocidos «generalmente no se aprueban», sea cual sea la calidad del código: hace falta visibilidad y comunidad, versiones publicadas y compilación en GitHub Actions, AppVeyor o GitLab. Se probó egui y se adoptó la salida 1 ([decisión 2](#2-todo-en-rust-o-rust-y-typescript)). La firma con SignPath queda para cuando el proyecto tenga versiones publicadas y usuarios: hasta entonces, las versiones salen sin firmar y con su huella SHA-256, como ya estaba previsto.

### Fuentes

1. [cargo-packager: configuración (código)](https://github.com/crabnebula-dev/cargo-packager/blob/main/crates/packager/src/config/mod.rs)
2. [Microsoft: opciones de firma de código](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options)
3. [Microsoft: reputación en SmartScreen](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)
4. [SignPath Foundation: condiciones](https://signpath.org/terms)
5. [Microsoft: guía de inicio de Artifact Signing](https://learn.microsoft.com/azure/artifact-signing/quickstart)
6. [Microsoft: Smart App Control](https://learn.microsoft.com/en-us/windows/apps/develop/smart-app-control/overview)

---

## 9. Nombre de la aplicación

**Estado:** decidida el 21/12/2026.

**Decisión:** la aplicación se llama **StackPass**. Se abandona el nombre inicial, PassSafe.

| Nombre | A favor | En contra |
|---|---|---|
| **StackPass** (elegido) | Corto, distinto de los gestores conocidos y ya usado en el repositorio de GitHub | Hay algunos repositorios pequeños de GitHub con el mismo nombre |
| PassSafe | Describe bien lo que hace | Se confunde con *Password Safe*, un gestor conocido |

**Comprobado el 21/12/2026:** una búsqueda en internet no encontró ningún gestor de contraseñas conocido con ese nombre, y `stackpass` está libre en crates.io. No se ha consultado el registro de marcas.

**Consecuencias:**

- El núcleo pasa a llamarse `stackpass-core`.
- Las bóvedas usan la extensión `.stck`, corta y derivada del nombre.

---

## 10. Licencia del proyecto

**Estado:** decidida el 21/12/2026.

### Qué se decide

Qué pueden hacer otras personas con el código. El repositorio empezó con la licencia **MIT**. El objetivo es que StackPass sea gratuito y de código abierto, y las dos opciones lo permiten. La diferencia es qué pasa con las **versiones modificadas por otros**.

| | MIT (inicial) | GPLv3 (elegida) |
|---|---|---|
| Usar, copiar y modificar | Sí | Sí |
| Alguien puede publicar una versión cerrada | **Sí** | **No:** si la distribuye, debe ofrecer el código |
| Alguien puede cobrar por una copia | Sí | Sí, pero con el código y la misma libertad para quien la reciba |
| Reutilizar el código en otros proyectos | Sin apenas condiciones | Solo en proyectos compatibles con la GPL |

Ninguna licencia de código abierto permite prohibir la venta.

### Puntos de vista

- **Confianza.** En un gestor de contraseñas, una copia modificada y cerrada es un riesgo para quien la instale, porque nadie puede revisarla. La GPL lo impide legalmente.
- **Encaje con Slint** (la interfaz elegida entonces; desde el 22/12/2026 se usa egui, ver [decisión 2](#2-todo-en-rust-o-rust-y-typescript)). Para que la aplicación sea de código abierto en todas sus partes se usaría Slint con su licencia GPLv3. En ese caso el programa completo se distribuye bajo GPLv3, aunque nuestro código sea MIT [1]. Usar GPLv3 en todo evita tener dos licencias.
- **Difusión.** MIT facilita que otros reutilicen el núcleo, por ejemplo para programar un lector de bóvedas.

### Recomendación

**GPLv3.** Es la que mejor asegura que StackPass y sus derivados sigan siendo abiertos, y encaja con Slint. MIT sería mejor si la prioridad fuera que cualquiera reutilice el código sin condiciones.

### Decisión

**GPLv3**, en concreto `GPL-3.0-only`, la misma variante que ofrece Slint.

**Motivo:** mantiene abiertos StackPass y sus derivados, y evita tener dos licencias.

**Consecuencias:**

- El archivo `LICENSE` contiene ahora el texto oficial de la GPLv3. Lo publicado antes con MIT sigue disponible bajo MIT para quien ya lo tuviera.
- Las dependencias deben tener licencias compatibles con la GPLv3. Se comprobará de forma automática.
- El aviso de autoría y licencia irá en el `README` y en «Acerca de».

**Nota (22/12/2026):** con el cambio a egui, que es MIT o Apache 2.0 y compatible con la GPLv3, la licencia no cambia. Sigue valiendo el primer motivo: que nadie pueda distribuir una versión cerrada.

### Fuentes

1. [Slint: preguntas frecuentes sobre licencias](https://github.com/slint-ui/slint/blob/master/FAQ.md)
