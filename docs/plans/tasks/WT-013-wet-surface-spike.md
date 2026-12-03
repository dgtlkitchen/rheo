---
id: WT-013
title: "Spike: wet surfaces as a screen-space pass"
status: todo
stage: stage 2
where: ~/Repos/godot-rheo
depends_on: [WT-012]
ideas: [WI-210, WI-209]
---

# WT-013 · Spike: wet surfaces as a screen-space pass

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 2 | ~/Repos/godot-rheo | WT-012 | WI-210, WI-209 |

## Goal

Find out whether a full-screen pass can make surfaces look wet under Forward+ with no material edits (WX-21).

## Work

- [ ] Build the pass in a throwaway scene with standard materials: darken by guessed porosity, gloss up, respect cover.
- [ ] Compare with the same scene using a shader include on converted materials.
- [ ] Measure both on the Deck profile.

## Done when

- [ ] A written result with screenshots and costs, and a recommendation.
- [ ] The user picks: the pass, or the fallback (include, puddle decals, material registry).

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
