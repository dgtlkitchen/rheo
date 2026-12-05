---
name: rheo-plan
description: How Rheo's plan documents work - research, ideas, interviews (decision logs), ACCEPTED/DISCARDED ledgers, tasks (WT-nnn), the technical spec, the examples catalogue and the layout - with their id prefixes, the order of authority, how to log a decision or revision, and how to update a task file. Read before editing anything under docs/, running an interview, or changing a decision.
---

# Rheo plan

Plan root: [docs/plans/README.md](../../../docs/plans/README.md). Decision logs: `docs/interviews/20` to `24`.

## The flow

```
research/  ->  ideas/  ->  interview  ->  ACCEPTED.md | DISCARDED.md  ->  tasks/
```

- **Research** (`docs/plans/research/NN_*.md`) records what others do. It is historical: never rewrite a claim; add a correction section instead. Mark claims not read at the source `[unverified]`.
- **Ideas** (`docs/plans/ideas/NN_*.md`) are a table per file: id, idea, source, status (`accepted (XQ-nn)`, `accepted-later`, `discarded`, `merged into …`).
- **Interviews** (`docs/interviews/NN_*.md`) are the decision logs. A decision is made only with the user, through the question tool.
- **Ledgers:** every idea that has been worked through gets a row in `ACCEPTED.md` or `DISCARDED.md`, with its reason and the round that decided it.
- **Tasks** (`docs/plans/tasks/WT-nnn-slug.md`; done ones are in `tasks/done/`) are written only from accepted ideas, and name the ideas they build.

## Ids (never reused, never renumbered)

| Prefix | Meaning | Lives in |
|---|---|---|
| `R0n`, `R1n` | Research file | `research/` |
| `WI-`, `AQI-`, `FQI-`, `TQI-` | Ideas (weather, water, gas/fire/sky, technical) | `ideas/` |
| `WX-`, `AQ-`, `FQ-`, `TQ-`, `RQ-` | Agreed decisions | interviews 20, 21, 22, 23, 24 |
| `WT-nnn` | Task (retired ids are listed in the plan README) | `tasks/`, `tasks/done/` |
| `EX-nnn` | Example scene | [examples.md](../../../docs/plans/examples.md), `examples/`, `docs/examples/` |
| `E1`…, `G1`… | Engine facts, gaps | technical spec §1, §15.2 |

**Order of authority:** an agreed decision beats the [technical spec](../../../docs/plans/technical_spec.md), which beats a task's wording. [repository_layout.md](../../../docs/plans/repository_layout.md) is binding for paths (RQ-31).

## Changing a decision

1. **Log it first** in the interview that owns the decision. Append a round or revision (`## Revision Rn`) with:
   - the question table: `# | Question | Options | Recommendation | Answer`;
   - the user's answer **verbatim**;
   - a **Reading**;
   - new ids under "Agreed".
   - Never edit the earlier rounds.
2. **Update, in this order:** the ledgers (ACCEPTED/DISCARDED), the idea status, the spec, the plan README's summary tables, then every affected task, each with a Log line.
3. **List every file you changed** under "Applied edits" in the interview.
4. **Consumers:** never write a consuming project's name, paths, task ids or plan into this repository, and never edit its repository from here (RQ-85).

## Interview format (as in 20 to 24)

- **Header:** a status line, "Builds on", the user's brief verbatim, "Checked before the questions" (facts with evidence tags).
- **Rounds:** each round has "Facts used", the question table, then "Reading". At most four questions per question-tool call, two to four options each, the recommended option first and labelled "(Recommended)".
- **Ending:** "Agreed (signed off …)" with the ids, then "Applied edits".

## Task files

- **Frontmatter:** `id`, `title`, `status` (`todo`, `in_progress`, `in_review`, `blocked`, `done`), `stage`, `where` (`rheo` or `host game`), `depends_on`, `ideas`.
- **Sections:** Goal, Work (checkboxes), Done when (checkboxes, including the example ids the module builds, TQ-25), Notes, and a Log of dated lines (`- 2026-12-03 — what changed (ids).`).
- **Your own task:** set the status and Log, and tick boxes with evidence (AGENTS.md, "How a task runs").
- **Other tasks:** never edit another task's file, or the README task table, unless the change is a plan edit you were asked to make.

## Style

- Short declarative sentences in plain English. Cite ids for every claim (`(TQ-13)`, `spec §5.3`).
- Evidence tags: `[M1]` (run by us on the Mac), `[API]`, `[R09]`, `[unverified]`, `[target]`.
- Dates are absolute (`2026-12-03`), never "today" or "last week".
- Never copy wording, names or numbers from `references/` or third-party products into the plan (clean room).
