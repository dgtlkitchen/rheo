---
id: WT-005
title: "Ray-marched volumetric clouds from one cloud map"
status: todo
stage: stage 1
where: ~/Repos/godot-rheo
depends_on: [WT-002, WT-004, WT-081, WT-092]
ideas: [WI-125, WI-127, WI-128, WI-119, WI-121, WI-301, WI-310, WI-620, WI-621, WI-622]
---

# WT-005 · Ray-marched volumetric clouds from one cloud map

| Stage | Where | Depends on | Ideas |
|---|---|---|---|
| stage 1 | ~/Repos/godot-rheo | WT-002, WT-004, WT-081, WT-092 | WI-125, WI-127, WI-128, WI-119, WI-121, WI-301, WI-310, WI-620, WI-621, WI-622 |

## Goal

Build the clouds: ray-marched on every preset, no 2D fallback (WX-20).

## Work

- [ ] One cloud map that is a pure function of time and seed (cover, density, type), moved by the global wind. The wind is one function of place and time, written for shaders and for script, with a test that both agree.
- [ ] A ray-march in a compute pass (`CompositorEffect`) with reduced resolution and accumulation over frames; a history reset and warm-up after a time jump.
- [ ] A cheap version of the clouds in the sky's ambient-light pass with a stepped refresh, so ambient light and reflections follow the clouds.
- [ ] One overcast value that dims the sun, greys the ambient light and softens shadows.
- [ ] **Measure first:** cost in milliseconds on the Deck profile at 800p against step count and resolution, reported before the look is polished.
- [ ] Start from the settings table of WT-081.
- [ ] The compute pass writes the clouds into a reduced-resolution texture that the sky shader samples by screen position. History resets on a seek, a cut and a time jump (technical spec §6).
- [ ] If WT-081 did not settle it: check whether a changed global refreshes the sky's radiance.
- [ ] **Layers (WX-28):** the ray marches several cloud layers in order, each with its own altitude band, map channel or loop, and cross-section profile; the cloud shadow map takes all of them into account.
- [ ] **Style interface (WX-29):** density, shading and an optional conservative bound are GLSL functions against an interface Rheo defines, compiled into the compute passes. Without a bound, skipping is off for that style and the budget view reports it.
- [ ] **Two built-in styles (WX-30):** the physically based style and a painted, anime-style style, both written against the interface. Generic names only.
- [ ] Read [research 14](../research/14_unreal_volumetric_clouds.md) section 4 before starting; implementers never open the Unreal checkout.

## Done when

- [ ] Its examples run in the examples project (WT-092) and pass their image tests: EX-103 ([catalogue](../examples.md)).
- [ ] Clouds render from clear to overcast in the demo scene, at street level and from a rooftop, with no smearing at skate speed.
- [ ] The measured Deck cost is written in this file. If it does not fit the 14 ms frame (render §3), the user decides what happens next; no fallback is built in advance.
- [ ] The cloud cost on the Mac is written beside the cloud share of TQ-02 (1.8 ms). The Deck column reads "not run: no machine (TQ-05)".
- [ ] EX-106 runs and passes its image test: the painted style, plus a project style shader loaded through the interface.

## Log

- 2026-12-02 — Written from the accepted ideas after interview 20 (sign-off 11.3).
- 2026-12-03 — Interview 22 (FQ-04): the cloud map gets its shapes from baked fluid loops in WT-065. Keep the map source replaceable.
- 2026-12-03 — Technical edits after interview 23 (TQ-02, TQ-05, TQ-06): the probe's numbers, the cloud share, Mac-only evidence.
- 2026-12-03 — Edits after revision R5 of interview 23 (TQ-22 to TQ-25): its examples from the examples catalogue.
- 2026-12-03 — Interview 20 revision R2 (WX-28 to WX-30): layered clouds, custom style shaders, a painted style with EX-106. Design study: research 14 (clean room, inspired by Unreal's cloud renderer).
- 2026-12-03 — Interview 23 revision R7 (TQ-27): the Unreal study is clean room; build from research 14 and public material only, credit Unreal's cloud renderer as the inspiration.
- 2026-12-03 — WT-081 measured the probe (WT-081 "Results"). Starting setting: 1/2 scale, 1-in-4 update, step cap 64 scaled with traced length, cloud shadow map refreshed in 8 slices (compare 4 marched light steps in overcast), map-bound, geometry and horizon skips, early exit at T < 0.01, 128³ R8 pre-combined noise moved by the flow. M1 (MoltenVK, relative, p50): 0.92 ms overcast with 8 slices, 1.89 ms overcast with full shadow refresh (does not fit 1.8 ms), 0.55 ms in broken cover (a nearly empty sky, so not a typical load); Deck not run: no machine (TQ-05). A changed global never refreshes the sky's radiance, while a sky material uniform does, so the stepped ambient refresh can set a uniform. Whether light changes refresh it was not tested. With frames uncapped, the in-callback timestamp pairs are invalid on 4.7.2 with MoltenVK; with vsync on they look valid, but the M1's GPU clock varies. The budget view must handle both (WT-081 Findings 1 and 2).
- 2026-12-03 — Decision by the user (relayed from the WT-081 session): "Use the sliced shadow map as WT-005's default." The default light method is the cloud shadow map refreshed in 8 slices (WT-081: 0.92 ms overcast on the M1, relative). 4 marched light steps stay a measured alternative.
