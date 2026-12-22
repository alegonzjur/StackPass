# StackPass: estructura

> **Estado:** decisiones aprobadas.
>
> Documentos hermanos: [funcionalidades.md](funcionalidades.md) (qué hace la aplicación), [decisiones.md](decisiones.md) (por qué se elige cada opción) y [desarrollo.md](desarrollo.md) (fases y avance).

## 1. Visión general

La aplicación se divide en dos piezas. El **núcleo** contiene toda la lógica y el cifrado, y no sabe nada de ventanas. La **aplicación de escritorio** muestra la interfaz y llama al núcleo.

```
┌──────────────────────── Aplicación de escritorio ───────────────────────┐
│  Interfaz (egui)                                                        │
│        │  llamadas directas en Rust                                     │
│  Capa de aplicación (Rust): sesión, bloqueo, portapapeles, ajustes      │
└────────┼────────────────────────────────────────────────────────────────┘
         ▼
┌──────────────────────── Núcleo: stackpass-core (Rust) ───────────────────┐
│  modelo · búsqueda · generador · cifrado · formato · almacenamiento     │
└────────┼────────────────────────────────────────────────────────────────┘
         ▼
   boveda.stck
```

Con esta separación, lo delicado se prueba sin abrir una ventana y la interfaz se puede cambiar sin tocar el cifrado.

## 2. Decisiones técnicas

### Interfaz

**egui**, con todo el programa en Rust y sin navegador integrado. Al principio se eligió Slint; el motivo del cambio y las alternativas están en la [decisión 2](decisiones.md#2-todo-en-rust-o-rust-y-typescript).

### Formato del archivo

**Formato propio**, descrito en la [sección 4](#4-la-bóveda). El motivo y las alternativas están en la [decisión 3](decisiones.md#3-formato-del-archivo).

### Cifrado

Se usan librerías existentes de RustCrypto; no se escribe criptografía propia. El motivo de cada elección está en la [decisión 4](decisiones.md#4-cifrado-y-contraseña-maestra).

| Necesidad | Elección |
|---|---|
| Clave a partir de la contraseña maestra | Argon2id: 256 MiB, 3 pasadas, 4 hilos |
| Cifrado y detección de cambios | XChaCha20-Poly1305 |
| Números aleatorios | Generador del sistema operativo |
| Borrado de secretos en memoria | `zeroize` y `secrecy` |

## 3. Carpetas

```
StackPass/
├── Cargo.toml                  # workspace de Rust
├── docs/
│   ├── funcionalidades.md
│   ├── estructura.md
│   ├── decisiones.md
│   ├── desarrollo.md           # fases y avance
│   └── formato-boveda.md       # especificación exacta (fase 1)
├── crates/
│   └── stackpass-core/
│       ├── src/
│       │   ├── lib.rs
│       │   ├── model.rs        # Vault, Entry
│       │   ├── crypto.rs       # derivar clave, cifrar, descifrar
│       │   ├── format.rs       # bytes del archivo <-> bóveda
│       │   ├── storage.rs      # guardado seguro y copias
│       │   ├── search.rs
│       │   ├── generator.rs
│       │   ├── export.rs       # exportar a CSV
│       │   └── error.rs
│       └── tests/
├── app-slint/                  # prueba con Slint, descartada; solo para comparar
└── app/
    ├── Cargo.toml
    ├── Packager.toml           # configuración del instalador
    └── src/
        ├── main.rs
        ├── ui/                 # pantallas (egui)
        │   ├── unlock.rs       # crear y desbloquear
        │   ├── entries.rs      # lista y detalle
        │   ├── settings.rs
        │   └── widgets.rs      # filas, campos y otros controles propios
        ├── controller.rs       # conecta las pantallas con el núcleo
        ├── session.rs          # bóveda abierta y bloqueo automático
        ├── clipboard.rs
        └── settings.rs
```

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
| `password_history` | hasta 5 contraseñas anteriores (secretas) con su fecha |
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
- Copiar una contraseña se hace desde la sesión, sin entregarla a la pantalla.
- Ningún secreto aparece en registros ni mensajes de error.
- Al bloquear se vacían los campos de la pantalla. egui puede conservar copias del texto en memoria que no controlamos, como su historial de deshacer, así que los secretos pasan por ella lo mínimo posible.
- No se añade ninguna dependencia que abra conexiones de red.
- El núcleo no usa `unsafe`.
- `cargo audit` busca fallos conocidos en las dependencias y `cargo deny` comprueba que sus licencias sean compatibles con la GPLv3, en cada cambio.

## 6. Fases

Las fases, sus tareas y las decisiones que se toman en cada una están en [desarrollo.md](desarrollo.md).

## 7. Pruebas

- **Cifrado:** vectores de prueba oficiales y un archivo de ejemplo fijo que las versiones futuras deben seguir abriendo.
- **Formato:** archivos truncados, alterados o aleatorios devuelven un error y nunca cierran la aplicación.
- **Guardado:** fallos simulados en cada paso, comprobando que siempre queda una bóveda válida.
- **Generador:** respeta la longitud y los tipos elegidos, sin sesgo.
- **Interfaz:** recorrido manual con una lista de comprobación en cada fase.

## 8. Instalador

- Lo genera `cargo-packager` con NSIS, para el usuario actual y sin permisos de administrador.
- No necesita WebView2 ni descargar nada durante la instalación. Se comprueba en un Windows limpio.
- Se compila en GitHub Actions desde el repositorio público, como exige SignPath para firmarlo.
- La primera versión pública sale sin firma y con su huella SHA-256; la firma se solicita después. Los requisitos están en la [decisión 8](decisiones.md#8-instalador-firma-y-actualizaciones).
- Las actualizaciones son manuales: se descarga y ejecuta el instalador nuevo.
