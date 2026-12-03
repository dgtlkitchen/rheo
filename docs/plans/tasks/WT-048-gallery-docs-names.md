---
id: WT-048
title: "Gallery scene, docs, frozen names and the skill text"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-041, WT-043, WT-045]
ideas: [AQI-506, AQI-513, AQI-514, AQI-503]
---

# WT-048 · Gallery scene, docs, frozen names and the skill text

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-041, WT-043, WT-045 | AQI-506, AQI-513, AQI-514, AQI-503 |

## Goal

Leave the water modules documented and with names that never change.

## Work

- [ ] The water examples of the [catalogue](../examples.md) exist in the examples project (WT-092), one scene each, every supported water case once and copyable (TQ-22).
- [ ] Docs that follow the same stage numbers.
- [ ] The frozen names: preset ids, event names, texture and shader parameter names, added to the list of WT-001.
- [ ] A check that no part of the plugin outside the native module (WT-090) holds native code or binaries (TQ-13).
- [ ] The text of the agent skill for water work; WT-049 installs it.

## Done when

- [ ] Every accepted water case has an example in the examples project.
- [ ] The name list is complete and matches the code.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Revision R2 of interview 23 (TQ-13): the native-code check names the one native module.
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22): the gallery became the examples project.
