# Arquitectura

Cómo se organiza el código y cómo se guardan los datos. Es el plan: aún no hay código.
Los motivos de cada elección están en [decisiones.md](decisiones.md).

## Piezas

```text
Cargo.toml  rust-toolchain.toml  clippy.toml  deny.toml  justfile
crates/
  core/       reglas del dinero, casos de uso y trait Store
  storage/    SQLite cifrado, migraciones y copias. Implementa Store
  app/        ventana y pantallas con gpui-kit, llavero y Touch ID
```

```mermaid
flowchart LR
  app --> core
  app --> storage
  storage --> core
```

Todo es Rust y corre en un solo proceso. No hay navegador, servidor ni mensajes entre dos lenguajes.

- `core` no lee archivos, red, reloj ni base de datos. La fecha de hoy y los datos le llegan como parámetros. No conoce `gpui`.
- `app` no calcula dinero. Llama a `core` y muestra el resultado.
- El trabajo con la base de datos y los archivos se hace en segundo plano. La ventana nunca se queda esperando.
- Las pantallas usan los componentes de gpui-kit. Solo se crea uno propio si el de la librería no sirve, como la isla.
- Hay un solo trait, `Store`. No se añade otro hasta que exista una segunda implementación.

## Librerías

| Para qué | Librería |
|---|---|
| Ventana, componentes y gráficas | `gpui-kit` 1.1, que fija su versión de `gpui` |
| Base de datos | `rusqlite` 0.43 con SQLCipher |
| Migraciones | `rusqlite_migration` 2.9 |
| Fechas | `jiff` |
| Identificadores | `uuid`, versión 7 |
| Errores | `thiserror` en `core` y `storage`, y `anyhow` en `app` |
| Registro | `tracing` |
| Llavero | `keyring` |
| Touch ID | `robius-authentication`, de `project-robius/robius` |

`rusqlite` se queda en 0.43 porque `rusqlite_migration` 2.9 la exige. Las fechas se guardan como texto ISO. La versión de `gpui-kit` es exacta y se actualiza en un pull request propio, porque `gpui` aún puede romper compatibilidad entre versiones.

## Ligereza

Los límites están en [calidad.md](calidad.md#límites-de-peso-y-velocidad). Para cumplirlos:

- La base de datos suma y filtra. Cada pantalla pide solo lo que va a enseñar, y las listas largas usan la lista virtual de gpui-kit.
- Tras un cambio se vuelve a dibujar solo lo afectado.
- Con la app quieta no hay temporizadores ni animaciones.
- Las funciones de gpui-kit que no se usan, como el editor de código o la voz, no se activan.
- La versión final se compila con optimización entre módulos y sin símbolos de depuración.

## Datos

Tablas previstas: `account`, `pot`, `movement`, `category`, `tag`, `movement_tag`, `recurring_charge`, `salary_split`, `person`, `budget`, `category_rule` y `setting`.

Todas las tablas de datos cumplen estas reglas para poder sincronizar en el sprint 2:

- Identificador UUID versión 7, en texto. Nunca un número autoincremental.
- `created_at` y `updated_at` en UTC.
- `deleted_at` en vez de borrar la fila.
- Un traspaso es una sola fila que nombra las dos bolsas. Así nunca puede quedar a medias.
- Los saldos no se guardan.
- Toda escritura pasa por un único módulo de `storage`.

No se construye todavía el registro de cambios, el servidor ni la fusión de datos. Una migración futura puede crear el registro a partir de las filas existentes.

## Cifrado

1. La base de datos se cifra entera con SQLCipher.
2. La primera vez, la app crea una clave aleatoria de 256 bits y la guarda en el llavero de macOS.
3. La app muestra una vez un **código de recuperación** que contiene esa clave. No deja continuar hasta que confirmas que lo has guardado fuera del Mac.
4. Las copias se cifran con la misma clave.
5. Con el código de recuperación puedes abrir los datos o una copia en otro Mac.

**Sin el llavero y sin el código, los datos y las copias se pierden.** No hay otra vía.

Touch ID tapa la app. El cifrado protege el archivo. Son dos protecciones distintas: un programa malicioso que controle tu sesión podría aún leer la memoria de la app o pedir la clave al llavero.

## Copias

- Una vez por semana, al abrir la app, y siempre antes de una migración.
- Se hacen con la API de copia de SQLite y se comprueban con `integrity_check` antes de darlas por buenas.
- Restaurar guarda primero una copia del estado actual.

## Errores y registro

- `core` y `storage` devuelven `Result`. No usan `unwrap`, `expect` ni `panic!`.
- `app` traduce cada error a un mensaje en español que dice qué hacer.
- El registro nunca contiene importes, conceptos, nombres de personas ni claves.

## Sprint 2

El iPhone reutiliza `core`, `storage` y los componentes de `app`. Las pantallas se adaptan. El soporte de iPhone de `gpui` es experimental, así que una prueba decide si se usa. La alternativa es hacer las pantallas del iPhone en SwiftUI sobre los mismos `core` y `storage`. Hay dos caminos para sincronizar, iCloud o un servidor propio pequeño, y se decide al empezar ese sprint.
