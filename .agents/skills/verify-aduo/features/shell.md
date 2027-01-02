# Window, sidebar and island

The frame of the app: eight sections in a glass sidebar, and a glass island with the available amount. The amount is invented and says «de ejemplo». The island takes a quick entry but does not save it yet, and its notice says so.

## Sub-features

- `sections` changes the section, by click or with a key.
- `island` opens the entry, asks for a text when it is empty, shows a notice and gives the text back.
- `typing` keeps `N` and the numbers as text inside a field.
- `width` moves the island to the bottom below 1240 px.
- `glass` keeps the text readable with a long list behind.

## How to get to it (user POV)

The app opens on **Resumen**. The rows of the sidebar and the keys `1` to `8` change the section. The island button and `N` open the entry. `Enter` and **Apuntar** send it. `Esc` closes the entry and the notice. **Deshacer** opens the entry again with its text.

## Driving it with run.sh

Preconditions: none.

```sh
.agents/skills/verify-aduo/scripts/run.sh shell <<'CMD'
resize 1360 900
wait 400
# 1. Sections
find id:title
key 6
find id:title
click id:Ajustes
wait 200
find id:title
screenshot 1-section-1360.png
# 2. Entry: error and typing
key n
wait 300
key enter
wait 300
find id:entry-error
type 18 noche
find id:entry
find id:title
screenshot 2-entry-1360.png
# 3. Notice and undo
key enter
wait 300
find id:notice
screenshot 3-notice-1360.png
click id:notice-undo
wait 300
find id:entry
key escape
wait 300
find id:entry
find id:available
# 4. Widths
resize 1000 700
wait 400
find id:island
screenshot 4-closed-1000.png
key n
wait 300
screenshot 5-entry-1000.png
key escape
resize 1920 1080
wait 400
find id:island
screenshot 6-closed-1920.png
# 5. The notice closes by itself
key n
type cena
key enter
wait 300
find id:notice
wait 8500
find id:notice
CMD
```

Expected results:

1. **Sections.** `title` has the value `Resumen`, then `Deudas`, then `Ajustes`. The row of the current section is blue.
2. **Entry.** `entry-error` has the label `Escribe el importe y el concepto.` `entry` has the value `18 noche` and `title` is still `Ajustes`.
3. **Notice.** `notice` has the label `Todavía no se guarda ningún apunte.` After **Deshacer**, `entry` has the value `18 noche` again. After `Esc`, `entry` has count 0 and `available` has count 1.
4. **Widths.** The island is at the bottom at 1000 px and on the line of the title at 1920 px. Nothing is cut or overlaps.
5. **Timer.** `notice` has count 1 and then 0.

To see a long list behind the glass, press `cmd-shift-m`. Only driver builds have it. The list scrolls for 600 frames, stays on the screen, and the log gets one `frames measured` line.

## Gotchas

- Screenshots do not draw the close, minimize and zoom buttons of macOS. The empty space at the left of **ADuo** is theirs.
- The island fades in for 150 ms, so wait before a screenshot.
- Frame numbers count only if `windows` says `"visible":true` before and after. macOS sends no frames to a covered window, and the driver paces it with a timer instead. Debug builds are slower than the installed app.
- Each run gets a new home folder, so the script cannot prove that the window comes back where it was.
