# StackPass: funcionalidades

> **Estado:** decisiones tomadas, pendiente de tu aprobación final. Lo marcado como *propuesta* no lo has pedido tú: es una sugerencia que puedes aceptar, cambiar o quitar.
>
> Documento hermano: [estructura.md](estructura.md) (cómo se construye y en qué orden) y [decisiones.md](decisiones.md) (por qué se elige cada opción).

## 1. Qué es

Un gestor de contraseñas de escritorio que funciona sin conexión. Todas las contraseñas se guardan en un único archivo cifrado, la **bóveda**, que se abre con una **contraseña maestra**. Toma la idea de KeePass y la reduce a lo que se usa a diario.

### Requisitos de partida

- Aplicación de escritorio con instalador.
- Funciona sin conexión.
- Desarrollada en Rust.
- Gratuita y de código abierto (GPLv3), para que la use cualquiera.
- Una contraseña maestra da acceso al resto.
- Similar a KeePass, pero más simple.

### Principios (*propuesta*)

1. **Sin red.** La aplicación no hace ninguna conexión: ni telemetría, ni búsqueda de actualizaciones, ni descarga de iconos.
2. **Sin recuperación.** Si se olvida la contraseña maestra, los datos se pierden. No hay puerta trasera, y la aplicación lo avisa al crear la bóveda.
3. **Pocas opciones.** Los valores por defecto son seguros. Los detalles criptográficos no se exponen al usuario.
4. **No perder datos.** Un corte de luz al guardar no puede dejar la bóveda inservible.

## 2. Qué simplificamos respecto a KeePass (*propuesta*)

| KeePass | StackPass |
|---|---|
| Árbol de grupos y subgrupos | Una categoría opcional por entrada, más favoritos |
| Contraseña, archivo de clave y cuenta de Windows | Solo contraseña maestra |
| Elección de cifrado y parámetros | Fijados por la aplicación |
| Campos personalizados, adjuntos, plantillas | Campos fijos y notas |
| Autoescritura configurable | Copiar al portapapeles |
| Plugins y disparadores | No hay |

## 3. Funcionalidades de la versión 1.0

Los identificadores (F1, F2...) se usan en el plan de [estructura.md](estructura.md).

### F1. Crear bóveda

- Se elige dónde guardar el archivo (`.stck`) y se escribe la contraseña maestra dos veces.
- Longitud mínima de 16 caracteres, con indicador de fortaleza. Si es débil se avisa, pero se permite continuar. No se exigen mayúsculas ni símbolos: se sugiere usar 5 o 6 palabras al azar.
- Se avisa de que no hay forma de recuperar la contraseña y hay que confirmarlo.
- Nunca se sobrescribe un archivo existente sin avisar.

### F2. Abrir y bloquear

- Al iniciar, la aplicación propone la última bóveda usada y pide la contraseña maestra.
- Si falla, muestra «Contraseña incorrecta o archivo dañado». El cifrado no permite distinguir los dos casos.
- Se bloquea con un botón, con `Ctrl+L`, tras 15 minutos sin usar StackPass (configurable de 1 a 60) y, de inmediato, al bloquear Windows, cambiar de usuario o suspender el equipo. Al minimizar no se bloquea.
- Al bloquear se descartan los datos descifrados. Un formulario a medio rellenar se pierde, y la aplicación avisa 30 segundos antes del bloqueo por inactividad. Si el bloqueo es inmediato no hay aviso.

### F3. Gestionar entradas

- Campos: **título** (obligatorio), usuario, contraseña, URL, notas, categoría y favorito. Las fechas de creación y modificación son automáticas.
- Crear, ver, editar y eliminar.
- La **categoría** es opcional y única por entrada. Se elige de las existentes o se escribe una nueva, sin distinguir mayúsculas. Renombrarla cambia todas sus entradas, y desaparece cuando ninguna la usa. Es un punto de partida, que se revisará con el uso.
- Cada cambio confirmado se guarda en disco al momento. No hay botón «Guardar bóveda».
- Las entradas eliminadas van a una papelera, desde la que se restauran o se borran definitivamente.

### F4. Buscar y filtrar

- Búsqueda instantánea por título, usuario, URL y categoría, sin distinguir mayúsculas ni acentos.
- Filtros por categoría, favoritos y papelera.
- La búsqueda no mira en las contraseñas ni en las notas.

### F5. Copiar y mostrar

- Botones para copiar usuario y contraseña.
- Lo copiado se borra del portapapeles a los 30 segundos (configurable de 10 a 90), con una cuenta atrás visible. También al bloquear o cerrar. Si se ha copiado otra cosa después, no se toca.
- Se excluye del historial del portapapeles de Windows y de su sincronización en la nube.
- Las contraseñas aparecen ocultas y se muestran a petición.

### F6. Generador de contraseñas

- Longitud de 8 a 64 (20 por defecto) y selección de mayúsculas, minúsculas, números y símbolos.
- Opción de excluir caracteres que se confunden (`O`/`0`, `l`/`1`).
- Disponible al crear o editar una entrada.

### F7. Cambiar la contraseña maestra

- Pide la actual y la nueva dos veces, con los mismos requisitos que al crear la bóveda, y vuelve a cifrarla.
- Avisa de que las copias antiguas siguen abriéndose con la contraseña anterior.

### F8. Copias de seguridad

- Se conserva automáticamente la versión anterior de la bóveda (`.bak`).
- «Guardar una copia» crea una copia cifrada donde se elija, por ejemplo en un USB.

### F9. Ajustes

- Tiempo de bloqueo, tiempo del portapapeles y tema claro u oscuro.
- Se guardan fuera de la bóveda y nunca contienen secretos.

### F10. Instalador

- Instalador para Windows 10 y 11 de 64 bits, que funciona sin conexión.
- Instala para el usuario actual, sin permisos de administrador, con acceso en el menú Inicio y desinstalador.
- Desinstalar **no** borra las bóvedas.
- Firmado con SignPath cuando aprueben el proyecto. Hasta entonces se publica sin firma y con su huella SHA-256.
- Las actualizaciones son manuales. «Acerca de» muestra la versión instalada.

### F11. Exportar

- Exporta las entradas a un archivo CSV, para poder pasar a otro gestor.
- Avisa de que el archivo queda **sin cifrar** y pide de nuevo la contraseña maestra.
- No incluye la papelera ni las contraseñas anteriores.

### F12. Contraseñas anteriores

- Al cambiar la contraseña de una entrada se conserva la anterior con su fecha, hasta un máximo de 5.
- Se consultan y copian desde el detalle de la entrada. Aparecen ocultas, como la actual.
- Se pueden borrar a mano, y desaparecen al borrar la entrada definitivamente.

## 4. Después de la 1.0

Por orden sugerido:

1. **Revisión de contraseñas**: repetidas, débiles o antiguas.
2. **Códigos TOTP** de verificación en dos pasos. Tenerlos junto a la contraseña reduce la utilidad del segundo factor.
3. **Importar** desde CSV o KeePass. No es prioritario: el traspaso inicial se hará a mano.
4. **Linux y macOS**, y desbloqueo con Windows Hello.

## 5. Fuera de alcance

Sincronización propia en la nube, extensión de navegador, aplicación móvil, bóvedas compartidas y plugins.

## 6. Contra qué protege

**Protege** frente a quien consiga el archivo de la bóveda (robo del equipo, de un USB o de una copia), siempre que la contraseña maestra sea buena. También detecta cualquier modificación del archivo.

**No protege** frente a programas maliciosos que se ejecuten con tu usuario mientras la bóveda está abierta (capturan teclado, pantalla o memoria), ni frente a una contraseña maestra débil. Ningún gestor de este tipo puede garantizarlo.

## 7. Decisiones

Todas las decisiones de la 1.0 están tomadas y explicadas en [decisiones.md](decisiones.md). Solo falta que SignPath confirme si admite proyectos con Slint ([decisión 8](decisiones.md#8-instalador-firma-y-actualizaciones)).
