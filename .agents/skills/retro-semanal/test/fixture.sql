-- A small record in the shape of Infinitary's published views (0.8.13), with
-- the event kinds and host wording a real ADuo week produced. Times are Unix
-- milliseconds from B = 1796320000000; one hour is 3600000.
-- The period under test is [B, B + 24 h).
CREATE TABLE v_tasks_v1 (task_id TEXT, key TEXT, project_key TEXT, parent_id TEXT,
  title TEXT, closed_reason TEXT, created_at INTEGER, started_at INTEGER,
  closed_at INTEGER, basis TEXT);
CREATE TABLE v_task_events_v1 (task_id TEXT, key TEXT, at INTEGER, kind TEXT, text TEXT);
CREATE TABLE v_usage_v1 (task_id TEXT, cost REAL);

INSERT INTO v_tasks_v1 VALUES
  -- t1: the plan; no PR of its own.
  ('t1', 'T-1', 'T', NULL, 'Plan', 'answered', 1796320000000, 1796320000000, 1796323600000, NULL),
  -- t2: built on the plan, merged; t3 is its review.
  ('t2', 'T-2', 'T', NULL, 'Build', 'merged', 1796323600000, 1796325400000, 1796332600000, 'T-1'),
  ('t3', 'T-3', 'T', 't2', 'Review', 'answered', 1796329000000, 1796329000000, 1796330800000, NULL),
  -- t4: a PR that was discarded after red checks.
  ('t4', 'T-4', 'T', NULL, 'Discarded', 'discarded', 1796334400000, 1796334400000, 1796341600000, NULL),
  -- t5: a merged PR with no intervention.
  ('t5', 'T-5', 'T', NULL, 'Clean', 'merged', 1796341600000, 1796343400000, 1796348800000, NULL),
  -- t7: filed, then started later by a captain message; never a PR.
  ('t7', 'T-7', 'T', NULL, 'Queued', 'cancelled', 1796350000000, 1796357200000, 1796360000000, NULL),
  -- t6: merged after the period ends.
  ('t6', 'T-6', 'T', NULL, 'Later', 'merged', 1796400000000, 1796400000000, 1796428000000, NULL),
  -- o1: another project in the same period.
  ('o1', 'O-1', 'O', NULL, 'Other', 'merged', 1796320000000, 1796320000000, 1796330000000, NULL);

INSERT INTO v_task_events_v1 VALUES
  ('t1', 'T-1', 1796320000010, 'ask', 'Plan the monitoring'),
  ('t1', 'T-1', 1796321800000, 'steered', 'The captain replied in the thread on your card. Do the work their words need first'),
  ('t1', 'T-1', 1796323600000, 'card_resolved', 'card "Plan": aprobar'),
  ('t2', 'T-2', 1796323600017, 'ask', 'Plan the monitoring'),
  ('t2', 'T-2', 1796327200000, 'ask', '14'),
  ('t2', 'T-2', 1796327300000, 'steered', 'The captain chose "Abrir la PR" on card card-x.'),
  ('t2', 'T-2', 1796332600000, 'card_resolved', 'card "Merge": merge'),
  ('t2', 'T-2', 1796332600000, 'steered', 'The captain opened the pull request by hand: number 14'),
  ('t2', 'T-2', 1796329000000, 'ci', 'CI pending on PR #14 head abc'),
  ('t2', 'T-2', 1796330800000, 'ci', 'CI green on PR #14 head abc'),
  ('t2', 'T-2', 1796332600000, 'merged', 'Merged #14 on GitHub.'),
  ('t4', 'T-4', 1796334400005, 'ask', 'Try something'),
  ('t4', 'T-4', 1796334400010, 'dispatched', 'crewmate 4 started on anthropic-claude/claude-sonnet-5-5'),
  ('t4', 'T-4', 1796336200000, 'dispatched', 'crewmate 4 started on anthropic-claude/claude-sonnet-5-5'),
  ('t4', 'T-4', 1796338000000, 'pr_opened', 'opened PR #15'),
  ('t4', 'T-4', 1796339800000, 'ci', 'CI red on PR #15 head def'),
  ('t4', 'T-4', 1796339000000, 'steered', 'The captain typed this to you in your task''s Crewmate tab, where they read your session as you work.'),
  ('t4', 'T-4', 1796340000000, 'interrupted', 'interrupt requested'),
  ('t4', 'T-4', 1796340000016, 'interrupted', 'interrupt requested'),
  ('t7', 'T-7', 1796350000005, 'ask', 'Queue this'),
  ('t7', 'T-7', 1796357200005, 'ask', 'Start it now'),
  ('t5', 'T-5', 1796341600005, 'ask', 'Clean change'),
  ('t5', 'T-5', 1796345200000, 'pr_opened', 'opened PR #16'),
  ('t5', 'T-5', 1796348800000, 'merged', 'Merged #16 on GitHub.'),
  ('t6', 'T-6', 1796420000000, 'ci', 'CI green on PR #17 head ghi'),
  ('t6', 'T-6', 1796428000000, 'merged', 'Merged #17 on GitHub.'),
  ('o1', 'O-1', 1796325000000, 'merged', 'Merged #1 on GitHub.');

INSERT INTO v_usage_v1 VALUES
  ('t1', 2.00), ('t2', 5.00), ('t2', 1.25), ('t3', 0.75),
  ('t4', 3.00), ('t4', NULL), ('t5', 4.00), ('t6', 100.00), ('o1', 50.00);
