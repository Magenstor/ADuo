# ADuo

ADuo es una aplicación de escritorio para llevar tu dinero: cuánto tienes, en qué bolsa está y en qué se va.
Es para una sola persona, guarda los datos en tu Mac y no necesita cuenta ni conexión.

**Estado:** base técnica en construcción. Todavía no hay una versión para usar.

![Pantalla de resumen con datos inventados](docs/diseno/resumen.png)

## Documentos

| Documento | Qué responde |
|---|---|
| [docs/producto.md](docs/producto.md) | Qué hace la app y con qué reglas calcula el dinero |
| [DESIGN.md](DESIGN.md) | Qué aspecto tiene y cómo se comporta cada pantalla |
| [docs/arquitectura.md](docs/arquitectura.md) | Cómo se organiza el código y cómo se guardan los datos |
| [docs/calidad.md](docs/calidad.md) | Cómo se comprueba que un cambio está bien |
| [docs/decisiones.md](docs/decisiones.md) | Qué se decidió, por qué y qué se descartó |
| [docs/plan.md](docs/plan.md) | En qué orden se construye y qué issue es cada tarea |
| [AGENTS.md](AGENTS.md) | Cómo trabajan aquí los agentes de IA |

## Preparar el Mac

Hacen falta las Command Line Tools de Apple, [Homebrew](https://brew.sh) y [rustup](https://rustup.rs). No hace falta Xcode.

```sh
xcode-select --install   # si aún no las tienes
brew install just cargo-nextest cargo-deny typos-cli
just setup               # activa la comprobación antes de cada push
just check               # la primera vez compila todo y tarda unos minutos
```

`rustup` instala solo la versión de Rust del proyecto. `just` sin nada más enseña todas las órdenes.

## Entregas

1. **Sprint 1:** aplicación de escritorio para macOS con todas las funciones.
2. **Sprint 2:** la misma aplicación en iPhone, con los datos sincronizados.

## Datos personales

Este repositorio es público. No subas extractos bancarios, bases de datos, capturas con datos reales ni claves.
