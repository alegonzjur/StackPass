# PassSafe: estructura y plan de desarrollo

> **Estado:** borrador para revisar. Las decisiones técnicas son propuestas hasta que las apruebes.
>
> Documento hermano: [funcionalidades.md](funcionalidades.md) (qué hace la aplicación; de ahí salen los códigos F1 a F10) y [decisiones.md](decisiones.md) (por qué se elige cada opción).
>
> **Aviso:** las secciones 1, 3, 5, 6 y 8 describen la variante con Tauri. Se ajustarán cuando se cierre la [decisión 2](decisiones.md#2-todo-en-rust-o-rust-y-typescript).

## 1. Visión general

La aplicación se divide en dos piezas. El **núcleo** contiene toda la lógica y el cifrado, y no sabe nada de ventanas. La **aplicación de escritorio** muestra la interfaz y llama al núcleo.

```
┌──────────────────────── Aplicación de escritorio ───────────────────────┐
│  Interfaz (HTML/CSS/TypeScript)                                         │
│        │  comandos de Tauri                                             │
│  Capa de aplicación (Rust): sesión, bloqueo, portapapeles, ajustes      │
└────────┼────────────────────────────────────────────────────────────────┘
         ▼
┌──────────────────────── Núcleo: passsafe-core (Rust) ───────────────────┐
│  modelo · búsqueda · generador · cifrado · formato · almacenamiento     │
└────────┼────────────────────────────────────────────────────────────────┘
         ▼
   boveda.psafe
```

Con esta separación, lo delicado se prueba sin abrir una ventana y la interfaz se puede cambiar sin tocar el cifrado.

## 2. Decisiones técnicas

### Interfaz

Pendiente entre Tauri 2 (Rust y TypeScript) y Slint (todo en Rust). Tras investigarlo, la recomendación es Slint. La comparación completa está en la [decisión 2](decisiones.md#2-todo-en-rust-o-rust-y-typescript).

### Formato del archivo

| Opción | A favor | En contra |
|---|---|---|
| **Formato propio** (propuesta) | Pequeño y fácil de revisar, ajustado a nuestros campos | Solo lo abre PassSafe, y el diseño es responsabilidad nuestra |
| KDBX (KeePass) | Formato probado, se abre con KeePass y KeePassXC | Más complejo, y la escritura en la librería `keepass` de Rust figura como experimental |

Si te importa poder abrir la bóveda con otros programas, conviene KDBX, y hay que decidirlo **antes de la fase 1**.

### Cifrado

Se usan librerías existentes de RustCrypto; no se escribe criptografía propia.

| Necesidad | Elección |
|---|---|
| Clave a partir de la contraseña maestra | Argon2id: 64 MiB, 3 pasadas, 4 hilos |
| Cifrado y detección de cambios | XChaCha20-Poly1305 |
| Números aleatorios | Generador del sistema operativo |
| Borrado de secretos en memoria | `zeroize` y `secrecy` |

## 3. Carpetas

```
PassSafe/
├── Cargo.toml                  # workspace de Rust
├── docs/
│   ├── funcionalidades.md
│   ├── estructura.md
│   └── formato-boveda.md       # especificación exacta (fase 1)
├── crates/
│   └── passsafe-core/
│       ├── src/
│       │   ├── lib.rs
│       │   ├── model.rs        # Vault, Entry
│       │   ├── crypto.rs       # derivar clave, cifrar, descifrar
│       │   ├── format.rs       # bytes del archivo <-> bóveda
│       │   ├── storage.rs      # guardado seguro y copias
│       │   ├── search.rs
│       │   ├── generator.rs
│       │   └── error.rs
│       └── tests/
└── app/
    ├── package.json
    ├── src/                    # interfaz en TypeScript
    │   ├── views/              # desbloqueo, lista, detalle, ajustes
    │   ├── components/
    │   └── api.ts              # único punto que llama a Rust
    └── src-tauri/
        ├── tauri.conf.json     # ventana, permisos, instalador
        └── src/
            ├── main.rs
            ├── commands.rs     # comandos disponibles para la interfaz
            ├── session.rs      # bóveda abierta y bloqueo automático
            ├── clipboard.rs
            └── settings.rs
```

La interfaz se hace con TypeScript y Svelte: son pocas pantallas y genera poco código.

## 4. La bóveda

### Archivo

```
┌─ Cabecera (sin cifrar, pero autenticada) ─┐┌─ Contenido cifrado ──────────┐
│ marca · versión · parámetros Argon2id ·   ││ entradas en JSON + etiqueta  │
│ sal (16 bytes) · nonce (24 bytes)         ││ de autenticación             │
└───────────────────────────────────────────┘└──────────────────────────────┘
```

- La cabecera se incluye en la autenticación, así que alterarla también se detecta.
- Cada guardado usa un nonce nuevo. Cambiar la contraseña maestra genera una sal nueva.
- Los parámetros de Argon2id se validan contra un máximo antes de usarlos, para que un archivo manipulado no agote la memoria.
- La versión permite cambiar el formato más adelante sin perder bóvedas antiguas.

### Entrada

| Campo | Tipo |
|---|---|
| `id` | UUID |
| `title`, `username`, `url`, `notes` | texto |
| `password` | texto secreto |
| `category` | texto opcional |
| `favorite` | sí/no |
| `created_at`, `updated_at` | fecha UTC |
| `deleted_at` | fecha opcional; con valor, está en la papelera |

### Guardado

1. Cifrar en memoria.
2. Comprobar que el archivo no ha cambiado desde la última lectura. Si ha cambiado, avisar en lugar de sobrescribir.
3. Escribir un archivo temporal en la misma carpeta y forzar su volcado a disco.
4. Conservar la versión anterior como `.bak`.
5. Sustituir el archivo original en una sola operación.

Si algo falla, la bóveda anterior queda intacta, el error se muestra y el cambio sigue en pantalla. Solo se permite una instancia de la aplicación.

## 5. Reglas de seguridad del código

- La lista y la búsqueda devuelven entradas **sin** contraseña. Esta solo llega a la interfaz al mostrarla o editarla.
- Copiar una contraseña se hace en Rust, sin pasar por la interfaz.
- Ningún secreto aparece en registros ni mensajes de error.
- Solo se habilitan los permisos de Tauri que se usan, y la política de contenido bloquea cualquier recurso externo.
- El núcleo no usa `unsafe`.
- `cargo audit` revisa las dependencias en cada cambio.

## 6. Fases

Cada fase termina con algo comprobable. No se empieza la siguiente hasta cumplir su criterio.

| Fase | Contenido | Funcionalidades | Se da por terminada cuando |
|---|---|---|---|
| **0. Preparación** | Instalar Rust y las Build Tools de C++, crear workspace y ventana vacía, integración continua | - | La ventana abre, y las pruebas, `clippy` y `fmt` pasan |
| **1. Núcleo cifrado** | Especificación del formato, modelo, cifrado, guardado seguro | Base de F1, F2, F7, F8 | Una bóveda se crea, guarda y reabre; se rechazan contraseñas erróneas y archivos alterados |
| **2. Primera versión usable** | Crear, abrir, bloquear a mano, entradas y papelera | F1, F2 (parcial), F3 | Se puede completar el ciclo entero desde la interfaz |
| **3. Uso diario** | Búsqueda, portapapeles, generador, bloqueo automático | F2, F4, F5, F6 | Encontrar y copiar una contraseña solo con teclado |
| **4. Mantenimiento** | Cambio de contraseña, copias, ajustes | F7, F8, F9 | Se restaura una copia correctamente |
| **5. Publicación 1.0** | Instalador, icono, revisión de seguridad, guía de uso | F10 | Instala, funciona y desinstala en un Windows limpio sin conexión |

Hasta terminar la fase 5, no guardes en PassSafe contraseñas que no tengas también en otro sitio.

### Cómo se desarrolla cada funcionalidad

1. Concretar su comportamiento en `funcionalidades.md`.
2. Escribir las pruebas del núcleo y después el código.
3. Exponerla como comando de Tauri.
4. Construir la pantalla.
5. Probarla en la aplicación real, revisar y unir a `main` desde una rama propia (`feature/f4-busqueda`).

## 7. Pruebas

- **Cifrado:** vectores de prueba oficiales y un archivo de ejemplo fijo que las versiones futuras deben seguir abriendo.
- **Formato:** archivos truncados, alterados o aleatorios devuelven un error y nunca cierran la aplicación.
- **Guardado:** fallos simulados en cada paso, comprobando que siempre queda una bóveda válida.
- **Generador:** respeta la longitud y los tipos elegidos, sin sesgo.
- **Interfaz:** recorrido manual con una lista de comprobación en cada fase.

## 8. Instalador

- Lo genera Tauri con NSIS, para el usuario actual y sin permisos de administrador.
- Windows 11 y las versiones actuales de Windows 10 ya incluyen WebView2. Para garantizar la instalación sin conexión en cualquier equipo se incluye su instalador completo, que añade unos **127 MB**. La alternativa es un instalador ligero que dé por hecho que WebView2 está presente.
- Sin un certificado de firma de código, que es de pago, Windows SmartScreen puede mostrar un aviso al instalar.
- Las actualizaciones son manuales: se descarga y ejecuta el instalador nuevo.
