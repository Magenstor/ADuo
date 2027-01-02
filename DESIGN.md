# Diseño

Aspecto y comportamiento aprobados. Las láminas de `docs/diseno/` mandan sobre este texto si se contradicen.
Todos los datos de las láminas son inventados.

## Idea

Aspecto oscuro de macOS con cristal translúcido. El dinero del mes se ve como un flujo: de los ingresos a las bolsas y de las bolsas a los gastos.

## Pantallas

| Pantalla | Lámina | Qué debe responder |
|---|---|---|
| Resumen | [resumen](docs/diseno/resumen.png) | ¿Cuánto puedo gastar y adónde va mi dinero? |
| Movimientos | [movimientos](docs/diseno/movimientos.png) | ¿Qué apunté y cuándo? |
| Bolsas | [bolsas](docs/diseno/bolsas.png) | ¿Cuánto hay en cada sitio y cuadra con el banco? |
| Presupuesto | [presupuesto](docs/diseno/presupuesto.png) | ¿Llego a fin de mes en cada categoría? |
| Fijos | [fijos](docs/diseno/fijos.png) | ¿Qué cargos vienen? |
| Deudas | [deudas](docs/diseno/deudas.png) | ¿Quién me debe y a quién debo? |
| Evolución | [evolucion](docs/diseno/evolucion.png) | ¿Voy mejor que antes? |
| Ajustes | [ajustes](docs/diseno/ajustes.png) | ¿Cómo está configurado? |

La sección «Importar» sale en las láminas, pero es una función futura: la app no la muestra hasta que se construya. Su diseño se conserva en [importar](docs/diseno/importar.png).

Hay además dos estados: el [apunte rápido](docs/diseno/apunte-rapido.png) en la isla y el [diálogo de gasto](docs/diseno/dialogo-gasto.png).

## Reglas de las gráficas

- **Nada de anillos ni gráficas circulares.** Son información financiera y tienen que leerse sobre una escala recta.
- Toda gráfica con ejes muestra sus importes en euros.
- Al pasar el puntero aparece el dato exacto. Lo mismo ocurre con el foco del teclado.
- El color sigue a la bolsa en todas las pantallas. No cambia al filtrar ni al ordenar.
- Ningún dato depende solo del color: siempre hay un texto.

### Flujo del mes

- Tres columnas: «Entra», «Se reparte en» y «Se va en».
- El grosor de cada rama es proporcional a su importe.
- Al señalar una rama o un nombre, se enciende su recorrido y se atenúa el resto.
- Al pulsar un nombre se abren sus movimientos. La suma de esa lista es igual al importe de la rama.
- «Prestado a…» abre la deuda de esa persona.
- La rama «Sin gastar» es lo que queda en la bolsa de lo que entró este mes.

### Presupuesto

Cada categoría es una barra recta con lo gastado, dónde acabarás a este ritmo y el límite.
El ritmo es una regla de tres: gastado ÷ días pasados × días del mes.

## Tokens

| Token | Valor | Uso |
|---|---|---|
| `--bg` | `#000000` | Fondo de la ventana |
| `--pan` | `#1e1e1e` | Tarjetas |
| `--ink` | `#ffffff` | Texto principal |
| `--mut` | `#a3a3a3` | Texto secundario |
| `--rule` | `#3a3a3a` | Separadores |
| `--acc` | `#0059d1` | Botón principal y sección activa |
| `--foco` | `#0091ff` | Contorno de foco |
| `--p1` a `--p4` | `#22b14c`, `#0a84ff`, `#e0761a`, `#c93ae0` | Bolsas, en este orden |
| `--p5` | `#e3b012` | Avisos. No se usa para una bolsa |
| `--entrada` | `#c7c7cc` | Ingresos en las gráficas |
| `--rojo` | `#ff6b6d` | Errores y borrar |
| `--cristal` | `rgb(38 38 40 / .46)` | Cristal, con desenfoque de 20 px |
| `--luz` | `#003975` | La luz azul de detrás del cristal |

Estos valores salen de medir las láminas. El código los tiene en `crates/ui/src/tokens.rs`, el único sitio donde se escriben colores y tamaños de letra.

| Pieza | Normal | Señalado | Pulsado |
|---|---|---|---|
| Botón principal | `#0059d1` | `#0a66e0` | `#004cb3` |
| Campo y botón pequeño | blanco al 9 % | blanco al 12 % | blanco al 5 % |
| Botón con borde y fila | transparente | blanco al 9 % | blanco al 5 % |
| Campo dentro de un diálogo | `#323232` | `#393939` | `#2a2a2a` |

- **Borde de los botones:** `#444444`. **Borde del diálogo:** blanco al 17 %. **Menús:** `#262628`, opacos.
- **Fondo tras un diálogo:** negro al 50 %. Las láminas usan cerca del 28 %, pero con texto blanco detrás el cristal sin desenfoque no llegaría al contraste AA.
- **Fila elegida:** `#0059d1`, sin cambios al señalarla o pulsarla.
- **Error:** borde `--rojo` y un mensaje debajo, con icono. VoiceOver lo anuncia y lo repite al volver al control. Una fila no lleva error porque no recoge datos.
- **Botón de borrar:** señalado `#323232`, pulsado `#2a2a2a`, opacos para leerse también sobre cristal.
- **Diálogo:** solo lo cierran `Esc` y sus botones. Un clic fuera no borra lo escrito.
- **Desactivado:** la pieza se atenúa. WCAG no pide contraste mínimo en ese estado.

Los cuatro colores de bolsa pasan un validador de daltonismo y contraste sobre `#1e1e1e`. A partir de la quinta bolsa hay que elegir y validar más colores.

- **Letra:** la del sistema, con cifras de ancho fijo en tablas y gráficas.
- **Tamaños:** cifra principal 84 px, título 28 px, sección 17 px, texto 15 px, nota 13 px. Los botones y campos usan 14 px, el tamaño de `gpui-kit`.
- **Espacios:** múltiplos de 4 px.
- **Radios:** barra lateral 30 px, tarjetas 26 px, diálogos 34 px, campos 16 px, filas 18 px, barras 3 px, botones redondos.

## Cristal

El cristal es solo para lo que flota: barra lateral, isla, botones de la cabecera y diálogos. Las tarjetas de datos son opacas.
Detrás hay una sola luz azul, arriba. Se desvanece hacia abajo y todavía llega al principio del contenido.

**Límite actual:** `gpui` todavía no desenfoca lo que hay detrás de una pieza. Hasta que pueda, el cristal es `rgb(38 38 40 / .86)`, sin desenfoque. El propietario lo eligió al ver el prototipo. Las láminas muestran el objetivo.

Sobre el cristal todo el texto es blanco. El gris `--mut` no llegaría al contraste AA con texto blanco detrás. Con «Reducir transparencia», el cristal es `#262628`, sólido.

## Comportamiento

- **Isla:** muestra el disponible. Al pulsarla, o con la tecla `N`, se convierte en el campo de apunte rápido.
- **Avisos:** salen en la isla, con «Deshacer» cuando se puede. Se cierran solos a los 8 segundos, salvo si el foco del teclado está dentro.
- **Teclado:** `N` apunta un gasto, `1` a `8` cambian de sección y `Esc` cierra. `N` y los números no hacen nada mientras se escribe en un campo o hay un diálogo abierto.
- **Ventana:** se abre con el tamaño y en el sitio de la última vez. Si esa pantalla ya no está, sale centrada.
- **Anchos:** funciona desde 1.000 px. Por debajo de 1.240 px la isla baja al borde inferior.
- **Accesibilidad:** respeta «Reducir movimiento» y «Reducir transparencia», y todo se puede usar con teclado y VoiceOver.

## Textos

Español, frases cortas y verbos concretos: «Guardar gasto», no «Aceptar». Un error dice qué pasa y cómo arreglarlo: «Escribe un importe mayor que cero, por ejemplo 12,50».
