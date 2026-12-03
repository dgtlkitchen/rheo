---
id: WT-032
title: "Spike: the water look"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-031]
ideas: [AQI-515, AQI-201, AQI-202]
---

# WT-032 · Spike: the water look

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-031 | AQI-515, AQI-201, AQI-202 |

## Goal

Get the user's OK on how water looks before the surface shader is built.

## Work

- [ ] One fountain basin, one patch of harbour and one splash in the game's art style (render §1): readable shapes, bold foam lines, a colour ramp by depth.
- [ ] Real depth inside Godot's transparent pass: refraction through the screen texture, reflections from a probe and the sky, no screen-space reflections.
- [ ] The same scene once under the X-ray grade (render §4), and once on the Deck profile.
- [ ] Screenshots and a short capture go to a temporary folder, never into the repository.

## Done when

- [ ] The user has approved the look or said what to change.
- [ ] The cost of the surface on the Deck profile is written down.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
