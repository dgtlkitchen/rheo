---
id: WT-081
title: "Cloud cost probe: a bare ray-march measured before WT-005"
status: todo
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-001]
ideas: [TQI-019, TQI-012]
---

# WT-081 · Cloud cost probe: a bare ray-march measured before WT-005

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-001 | TQI-019, TQI-012 |

## Goal

Measure the biggest risk first: what ray-marched clouds cost (README risk 1, WX-20, TQ-06). It builds no look (interview 20, 7.4).

## Work

- [ ] **A throwaway scene:** a CompositorEffect compute pass that ray-marches one tiling 3D noise and one 2D coverage map into a reduced-resolution texture. A sky shader composites it by screen position. There is no lighting model beyond Beer's law and one light sample.
- [ ] **A sweep at 1280×800:**
  - render scale 1/2 and 1/4;
  - 32, 64 and 96 primary steps;
  - 4 and 6 light steps;
  - with and without a 1-in-16 temporal update and reprojection.
- [ ] **Timestamps** on the main device (technical spec E11) through the bench of WT-079, with p50 and p95 per setting.
- [ ] Write down the noise texture sizes and the memory of every target.
- [ ] Check whether changing a global that the sky shader reads triggers a refresh of the sky's radiance (spec §15.3), and write the result down.

## Done when

- [ ] A table of cost per setting on the Mac, with the settings that fit the 1.8 ms cloud share of TQ-02 if the Mac were the target, is written in this file.
- [ ] The Deck columns read "not run: no machine (TQ-05)".
- [ ] WT-005 has a starting setting from this table.

## Notes

- WT-005 starts from this task's table, so stage 1 waits for it. The code is not merged.

## Log

- 2026-12-03 — Written after interview 23 (TQ-06).
- 2026-12-03 — Revision R1 of interview 23 (TQ-06): note fixed: WT-005 waits for this probe.
