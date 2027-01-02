# Plan

En qué orden se construye ADuo. Cada tarea es una issue de GitHub, y su estado se mira allí.

**Objetivo:** una app de escritorio para llevar tu dinero, y después la misma app en el iPhone.
**Rama de este plan:** `chore/desktop-restart`.

## Specs

Lo que pidió el propietario, con sus palabras.

- **S1:** «tirar todo abajo y crear los documentos *.md necesarios y yo a mano instalar las skills de codigo»
- **S2:** «sprint 1 es Aplicacion Escritorio de manera funcional», con «todas las funcionalidades»
- **S3:** «lo primero Escritorio, lo segundo solamente ihpone de momento»
- **S4:** «Empezamos cifrando»
- **S5:** «quedarnos con el diseño número 6», con la gráfica de flujo al principio y sin gráficas circulares
- **S6:** «Copia de seguridad semanal»
- **S7:** «No empieces a implementar nada solamente planeamos y creamos las github issues»
- **S8:** «El tema del extracto xlsx y/o csv lo vamos a dejar como funcionalidad futura, no a implementar»
- **S9:** «Una vez instalemos las nuevas tecnologias habra que ir implementando estas nuevas skills»
- **S10:** una aplicación «lo mas optimizada y liviana posible», y «vamos a usar gpu-kit»

## Por dónde se empieza

1. El propietario instala las skills de código.
2. Se integra esta rama en `main`, para que las issues enlacen a los documentos.
3. El prototipo, [#29](https://github.com/Magenstor/ADuo/issues/29), es la primera tarea técnica. Las reglas de dinero, [#28](https://github.com/Magenstor/ADuo/issues/28), ya están aprobadas. La retirada del servicio antiguo, [#33](https://github.com/Magenstor/ADuo/issues/33), se puede hacer en cualquier momento.

El prototipo es la única tarea que puede cambiar la tecnología. Por eso va antes que el resto del código.

## Tasks

### Sprint 1: escritorio (S2, S4, S5, S6)

#### Bloque 0: Base técnica ([#20](https://github.com/Magenstor/ADuo/issues/20))

Dejar el proyecto listo para construir con control: decisiones cerradas, riesgos probados, código organizado y comprobaciones automáticas.

| Issue | Tarea | Espera a |
|---|---|---|
| [#28](https://github.com/Magenstor/ADuo/issues/28) | Confirmar las reglas de dinero abiertas | Nadie |
| [#29](https://github.com/Magenstor/ADuo/issues/29) | Probar gpui-kit y el cifrado con un prototipo de una pantalla | Nadie |
| [#30](https://github.com/Magenstor/ADuo/issues/30) | Crear el proyecto de Rust con sus reglas y órdenes | [#29](https://github.com/Magenstor/ADuo/issues/29) |
| [#31](https://github.com/Magenstor/ADuo/issues/31) | Montar la integración continua | [#30](https://github.com/Magenstor/ADuo/issues/30) |
| [#32](https://github.com/Magenstor/ADuo/issues/32) | Abrir la ventana y unirla con la lógica | [#30](https://github.com/Magenstor/ADuo/issues/30) |
| [#33](https://github.com/Magenstor/ADuo/issues/33) | Retirar el servicio en la nube de la web anterior | Nadie |
| [#80](https://github.com/Magenstor/ADuo/issues/80) | Crear la skill que comprueba la app real | [#32](https://github.com/Magenstor/ADuo/issues/32) |

#### Bloque 1: Dinero y datos ([#21](https://github.com/Magenstor/ADuo/issues/21))

Tener las reglas del dinero y el almacenamiento cifrado funcionando y probados, sin depender de ninguna pantalla.

| Issue | Tarea | Espera a |
|---|---|---|
| [#34](https://github.com/Magenstor/ADuo/issues/34) | Crear el tipo Dinero y leer importes escritos a mano | [#30](https://github.com/Magenstor/ADuo/issues/30) |
| [#86](https://github.com/Magenstor/ADuo/issues/86) | Crear la skill que demuestra que el dinero nunca pierde un céntimo | [#34](https://github.com/Magenstor/ADuo/issues/34) |
| [#35](https://github.com/Magenstor/ADuo/issues/35) | Modelar cuentas, bolsas y movimientos | [#34](https://github.com/Magenstor/ADuo/issues/34), [#28](https://github.com/Magenstor/ADuo/issues/28) |
| [#36](https://github.com/Magenstor/ADuo/issues/36) | Abrir la base de datos cifrada con la clave en el llavero | [#30](https://github.com/Magenstor/ADuo/issues/30) |
| [#37](https://github.com/Magenstor/ADuo/issues/37) | Crear el esquema y las migraciones, listos para sincronizar | [#36](https://github.com/Magenstor/ADuo/issues/36), [#35](https://github.com/Magenstor/ADuo/issues/35) |
| [#38](https://github.com/Magenstor/ADuo/issues/38) | Guardar y leer con un único módulo de escritura y deshacer | [#37](https://github.com/Magenstor/ADuo/issues/37) |
| [#39](https://github.com/Magenstor/ADuo/issues/39) | Hacer copias de seguridad semanales y restaurarlas | [#38](https://github.com/Magenstor/ADuo/issues/38) |

#### Bloque 2: Interfaz base ([#22](https://github.com/Magenstor/ADuo/issues/22))

Tener el aspecto aprobado hecho en piezas reutilizables: ventana, cristal, isla, diálogos y gráficas.

| Issue | Tarea | Espera a |
|---|---|---|
| [#40](https://github.com/Magenstor/ADuo/issues/40) | Hacer los tokens y componentes básicos del diseño | [#32](https://github.com/Magenstor/ADuo/issues/32) |
| [#41](https://github.com/Magenstor/ADuo/issues/41) | Montar la ventana, la barra lateral y la isla de cristal | [#40](https://github.com/Magenstor/ADuo/issues/40) |
| [#42](https://github.com/Magenstor/ADuo/issues/42) | Hacer las gráficas de líneas y barras | [#40](https://github.com/Magenstor/ADuo/issues/40) |
| [#43](https://github.com/Magenstor/ADuo/issues/43) | Hacer la gráfica de flujo del mes | [#40](https://github.com/Magenstor/ADuo/issues/40), [#35](https://github.com/Magenstor/ADuo/issues/35) |

#### Bloque 3: Bolsas y movimientos ([#23](https://github.com/Magenstor/ADuo/issues/23))

Poder llevar el dinero del día a día: bolsas, gastos, ingresos, traspasos, cargos fijos y la pantalla de resumen.

| Issue | Tarea | Espera a |
|---|---|---|
| [#44](https://github.com/Magenstor/ADuo/issues/44) | Guiar la primera vez que se abre la app | [#41](https://github.com/Magenstor/ADuo/issues/41), [#38](https://github.com/Magenstor/ADuo/issues/38) |
| [#45](https://github.com/Magenstor/ADuo/issues/45) | Gestionar cuentas y bolsas | [#41](https://github.com/Magenstor/ADuo/issues/41), [#38](https://github.com/Magenstor/ADuo/issues/38), [#80](https://github.com/Magenstor/ADuo/issues/80) |
| [#46](https://github.com/Magenstor/ADuo/issues/46) | Cuadrar una cuenta con el banco | [#45](https://github.com/Magenstor/ADuo/issues/45) |
| [#47](https://github.com/Magenstor/ADuo/issues/47) | Apuntar y editar un gasto | [#45](https://github.com/Magenstor/ADuo/issues/45) |
| [#48](https://github.com/Magenstor/ADuo/issues/48) | Apuntar escribiendo una frase en la isla | [#47](https://github.com/Magenstor/ADuo/issues/47), [#49](https://github.com/Magenstor/ADuo/issues/49), [#50](https://github.com/Magenstor/ADuo/issues/50) |
| [#49](https://github.com/Magenstor/ADuo/issues/49) | Registrar ingresos y repartir la nómina | [#45](https://github.com/Magenstor/ADuo/issues/45) |
| [#50](https://github.com/Magenstor/ADuo/issues/50) | Mover dinero entre bolsas | [#45](https://github.com/Magenstor/ADuo/issues/45) |
| [#51](https://github.com/Magenstor/ADuo/issues/51) | Ver, buscar y filtrar movimientos | [#47](https://github.com/Magenstor/ADuo/issues/47), [#49](https://github.com/Magenstor/ADuo/issues/49), [#50](https://github.com/Magenstor/ADuo/issues/50) |
| [#52](https://github.com/Magenstor/ADuo/issues/52) | Gestionar cargos fijos mensuales y no mensuales | [#47](https://github.com/Magenstor/ADuo/issues/47) |
| [#53](https://github.com/Magenstor/ADuo/issues/53) | Calcular el dinero disponible | [#52](https://github.com/Magenstor/ADuo/issues/52), [#49](https://github.com/Magenstor/ADuo/issues/49), [#50](https://github.com/Magenstor/ADuo/issues/50) |
| [#54](https://github.com/Magenstor/ADuo/issues/54) | Montar la pantalla de resumen | [#53](https://github.com/Magenstor/ADuo/issues/53), [#43](https://github.com/Magenstor/ADuo/issues/43), [#42](https://github.com/Magenstor/ADuo/issues/42), [#51](https://github.com/Magenstor/ADuo/issues/51) |

#### Bloque 4: Control del dinero ([#24](https://github.com/Magenstor/ADuo/issues/24))

Saber quién debe qué, si llegas a fin de mes y si vas mejor que antes.

| Issue | Tarea | Espera a |
|---|---|---|
| [#55](https://github.com/Magenstor/ADuo/issues/55) | Llevar deudas con personas | [#51](https://github.com/Magenstor/ADuo/issues/51) |
| [#56](https://github.com/Magenstor/ADuo/issues/56) | Poner presupuestos por categoría | [#51](https://github.com/Magenstor/ADuo/issues/51), [#42](https://github.com/Magenstor/ADuo/issues/42) |
| [#57](https://github.com/Magenstor/ADuo/issues/57) | Prever el saldo a fin de mes | [#53](https://github.com/Magenstor/ADuo/issues/53) |
| [#58](https://github.com/Magenstor/ADuo/issues/58) | Comparar meses y ver el gasto recurrente | [#51](https://github.com/Magenstor/ADuo/issues/51), [#42](https://github.com/Magenstor/ADuo/issues/42) |
| [#59](https://github.com/Magenstor/ADuo/issues/59) | Mostrar la evolución del patrimonio | [#55](https://github.com/Magenstor/ADuo/issues/55), [#58](https://github.com/Magenstor/ADuo/issues/58) |

#### Bloque 5: Reglas y seguridad ([#25](https://github.com/Magenstor/ADuo/issues/25))

Clasificar los gastos sin esfuerzo y proteger la app.

| Issue | Tarea | Espera a |
|---|---|---|
| [#64](https://github.com/Magenstor/ADuo/issues/64) | Poner categoría automáticamente con reglas | [#47](https://github.com/Magenstor/ADuo/issues/47) |
| [#65](https://github.com/Magenstor/ADuo/issues/65) | Bloquear la app con Touch ID | [#44](https://github.com/Magenstor/ADuo/issues/44) |
| [#66](https://github.com/Magenstor/ADuo/issues/66) | Montar la pantalla de ajustes | [#64](https://github.com/Magenstor/ADuo/issues/64), [#39](https://github.com/Magenstor/ADuo/issues/39), [#65](https://github.com/Magenstor/ADuo/issues/65) |

#### Bloque 6: Cierre del sprint 1 ([#26](https://github.com/Magenstor/ADuo/issues/26))

Comprobar la app entera, instalarla y usarla de verdad antes de pasar al iPhone.

| Issue | Tarea | Espera a |
|---|---|---|
| [#67](https://github.com/Magenstor/ADuo/issues/67) | Probar la app entera de forma automática | [#31](https://github.com/Magenstor/ADuo/issues/31), [#54](https://github.com/Magenstor/ADuo/issues/54), [#56](https://github.com/Magenstor/ADuo/issues/56), [#57](https://github.com/Magenstor/ADuo/issues/57), [#59](https://github.com/Magenstor/ADuo/issues/59), [#66](https://github.com/Magenstor/ADuo/issues/66), [#46](https://github.com/Magenstor/ADuo/issues/46), [#48](https://github.com/Magenstor/ADuo/issues/48) |
| [#68](https://github.com/Magenstor/ADuo/issues/68) | Revisar accesibilidad y anchos de ventana | [#54](https://github.com/Magenstor/ADuo/issues/54), [#56](https://github.com/Magenstor/ADuo/issues/56), [#57](https://github.com/Magenstor/ADuo/issues/57), [#59](https://github.com/Magenstor/ADuo/issues/59), [#66](https://github.com/Magenstor/ADuo/issues/66) |
| [#69](https://github.com/Magenstor/ADuo/issues/69) | Empaquetar e instalar la app en el Mac | [#67](https://github.com/Magenstor/ADuo/issues/67) |
| [#102](https://github.com/Magenstor/ADuo/issues/102) | Impedir que haya dos copias de la app abiertas | [#38](https://github.com/Magenstor/ADuo/issues/38) |
| [#70](https://github.com/Magenstor/ADuo/issues/70) | Usar la app con dinero real durante un mes | [#69](https://github.com/Magenstor/ADuo/issues/69), [#68](https://github.com/Magenstor/ADuo/issues/68), [#102](https://github.com/Magenstor/ADuo/issues/102) |

### Sprint 2: iPhone (S3)

#### Bloque 7: iPhone y sincronización ([#27](https://github.com/Magenstor/ADuo/issues/27))

Llevar la app al iPhone con los mismos datos que el Mac, también sin conexión.

| Issue | Tarea | Espera a |
|---|---|---|
| [#71](https://github.com/Magenstor/ADuo/issues/71) | Probar la app en un iPhone | [#30](https://github.com/Magenstor/ADuo/issues/30) |
| [#72](https://github.com/Magenstor/ADuo/issues/72) | Elegir cómo se sincronizan el Mac y el iPhone | [#70](https://github.com/Magenstor/ADuo/issues/70), [#71](https://github.com/Magenstor/ADuo/issues/71) |
| [#73](https://github.com/Magenstor/ADuo/issues/73) | Registrar y fusionar cambios entre dispositivos | [#72](https://github.com/Magenstor/ADuo/issues/72) |
| [#81](https://github.com/Magenstor/ADuo/issues/81) | Crear la skill que comprueba que los dispositivos acaban iguales | [#73](https://github.com/Magenstor/ADuo/issues/73) |
| [#74](https://github.com/Magenstor/ADuo/issues/74) | Enviar los cambios entre el Mac y el iPhone | [#81](https://github.com/Magenstor/ADuo/issues/81) |
| [#75](https://github.com/Magenstor/ADuo/issues/75) | Diseñar las pantallas del iPhone | [#71](https://github.com/Magenstor/ADuo/issues/71) |
| [#76](https://github.com/Magenstor/ADuo/issues/76) | Construir las pantallas del iPhone | [#75](https://github.com/Magenstor/ADuo/issues/75), [#70](https://github.com/Magenstor/ADuo/issues/70) |
| [#77](https://github.com/Magenstor/ADuo/issues/77) | Proteger los datos en el iPhone | [#76](https://github.com/Magenstor/ADuo/issues/76) |
| [#78](https://github.com/Magenstor/ADuo/issues/78) | Instalar la app en el iPhone de forma estable | [#77](https://github.com/Magenstor/ADuo/issues/77), [#74](https://github.com/Magenstor/ADuo/issues/74) |

### Futuro: no se construye en estos sprints (S8)

#### Bloque 8: Importar el extracto del banco ([#79](https://github.com/Magenstor/ADuo/issues/79))

Traer los movimientos del banco desde un archivo, sin duplicados. Es una función futura: no se construye en el sprint 1 ni en el 2.

| Issue | Tarea | Espera a |
|---|---|---|
| [#60](https://github.com/Magenstor/ADuo/issues/60) | Conseguir un extracto de muestra sin datos personales | Nadie |
| [#61](https://github.com/Magenstor/ADuo/issues/61) | Leer el extracto del banco | [#60](https://github.com/Magenstor/ADuo/issues/60), [#35](https://github.com/Magenstor/ADuo/issues/35) |
| [#62](https://github.com/Magenstor/ADuo/issues/62) | Evitar duplicados al importar | [#61](https://github.com/Magenstor/ADuo/issues/61), [#38](https://github.com/Magenstor/ADuo/issues/38) |
| [#63](https://github.com/Magenstor/ADuo/issues/63) | Revisar y guardar una importación | [#62](https://github.com/Magenstor/ADuo/issues/62), [#64](https://github.com/Magenstor/ADuo/issues/64), [#39](https://github.com/Magenstor/ADuo/issues/39) |

## Log

- **L1 (26 de diciembre de 2026), petición original:** «1- Empezamos cifrando. 2- No instales nada, empieza a desmontar lo actual, crea los archivos *.MD del proyecto necesarios y CREA todas las github issues que seran las tareas del proyecto, para esto usa todas las skills y/o herramientas que te vengan bien que tenemos instaladas para ello. No empieces a implementar nada solamente planeamos y creamos las github issues.»
- **L2 (26 de diciembre de 2026):** web retirada, documentos escritos e issues creadas. No hay código de la app.
- **L3 (26 de diciembre de 2026):** el propietario aprueba las reglas de dinero, pasa la importación al futuro y pide borrar las skills de verificación de la web y rehacerlas para la app nueva.
- **L4 (26 de diciembre de 2026):** «Adelante entonces con dicho stack, rust for backend, tauri + react. La idea era hacer una aplicacion lo mas optimizada y liviana posible.» React sustituye a Leptos y se fijan límites de peso y velocidad.
- **L5 (26 de diciembre de 2026):** tras comparar lo más usado con Rust y su consumo, el propietario confirma: «Adelante Tauri + React».
- **L6 (26 de diciembre de 2026):** «No, he pensado mejor vamos a usar gpu-kit». gpui-kit sustituye a Tauri y React. El cristal pierde el desenfoque hasta que `gpui` lo permita.
- **L7 (26 de diciembre de 2026):** el propietario confirma que gpui-kit sustituye también a Tauri («Okey pues adelante, gpui-kit»). Prototipo #29 construido y medido en la rama `prototype/gpui-kit`. Faltan las comprobaciones a mano y su decisión. Pide decidir también la arquitectura antes de #30.
- **L8 (26 de diciembre de 2026):** «Adelante vamos a usar vertical slice para todo, pero siguiendo la documentacion oficial donde la vista tambien estara dentro de la misma carpeta.» El propietario confirma gpui-kit, elige el cristal denso y se cambia la arquitectura. Falta su prueba de Touch ID y VoiceOver para cerrar #29.
- **L9 (29 de diciembre de 2026):** «Vale damos el prototipo por aceptado, seguimos con las siguientes tareas.» Se cierra #29 y empieza #30. Touch ID y VoiceOver se comprueban en #65 y #43. El propietario dice que ya ha eliminado el proyecto de InsForge (#33).
- **L10 (29 de diciembre de 2026):** #30 hecha y comprobada en la rama `chore/rust-workspace`, que sale de `docs/vertical-slice`. Falta subirla y que el propietario la integre. Un clon limpio tarda 118 s en `just check`; después, 2 s. `just quick` tarda menos de 1 s.
- **L11 (29 de diciembre de 2026):** el propietario aprueba #30, elige pstack con presupuesto `large` y pide verificación formal también en el dinero. Se crea #86. Confirma que InsForge y el acceso de Google están retirados, y se borra `frontend/.env`. Las skills del proyecto se enlazan en `.claude/skills` y se versionan.
- **L12 (29 de diciembre de 2026):** el propietario probó Touch ID en el prototipo y funciona; VoiceOver no lo probó. Autoriza a subir ramas y abrir pull requests sin preguntar, y elige un certificado de firma propio para #36. Se borran 19 ramas antiguas de GitHub, incluida la del PR #18, y se cierra #33.
- **L13 (29 de diciembre de 2026):** el propietario pide integración automática cuando se cumplan los requisitos. Se integran solos los pull requests en verde, salvo los de la lista de `docs/calidad.md`. Empieza #31.
- **L14 (29 de diciembre de 2026):** el propietario pide que una sesión coordine y que cada issue tenga su propio worktree y su sesión de Claude Code en Herdr, con dos tareas a la vez como máximo. #31, #32, #34, #35 y #36 están integradas. #80 está en el pull request #95, con la integración automática activada. El propietario decide que el saldo inicial cuenta en cualquier fecha (#35) y que el código de recuperación lleva letras y números en grupos (#36). El certificado de firma pasa a #69. Las descripciones de los pull requests van en español, con evidencias, y cada tarea pasa la limpieza de comentarios de pstack antes de la revisión. «Termina estas 3 tareas que estan en proceso y lo dejamos aqui por hoy.» Siguiente: #40, #86 y #37.
- **L15 (29 de diciembre de 2026):** «cuando empiecen las primeras pantallas empezaremos a meter e2e». `just e2e` nace en #45, o en #44 si se hace antes, y no en #67. Cada issue de pantalla de los bloques 3, 4 y 5 lleva su recorrido como criterio de aceptación. #67 añade los que cruzan varias funciones.
- **L16 (29 de diciembre de 2026, noche):** el propietario pide seguir con las issues de una en una, cada una con su worktree y su sesión en Herdr, y dejar siempre limpia la carpeta principal. #37 está en el pull request #98 y #40 en el #99. Los dos esperan su revisión. El trabajo de macOS de la integración continua falla sin arrancar, porque GitHub no tiene máquinas libres, y bloquea #97, #98 y #99. Queda por decidir si se puede apuntar un gasto propio que pagó otra persona: hace falta saberlo antes de #38. «Lo dejamos por hoy.» Siguiente: integrar los tres pull requests y empezar #38.
- **L17 (31 de diciembre de 2026):** #37 y #40 están integradas. El propietario decide que no se apunta un gasto propio que pagó otra persona: «para eso apunto un gasto de 30 directamente a mi bolsa». Se apunta la parte propia como un gasto normal, y el pago posterior a esa persona no se apunta otra vez. #38 está en el pull request #100 y espera su revisión. Siguiente: #41.
- **L18 (2 de enero de 2027):** #38 y #39 están integradas. Se crea #102, para que solo haya una copia de la app abierta. Hace falta antes de #70. #41 y #86 se pararon el 31 de diciembre («Para todo, mañana continuamos») y hoy se han terminado: «Continua las sesiones que se quedaron pendientes el otro dia». #41 está en el pull request #106 y #86 en el #107. Los dos esperan la revisión del propietario. Chocan en `docs/decisiones.md`: el segundo que se integre necesita un rebase. Siguiente: #42, #43, #44, #45 o #102.
