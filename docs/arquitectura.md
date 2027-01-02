# Arquitectura

Cómo se organiza el código y cómo se guardan los datos. Es el plan: solo existe lo que ya tenga su issue cerrada.
Los motivos de cada elección están en [decisiones.md](decisiones.md).

## Piezas

El código se organiza por funcionalidad (*vertical slice*), como recomienda la [guía de gpui-kit](https://gpui-kit.com/docs/coding-guides). Cada funcionalidad es un crate con sus reglas, sus consultas y sus pantallas.

```text
Cargo.toml  rust-toolchain.toml  clippy.toml  deny.toml  justfile
crates/
  app/         abre la ventana, la navegación y la isla. Junta las funcionalidades
  summary/     resumen: dinero disponible y flujo del mes
  ledger/      cuentas, bolsas, movimientos, traspasos y categorías
  recurring/   cargos fijos
  budgets/     presupuestos
  people/      deudas con personas
  insights/    comparar meses, previsión y patrimonio
  settings/    copias, código de recuperación y bloqueo con Touch ID
  ui/          tema, cristal y gráficas que usan varias funcionalidades
  storage/     SQLite cifrado, migraciones, escritura y copias
  money/       tipo Money y reparto de céntimos
```

Un crate se crea cuando llega su primera issue, nunca vacío por adelantado.

```mermaid
flowchart TD
  app --> summary & budgets & people & insights & settings
  summary --> recurring
  summary & recurring & budgets & people & insights --> ledger
  ledger --> ui & storage & money
```

El dibujo muestra las dependencias principales. Todas las funcionalidades pueden usar `ui`, `storage` y `money`.

Todo es Rust y corre en un solo proceso. No hay navegador, servidor ni mensajes entre dos lenguajes.

### Dentro de una funcionalidad

```text
crates/ledger/src/
  lib.rs                  lo único que ven las demás
  model.rs                reglas. Sin gpui, base de datos, archivos ni reloj
  store.rs                sus consultas y escrituras. Sin gpui
  commands.rs             acciones que comparten botones, menús y atajos
  movements_view.rs       pantalla
  add_expense_dialog.rs   diálogo
```

Los archivos nacen cuando hacen falta. Si `model.rs` o `store.rs` crecen, se convierten en una carpeta con el mismo nombre.

### Reglas

- No hay carpetas globales `models/`, `views/` ni `dialogs/`.
- Una funcionalidad solo usa lo que otra publica en `lib.rs`. Las dependencias no forman círculos y ninguna depende de `app`.
- Cuentas, bolsas y movimientos van juntos en `ledger` porque un gasto o un traspaso los cambia a la vez.
- El dinero se calcula en `model.rs`, nunca en una pantalla. La fecha de hoy y los datos llegan como parámetros.
- `model.rs` y `store.rs` no usan `gpui`. Una comprobación de `just check` lo vigila.
- Algo pasa a `ui`, `storage` o `money` solo cuando lo usan dos funcionalidades.

### Pantallas

- Cada pantalla es una entidad de gpui dueña de su estado. Lo que no guarda estado es un elemento `RenderOnce`.
- `render` solo muestra datos. No calcula dinero, no lee la base de datos y no guarda nada.
- La base de datos es un servicio compartido. Se usa en segundo plano y una respuesta que llega tarde se descarta.
- Después de guardar, la funcionalidad avisa y las pantallas abiertas vuelven a leer lo suyo.
- Guardar no depende de la ventana: la tarea es del estado de la app. Si cierras la ventana a mitad, el guardado termina entero y después se cierra la app. Salir de la app desde el Dock no espera: ese guardado se pierde entero, nunca a medias.
- Un botón, un menú y un atajo ejecutan la misma acción.
- Los colores y medidas salen del tema. No se escriben a mano en una pantalla.
- El tamaño y el sitio de la ventana se guardan en `~/Library/Application Support/ADuo/window`, un archivo de texto sin datos personales. No van en la base de datos porque hacen falta antes de abrirla.
- Se usan los componentes de gpui-kit. Solo se crea uno propio si el de la librería no sirve, como la isla o la gráfica de flujo.

## Librerías

| Para qué | Librería |
|---|---|
| Ventana, componentes y gráficas | `gpui-kit` 1.1, que fija su versión de `gpui` |
| Base de datos | `rusqlite` 0.43 con SQLCipher |
| Fechas | `jiff` |
| Identificadores | `uuid`, versión 7 |
| Errores | `thiserror` en las reglas y los datos, y `anyhow` en `app` |
| Registro | `tracing` |
| Llavero | `keyring` |
| Touch ID | `robius-authentication`, de `project-robius/robius` |
| «Reducir transparencia» | `objc2-app-kit`, solo en `ui` |

Las fechas se guardan como texto ISO. La versión de `gpui-kit` es exacta y se actualiza en un pull request propio, porque `gpui` aún puede romper compatibilidad entre versiones.

## Ligereza

Los límites están en [calidad.md](calidad.md#límites-de-peso-y-velocidad). Para cumplirlos:

- La base de datos suma y filtra. Cada pantalla pide solo lo que va a enseñar, y las listas largas usan la lista virtual de gpui-kit.
- Tras un cambio se vuelve a dibujar solo lo afectado.
- Con la app quieta no hay temporizadores ni animaciones.
- Las funciones de gpui-kit que no se usan, como el editor de código o la voz, no se activan.
- La versión final se compila con optimización entre módulos y sin símbolos de depuración.

## Datos

Tablas: `account`, `pot`, `movement`, `category`, `tag`, `movement_tag`, `recurring_charge`, `salary_split`, `person`, `budget`, `category_rule` y `setting`.

Todas las tablas de datos cumplen estas reglas para poder sincronizar en el sprint 2:

- Identificador UUID versión 7, en texto. Nunca un número autoincremental.
- `created_at` y `updated_at` en UTC, siempre con la forma `2026-12-01T08:00:00.000Z`. Así el orden del texto es el de las fechas.
- `deleted_at` en vez de borrar la fila.
- Un traspaso es una sola fila que nombra las dos bolsas. Así nunca puede quedar a medias.
- Los saldos no se guardan.
- Toda escritura pasa por la única función de escritura de `storage`, que abre la transacción y permite deshacer. Cada funcionalidad le da sus consultas. [Así funciona](#leer-escribir-y-deshacer).
- Las migraciones están todas en `storage`, porque su orden es único.

La base rechaza una fila imposible, como un traspaso sin destino o un cargo registrado dos veces. Las reglas que dependen de varias filas, como no repetir el nombre de una bolsa, son de cada funcionalidad.

### Leer, escribir y deshacer

`storage::open` entrega una `Database`, que no enseña su conexión. Solo ofrece tres cosas:

| Función | Qué hace |
|---|---|
| `read` | Da una conexión para consultar. SQLite rechaza cambiar filas o tablas |
| `write` | Abre una transacción y ejecuta un cambio. Si algo falla, no queda nada guardado |
| `undo` | Deshace el último cambio entero. Responde si había algo que deshacer |

- **Las escrituras de cada `store.rs` reciben el cambio abierto.** Así, varias pueden ir en un solo `write`, aunque sean de funcionalidades distintas, y se guardan y se deshacen juntas.
- **Deshacer no necesita código en cada funcionalidad.** La base apunta, por cada fila que cambia, cómo devolverla a su estado anterior. Vale para todas las tablas de datos, también las que lleguen después.
- **Las notas para deshacer están solo en memoria.** Al cerrar la app se pierden: el último cambio de ayer no se puede deshacer hoy.
- **Un cambio que falla, o que no cambia ninguna fila, no toca las notas:** el anterior se puede seguir deshaciendo.
- **Deshacer también es un cambio.** Las filas recuperan sus datos con un `updated_at` nuevo, y las que se habían añadido reciben un `deleted_at`. Así la sincronización del sprint 2 lo verá.
- **Las filas no se borran.** La base rechaza `DELETE` e `INSERT OR REPLACE`.
- **Un `store.rs` solo lee y escribe filas.** No usa `COMMIT`, `ROLLBACK`, `PRAGMA` ni cambia tablas: eso se salta la transacción y el deshacer, y nada lo impide.

`crates/ledger/src/sample.rs` crea datos inventados. Solo se compila en las pruebas o con la opción `sample` del crate, que la app instalada nunca activa.

### Migraciones

- Cada una es un archivo de `crates/storage/migrations/`. La versión de una base es cuántas tiene aplicadas.
- Se aplican al abrir. Las que faltan van juntas en una transacción: o entran todas o no cambia nada.
- Antes se guarda una copia comprobada al lado de la base, por ejemplo `aduo.db.v1`, con la misma clave. Si la copia falla, no se migra.
- `crates/storage/fixtures/` guarda una base inventada de cada versión. Al añadir una migración se añade la suya con `cargo nextest run -p storage --run-ignored only save_a_fixture`. Si la migración cambia una tabla, se añaden antes datos para ella en un `vN.sql` nuevo. Si alguien cambia las tablas de una migración ya publicada, las pruebas fallan.
- Para cambiar una regla de una tabla se crea otra tabla, se copian las filas y se sustituye. Antes de confirmar se comprueba que ninguna fila apunta a algo que ya no existe.

No se construye todavía el registro de cambios, el servidor ni la fusión de datos. Una migración futura puede crear el registro a partir de las filas existentes.

## Cifrado

1. La base de datos se cifra entera con SQLCipher.
2. La primera vez, la app crea una clave aleatoria de 256 bits y la guarda en el llavero de macOS.
3. La app muestra una vez un **código de recuperación** que contiene esa clave. No deja continuar hasta que confirmas que lo has guardado fuera del Mac.
4. Las copias se cifran con la misma clave.
5. Con el código de recuperación puedes abrir los datos o una copia en otro Mac.

**Sin el llavero y sin el código, los datos y las copias se pierden.** No hay otra vía.

El código son 14 grupos de 4 letras y números, sin I, L, O ni U para no confundirlas. Da igual escribirlo en minúsculas, sin guiones o con O en vez de 0. Lleva una comprobación que detecta cualquier carácter mal tecleado y cualquier par cambiado de orden antes de tocar el archivo.

`storage::open` responde una de estas cosas, y la app decide qué pantalla enseñar:

| Qué encuentra | Qué hace |
|---|---|
| Ni datos ni clave | Crea la clave, la guarda en el llavero y después crea la base |
| Clave sin datos | Crea la base con esa clave. Pasa si el primer arranque se cortó a la mitad |
| Datos y clave | Comprueba la firma de todas las páginas y abre |
| Datos sin clave | Pide el código. No crea ni toca nada |
| El llavero no responde | Error propio. No crea ni toca nada |
| La clave no abre el archivo | Error propio. Se puede probar con un código |
| Solo falla parte del archivo, o está cortado o vacío | Error de archivo dañado |
| Los datos son de una versión más nueva de la app | Error propio. No toca nada |

La clave del llavero solo se cambia por la de un código cuando ese código ya ha abierto los datos. Cuando no se puede leer ninguna página, el error es el de clave incorrecta, porque desde fuera no se distinguen. Pasa con un archivo que no es de ADuo, si se dañan los 16 primeros bytes, o si se daña la única página de una base que aún no tiene tablas.

Si la app se cierra justo después de crear la base, el siguiente arranque la abre sin más. Por eso la app tiene que apuntar si el código ya se confirmó, y volver a enseñarlo mientras no conste ([#44](https://github.com/Magenstor/ADuo/issues/44)).

Touch ID tapa la app. El cifrado protege el archivo. Son dos protecciones distintas: un programa malicioso que controle tu sesión podría aún leer la memoria de la app o pedir la clave al llavero.

## Copias

`storage::Backups` hace las copias y las restaura. Recibe la ruta de la base, la clave, la carpeta y la hora local. Hoy ninguna pantalla lo llama todavía.

### Hacer una copia

- **Cada semana:** la app llama a `back_up_if_due` al abrirse, en segundo plano. Solo hace una copia si la última buena tiene 7 días o más. Tras un mes cerrada, hace una.
- **Antes de migrar:** la copia queda junto a la base, como `aduo.db.v1`. [Así funciona](#migraciones).
- **Se comprueba antes de darle su nombre:** la firma de cada página y `integrity_check`. Hasta entonces se llama `aduo-copy.new` y no cuenta.
- **Se prepara junto a la base y después se lleva a la carpeta.** Así, un disco lento o que no responde no impide guardar un gasto.
- **La última copia se comprueba cada vez que se abre la app.** Si está dañada, la app recibe el aviso y hace otra ese mismo día. El aviso llega aunque la nueva falle.
- **Se conservan las 8 últimas buenas.** Una copia se borra solo si se abre con la clave actual y hay 8 más nuevas que también se abren. Las dañadas, las de otra clave y las de fecha futura no se tocan.
- **Cada Mac necesita su propia carpeta.** Dos con la misma clave en la misma carpeta se quitarían el turno. Lo resuelve la pantalla que la pide ([#44](https://github.com/Magenstor/ADuo/issues/44)).
- **Si la carpeta no existe, no se crea:** puede ser un disco sin conectar.

### Restaurar

| Función | Cuándo |
|---|---|
| `restore` | La app tiene su base abierta |
| `restore_unopened` | No se pudo abrir la base, o no hay ninguna, como en un Mac nuevo |

1. La copia se prepara junto a la base: se comprueba y se le aplican las migraciones que falten. El archivo original no cambia. Si no sirve, se para aquí.
2. El estado actual se guarda junto a la base, como `aduo-before-restore-2026-12-01-100000.db`. Para volver atrás se restaura ese archivo. Estas copias no se borran solas.
3. Se borran las notas para deshacer y los datos se sustituyen en una sola transacción. Si se corta, SQLite vuelve al estado anterior al abrir.

Con `restore_unopened`, un archivo que no se abre o está roto por dentro se conserva como `aduo-unopened-….db` y la copia ocupa su lugar. Si era de otra clave, hará falta su código para volver a abrirlo.

Solo puede haber una ADuo abierta al restaurar. Si hay otra, lo que guarde en ese momento puede perderse. Impedirlo le toca a la app.

### Errores

| Error | Qué decir |
|---|---|
| `FolderMissing` | La carpeta no está. Conectar el disco o elegir otra |
| `DiskFull` | Falta espacio en el disco de los datos o, al copiar, en el de la carpeta |
| `BadCopy` | La copia no sirve, y por qué: dañada, de otra clave o de una versión más nueva |
| `Other(Damaged)` | Los datos actuales están dañados. Restaurar con `restore_unopened` |

En todos los casos los datos quedan como estaban y la app puede seguir. Si restaurar falla en el paso 3, el último cambio ya no se puede deshacer.

## Errores y registro

- Las reglas y los datos devuelven `Result`. Nadie usa `unwrap`, `expect` ni `panic!`.
- La pantalla traduce cada error a un mensaje en español que dice qué hacer.
- El registro nunca contiene importes, conceptos, nombres de personas ni claves.
- Cada evento es un texto fijo con datos seguros, como una duración o el tipo de error. Sale en una línea por la salida de errores, desde el nivel `INFO`.
- Solo pasan los eventos de los crates propios, que están en la lista de `crates/app/src/log.rs`. Los de las librerías se descartan, porque no controlamos qué contienen.

## Sprint 2

El iPhone reutiliza las funcionalidades y adapta sus pantallas. El soporte de iPhone de `gpui` es experimental, así que una prueba decide si se usa. La alternativa es hacer sus pantallas en SwiftUI. En ese caso habría que separar antes `model.rs` y `store.rs` de cada funcionalidad en un crate sin pantallas, y por eso no usan `gpui`. Hay dos caminos para sincronizar, iCloud o un servidor propio pequeño, y se decide al empezar ese sprint.
