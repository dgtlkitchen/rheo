---
id: WT-096
title: "Ground mist: a flat mist layer that bodies stir and part"
status: todo
stage: gas
where: ~/Repos/godot-rheo
depends_on: [WT-035, WT-066, WT-067]
ideas: [TQI-039]
---

# WT-096 · Ground mist: a flat mist layer that bodies stir and part

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| gas | ~/Repos/godot-rheo | WT-035, WT-066, WT-067 | TQI-039 |

## Goal

Let mist lie on the ground and part around whatever moves through it (TQ-23). Today gas is only upright cards (FQ-01).

## Work

- [ ] A flat gas layer in the follow window or a flat container: density and velocity on the ground plane, stirred by the shared disturbers.
- [ ] Drawn as a thin ray-marched layer over the ground, with self-shadow from one light and an unlit tier, under the caps of spec §7.
- [ ] It blends with the weather fog (WT-018) so the two never double up.
- [ ] It works on the Deck preset with volumetric fog off.
- [ ] Examples EX-302 and EX-303.

## Done when

- [ ] EX-302 and EX-303 run and pass their image tests.
- [ ] EX-303 holds its cost on each tier; the Deck figure reads "not run: no machine (TQ-05)".

## Log

- 2026-12-03 — Written after revision R5 of interview 23 (TQ-22 to TQ-25).
