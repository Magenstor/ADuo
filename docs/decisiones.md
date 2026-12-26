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

Un prototipo confirma o tumba esta decisión antes de construir.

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

**26 de diciembre de 2026.** El propietario pide una aplicación «lo mas optimizada y liviana posible». Hay límites de peso, memoria y velocidad en [calidad.md](calidad.md#límites-de-peso-y-velocidad). No se añade una librería para algo que `gpui-kit` ya trae, y sus funciones opcionales quedan apagadas si no se usan.
