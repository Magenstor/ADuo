# ADuo: instructions for agents

ADuo is a personal money app for macOS, written entirely in Rust with gpui-kit. One person uses it. The repository is **public**.

**Current state: technical base.** gpui-kit passed its prototype (#29). Do not implement an issue until the user asks for it.

## Read first

- `docs/producto.md`: features, vocabulary and money rules.
- `docs/arquitectura.md`: crates, data model and encryption.
- `DESIGN.md`: approved look and behaviour, with screenshots.
- `docs/calidad.md`: checks and the definition of done.
- `docs/plan.md`: build order. Each task is a GitHub issue.

## Rules

1. **Never publish personal data.** No real amounts, bank names, statements, databases, screenshots or keys in code, tests, issues, pull requests or logs. Use invented data.
2. **Money is integer cents** in the `Money` type. Never a float. Calculate it only in a `model.rs` or in the `money` crate, never in a view.
3. **Organize by feature.** Rules, queries and screens of one feature live in its own crate. No global `models/`, `views/` or `dialogs/`. Use another feature only through its `lib.rs`.
4. **`model.rs` stays pure.** No file, network, clock, database or `gpui` work. `store.rs` does not use `gpui` either.
5. **All writes go through the single write function in `storage`.**
6. **Never edit a migration that has shipped.** Add a new one.
7. **Do not add a dependency for a few lines of code.** Record a new dependency in `docs/decisiones.md`.
8. **Keep it light.** Stay inside the limits in `docs/calidad.md`. Measure before you add a runtime library.
9. **Never block the window.** Database and file work runs in the background, outside `render`.
10. **Stay in the scope of the issue.** If you find something else, open an issue.

## Working on an issue

1. Read the issue, its blockers and the documents it links. Do not start if a blocker is open.
2. Branch from `main`. One issue is one pull request that targets `main`.
3. Follow its acceptance criteria. Reproduce a bug with a failing test before you fix it.
4. Run the checks in `docs/calidad.md` and use the feature in the real app.
5. Write in the pull request what you ran and what you did not check. Close the issue with `Closes #N`.

Once the user asks for an issue, push its branch and open its pull request without asking again. Stop when the next issue depends on one that is not merged.

Turn on auto-merge for your own finished pull request with `gh pr merge <number> --auto --squash`, only when its base is `main` and `main` requires the CI checks. Leave these for the user to merge, and say so in the pull request:

- screens and design;
- money rules and calculations;
- encryption, keys, backups and migrations;
- new or updated libraries;
- CI, repository rules and this file.

If in doubt, leave it for the user. Never merge around a failing or missing check.
A started Infinitary build task counts as that request for its own branch and pull request, never for a merge that this list leaves to the user.

## Language

- Interface text, documents in `docs/` and issues: Spanish, with correct accents.
- Code, comments, commit messages and this file: English.
- Commits follow Conventional Commits.
- Never credit an AI tool in a commit, issue or pull request: no "Generated with" line and no `Co-Authored-By` for an assistant.

## Tools

- The user installs the code skills by hand. Do not install skills, tools or libraries without a request.
- Before you write code, read `rust-best-practices` and `gpui-kit` in `.agents/skills/`. Before you change a screen, read `gpui-kit-design-guides` too. If a skill contradicts `DESIGN.md` or `docs/`, this repository wins.
- Read the installed gpui-kit version's own docs and examples before you use a component. The library changes often and memory of it is unreliable.
- Development uses pstack. Project skills live in `.agents/skills`, with a relative link in `.claude/skills` so Claude Code finds them. Commit both.
- The plan document is `docs/plan.md`, with its Engram copy under `pstack/app-escritorio/tasks`. Do not create a second one.
