# Decisiones

Qué se decidió, por qué y qué se descartó. Si una decisión cambia, añade una nueva y marca la anterior como sustituida.

## 1. Empezar de cero

**26 de diciembre de 2026.** ADuo deja de ser una web para compartir la lista de la compra y pasa a ser una app personal de dinero. No se migra ningún dato. El código anterior está en el historial, en el commit `bff1844`.

## 2. Primero Mac, después iPhone

El sprint 1 es la app de escritorio con todas las funciones. El sprint 2 la lleva a iPhone con los datos sincronizados. Android y web quedan fuera de momento.

## 3. Tauri 2 con Leptos

La interfaz y la lógica se escriben en Rust, y la interfaz se dibuja con HTML y CSS.

| Opción | Por qué no |
|---|---|
| Slint | Alternativa si Tauri falla. Usa un lenguaje propio para las pantallas |
| Dioxus | Su equipo [anunció menos dedicación](https://dioxuslabs.com/blog/joining-cognition) y tiene abierto [un fallo de arranque en iPhone](https://github.com/DioxusLabs/dioxus/issues/5853) |
| gpui-kit | [Hecho para escritorio](https://gpui-kit.com), sin desenfoque dentro de la ventana |

**Riesgos:** la interfaz y la lógica se hablan por mensajes, [el teclado de iPhone tiene un fallo abierto](https://github.com/tauri-apps/tauri/issues/9907) y Leptos depende mucho de una persona. Un prototipo confirma o tumba esta decisión antes de construir.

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

Las de la web se han borrado. Las nuevas se crean cuando existe lo que comprueban: la que maneja la app, al tener la primera ventana, y la que comprueba la sincronización, en el sprint 2.
