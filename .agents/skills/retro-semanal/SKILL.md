---
name: retro-semanal
description: "Trigger: retro semanal, weekly retro, the Monday retro task. Read ADuo's week from Infinitary's task record, compute the four numbers, find causes repeated in two or more tasks, and propose at most 2 changes to AGENTS.md or the skills in one pull request to main."
metadata:
  version: "1.0"
---

## When to Use

Load this skill when an Infinitary task asks for ADuo's weekly retro. An Automation rule starts that task every Monday at 9:00 (Europe/Madrid) with a title starting `Retro semanal ADuo`.

The retro measures how the agents worked last week and proposes the smallest changes to their instructions that would have avoided a repeated problem. The captain applies them by merging the pull request; nothing changes without that merge.

## Critical Rules

| Rule | Requirement |
|------|-------------|
| What it may change | Only `AGENTS.md` and the `SKILL.md` files under `.agents/skills/`. Never app code, CI, tests, scripts or SQL, including this skill's `run.sh`, `cifras.sql` and `test/`. |
| How much | At most 2 changes, each one commit, in one pull request to `main`. |
| When | Only for a cause repeated in two or more tasks. One-off problems are reported, never turned into rules. |
| Evidence | Each change names the pull requests (`#N`) that show its cause. Task keys go on the card and the report, never in the pull request text. |
| Copied block | Never edit inside `<!-- gentle-ai:agent-routing -->` in `AGENTS.md`: it is copied unchanged from gentle-ai. Add to "Working inside an Infinitary task" instead. |
| Language | The report, card and pull request are in Spanish. |
| Record | The Infinitary record is read through a deleted-on-exit copy; never open it for writing. |

## The four numbers

Definitions from the approved monitoring plan. A PR counts in the week its task closed.

- **Coste por PR**: median estimated cost of merged PRs, adding the task that opened the PR, every task below it (its reviews) and the plan it was built on (`basis`). It is the pay-per-use estimate Infinitary records, not an invoice; calls without a price are counted apart (`unpriced_calls`).
- **Tiempo de ciclo**: median hours from the creation of the first task of the ticket (the plan, if any) to the merge, split into waiting to start (`wait_h`), work until the PR (`work_h`) and PR until merge (`pr_h`).
- **Tasa de aceptación**: merged PRs out of the PR tasks that closed. Dropped, cancelled, failed or replaced count as not accepted.
- **Tasa de intervención**: share of merged PRs whose task, plan or reviews got at least one interrupt, a captain message in the Crewmate tab, a captain reply in a card thread, or a captain message the first mate relayed to the task after it started. The two expected clicks, approving the plan and merging, never count.

Every number says how many PRs it rests on. With none, write `—`, never 0.

## Steps

1. **Check the query.** Run `.agents/skills/retro-semanal/test/run-test.sh`. If it fails, stop: report the failure and do not compute numbers, because `cifras.sql` or its fixture is broken.
2. **Pick the period.** It ends when your task started and begins 7 days earlier, both in Unix milliseconds (`date +%s` times 1000). Find the previous retro with the `tasks` tool (project `ADUO`, status `closed`, text `Retro semanal ADuo`). If it is older than 7 days, start the period at its creation instead, so no week is skipped. The previous period is the same length just before.
3. **Read the numbers.** Run `.agents/skills/retro-semanal/run.sh ADUO <since> <until>` for this period and again for the previous one. Each prints four sections: `pr` (one row per PR), `summary` (the four numbers and their counts), `intervention` (each event counted) and `task` (every task closed in the period with its signals).
4. **Read the previous retro.** Read its report with the `tasks` tool. Note what it changed, whether that pull request merged, and whether the numbers it targeted moved.
5. **Find repeated causes.** For each `task` row with a signal (`ci_not_green` > 0, `interventions` > 0, `child_tasks` > 0, `starts` > 1, or a close other than merged, finished or answered, such as superseded when the work moved to a stronger model), read that task with the `tasks` tool: its reports, checks and reviews, and choices. Read the timeline only for the events you need. Name the cause in one line each: a captain correction, failed checks, a review finding, an interrupt, a restart or a stronger model. A cause is repeated when the same cause appears in two or more tasks.
6. **Decide.**
   - No repeated cause: no pull request. Show a note card with the numbers and the causes seen once, and report.
   - Repeated causes: pick at most the 2 whose fix is clearest. For each, write the smallest edit to `AGENTS.md` or a `SKILL.md` that would have avoided it. Prefer sharpening an existing rule over adding a new one.
7. **Deliver.** Branch from `main`, one commit per change (`docs(agents): …` or `docs(skills): …`), push and open the pull request to `main` with `show_merge_card`. The pull request names, for each change, the cause it answers and the `#N` pull requests that show it. The four numbers come from the captain's private task record: they go on the card and in the report, never in the pull request.
8. **Report.** Your card and final report carry the retro in Spanish:
   - the period, and the four numbers with their PR counts beside last period's;
   - what the previous retro changed and whether its numbers moved;
   - each repeated cause with its task keys and PRs, and the causes seen only once;
   - the interventions counted, from the `intervention` section;
   - the pull request, or that none was needed.
   The next retro reads this report, so keep the numbers in it even when there is no pull request.

## Limits

- The intervention rule matches the host's English wording for thread replies and Crewmate-tab messages (Infinitary 0.8.13). If those phrases change, interventions stop being counted without an error; when the count is lower than what you read in step 5, say so in the report.
- A plan shared by several PRs adds its full cost to each of them.
- A merge or discard the captain types as a message, instead of clicking, counts as an intervention.
- The script reads `~/Library/Application Support/infinitary/firstmate.db`, Infinitary's record on macOS. Pass another path as the fourth argument when it lives elsewhere.
