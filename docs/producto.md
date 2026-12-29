# Producto

Qué hace ADuo y con qué reglas calcula el dinero. El aspecto está en [DESIGN.md](../DESIGN.md).

## Para quién

Una persona que quiere saber cuánto dinero tiene, cuánto puede gastar y en qué se le va.
No hay usuarios, contraseñas ni conexión con el banco.

## Vocabulario

Usa estas palabras en la interfaz, en las issues y en el código.

| Palabra | Significado | En el código |
|---|---|---|
| Cuenta | Una cuenta real del banco | `Account` |
| Bolsa | Una parte del dinero de una cuenta, con un propósito. Está en una sola cuenta | `Pot` |
| Movimiento | Cualquier apunte que cambia el saldo de una bolsa | `Movement` |
| Gasto | Dinero que sale y es tuyo | `Expense` |
| Ingreso | Dinero que entra, como la nómina o un extra | `Income` |
| Traspaso | Dinero que pasa de una bolsa a otra | `Transfer` |
| Ajuste | Corrección para que una cuenta cuadre, o cambio de valor de una inversión | `Adjustment` |
| Cobro y pago | Dinero que te devuelven y dinero que devuelves | `Repayment` |
| Cargo fijo | Un gasto que se repite cada uno o más meses | `RecurringCharge` |
| Persona | Un nombre para apuntar deudas. No es un usuario | `Person` |
| Reparto | Cuánto de la nómina va a cada bolsa | `SalarySplit` |
| Disponible | Lo que puedes gastar sin tocar lo comprometido | `Available` |

## Funciones del sprint 1

- Bolsas y cuentas, con el saldo al momento y cuadre con el banco.
- Gastos con categoría, nota y etiquetas. Ingresos y extras. Traspasos.
- Reparto de la nómina entre bolsas.
- Cargos fijos mensuales y no mensuales, con la bolsa de la que salen.
- Personas y deudas en los dos sentidos, con pagos parciales e historial.
- Presupuesto por categoría.
- Previsión de saldo a fin de mes.
- Historial de gasto recurrente y comparación entre meses.
- Patrimonio total.
- Reglas que ponen la categoría según el concepto.
- Bloqueo con Touch ID, datos cifrados y copia de seguridad semanal.

## Para el futuro

- Importar el extracto del banco desde un archivo `.xls`, `.xlsx` o `.csv`. No entra en el sprint 1 ni en el 2.

## Fuera

- Dividir un gasto entre varias categorías.
- Metas de ahorro.
- Notificaciones de macOS.
- Exportar a CSV.
- Usuarios, hogares compartidos y conexión directa con el banco.
- Android y web, de momento.

## Reglas del dinero

El propietario aprobó estas reglas el 26 de diciembre de 2026.

1. **Importes.** Son céntimos enteros en euros. Nunca se usan decimales flotantes.
2. **Saldo.** El saldo de una bolsa se calcula: saldo inicial más sus movimientos. No se guarda. El saldo inicial cuenta en cualquier fecha, también antes de crear la bolsa. Se puede apuntar un movimiento antiguo, y cambia el saldo desde su fecha.
3. **Traspaso.** No es gasto ni ingreso. La suma de todas las bolsas no cambia.
4. **Ajuste.** Tiene su propio tipo y no cuenta como gasto ni como ingreso.
5. **Cuadre.** Se compara la cuenta entera con el banco. La diferencia se lleva a una bolsa de esa cuenta con un ajuste.
6. **Gasto compartido.** Solo tu parte cuenta como gasto. La otra parte es una deuda. De la bolsa sale el importe entero.
7. **Cobro y pago.** Nunca cuentan como ingreso ni como gasto.
8. **Reparto.** La suma de las partes es exactamente el importe. Lo que no se reparte se queda en la bolsa donde entró.
9. **Cargo fijo.** Registrarlo crea un gasto y avanza la fecha según su frecuencia. Un cargo del día 31 cae el último día de los meses cortos y vuelve al 31 en los largos.
10. **Un cargo, una vez.** Un cargo se identifica por el cargo y su fecha original. No se puede registrar dos veces.
11. **Disponible.** Es el saldo de las bolsas marcadas, menos los cargos pendientes de este mes, menos lo apartado para cargos no mensuales.
12. **Apartado.** Para un cargo cada `N` meses al que le faltan `m`, con `N > 1` y `m >= 1`, se aparta `importe × max(0, N − m) / N`.
13. **Previsión.** El saldo seguro resta solo los cargos conocidos. El saldo estimado resta además tu gasto diario habitual.
14. **Mes.** Empieza el día 1.
15. **Patrimonio.** Es la suma de las bolsas más lo que te deben menos lo que debes.

### Ejemplos comprobables

Salen de los datos inventados de la maqueta, con fecha 25 de diciembre de 2026.

| Dato | Cálculo | Resultado |
|---|---|---|
| Disponible | 1.240 − 95 − 450 | 695,00 € |
| Apartado del seguro | 600 € al año, faltan 3 meses: 600 × 9 / 12 | 450,00 € |
| Gasto compartido | Cena de 60 € a medias | 30 € de gasto y 30 € de deuda |
| Saldo seguro a fin de mes | 1.240 − 35 − 60 | 1.145,00 € |
| Presupuesto restante | 700 − 551,80 | 148,20 € |
| Patrimonio | 10.690 + 130 − 20 | 10.800,00 € |
