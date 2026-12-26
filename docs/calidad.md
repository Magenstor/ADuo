# Calidad

Cómo se comprueba un cambio. Las órdenes son el objetivo de las issues de la base técnica: todavía no existen.

## Órdenes

| Orden | Qué ejecuta | De qué protege |
|---|---|---|
| `just fmt` | `cargo fmt --all` | Cambios de formato mezclados |
| `just quick` | clippy y pruebas de `core` | Errores de dinero mientras editas |
| `just check` | formato, `typos`, clippy, pruebas y doctests de todo | Subir código roto |
| `just deny` | `cargo deny check` | Librerías vulnerables, abandonadas o sin licencia válida |
| `just e2e` | la app real, manejada por WebDriver | Pantallas que compilan y no funcionan |
| `just app` | crea e instala `ADuo.app` | Fallos que solo salen al empaquetar |

Un gancho `pre-push` ejecuta `just check`.

## Herramientas

`rustfmt`, `clippy`, `typos`, `cargo-deny`, `cargo-nextest`, `proptest`, `insta` y `just`.

Más adelante, si hacen falta: `cargo-mutants` cuando existan las reglas del dinero, `cargo-llvm-cov` a demanda y `cargo-fuzz` para el lector del extracto.

## Reglas de código

En todo el proyecto se prohíben `unsafe`, `unwrap`, `expect`, `panic!`, `todo!`, `dbg!` y las conversiones de números que pierden datos.

En `core` se prohíben además:

- la suma, resta y multiplicación sin comprobar desbordamiento;
- los decimales flotantes;
- la división entera y el resto sin una función que diga qué pasa con el céntimo que sobra;
- el acceso por índice.

La versión de Rust es exacta en `rust-toolchain.toml` y `Cargo.lock` se versiona. Una versión nueva de una librería espera 7 días antes de aceptarse.

## Qué se prueba

- **Reglas del dinero:** pruebas de propiedades. Repartir nunca pierde un céntimo, un traspaso suma cero, importar dos veces no añade nada.
- **Migraciones:** todas en memoria, y además sobre una base antigua guardada por cada versión.
- **Lector del extracto:** nunca se cae con bytes arbitrarios.
- **Pantallas:** al menos un recorrido completo por función, en la app real.
- **Fallos:** primero una prueba que falla y después el arreglo.

Una prueba comprueba lo que ve quien usa el código, no cómo está hecho por dentro.

## Cuándo está terminada una issue

1. Cumple todos sus criterios de aceptación.
2. `just check` pasa.
3. La función se ha usado en la app real y hay una captura o una salida que lo demuestra, con datos inventados.
4. Los documentos afectados están actualizados.
5. Una persona ha aprobado el pull request.

## Integración continua

| Cuándo | Dónde | Qué |
|---|---|---|
| Cada pull request | Linux | formato, `typos`, clippy, pruebas de `core` y `storage`, `cargo-deny` |
| Al integrar en `main` | macOS | clippy, pruebas y compilación de todo |
| Cada semana | Linux | `cargo-deny`, porque los avisos aparecen sin cambios de código |
