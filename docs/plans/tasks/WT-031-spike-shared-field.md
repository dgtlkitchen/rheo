---
id: WT-031
title: "Spike: the shared field on Metal and the Deck profile"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-001, WT-079]
ideas: [AQI-516, AQI-001, AQI-002, AQI-013, AQI-017, AQI-019, FQI-008, TQI-006, TQI-012, TQI-031, TQI-033]
---

# WT-031 · Spike: the shared field on Metal and the Deck profile

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-001, WT-079 | AQI-516, AQI-001, AQI-002, AQI-013, AQI-017, AQI-019, FQI-008, TQI-006, TQI-012, TQI-031, TQI-033 |

## Goal

Prove the field core on our weakest targets and measure it, before anything is built on it.

## Work

- [ ] A throwaway demo scene: a follow window that moves in whole-cell steps and shifts its content, so marks stay fixed in the world.
- [ ] The three solver layers as compute kernels on the main rendering device: ripples, velocity, and a shallow-water patch. The textures reach materials through `Texture2DRD`.
- [ ] Three readers: a water surface, an opaque wet-ground material and a particle shader.
- [ ] A scripted disturber at skate speed (10 to 15 m/s) to find the window size, the cell size and whether the window must lead the anchor.
- [ ] Run it on Apple Silicon (Metal), on Vulkan, on D3D12 and on the Deck profile. Check every texture format at start-up.
- [ ] Measure field cost and reader cost apart at 128², 256² and 512², at full and half step rate.
- [ ] One upright gas container with buoyancy and a ray-marched smoke card beside the water field: sim and drawing cost apart, with the card small and filling the screen (FQ-03).
- [ ] Every figure comes from timestamps on the main device through the bench of WT-079 (technical spec E11). Wall clock around a submit is not a figure.
- [ ] Try the formats of spec §5.3 and the pressure iterations per tier; report the divergence left after n iterations.
- [ ] **Pressure method (TQ-16):** beside the red-black relaxation, build a warm-started separable filter step with filters we fit ourselves from the published Poisson filters (research 13, public sources). Compare GPU time, divergence after 1 and after k still steps, and the leak through a kerb and a bench one and two cells thick (spec §5.3.1).
- [ ] **Measured options (TQ-18):** pressure on a half-resolution grid on Deck and Low; downhill flow from the `GRND` slope; the cheap floater mode on the Deck (height from the field, no vertical inertia). Each against its full version, cost and look.
- [ ] Measure against the shares of TQ-02: field 1.0 ms, water 1.2 ms, gas 0.9 ms.
- [ ] Only the Mac exists (TQ-05): the Vulkan, D3D12 and Deck-profile rows read "not run: no machine".

## Done when

- [ ] A cost table per grid size and tier, with the Deck figure set against the 14 ms frame (render §3).
- [ ] A written answer: window size, cell size, grid size per tier, and whether compute holds on all three back ends.
- [ ] If compute fails or is too slow somewhere, the parked ideas AQI-018 (a second back end) and AQI-020 (a floor tier with no solver) go back to the user.
- [ ] The sum of water and gas on the Deck profile is brought to the user as a new interview round, which decides what gives way if it does not fit (FQ-07).
- [ ] The written answer names which back ends ran and which did not (TQ-05).
- [ ] A per-tier answer for the pressure method, half-resolution pressure, downhill flow and the cheap floater mode, each with its figure and a before-and-after capture. An option is adopted only where it saves cost with no visible loss.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Widened to one gas container after interview 22 (FQ-03, FQ-07).
- 2026-12-03 — Technical edits after interview 23 (TQ-02, TQ-05): timestamps, formats, shares, Mac-only evidence.
- 2026-12-03 — Technical edits after revision R3 of interview 23 (TQ-16 to TQ-18), from the source study (research 13).
