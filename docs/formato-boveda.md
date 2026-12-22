# StackPass: formato de la bóveda

> **Estado:** aprobada el 22/12/2026 (decisiones [D1.1 a D1.4](desarrollo.md#d11-argon2id-con-256-mib-calculado-en-paralelo-22122026)). Versión 1 del formato.
>
> Documentos hermanos: [decisiones.md](decisiones.md) (decisiones 3 y 4), [estructura.md](estructura.md#4-la-bóveda) y [desarrollo.md](desarrollo.md#fase-1-núcleo-cifrado).

Esta es la especificación exacta del archivo `.stck`, versión 1. Con ella cualquiera puede programar un lector sin mirar el código de StackPass. Las versiones futuras de StackPass deben seguir abriendo los archivos de esta versión.

## 1. Vista general

```
┌───────────── Cabecera: 64 bytes, sin cifrar ─────────────┐┌──── Contenido cifrado ────┐
│ marca · versión · algoritmos · Argon2id · sal · nonce    ││ JSON cifrado + etiqueta   │
└──────────────────────────────────────────────────────────┘└───────────────────────────┘
```

Para abrir el archivo:

1. Leer y validar la cabecera ([sección 2](#2-cabecera)).
2. Derivar la clave con Argon2id a partir de la contraseña maestra ([sección 3](#3-derivación-de-la-clave)).
3. Descifrar el resto del archivo con XChaCha20-Poly1305, usando la cabecera entera como datos asociados ([sección 4](#4-cifrado)). Si la contraseña es incorrecta, o si se ha alterado cualquier byte del archivo, falla la autenticación.
4. Interpretar el texto descifrado como JSON ([sección 5](#5-contenido)).

Un fallo en el paso 3 no permite distinguir una contraseña incorrecta de un archivo alterado. Por eso la aplicación dice «Contraseña incorrecta o archivo dañado».

## 2. Cabecera

64 bytes. Los números son enteros sin signo en *little-endian*.

| Posición | Tamaño | Campo | Valor en la versión 1 |
|---|---|---|---|
| 0 | 8 | Marca | `53 54 43 4B 50 41 53 53` (`STCKPASS` en ASCII) |
| 8 | 2 | Versión del formato | `1` |
| 10 | 1 | Algoritmo de derivación | `1` = Argon2id, versión `0x13` |
| 11 | 1 | Algoritmo de cifrado | `1` = XChaCha20-Poly1305 |
| 12 | 4 | Memoria de Argon2id, en KiB | `262144` (256 MiB) al crear la bóveda |
| 16 | 4 | Pasadas de Argon2id | `3` |
| 20 | 4 | Hilos (carriles) de Argon2id | `4` |
| 24 | 16 | Sal | Aleatoria |
| 40 | 24 | Nonce | Aleatorio |

**Por qué así:**

- **La marca** permite reconocer el archivo antes de pedir la contraseña.
- **La versión y los dos identificadores de algoritmo** permiten cambiar el formato o los algoritmos sin perder las bóvedas antiguas. Hoy solo existe el valor `1` de cada uno.
- **Los parámetros de Argon2id se guardan en el archivo.** Así se podrán subir en el futuro y cada bóveda seguirá abriéndose con los suyos.
- **Los tamaños son fijos.** El lector no tiene que interpretar longitudes, que es donde suelen aparecer los fallos al leer archivos manipulados.

**Al leer, se rechaza el archivo antes de pedir nada** si:

- mide menos de 64 + 16 bytes (cabecera más etiqueta);
- la marca no coincide;
- la versión es mayor que la que entiende el programa. El mensaje pide actualizar StackPass;
- algún identificador de algoritmo es desconocido;
- los parámetros de Argon2id están fuera de los límites de la [sección 3](#3-derivación-de-la-clave).

## 3. Derivación de la clave

```
clave (32 bytes) = Argon2id(contraseña, sal, memoria, pasadas, hilos)
```

- **Algoritmo:** Argon2id, versión `0x13`, según el RFC 9106 [1]. Sin clave secreta ni datos asociados propios de Argon2.
- **Contraseña:** la contraseña maestra en UTF-8, normalizada a **NFC** ([sección 3.1](#31-tildes-y-ñ)).
- **Salida:** 32 bytes, la longitud de clave de XChaCha20-Poly1305.

**Valores al crear una bóveda:** 256 MiB, 3 pasadas y 4 hilos ([decisión 4](decisiones.md#4-cifrado-y-contraseña-maestra)). StackPass calcula los 4 carriles en paralelo: en el equipo de desarrollo (Intel i5-6500) tarda 0,28 s.

**Límites al abrir.** Un archivo manipulado podría pedir, por ejemplo, 4 GiB de memoria. Los parámetros se validan antes de derivar nada:

| Parámetro | Mínimo | Máximo | Motivo del máximo |
|---|---|---|---|
| Memoria | 8 × hilos KiB (mínimo de Argon2) | 1 GiB (`1048576` KiB) | Cuatro veces el valor actual: deja margen para subirlo |
| Pasadas | 1 | 10 | Algo más de tres veces el valor actual |
| Hilos | 1 | 16 | Más carriles no aportan en un equipo de escritorio |

Con los máximos, abrir tardaría unos 8 segundos en el equipo de desarrollo calculando en un hilo, y unos 4 en paralelo. No hay mínimos de seguridad: rebajar los parámetros de un archivo ajeno no ayuda a un atacante, porque sin la contraseña la clave sale distinta y el descifrado falla.

### 3.1. Tildes y `ñ`

Un mismo carácter puede guardarse de dos formas. La `é`, por ejemplo, puede ser un solo carácter (`U+00E9`) o una `e` seguida de un acento (`U+0065 U+0301`). Se ven igual, pero dan bytes distintos y, por tanto, una clave distinta. El teclado de Windows produce la primera forma, pero una contraseña pegada desde otro programa o sistema puede venir con la segunda.

**Regla:** la contraseña se normaliza a **NFC** (la forma compuesta) antes de derivar la clave, tanto al crear la bóveda como al abrirla. Es la normalización que usa el perfil `OpaqueString` del RFC 8265 [2], el estándar para tratar contraseñas Unicode. Ese perfil también convierte los espacios no ASCII en espacios normales; aquí no se hace. No se cambia nada más: ni mayúsculas, ni espacios.

El mínimo de 16 caracteres se cuenta sobre la contraseña ya normalizada.

## 4. Cifrado

```
cifrado = XChaCha20-Poly1305(clave, nonce, texto = contenido JSON, datos asociados = cabecera)
```

- **Algoritmo:** XChaCha20-Poly1305 [3], con clave de 32 bytes y nonce de 24 bytes.
- **Datos asociados:** los 64 bytes de la cabecera, tal como están en el archivo. Cambiar cualquiera de ellos hace fallar el descifrado.
- **Resultado:** el texto cifrado, del mismo tamaño que el JSON, seguido de la etiqueta de 16 bytes. Va justo después de la cabecera y llega hasta el final del archivo.

**Cada guardado genera un nonce nuevo** con el generador aleatorio del sistema operativo. **Cambiar la contraseña maestra genera también una sal nueva.** Guardar una entrada reutiliza la clave ya derivada y no repite Argon2id.

## 5. Contenido

El texto descifrado es un documento JSON en UTF-8 (RFC 8259) [4], sin BOM.

```json
{
  "entries": [
    {
      "id": "5f0c6a2e-3b1d-4c8e-9a47-2d6f1e8b7c90",
      "title": "Correo",
      "username": "demo@correo.example",
      "password": "falsa-correo-9012",
      "url": "https://correo.example",
      "notes": "",
      "category": "Personal",
      "favorite": false,
      "password_history": [
        { "password": "anterior-1234", "changed_at": "2026-11-02T18:30:00Z" }
      ],
      "created_at": "2026-10-01T09:00:00Z",
      "updated_at": "2026-11-02T18:30:00Z",
      "deleted_at": null
    }
  ]
}
```

| Campo | Tipo | Notas |
|---|---|---|
| `entries` | lista | Puede estar vacía |
| `id` | texto | UUID versión 4, en minúsculas y con guiones. Único en la bóveda |
| `title` | texto | No vacío |
| `username`, `password`, `url`, `notes` | texto | Pueden estar vacíos |
| `category` | texto o `null` | `null` = sin categoría |
| `favorite` | booleano | |
| `password_history` | lista | Hasta 5 contraseñas anteriores, de la más reciente a la más antigua ([F12](funcionalidades.md)) |
| `password_history[].password` | texto | |
| `password_history[].changed_at` | texto | Fecha en que dejó de usarse |
| `created_at`, `updated_at` | texto | Fecha y hora UTC en RFC 3339 terminada en `Z`, con segundos |
| `deleted_at` | texto o `null` | Con fecha, la entrada está en la papelera |

**Reglas de lectura:**

- Todos los campos son obligatorios. Un campo que falte, un tipo equivocado o un `id` repetido hacen que el archivo se rechace como dañado.
- Los campos desconocidos también se rechazan. Si una versión futura añade campos, subirá la versión del formato de la cabecera.
- El orden de las entradas no tiene significado.

## 6. Qué no protege el formato

- **El tamaño del archivo** revela, de forma aproximada, cuánto contenido hay.
- **La cabecera no está cifrada.** Muestra que el archivo es una bóveda de StackPass y con qué parámetros se creó. No contiene nada de las entradas.
- **Una contraseña maestra débil.** El formato solo encarece cada intento ([decisión 4](decisiones.md#4-cifrado-y-contraseña-maestra)).

## 7. Archivo de ejemplo

El repositorio incluirá una bóveda de ejemplo con contraseña conocida. Las pruebas comprueban que cada versión de StackPass la sigue abriendo y que su contenido no cambia. Se crea en la fase 1.

## Fuentes

1. [RFC 9106: Argon2](https://www.rfc-editor.org/rfc/rfc9106.html)
2. [RFC 8265: PRECIS, perfil `OpaqueString` para contraseñas](https://www.rfc-editor.org/rfc/rfc8265.html)
3. [IETF: borrador de XChaCha20-Poly1305](https://datatracker.ietf.org/doc/html/draft-irtf-cfrg-xchacha)
4. [RFC 8259: JSON](https://www.rfc-editor.org/rfc/rfc8259.html)
