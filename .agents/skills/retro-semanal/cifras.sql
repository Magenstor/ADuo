-- The four numbers of the weekly retro, read only from Infinitary's published
-- record views (v_tasks_v1, v_task_events_v1, v_usage_v1). The views are the
-- app's stable contract; the tables under them migrate between versions.
--
-- Parameters (set by run.sh): :project (project key, e.g. ADUO), :since and
-- :until (Unix time in milliseconds, half-open period [since, until)).
-- All times in the record are Unix milliseconds.

-- A task "had a PR" when the record shows the PR opened, its checks or its
-- merge. pr_opened alone is not enough: a PR opened by hand on the forge and
-- taken over by the task leaves only ci and merged events.
CREATE TEMP TABLE prs AS
SELECT
  t.task_id,
  t.key,
  t.title,
  t.closed_reason,
  t.created_at,
  t.started_at,
  t.closed_at,
  (SELECT MIN(e.at) FROM v_task_events_v1 e
    WHERE e.task_id = t.task_id AND e.kind IN ('pr_opened', 'ci')) AS pr_at,
  (SELECT MAX(e.at) FROM v_task_events_v1 e
    WHERE e.task_id = t.task_id AND e.kind = 'merged') AS merged_at,
  (SELECT b.task_id FROM v_tasks_v1 b
    WHERE b.key = t.basis OR b.task_id = t.basis LIMIT 1) AS basis_id,
  (SELECT b.created_at FROM v_tasks_v1 b
    WHERE b.key = t.basis OR b.task_id = t.basis LIMIT 1) AS basis_created_at
FROM v_tasks_v1 t
WHERE t.project_key = :project
  AND t.closed_at >= :since AND t.closed_at < :until
  AND EXISTS (SELECT 1 FROM v_task_events_v1 e
    WHERE e.task_id = t.task_id AND e.kind IN ('pr_opened', 'ci', 'merged'));

-- A PR's family: its task, every task below it (reviews are children of the
-- task they review) and the plan it was built on. Only the PR task's own
-- descendants are walked: the plan's children are usually sibling pieces with
-- PRs of their own.
CREATE TEMP TABLE fam AS
WITH RECURSIVE down(root, id) AS (
  SELECT task_id, task_id FROM prs
  UNION
  SELECT d.root, c.task_id FROM down d JOIN v_tasks_v1 c ON c.parent_id = d.id
)
SELECT root, id FROM down
UNION
SELECT task_id, basis_id FROM prs WHERE basis_id IS NOT NULL;

-- A captain intervention: an interrupt, a message in the Crewmate tab, a reply
-- in a card's thread, or a message the first mate relayed to the task after it
-- started. The ask that files a task, and the message that starts a queued one,
-- land within milliseconds of its creation or start, so only asks more than a
-- minute after the start count. Each stop of a running turn writes two
-- identical interrupted rows (on request and when the turn aborts), so a second
-- one within a minute of the first is the same interrupt. Approve and merge
-- clicks are card_resolved events and never count. The steered phrases are the
-- host's own English wording for thread replies and Crewmate-tab messages
-- (Infinitary 0.8.13); if it changes, these stop matching.
CREATE TEMP TABLE captain_events AS
SELECT e.task_id, e.key, e.at, e.kind,
       replace(substr(e.text, 1, 120), char(10), ' ') AS text
FROM v_task_events_v1 e
JOIN v_tasks_v1 owner ON owner.task_id = e.task_id
WHERE (e.kind = 'interrupted' AND NOT EXISTS (
          SELECT 1 FROM v_task_events_v1 p
          WHERE p.task_id = e.task_id AND p.kind = 'interrupted'
            AND p.at < e.at AND p.at >= e.at - 60000))
   OR (e.kind = 'steered' AND (e.text LIKE 'The captain replied in the thread%'
                            OR e.text LIKE 'The captain typed this to you%'))
   OR (e.kind = 'ask' AND e.at > COALESCE(owner.started_at, owner.created_at) + 60000);

CREATE TEMP TABLE inter AS
SELECT f.root, c.key, c.at, c.kind, c.text
FROM fam f JOIN captain_events c ON c.task_id = f.id;

CREATE TEMP TABLE pr_rows AS
SELECT
  p.key,
  p.title,
  CASE WHEN p.merged_at IS NOT NULL OR p.closed_reason = 'merged'
       THEN 1 ELSE 0 END AS merged,
  p.closed_reason,
  (SELECT ROUND(SUM(u.cost), 2) FROM fam f JOIN v_usage_v1 u ON u.task_id = f.id
    WHERE f.root = p.task_id) AS cost_usd,
  (SELECT COUNT(*) FROM fam f JOIN v_usage_v1 u ON u.task_id = f.id
    WHERE f.root = p.task_id AND u.cost IS NULL) AS unpriced_calls,
  ROUND((p.merged_at - COALESCE(p.basis_created_at, p.created_at)) / 3600000.0, 2) AS cycle_h,
  ROUND((p.started_at - COALESCE(p.basis_created_at, p.created_at)) / 3600000.0, 2) AS wait_h,
  ROUND((p.pr_at - p.started_at) / 3600000.0, 2) AS work_h,
  ROUND((p.merged_at - p.pr_at) / 3600000.0, 2) AS pr_h,
  (SELECT COUNT(*) FROM inter i WHERE i.root = p.task_id) AS interventions
FROM prs p;

-- 1. One row per PR whose task closed in the period.
SELECT 'pr' AS section, * FROM pr_rows ORDER BY key;

-- 2. The four numbers. Cost and cycle are medians over merged PRs; acceptance
-- is merged over closed PR tasks; intervention is the share of merged PRs with
-- at least one intervention. Every number names how many PRs it rests on; with
-- none it is NULL, which the report writes as a dash, never as 0.
WITH merged AS (SELECT * FROM pr_rows WHERE merged = 1),
cost AS (
  SELECT cost_usd AS x, ROW_NUMBER() OVER (ORDER BY cost_usd) AS rn,
         COUNT(*) OVER () AS n
  FROM merged WHERE cost_usd IS NOT NULL
),
cycle AS (
  SELECT cycle_h AS x, ROW_NUMBER() OVER (ORDER BY cycle_h) AS rn,
         COUNT(*) OVER () AS n
  FROM merged WHERE cycle_h IS NOT NULL
)
SELECT
  'summary' AS section,
  (SELECT ROUND(AVG(x), 2) FROM cost WHERE rn IN ((n + 1) / 2, (n + 2) / 2)) AS cost_median_usd,
  (SELECT COUNT(*) FROM cost) AS cost_n,
  (SELECT ROUND(AVG(x), 2) FROM cycle WHERE rn IN ((n + 1) / 2, (n + 2) / 2)) AS cycle_median_h,
  (SELECT COUNT(*) FROM cycle) AS cycle_n,
  (SELECT ROUND(100.0 * SUM(merged) / COUNT(*), 1) FROM pr_rows) AS acceptance_pct,
  (SELECT COUNT(*) FROM pr_rows) AS acceptance_n,
  (SELECT ROUND(100.0 * SUM(interventions > 0) / COUNT(*), 1) FROM merged) AS intervention_pct,
  (SELECT COUNT(*) FROM merged) AS intervention_n;

-- 3. Each intervention counted, so the report can show what it rests on.
SELECT 'intervention' AS section, r.key AS pr_task, i.key AS on_task,
       i.at, i.kind, i.text
FROM inter i JOIN prs r ON r.task_id = i.root
ORDER BY r.key, i.at;

-- 4. Every task of the project closed in the period, PR or not, with the
-- signals the retro reads for repeated causes. A task started more than once
-- was restarted; work moved to a stronger model continues in a new task and
-- the old one closes as superseded.
SELECT 'task' AS section, t.key, t.title, t.closed_reason,
  (SELECT COUNT(*) FROM v_task_events_v1 e WHERE e.task_id = t.task_id
     AND e.kind = 'ci' AND e.text NOT LIKE 'CI green%'
     AND e.text NOT LIKE 'CI pending%') AS ci_not_green,
  (SELECT COUNT(*) FROM captain_events c WHERE c.task_id = t.task_id) AS interventions,
  (SELECT COUNT(*) FROM v_tasks_v1 c WHERE c.parent_id = t.task_id) AS child_tasks,
  (SELECT COUNT(*) FROM v_task_events_v1 e WHERE e.task_id = t.task_id
     AND e.kind = 'dispatched') AS starts
FROM v_tasks_v1 t
WHERE t.project_key = :project
  AND t.closed_at >= :since AND t.closed_at < :until
ORDER BY t.key;
