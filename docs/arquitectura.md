# Arquitectura

Cómo se organiza el código y cómo se guardan los datos. Es el plan: aún no hay código.
Los motivos de cada elección están en [decisiones.md](decisiones.md).

## Piezas

```text
Cargo.toml  rust-toolchain.toml  clippy.toml  deny.toml  justfile
crates/
  core/       reglas del dinero, casos de uso y trait Store
  storage/    SQLite cifrado, migraciones y copias. Implementa Store
  desktop/    app de Tauri: ventana, comandos, llavero y Touch ID
ui/           interfaz en React y TypeScript
```

```mermaid
flowchart LR
  ui -- comandos de Tauri --> desktop
  desktop --> core
  desktop --> storage
  storage --> core
```

- `core` no lee archivos, red, reloj ni base de datos. La fecha de hoy y los datos le llegan como parámetros.
- `ui` no calcula dinero. Pide los importes ya calculados y los muestra.
- Los tipos de los comandos se escriben una vez, en `desktop`, y `ts-rs` genera los de TypeScript. Los archivos generados se versionan y `just check` falla si no están al día.
- `ui` solo usa tres librerías al ejecutarse: `react`, `react-dom` y `@tauri-apps/api`. Los estilos son CSS normal y las gráficas son SVG propio.
- Hay un solo trait, `Store`. No se añade otro hasta que exista una segunda implementación.

## Librerías

| Para qué | Librería |
|---|---|
| App y empaquetado | `tauri` 2 |
| Interfaz | `react` 19, TypeScript y Vite |
| Tipos para la interfaz | `ts-rs` |
| Base de datos | `rusqlite` 0.43 con SQLCipher |
| Migraciones | `rusqlite_migration` 2.9 |
| Fechas | `jiff` |
| Identificadores | `uuid`, versión 7 |
| Errores | `thiserror` en las librerías y `anyhow` en `desktop` |
| Registro | `tracing` |
| Llavero | `keyring` |
| Touch ID | `robius-authentication`, de `project-robius/robius` |

`rusqlite` se queda en 0.43 porque `rusqlite_migration` 2.9 la exige. Las fechas se guardan como texto ISO.

## Ligereza

Los límites están en [calidad.md](calidad.md#límites-de-peso-y-velocidad). Para cumplirlos:

- La base de datos suma y filtra. La interfaz recibe solo lo que va a enseñar, y las listas largas llegan por páginas.
- Tras un cambio se vuelve a pedir solo lo afectado.
- Con la app quieta no hay temporizadores ni animaciones.
- El desenfoque se limita a las piezas de cristal que flotan.
- La versión final se compila con optimización entre módulos y sin símbolos de depuración.
- Se usa el motor web de macOS. No se incluye un navegador dentro de la app.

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
- `desktop` traduce cada error a un mensaje en español que dice qué hacer.
- El registro nunca contiene importes, conceptos, nombres de personas ni claves.

## Sprint 2

El iPhone reutiliza `core`, `storage` y los componentes de `ui`. Las pantallas se adaptan. Hay dos caminos para sincronizar, iCloud o un servidor propio pequeño, y se decide al empezar ese sprint.
