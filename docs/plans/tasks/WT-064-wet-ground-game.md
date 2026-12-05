---
id: WT-064
title: "Wet ground in the game: grip sources, puddle drag and wet bodies"
status: todo
stage: game
where: host game
depends_on: [WT-023, WT-063]
ideas: [AQI-110, AQI-111, AQI-112, AQI-118, AQI-321]
---

# WT-064 · Wet ground in the game: grip sources, puddle drag and wet bodies

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| game | host game | WT-023, WT-063 | AQI-110, AQI-111, AQI-112, AQI-118, AQI-321 |

## Goal

Let water, and not only rain, make the ground and the board slippery.

## Work

- [ ] Wetness sources beyond rain: splash zones around water, the ground a spill or a hydrant leaves wet, and bodies that carry water out.
- [ ] Simulation wetness as coarse integers per authored patch; it is not the GPU wet map.
- [ ] Puddles with a depth, and the film and puddle depth classes: shallow and fast, the board aquaplanes; deep, it drags. This extends the puddle slide of WT-023.
- [ ] Wet bodies: a board that leaves water slides further on grinds and its wheels grip less, for some seconds.
- [ ] Splashed pedestrians: puddle spray hits them, they react (WT-027), and it scores a little.
- [ ] Golden replays for each rule.

## Done when

- [ ] A golden replay through a deep puddle and one with a wet board on a rail.
- [ ] Grip changes only where the simulation's wetness says so, never from the picture.

## Notes

- After v1 by decision: wet ground waits for stage 2 (interview 21, 10.1).

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-05 — Retired ids dropped from `depends_on`, and references to the host game's plan made neutral (RQ-85).
