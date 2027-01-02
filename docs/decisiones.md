# Decisiones

Qué se decidió, por qué y qué se descartó. Si una decisión cambia, añade una nueva y marca la anterior como sustituida.

## 1. Empezar de cero

**26 de diciembre de 2026.** ADuo deja de ser una web para compartir la lista de la compra y pasa a ser una app personal de dinero. No se migra ningún dato. El código anterior está en el historial, en el commit `bff1844`.

## 2. Primero Mac, después iPhone

El sprint 1 es la app de escritorio con todas las funciones. El sprint 2 la lleva a iPhone con los datos sincronizados. Android y web quedan fuera de momento.

## 3. gpui-kit, todo en Rust

**26 de diciembre de 2026.** La app entera se escribe en Rust. [gpui-kit](https://gpui-kit.com) dibuja las pantallas directamente con la tarjeta gráfica, sin navegador. Lo elige el propietario, que quiere la app más ligera y optimizada posible.

**A favor**

- Un solo lenguaje y un solo proceso.
- Trae los componentes que hacen falta, incluida una gráfica de flujo con interacción, listas virtuales y diálogos.
- Trae un sistema para manejar la app en las pruebas y skills oficiales para agentes.
- En [una comparativa de apps mínimas en macOS](https://github.com/HeyVasily/rust-desktop-comparison), de un solo autor, `gpui` ocupa 28 MB de memoria y Tauri 45 MB.

**En contra**

- **No hay cristal con desenfoque dentro de la ventana.** gpui-kit [lo deja en manos de `gpui`](https://github.com/longbridge/gpui-kit/issues/3598), donde hay [una](https://github.com/zed-industries/gpui/pull/999) y [otra](https://github.com/zed-industries/gpui/pull/1020) propuesta abiertas. Mientras no se integren, el cristal es un color translúcido sin desenfoque. No se mantiene una copia propia de `gpui`.
- **El iPhone es experimental.** Lo dice [el propio `gpui`](https://github.com/zed-industries/gpui). Se prueba pronto, con SwiftUI como alternativa para esas pantallas.
- **`gpui` cambia a menudo.** Aún no ha llegado a su versión 1.0.

| Opción | Por qué no |
|---|---|
| Tauri con React | La más usada y permite el cristal. Más memoria, dos lenguajes y Node. Es la alternativa si el prototipo falla |
| Tauri con Leptos | Todo en Rust, pero sigue necesitando el motor web y lo usan muy pocos proyectos |
| Slint | La más ligera de las comparadas. Usa un lenguaje propio para las pantallas |
| egui | Habría que hacer a mano casi todo el diseño |
| SwiftUI | Muy integrado en macOS, pero las pantallas serían en Swift |

**Resultado del prototipo ([#29](https://github.com/Magenstor/ADuo/issues/29)), 26 de diciembre de 2026.** Medido en un Apple M1 con 16 GB, versión final y 50.000 movimientos inventados. **El propietario confirma gpui-kit**, con los cambios de abajo.

| Qué | Límite | Medido |
|---|---|---|
| App instalada | 40 MB | 12,3 MB |
| Desde que se abre hasta ver el resumen | 1 s | 0,23 a 0,29 s |
| Memoria en reposo | 150 MB | 36 a 66 MB |
| Procesador en reposo | Cerca del 0 % | 0,1 % durante 30 s. Una medida anterior de 5 s dio 4 %, no se repitió y no se sabe la causa |
| Guardar un gasto y ver el nuevo saldo | 100 ms | 25 a 44 ms |
| Desplazar una lista de 500 filas | Sin saltos | Un fotograma cada 16,7 ms. El peor de 1.800, 23 ms |

Compilar desde cero tarda 1 min 18 s en desarrollo y 3 min 37 s en la versión final. Tras un cambio pequeño, 3 s en desarrollo. Bastan las Command Line Tools.

Funcionan: la gráfica de flujo con ratón y teclado, el diálogo, la base de datos cifrada, la copia, la restauración y el llavero. El propietario elige el cristal denso, con un 86 % de opacidad. El 29 de diciembre de 2026 da el prototipo por aceptado, con Touch ID probado. VoiceOver queda sin probar, para [#43](https://github.com/Magenstor/ADuo/issues/43).

Cambios respecto al plan:

- **La gráfica de flujo de la librería no sirve tal cual.** Solo reacciona al pasar el ratón y VoiceOver la ve como una sola imagen. Se usa su cálculo de posiciones, la app pinta las cintas y pone un botón real en cada rama. Son unas 200 líneas.
- **Hace falta un certificado de firma estable.** Sin él, macOS vuelve a pedir permiso para leer la clave cada vez que cambia el ejecutable. Se usa uno propio y gratuito, que el propietario crea en Acceso a Llaveros al llegar a [#36](https://github.com/Magenstor/ADuo/issues/36).
- **Los elementos propios necesitan `.test_support()`** para que las pruebas los encuentren.
- **`use gpui_kit::*` tapa la macro `#[test]` de Rust.** En los módulos de pruebas hay que importar `std::prelude::v1::test`.

## 4. SQLite con `rusqlite`

Un archivo local, sin servidor ni API en el sprint 1.

Turso se descarta por ahora. Su sincronización está [en beta](https://docs.turso.tech/feature-status) y tiene fallos abiertos que [sobrescriben datos más nuevos](https://github.com/tursodatabase/turso/issues/14303). Es compatible con SQLite, así que se puede volver a valorar.

## 5. Datos cifrados desde el primer día

La base de datos y las copias se cifran con SQLCipher. La clave vive en el llavero y en un código de recuperación que guardas fuera del Mac.

**Coste aceptado:** perder el llavero y el código es perder los datos.

## 6. Importes en céntimos enteros

Un tipo propio sobre `i64` con operaciones comprobadas. Evita los errores de redondeo y no necesita una librería de moneda para un solo tipo de moneda.

## 7. `jiff` para las fechas

`chrono` consta como [sin mantenimiento](https://rustsec.org/advisories/RUSTSEC-2026-0543.html).

## 8. Sin gráficas circulares

Un anillo no dice cuánto queda ni si llegas a fin de mes. El flujo del mes y las barras rectas sustituyen a los anillos.

## 9. Sin cuenta de pago de Apple en el sprint 1

La app se compila y se usa en el mismo Mac. Para usar la app a diario en un iPhone hará falta el [programa de desarrolladores](https://developer.apple.com/programs/whats-included/), de 99 dólares al año.

## 10. Importar el extracto del banco queda para el futuro

**26 de diciembre de 2026.** Los movimientos se apuntan a mano y cada cuenta se cuadra con el saldo del banco. Las issues de importación se conservan en el hito «Futuro». Cuando se retomen, `calamine` 0.39 o posterior es la candidata para leer el archivo.

## 11. Las skills de verificación se rehacen con la app nueva

Las de la web se han borrado. Las nuevas se crean con pstack cuando existe lo que comprueban:

| Skill | Cuándo |
|---|---|
| La que maneja la app real, [#80](https://github.com/Magenstor/ADuo/issues/80) | Al tener la primera ventana |
| La que demuestra que el dinero no pierde céntimos, [#86](https://github.com/Magenstor/ADuo/issues/86) | Al tener el tipo Dinero |
| La que comprueba la sincronización, [#81](https://github.com/Magenstor/ADuo/issues/81) | Sprint 2 |

Las de mantenimiento de pstack, `maintain-verification-skill` y `maintain-formal-verification-skill`, se pasan al cerrar cada bloque desde que exista la skill que mantienen.

## 12. La app tiene que ser ligera

**26 de diciembre de 2026.** El propietario pide una aplicación «lo mas optimizada y liviana posible». Hay límites de peso, memoria y velocidad en [calidad.md](calidad.md#límites-de-peso-y-velocidad). No se añade una librería para algo que `gpui-kit` ya trae, y sus funciones opcionales quedan apagadas si no se usan.

## 13. Organizar por funcionalidad

**26 de diciembre de 2026.** Cada funcionalidad es un crate con sus reglas, sus consultas y sus pantallas. Lo elige el propietario, siguiendo la [guía de gpui-kit](https://gpui-kit.com/docs/coding-guides). Sustituye a la división por capas `core`, `storage` y `app`.

**A favor:** un cambio se hace en un solo sitio, Rust recompila y prueba solo ese crate, y una función se puede quitar entera.

**Coste aceptado:** el compilador ya no impide que las reglas del dinero usen `gpui`, así que lo vigila una comprobación por archivo. Si el iPhone acaba con pantallas en SwiftUI, habrá que separar antes las reglas y los datos.

| Opción | Por qué no |
|---|---|
| Capas `core`, `storage` y `app` | Cada función queda repartida en tres sitios |
| Un crate con la lógica y otro con las pantallas | Facilita SwiftUI, pero separa cada función en dos y se aparta de la guía |

## 14. Leer y comprobar los importes

**29 de diciembre de 2026.** Un importe escrito a mano se lee bien o se rechaza con un error. Nunca se adivina ni se redondea.

- **La coma** separa siempre los decimales.
- **Un punto** seguido de tres cifras separa los miles: `1.200` son mil doscientos euros. Seguido de otra cantidad de cifras separa los decimales: `12.5` son doce con cincuenta.
- **Varios puntos** separan siempre los miles.
- **Los miles** tienen que estar bien agrupados: `1200.500`, `0.500` y `1.20.300` se rechazan.
- **Tres decimales o más** son un error. `1,200` se rechaza, porque podría ser un importe con los signos de otro país.
- **Se pueden sumar** importes con `+`, como `8+4,50`. Un importe puede llevar un `-` delante, pero `10-2` se rechaza: no hay restas.

El crate `money` usa dos librerías:

- `thiserror` da a cada error su tipo y su mensaje. Es la opción aprobada en [arquitectura.md](arquitectura.md) y solo genera código al compilar.
- `proptest` genera cientos de importes en cada prueba y busca uno que falle. Una tabla de casos solo cubre lo que ya se nos ha ocurrido. Se usa solo en las pruebas y no llega a la app. De sus funciones opcionales solo se activa `std`.

## 15. `tracing`, sin `tracing-subscriber`

**29 de diciembre de 2026.** `tracing` entra con la primera ventana, [#32](https://github.com/Magenstor/ADuo/issues/32). Permite registrar desde cualquier crate sin saber adónde va el registro. `gpui-kit` ya la usaba, así que la app no compila ninguna librería más.

`tracing-subscriber` se descarta. Solo hace falta escribir una línea por evento y dejar fuera los de las librerías, y eso son unas 60 líneas en `crates/app/src/log.rs`. Si algún día hacen falta archivos que rotan o filtros que se cambian al abrir la app, se vuelve a valorar.

## 16. Código de recuperación y librerías del cifrado

**29 de diciembre de 2026.** Entran con [#36](https://github.com/Magenstor/ADuo/issues/36). El propietario elige letras y números en grupos, no palabras.

- **El código** lleva los 256 bits de la clave y 24 de comprobación. Con palabras haría falta una lista de 2.048 y teclear 24.
- **`rusqlite`** trae SQLCipher y lo compila con el cifrado de macOS, sin OpenSSL. **`keyring`** guarda la clave en el llavero. Las dos estaban previstas en [arquitectura.md](arquitectura.md).
- **La clave sale de `/dev/urandom`**, el generador seguro del sistema. No hace falta otra librería.
- **Al abrir se comprueba la firma de cada página.** Así se distingue una clave incorrecta de un archivo dañado, y una página dañada se ve al abrir y no semanas después. No detecta una copia hecha a mano mientras la app escribe: las copias se hacen con la API de SQLite. En un Mac M1, versión final y 50.000 filas inventadas (12,8 MB), abrir tarda 43 ms.
- **El certificado de firma no hace falta todavía.** Sirve para que macOS no vuelva a preguntar al actualizar la app instalada, así que se crea en [#69](https://github.com/Magenstor/ADuo/issues/69).

## 17. Cuentas, bolsas y movimientos

**29 de diciembre de 2026.** El crate `ledger` define los datos centrales. El saldo, el gasto y el ingreso se calculan siempre a partir de ellos.

- **El saldo inicial cuenta en cualquier fecha.** Lo elige el propietario. Una bolsa no tiene fecha de apertura: si se crea el 10 de marzo con 500 €, su saldo del 31 de enero también es de 500 €. Un movimiento con fecha anterior se acepta y cambia el saldo desde ese día.
- **Cada tipo de movimiento lleva solo sus datos.** Un movimiento es un gasto, un ingreso, un traspaso, un ajuste, un cobro o un pago. Los datos imposibles se rechazan al crearlos: un importe de cero o negativo, un ajuste de cero, un traspaso a la misma bolsa o una parte mayor que el importe.

| Opción | Por qué no |
|---|---|
| Una bolsa con fecha de apertura | Habría que decidir qué hacer con los movimientos anteriores a ella |
| Una sola fila con todos los campos y bolsas opcionales | Permite escribir un traspaso sin destino o un gasto con dos bolsas, y cada cálculo tendría que comprobarlo |

El crate `ledger` usa dos librerías ya aprobadas en [arquitectura.md](arquitectura.md):

- `jiff` da la fecha sin hora de cada movimiento.
- `uuid` da el identificador de cada dato. Crear uno nuevo necesita el reloj, así que llegará con el guardado en [#38](https://github.com/Magenstor/ADuo/issues/38).

De sus funciones opcionales solo se activa `std`. Las dos estaban ya en `Cargo.lock`.

## 18. Esquema y migraciones sin librería

**29 de diciembre de 2026.** Entran con [#37](https://github.com/Magenstor/ADuo/issues/37). `rusqlite_migration`, prevista en [arquitectura.md](arquitectura.md), se descarta: lo que haría falta de ella son unas 15 líneas, y obliga a quedarse en una versión concreta de `rusqlite`. La copia previa y el aviso de una base más nueva habría que escribirlos igual.

- **Las 12 tablas se crean ya**, también las de pantallas que aún no existen. Si una pantalla necesita otra columna, llega con su propia migración.
- **La base comprueba cada fila**, además de `model.rs`. Un error de programación no puede guardar un dato imposible.
- **Un límite de presupuesto vale desde un mes** hasta la siguiente fila de su categoría. Así, cambiarlo no altera los meses anteriores.
- **Un cargo fijo guarda su día aparte** de la próxima fecha. Así, uno del 31 vuelve al 31 después de febrero.
- **Los índices para ir más rápido** llegan con las consultas de [#38](https://github.com/Magenstor/ADuo/issues/38), cuando se puedan medir. Aquí solo hay índices que impiden duplicados. Los demás están en la decisión 19.

## 19. Escribir, deshacer e índices

**31 de diciembre de 2026.** Entran con [#38](https://github.com/Magenstor/ADuo/issues/38). Cómo funciona está en [arquitectura.md](arquitectura.md#leer-escribir-y-deshacer).

- **Deshacer usa disparadores temporales de SQLite.** Apuntan en memoria la instrucción que devuelve cada fila a su estado anterior.
- **Solo se deshace el último cambio desde que se abrió la app.** Guardarlo en el archivo pediría otra tabla para algo que se usa segundos después de equivocarse.
- **El diario de SQLite sigue siendo el normal, sin WAL.** WAL sirve para leer mientras se escribe con varias conexiones, y la app usa una. Además deja archivos que complican las copias.
- **La migración 2 añade tres índices.** Sin ellos ninguna consulta pasa del límite de 100 ms con 50.000 movimientos, pero la más lenta se queda en 78 y una pantalla hace varias. Con ellos, los saldos pasan de 53 ms a 17, y las listas y sumas de un mes, de unos 19 a menos de 1. A cambio, sumar todo el historial sube de unos 20 a 27, y el archivo de 17 MB a 30.
- **`uuid` activa su opción `v7`** para crear identificadores. Usa `getrandom`, que ya estaba en `Cargo.lock`.

| Otra forma de deshacer | Por qué no |
|---|---|
| Que cada funcionalidad escriba cómo se deshace lo suyo | Repite trabajo en cada `store.rs`, y un olvido estropea un saldo sin avisar |
| La extensión `session` de SQLite | Deshace un alta borrando la fila, y aquí las filas se marcan con `deleted_at` |
| Guardar una copia de la base antes de cada cambio | Copiar 30 MB por cada gasto |

## 20. Copias semanales y restauración

**31 de diciembre de 2026.** Entran con [#39](https://github.com/Magenstor/ADuo/issues/39). Cómo funciona está en [arquitectura.md](arquitectura.md#copias).

- **La fecha está en el nombre de la copia.** No hay un registro aparte que pueda decir otra cosa que la carpeta.
- **Restaurar vuelca la copia dentro de la base abierta** con la API de copia de SQLite. Es una transacción, y la conexión de la app sigue sirviendo.
- **Lo que había antes de restaurar se guarda junto a la base**, no en la carpeta de copias. Así se puede restaurar aunque esa carpeta esté llena o solo permita leer.
- **La carpeta elegida no debe guardarse dentro de la base.** Restaurar una copia antigua la cambiaría, y con la base dañada no se podría leer. La guardará la pantalla que la pide ([#44](https://github.com/Magenstor/ADuo/issues/44) y [#66](https://github.com/Magenstor/ADuo/issues/66)).
- **Con la app abierta solo se restauran copias de la misma clave.** Las de otra se rechazan sin tocar nada.
- **`storage` usa `jiff`** para las fechas. Ya estaba en `Cargo.lock`.

| Otra forma | Por qué no |
|---|---|
| Restaurar cambiando el archivo por otro | La conexión abierta seguiría escribiendo en el archivo viejo, y esos datos se perderían. Solo se usa si la base no se abre |
| Borrar las copias por fecha, sin abrirlas | Con las 8 últimas dañadas, borraría la única buena |

## 21. Ventana, barra lateral e isla

**31 de diciembre de 2026.** Entran con [#41](https://github.com/Magenstor/ADuo/issues/41).

- **`objc2-app-kit` pasa a ser dependencia directa de `ui`.** El propietario la aprueba. Lee «Reducir transparencia», que `gpui-kit` no mira. Ya se compilaba a través de `gpui-kit`, así que la app no suma ninguna librería.
- **Los ajustes de accesibilidad se vuelven a leer cuando la ventana pasa a primer plano.** `gpui-kit` solo lee «Reducir movimiento» al arrancar.
- **La barra lateral está hecha con botones.** El `Sidebar` de `gpui-kit` usa el mismo color para la fila señalada y la activa, y no tiene estado pulsado.
- **La isla enseña «Disponible de ejemplo» y no guarda nada.** El importe real llega con [#53](https://github.com/Magenstor/ADuo/issues/53) y leer el apunte, con [#48](https://github.com/Magenstor/ADuo/issues/48).

| Otra opción | Por qué no |
|---|---|
| Leer «Reducir transparencia» con la orden `defaults` | Depende de un ajuste interno que Apple no documenta |
| Cristal sólido para todos | Cambia el diseño aprobado |
| Guardar el sitio de la ventana en la base de datos | Hace falta antes de abrirla, y puede estar bloqueada |

## 22. Kani para demostrar que repartir no pierde céntimos

**31 de diciembre de 2026.** Entra con [#86](https://github.com/Magenstor/ADuo/issues/86). El propietario autoriza instalar Kani 0.69.0 en su Mac. Es una herramienta de desarrollo: la app no gana ninguna librería.

- **Una prueba mira algunos importes. Kani los examina todos a la vez**, dentro de un límite. Con un error que perdía céntimos solo en 43.219,87 €, las 19 pruebas de `money` siguieron en verde y Kani lo encontró.
- **La suma de las partes se demuestra hasta un millón de euros, en positivo y en negativo, y de 1 a 12 partes.** El límite es de tiempo: todo tarda unos 45 segundos en un Mac M1. Sumar, restar y cambiar de signo se demuestran para cualquier importe.
- **Se ejecuta a mano, con `just prove-money`.** Llevarlo a la integración continua es otra decisión.

La skill [`verify-money`](../.agents/skills/verify-money/SKILL.md) detalla qué queda cubierto y qué no.

| Opción | Por qué no |
|---|---|
| Solo las pruebas de propiedades | Prueban casos al azar, y un fallo en un importe concreto se les escapa |
| Añadir un programa como Bitwuzla o Z3 para intentar cubrir importes mayores | Es otra instalación, no se ha probado y un millón de euros sobra para esta app |
| Cambiar `split` para que se demuestre antes | Tocar el código que calcula el dinero solo para la herramienta |
