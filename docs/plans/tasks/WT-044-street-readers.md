---
id: WT-044
title: "Street readers: litter, plants, banners and mist"
status: todo
stage: water
where: ~/Repos/godot-rheo
depends_on: [WT-037, WT-092]
ideas: [AQI-023, AQI-024]
---

# WT-044 · Street readers: litter, plants, banners and mist

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| water | ~/Repos/godot-rheo | WT-037, WT-092 | AQI-023, AQI-024 |

## Goal

Let the field move the things around the water.

## Work

- [ ] A vertex-shader include that sways leaves, litter, banners and plants by the field's velocity.
- [ ] Mist and steam: small fog volumes near spray that read the field's density, only on the tiers with volumetric fog (High and up).
- [ ] It adds to the wind sway of WT-016 when stage 2 arrives; both use the same include.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-601, EX-602 ([catalogue](../examples.md)).
- [ ] A passing disturber moves litter and leaves in the demo.
- [ ] Mist is off on Low and Medium.

## Log

- 2026-12-02 — Written from the accepted water ideas after interview 21 (sign-off 10.2).
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Tiers renamed by RQ-39: no Deck tier; features gated on High stay on High and up (High, Very High, Ultra), so mist is off on Low and Medium.
