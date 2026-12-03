---
id: WT-053
title: "The splash event, the big splash and soft landings"
status: moved
stage: water game
where: ~/Repos/meat-bones-n-boards-game
depends_on: [WT-050, WT-085]
ideas: [AQI-116, AQI-117, AQI-126, TQI-026]
---

# WT-053 · The splash event, the big splash and soft landings

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water game | ~/Repos/meat-bones-n-boards-game | WT-050, WT-085 | AQI-116, AQI-117, AQI-126, TQI-026 |

> **Moved to the game plan as [WP-3013](../../../../meat-bones-n-boards-game/docs/plans/mbnb-v1/injury_scoring/tasks/WP-3013-splash-event.md) (TQ-24).** This id is retired and never reused. The file stays as the source the game task links to; WP-3013 is the live task. Do not work from this file.

## Goal

Give every water entry one event that score, sound, particles and camera hang on.

## Work

- [ ] Surface crossings come from the plugin's water volume rules (WT-085) with speed, angle, mass, the part under water and a cooldown. The game turns each into one splash event with a size class.
- [ ] `special:big_splash` from the largest splash event of the wipeout (a world §5 revision).
- [ ] Soft landing: impact damage is scaled down in deep water by depth, and not at all in wade-class water. This is a revision of the injury rules (interview 03).
- [ ] The event feeds the plugin's splash kit and the audio.
- [ ] The size class, big splash and soft landing are game-only rules (technical spec §8.3) in integer GDScript under `game/sim/`. Splash events also go to the cosmetic event track (WT-083).

## Done when

- [ ] A golden replay with a big splash and a soft landing.
- [ ] A test shows a dive into deep water breaks fewer bones than the same fall onto the quay.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Technical edits after interview 23 (TQ-04): native SplashDetector.
- 2026-12-03 — Revision R1 of interview 23 (TQ-11): crossings from the plugin; splash scoring stays in the game.
- 2026-12-03 — Moved to the game plan as WP-3013 by its orchestrator (TQ-24); id retired here.
