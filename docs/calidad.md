# Calidad

Cómo se comprueba un cambio. `just e2e` y `just app` todavía no existen: el primero llega con la primera pantalla de datos reales ([#45](https://github.com/Magenstor/ADuo/issues/45)) y el segundo con [#69](https://github.com/Magenstor/ADuo/issues/69).

## Órdenes

| Orden | Qué ejecuta | De qué protege |
|---|---|---|
| `just fmt` | `cargo fmt --all` | Cambios de formato mezclados |
| `just quick` | clippy y pruebas de un crate, `money` si no se dice otro | Errores de dinero mientras editas |
| `just check` | formato, `typos`, clippy, pruebas y doctests de todo, que `model.rs` y `store.rs` no usen `gpui`, y que los colores y tamaños de letra solo estén en los tokens | Subir código roto |
| `just deny` | `cargo deny check` | Librerías vulnerables, abandonadas o sin licencia válida |
| `just prove-money` | [Kani](https://model-checking.github.io/kani/), solo sobre `crates/money` | Perder un céntimo con un importe que nadie probó |
| `just e2e` | la app real, manejada con el `driver` de gpui-kit | Pantallas que compilan y no funcionan |
| `just app` | crea e instala `ADuo.app` | Fallos que solo salen al empaquetar |

`just prove-money` no forma parte de `just check` ni de la integración continua. Se ejecuta a mano cuando cambian las operaciones de `crates/money` o la versión de Rust. La skill [`verify-money`](../.agents/skills/verify-money/SKILL.md) dice qué demuestra, con qué límites y cómo se instala.

Un gancho `pre-push` ejecuta `just check`. Se activa una vez con `just setup`. `typos` solo entiende inglés, así que no revisa los documentos en español.

## Herramientas

`rustfmt`, `clippy`, `typos`, `cargo-deny`, `cargo-nextest`, `proptest`, `insta` y `just`. Las pantallas se prueban con las utilidades de `gpui-kit` y su `driver`, que solo se activa al desarrollar.

Más adelante, si hacen falta: `cargo-mutants` cuando existan las reglas del dinero y `cargo-llvm-cov` a demanda.

## Reglas de código

En todo el proyecto se prohíben `unsafe`, `unwrap`, `expect`, `panic!`, `todo!`, `dbg!` y las conversiones de números que pierden datos.

En `money` y en cada `model.rs` se prohíben además:

- la suma, resta y multiplicación sin comprobar desbordamiento;
- los decimales flotantes;
- la división entera y el resto sin una función que diga qué pasa con el céntimo que sobra;
- el acceso por índice.

Cada `model.rs` empieza con la misma lista `#![deny(...)]` que `crates/money/src/lib.rs`. `just check` falla si falta.

En una pantalla se prohíbe calcular dinero, abrir la base de datos desde el dibujo e ignorar un error.

Las versiones de Rust y `gpui-kit` son exactas, y `Cargo.lock` se versiona. Una versión nueva de una librería espera 7 días antes de aceptarse: lo aplica Cargo con `.cargo/config.toml`.

## Límites de peso y velocidad

El prototipo los cumple todos con margen. Sus medidas están en [decisiones.md](decisiones.md#3-gpui-kit-todo-en-rust).

| Qué | Límite |
|---|---|
| App instalada | 40 MB |
| Desde que se abre hasta ver el resumen | 1 segundo |
| Memoria en reposo | 150 MB |
| Procesador en reposo | Cerca del 0 % |
| Guardar un gasto y ver el nuevo saldo | 100 ms |
| Cada consulta de una pantalla | 100 ms |

Se miden con la versión final, en el Mac del propietario y con 50.000 movimientos inventados. Las consultas de `ledger` se miden con `cargo nextest run --release -p ledger --run-ignored only --no-capture`, que falla si una pasa del límite. Una consulta nueva se añade a esa prueba. Si un cambio supera un límite, se arregla o se explica en el pull request.

## Qué se prueba

- **Reglas del dinero:** pruebas de propiedades. Repartir nunca pierde un céntimo y un traspaso suma cero. Las operaciones de `money` se demuestran además con `just prove-money`.
- **Migraciones:** todas en memoria, y además sobre una base antigua guardada por cada versión.
- **Pantallas:** al menos un recorrido automático completo por función, en la app real y dentro de `just e2e`. Llega en el mismo pull request que la pantalla. Los que cruzan varias funciones llegan con [#67](https://github.com/Magenstor/ADuo/issues/67).
- **Fallos:** primero una prueba que falla y después el arreglo.

Una prueba comprueba lo que ve quien usa el código, no cómo está hecho por dentro.

## Cuándo está terminada una issue

1. Cumple todos sus criterios de aceptación.
2. `just check` pasa y, si cambia una pantalla, `just e2e` también, desde que exista.
3. La función se ha usado en la app real y hay una captura o una salida que lo demuestra, con datos inventados. La skill [`verify-aduo`](../.agents/skills/verify-aduo/SKILL.md) dice cómo se hace sin tocar los datos reales.
4. Los documentos afectados están actualizados.
5. Las comprobaciones del pull request están en verde.
6. El propietario lo ha integrado, si es de los que [esperan su revisión](#integración-automática).

## Integración continua

| Cuándo | Dónde | Qué |
|---|---|---|
| Cada pull request y cada cambio en `main` | Linux | formato, `typos` y `cargo-deny` |
| Cada pull request y cada cambio en `main` | macOS | clippy, pruebas y compilación de todo |
| Cada semana | Linux | `cargo-deny`, porque los avisos aparecen sin cambios de código |

`main` exige los dos trabajos: `Format, spelling and libraries` y `Lint, test and build`. Sus nombres están en la regla «Require CI on main» de GitHub. Si cambian en `.github/workflows/ci.yml`, hay que cambiarlos también allí.

Dependabot propone versiones nuevas una vez al mes, agrupadas. `gpui-kit` va siempre en su propio pull request.

## Integración automática

Un pull request terminado se integra solo cuando pasa los dos trabajos. Estos esperan a que el propietario los mire y los integre:

- pantallas y cambios de diseño;
- reglas y cálculos de dinero;
- cifrado, claves, copias de seguridad y migraciones;
- librerías nuevas o actualizadas;
- integración continua, reglas del repositorio y `AGENTS.md`.
