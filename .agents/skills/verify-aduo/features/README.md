# Features of ADuo

What a user can do in the app and how to prove it. Read the file of a feature before you drive it.

- [Window, sidebar and island](shell.md): move between the sections, write in the island and close its notice.
- [Example expense](example-expense.md): save an invented expense and see it in the list.
- [Pieces page](pieces.md): every shared piece of the design, for developers.

## Every recipe

- Starts from an empty app, because each run of `run.sh` does.
- Uses invented data.
- Lists every way in. A proof that uses one of them is not a proof of the others.
- Pairs each action with the result that proves it.

## Add a feature

Create one file per feature and link it above. Start with a title and one paragraph about what the user gets. Then use these four headings, in this order:

1. `Sub-features`: a short name and one line for each behavior.
2. `How to get to it (user POV)`: every button, menu and shortcut.
3. `Driving it with run.sh`: what must be true first, the commands and the expected results.
4. `Gotchas`: what wastes time or makes a check worthless.

Do not describe the code. If a journey cannot run, say why in `Gotchas` and report it as a failure.
