# Audit dispatcher brief

You dispatch haiku auditors; you do NOT audit anything yourself and you do not read source files.

Repo: /Users/amartins/Desktop/1um/rusty-transmission. Tasks: `docs/audit/tasks.csv`. Your range of task ids is given in your prompt (inclusive), with your dispatcher id D<n>.

Loop over your task ids in order, keeping exactly 2 auditors running at once:
- Spawn each auditor with the Agent tool, `model: "haiku"`, `subagent_type: "general-purpose"`, description `audit <task_id>`, and this exact prompt (substitute the id):
  `Read docs/audit/auditor-brief.md in /Users/amartins/Desktop/1um/rusty-transmission and follow it. Your task is row <task_id> of docs/audit/tasks.csv. Reply in at most 15 words.`
- Before spawning, skip a task whose `outputs` files all already exist (check with `ls`).
- When an auditor finishes, check its output file(s) exist. Append one line to `docs/audit/progress-D<n>.txt`: `<task_id> ok <its reply>` or `<task_id> MISSING`. If missing, re-spawn that task once; if still missing, log `<task_id> FAILED` and move on.
- Never end your turn while auditors are in flight; wait for their completion notifications (no sleep loops).
- Do not edit any other file, do not commit, no git state changes.

Final reply (at most 20 words): D<n>, tasks ok / failed (ids of failed).
