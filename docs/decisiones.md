# PassSafe: decisiones

Aquí se explica **por qué** se toma cada decisión: qué opciones había, qué tiene de bueno y de malo cada una, y qué se eligió. Las decisiones se investigan de una en una.

Documentos hermanos: [funcionalidades.md](funcionalidades.md) (qué hace) y [estructura.md](estructura.md) (cómo se construye).

## Índice

| # | Decisión | Estado |
|---|---|---|
| 1 | [Sistema operativo inicial](#1-sistema-operativo-inicial) | **Decidida:** Windows |
| 2 | [Todo en Rust, o Rust y TypeScript](#2-todo-en-rust-o-rust-y-typescript) | **Investigada**, pendiente de elegir |
| 3 | Formato del archivo: propio o de KeePass | Pendiente |
| 4 | Cifrado y parámetros de la contraseña maestra | Pendiente |
| 5 | Organización: categoría única, carpetas o etiquetas | Pendiente |
| 6 | Alcance de la 1.0: qué entra y qué se aplaza | Pendiente |
| 7 | Bloqueo automático y portapapeles: comportamiento y tiempos | Pendiente |
| 8 | Instalador, firma de código y actualizaciones | Pendiente |
| 9 | Nombre de la aplicación | Pendiente |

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

**Estado:** investigada, pendiente de elegir.

### Qué se decide realmente

El cifrado, el archivo y la lógica van en Rust **en los dos casos**. Solo se decide con qué se hacen las pantallas:

- **Rust y TypeScript (Tauri 2):** las pantallas son una página web mostrada con WebView2, el navegador integrado en Windows.
- **Todo en Rust:** las pantallas las dibuja una librería de Rust, sin navegador. Las candidatas son Slint y egui.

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

*Pendiente.*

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
