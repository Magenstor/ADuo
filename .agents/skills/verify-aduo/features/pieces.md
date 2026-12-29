# Pieces page

A page for developers with every shared piece of the design: buttons, fields, switches, list, table, bar, dialog, empty state and loading state. All its data is invented and nothing is saved. Only debug builds have it.

## Sub-features

- `focus` moves through every control with `Tab`, in reading order, and skips the disabled ones.
- `dialog` keeps the focus inside, closes with `Esc` and gives the focus back.
- `errors` keeps the dialog open and says how to fix each field.
- `list` moves the selection with the arrows and skips the disabled row.

## How to get to it (user POV)

Press `⇧⌘P` in the main window. The page opens in its own window. **Nuevo gasto** and **Apuntar un gasto** open the dialog.

## Driving it with run.sh

Preconditions: none.

```sh
.agents/skills/verify-aduo/scripts/run.sh pieces <<'CMD'
key cmd-shift-p
wait 700
target "ADuo · Piezas"
resize 1360 900
# 1. Page
key tab
wait 200
find id:new-expense
screenshot 1-page.png
# 2. Dialog, with errors
key enter
wait 500
find id:amount
key enter
wait 300
find id:amount-error
find id:expense-concept-error
screenshot 2-errors.png
# 3. The focus stays inside
key tab
key tab
key tab
key tab
find id:dialog-submit
key tab
find id:dialog-cancel
key tab
find id:amount
# 4. Esc closes the menu first and the dialog after
type 12,50
key tab
type Cena
key tab
key down
wait 300
screenshot 3-menu.png
key escape
wait 300
find id:dialog-submit
key escape
wait 500
find id:dialog-submit
find id:new-expense
# 5. Every control
key tab
key tab
key tab
key tab
key tab
key tab
wait 200
find id:text
screenshot 4-field-focus.png
key tab
key tab
key tab
key tab
find id:switch
key space
wait 200
find id:switch
screenshot 5-switch-focus.png
# 6. List
key tab
key tab
key down
key down
key down
wait 200
screenshot 6-list.png
key down
wait 200
screenshot 7-list-skips.png
CMD
```

Expected results:

1. **Page.** `new-expense` is focused and the image shows its blue ring.
2. **Errors.** `amount` is focused when the dialog opens. `amount-error` has the label `Escribe un importe mayor que cero, por ejemplo 12,50.` and `expense-concept-error` has `Escribe un concepto, por ejemplo «Cena».`
3. **Focus.** `dialog-submit`, `dialog-cancel` and `amount` are focused, in that order.
4. **Esc.** After the first one `dialog-submit` has count 1. After the second it has count 0 and `new-expense` is focused.
5. **Controls.** `text` is focused. `switch` is focused both times. Its `checked` goes from `true` to `false`.
6. **List.** The blue row is **Gasolina** and then **Extra de Navidad**. **Pendiente de confirmar** is never blue.

## Gotchas

- The first `target` needs the wait before it, because the window opens in the background.
- The two enabled switches share one value, so they change together.
- The page scrolls to the focused control. Take the images of the top before you press `Tab` many times.
