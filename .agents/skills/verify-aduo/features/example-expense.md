# Example expense

The user writes a concept, saves it and sees it in the list. The amount is fixed and invented, and the screen does not show it. The screen stands in for the first real feature, which will replace it and this file.

## Sub-features

- `save` adds the concept to the end of the list.
- `busy` keeps the window working while a save runs, which takes 2 seconds.
- `error` asks for a concept when the field is empty or has only spaces.

## How to get to it (user POV)

Open **Movimientos** in the sidebar, or press `2`, and click the **Concepto** field. There are two ways to save:

- The button **Guardar gasto**.
- `Enter` in the **Concepto** field.

## Driving it with run.sh

Preconditions: none. The list starts empty.

```sh
.agents/skills/verify-aduo/scripts/run.sh example-expense <<'CMD'
# 1. Start
key 2
click id:concept
find id:save-status
find id:expenses-empty
find id:concept
screenshot 1-start.png
# 2. Error: save with no concept
click id:save
wait 300
find id:concept-error
screenshot 2-error.png
type "  "
key enter
wait 300
find id:concept-error
# 3. Save with the button, and keep typing while it saves
key secondary-a
type Cena
click id:save
find id:concept-error
find id:save-status
type " fuera"
key enter
find id:concept
find id:expense-0
screenshot 3-saving.png
# 4. Saved
wait 2500
find id:save-status
find id:expense-0
find id:expense-1
# 5. Save with Enter
key enter
wait 2500
find id:expense-0
find id:expense-1
find id:expense-2
find id:save-status
screenshot 4-saved.png
CMD
```

Expected results:

1. **Start.** `save-status` has the label `Listo`. `expenses-empty` has count 1. `concept` is focused and empty.
2. **Error.** Both times, with the field empty and with only spaces, `concept-error` has the label `Escribe un concepto, por ejemplo «Cena».` The first message is still there when the second save runs, so the second line in the log is what proves the second error.
3. **Saving.** `concept-error` has count 0. `save-status` has the label `Guardando el gasto…`. `concept` has the value `Cena fuera`. `expense-0` has count 0.
4. **Saved.** `save-status` has the label `Listo`. `expense-0` has the value `Cena`, without the text typed later. `expense-1` has count 0, because the app ignores the `enter` pressed during the save.
5. **Enter.** `expense-0` still has the value `Cena`. `expense-1` has the value `Cena fuera`. `expense-2` has count 0. `save-status` has the label `Listo`.

The log has two `expense not saved` lines with `error=empty concept`, and then two `expense saved` lines with `elapsed_ms` close to 2000. It never contains `Cena`.

The images match these states. In `2-error.png` the message has an icon on its left. In `3-saving.png` the button is darker and has a spinner on its left.

## Gotchas

- The field keeps its text after a save. To write another concept, press `secondary-a` and type over it.
- The list lives in memory. Closing the app loses it, so no check can prove that an expense survives a restart.
