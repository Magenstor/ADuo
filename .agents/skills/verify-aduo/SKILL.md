---
name: verify-aduo
description: Drive the real ADuo desktop app (macOS, gpui-kit) the way a user does, with invented data, and prove that a change works. Use it after you change a screen, a save or anything a user can see, to reproduce a bug in the running app, and to take the screenshots or the video of a pull request.
---

# Verify ADuo

One script builds the app, opens its window, runs your commands, saves the evidence and closes the app:

```sh
.agents/skills/verify-aduo/scripts/run.sh save-expense <<'CMD'
find role:button
screenshot start.png
CMD
```

The window opens without taking the keyboard, the pointer or the front of the screen. The user can keep working.

`docs/calidad.md` says which checks a change needs. This skill covers only "used in the real app".

## Launch

`run.sh NAME < commands.txt` does all of it. `NAME` is a short name for the evidence folder.

- The first build in a new worktree takes several minutes. Run it in the background or with a long timeout. Later builds take seconds. Never run two Cargo builds at once on this Mac.
- Every run starts a new app with an empty, temporary home folder. State does not pass from one run to the next, so put a whole journey in one run.
- The driver waits for the window before it runs the first command.
- The app closes when the commands end. The system kills it 180 seconds after the launch, even if it still works. Split a longer journey.

You need Rust and the Apple command line tools, which building ADuo already needs. If something else is missing, tell the user. Do not install it.

## Doctor

Run this first when anything looks wrong:

```sh
.agents/skills/verify-aduo/scripts/run.sh doctor <<'CMD'
windows
find role:button
CMD
```

A healthy app lists one window titled `ADuo` and at least one button, and the script exits with 0. The window says `"visible":false` when other windows cover it. That is normal. If the build fails, fix the build before you drive anything.

## Drive

Write one command per line. A line that starts with `#` is a comment. These are the useful ones:

| Command | What it does |
|---|---|
| `find id:save` | Lists the matching elements with their label, value, focus and visibility |
| `click id:save` | Clicks an element. It fails if the element is missing, hidden or disabled |
| `type Cena` | Types into the focused field. `type delay=80 Cena` types slowly, for a video |
| `key enter` | Presses a key or a shortcut, such as `secondary-a` for ⌘A |
| `scroll id:title 0 -200` | Scrolls over an element |
| `move id:save` | Puts the pointer over an element, to see its hover state |
| `down id:save`, `up id:save` | Presses and releases, to see the pressed state |
| `resize 1360 900` | Changes the window size. It accepts sizes below the minimum of the app, which no user can reach |
| `wait 2500` | Waits that many milliseconds. Commands take time too, and a screenshot is the slowest |
| `screenshot name.png` | Saves the window as an image |
| `record start name.mp4`, `record stop` | Records the window |

- Select by `id:`, `label:` or `role:`. Quote a value with spaces: `label:"Guardar gasto"`. Avoid coordinates.
- `find` replies `"ok":true` even with `"count":0`. **You must read the count, the label and the value.**
- A `Label` has its text in `value`, not in `label`. Find it by `id:`.
- A row is `id:expense-0`: its name, a hyphen and its position from 0.
- An element that `find` cannot see needs an `id` and `.test_support()` in its view. Add them there. Do not fall back to coordinates.
- The file `src/driver.rs` and the folder `src/driver/` of the installed `gpui-kit` crate hold the full protocol.

The recipes for each feature are in [`features/`](features/README.md). Read the one you need. **When you add or change a screen, add or update its file in the same pull request.**

## Evidence

The script prints the folder: `target/verify-aduo/<NAME>-<time>/`. Git ignores it, and it stays after the app closes. It holds `transcript.txt` with every command and its reply, `log.txt` with the app's log, and your images and videos. `cargo clean` deletes it.

A proof meets all of these rules:

1. Write down the expected result before you run. Take it from the feature file or the issue, not from what the app shows.
2. Use the path of a user: click, type and press keys.
3. Capture the state before the action, during it if it takes time, and after it.
4. Compare each reply with the expected result. **Exit code 0 means that the commands ran, not that the app is right.** Exit code 1 means that a command failed, or that the app crashed, panicked, hung or closed early.
5. Check the effect in a second place: the list after a save, a balance after a movement, the line in the log.
6. Open every screenshot and look at it. A reply cannot show a cut text, a missing icon or a wrong color.
7. Report what you saw. If one expected result is missing, the check fails. Do not change the recipe to make it pass.

### Images and video for a pull request

`screenshot` and `record` draw only the ADuo window. Never use `screencapture`, which can show the rest of the user's screen.

```sh
.agents/skills/verify-aduo/scripts/run.sh video <<'CMD'
record start save.mp4
wait 500
type delay=80 Cena
click id:save
wait 3000
record stop
CMD
```

- Keep a video under 15 seconds. It does not show the pointer, so write the steps in the sentence above it.
- This Mac has no `ffmpeg`. The script compiles `scripts/ffmpeg.swift`, a small stand-in that uses AVFoundation, and only the app sees it. It writes `.mp4`, not `.gif`.
- To look at a video, make a still image of it: `qlmanage -t -s 1200 -o <folder> <video>`.

## Real data stays closed

Use invented data only. The repository is public, and so is its evidence.

`run.sh` protects the user's data in two ways. The app gets an empty home folder, where there is no data and no keychain. A sandbox also stops the app from reading or writing the files of the real home folder, its preferences and the clipboard. It can still write the evidence folder and read the source code of the libraries, which holds the icons.

- Never start the app in another way to check a change: no `cargo run` and no installed `ADuo.app`.
- The clipboard is closed, so `secondary-c` and `secondary-v` do nothing useful. Report copy and paste as not checked.
- Never relax the sandbox or pass the real `HOME` to make something work.

Today the app keeps its data in memory and opens no key. The only file it uses is `Library/Application Support/ADuo/window`, inside the home folder it is given. It holds the size and the position of the window. The change that joins the encrypted database to the app must update `run.sh` and this section:

- **Data folder.** The app must find it from the home folder it is given. Check that the database file appears inside the temporary home.
- **Key.** The temporary home has no login keychain, so the real key is out of reach and the app gets an error instead. That change must give a verification run its own key store, away from the user's keychain. Another service name is not enough, because it still needs a keychain.
- **Restart.** `run.sh` deletes the home folder at the end. A check that closes and reopens the app needs a way to use the same folder twice.

## Cleanup

There is nothing to do after a normal run. The script closes the app that it started and deletes the temporary home. The evidence stays.

If you interrupt the script, the app ends by itself within 180 seconds. To list the copies that are running, yours and those of other sessions:

```sh
pgrep -fl "/bin/app$"
```

Never kill a process by name. Wait for the limit instead.
