# PassSafe: funcionalidades

> **Estado:** borrador para revisar. Lo marcado como *propuesta* no lo has pedido tú: es una sugerencia que puedes aceptar, cambiar o quitar.
>
> Documento hermano: [estructura.md](estructura.md) (cómo se construye y en qué orden) y [decisiones.md](decisiones.md) (por qué se elige cada opción).

## 1. Qué es

Un gestor de contraseñas de escritorio que funciona sin conexión. Todas las contraseñas se guardan en un único archivo cifrado, la **bóveda**, que se abre con una **contraseña maestra**. Toma la idea de KeePass y la reduce a lo que se usa a diario.

### Requisitos de partida

- Aplicación de escritorio con instalador.
- Funciona sin conexión.
- Desarrollada en Rust.
- Una contraseña maestra da acceso al resto.
- Similar a KeePass, pero más simple.

### Principios (*propuesta*)

1. **Sin red.** La aplicación no hace ninguna conexión: ni telemetría, ni búsqueda de actualizaciones, ni descarga de iconos.
2. **Sin recuperación.** Si se olvida la contraseña maestra, los datos se pierden. No hay puerta trasera, y la aplicación lo avisa al crear la bóveda.
3. **Pocas opciones.** Los valores por defecto son seguros. Los detalles criptográficos no se exponen al usuario.
4. **No perder datos.** Un corte de luz al guardar no puede dejar la bóveda inservible.

## 2. Qué simplificamos respecto a KeePass (*propuesta*)

| KeePass | PassSafe |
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

- Se elige dónde guardar el archivo (`.psafe`) y se escribe la contraseña maestra dos veces.
- Longitud mínima de 12 caracteres, con indicador de fortaleza. No se exigen mayúsculas ni símbolos: una frase larga es válida.
- Se avisa de que no hay forma de recuperar la contraseña y hay que confirmarlo.
- Nunca se sobrescribe un archivo existente sin avisar.

### F2. Abrir y bloquear

- Al iniciar, la aplicación propone la última bóveda usada y pide la contraseña maestra.
- Si falla, muestra «Contraseña incorrecta o archivo dañado». El cifrado no permite distinguir los dos casos.
- Se bloquea con un botón, con `Ctrl+L`, tras 5 minutos de inactividad (configurable) y al bloquear la sesión de Windows.
- Al bloquear se descartan los datos descifrados. Un formulario a medio rellenar se pierde, y la aplicación avisa 30 segundos antes del bloqueo por inactividad.

### F3. Gestionar entradas

- Campos: **título** (obligatorio), usuario, contraseña, URL, notas, categoría y favorito. Las fechas de creación y modificación son automáticas.
- Crear, ver, editar y eliminar.
- Cada cambio confirmado se guarda en disco al momento. No hay botón «Guardar bóveda».
- Las entradas eliminadas van a una papelera, desde la que se restauran o se borran definitivamente.

### F4. Buscar y filtrar

- Búsqueda instantánea por título, usuario, URL y categoría, sin distinguir mayúsculas ni acentos.
- Filtros por categoría, favoritos y papelera.
- La búsqueda no mira en las contraseñas ni en las notas.

### F5. Copiar y mostrar

- Botones para copiar usuario y contraseña.
- La contraseña copiada se borra del portapapeles a los 20 segundos (configurable), solo si sigue siendo lo que hay copiado.
- Se excluye del historial del portapapeles de Windows y de su sincronización en la nube.
- Las contraseñas aparecen ocultas y se muestran a petición.

### F6. Generador de contraseñas

- Longitud de 8 a 64 (20 por defecto) y selección de mayúsculas, minúsculas, números y símbolos.
- Opción de excluir caracteres que se confunden (`O`/`0`, `l`/`1`).
- Disponible al crear o editar una entrada.

### F7. Cambiar la contraseña maestra

- Pide la actual y la nueva dos veces, y vuelve a cifrar la bóveda.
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

## 4. Después de la 1.0

Por orden sugerido:

1. **Importar** desde KeePass (`.kdbx`) y desde CSV.
2. **Exportar** a CSV sin cifrar, con un aviso claro.
3. **Revisión de contraseñas**: repetidas, débiles o antiguas.
4. **Historial** de contraseñas anteriores de cada entrada.
5. **Códigos TOTP** de verificación en dos pasos. Tenerlos junto a la contraseña reduce la utilidad del segundo factor.
6. **Linux y macOS**, y desbloqueo con Windows Hello.

## 5. Fuera de alcance

Sincronización propia en la nube, extensión de navegador, aplicación móvil, bóvedas compartidas y plugins.

## 6. Contra qué protege

**Protege** frente a quien consiga el archivo de la bóveda (robo del equipo, de un USB o de una copia), siempre que la contraseña maestra sea buena. También detecta cualquier modificación del archivo.

**No protege** frente a programas maliciosos que se ejecuten con tu usuario mientras la bóveda está abierta (capturan teclado, pantalla o memoria), ni frente a una contraseña maestra débil. Ningún gestor de este tipo puede garantizarlo.

## 7. Decisiones pendientes

El análisis y el estado de todas las decisiones están en [decisiones.md](decisiones.md). Las que afectan a las funcionalidades son:

| # | Pregunta | Propuesta |
|---|---|---|
| 3 | ¿El archivo debe poder abrirse también con KeePass? | No: formato propio, e importación desde KeePass tras la 1.0. Ver [estructura.md, sección 2](estructura.md#2-decisiones-técnicas) |
| 5 | ¿Categoría única o carpetas? | Categoría única |
| 9 | ¿Nombre definitivo? | Conviene pensarlo: ya existe *Password Safe*, un gestor conocido con nombre muy parecido |
