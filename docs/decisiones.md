# Decisiones

Qué se decidió, por qué y qué se descartó. Si una decisión cambia, añade una nueva y marca la anterior como sustituida.

## 1. Empezar de cero

**26 de diciembre de 2026.** ADuo deja de ser una web para compartir la lista de la compra y pasa a ser una app personal de dinero. No se migra ningún dato. El código anterior está en el historial, en el commit `bff1844`.

## 2. Primero Mac, después iPhone

El sprint 1 es la app de escritorio con todas las funciones. El sprint 2 la lleva a iPhone con los datos sincronizados. Android y web quedan fuera de momento.

## 3. Tauri 2 con React

**26 de diciembre de 2026.** Rust hace los cálculos, los datos y la seguridad. React y TypeScript dibujan las pantallas. Tauri los une usando el motor web de macOS, sin incluir un navegador.

| Opción | Por qué no |
|---|---|
| Leptos | Todo en Rust, pero con muy pocos proyectos sobre Tauri y muy dependiente de una persona |
| Svelte | Genera menos código. Tiene menos librerías y el propietario ya conoce React |
| Slint | Alternativa si Tauri falla. Usa un lenguaje propio para las pantallas |
| Dioxus | Su equipo [anunció menos dedicación](https://dioxuslabs.com/blog/joining-cognition) y tiene abierto [un fallo de arranque en iPhone](https://github.com/DioxusLabs/dioxus/issues/5853) |
| gpui-kit | Más ligero, pero [descartó añadir el efecto cristal](https://github.com/longbridge/gpui-kit/issues/3598) y [su soporte de iPhone es experimental](https://github.com/zed-industries/zed/pull/63068) |
| egui | Más ligero, pero habría que hacer a mano el cristal del diseño |
| SwiftUI | Muy integrado en macOS, pero las pantallas serían en Swift |

El 26 de diciembre, GitHub contaba 9.446 proyectos con las etiquetas `tauri` y `react`, 2.308 con `svelte` y 123 con `leptos`. Es una orientación: cada autor pone sus etiquetas.

Tauri no es la opción que menos memoria usa. En [una comparativa de apps mínimas en macOS](https://github.com/HeyVasily/rust-desktop-comparison), de un solo autor, Slint ocupa 16 MB, gpui 28 MB, egui 31 MB y Tauri 45 MB.

**Coste aceptado:** algo más de memoria, dos lenguajes y herramientas de Node para desarrollar. Los tipos se generan desde Rust con `ts-rs` para que los dos lados no se separen.

**Riesgos:** la interfaz y la lógica se hablan por mensajes y [el teclado de iPhone tiene un fallo abierto](https://github.com/tauri-apps/tauri/issues/9907). Un prototipo confirma o tumba esta decisión antes de construir.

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

## 12. La app tiene que ser ligera

**26 de diciembre de 2026.** El propietario pide una aplicación «lo mas optimizada y liviana posible». Hay límites de peso, memoria y velocidad en [calidad.md](calidad.md#límites-de-peso-y-velocidad), y la interfaz usa solo tres librerías al ejecutarse. No se añaden librerías de estilos, componentes, gráficas, navegación ni estado sin una medida que lo justifique.
