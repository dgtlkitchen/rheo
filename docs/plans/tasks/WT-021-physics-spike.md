---
id: WT-021
title: "Spike: how much wind and how little grip"
status: todo
stage: game
where: host game
depends_on: []
ideas: [WI-416]
---

# WT-021 · Spike: how much wind and how little grip

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| game | host game | — | WI-416 |

## Goal

Find the limits before any weather physics is built.

## Work

- [ ] A test scene: the skater and the ragdoll under falling friction and rising wind drag, on flat ground, stairs and a gap.
- [ ] Find the range where it still looks right and stays fun; record the values.
- [ ] Check the solver cost of drag on a ragdoll and on light props.

## Done when

- [ ] A written result with clips and a value range for grip and wind force.
- [ ] The user approves the range.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-05 — Retired ids dropped from `depends_on`, and references to the host game's plan made neutral (RQ-85).
