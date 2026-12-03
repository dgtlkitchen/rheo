# Godot MCP Tool Reference

**Catalog trim, 2026-11-30:** the server now advertises 30 tools. See [inline-execution.md](inline-execution.md) for the list and for the inline GDScript route that replaces the rest.
The sections below are a historical record of the earlier 278-tool catalog. The descriptors and handlers of 251 of those tools were deleted on 2026-11-30.

Before the trim Godot MCP exposed 278 tools, including 17 physics, 16 audio, and 16 input tools. Access labels follow the registered MCP readOnlyHint annotation.

A read-only label means the tool reports state without intentional mutation. All other tools require mutation review and task-specific authorization.

## Native UI Additions, 2026-09-09

Godot 4.7.2 and Node 24 exposed these six tools in the isolated 278-tool catalog.

| Tool | Access | Contract |
| --- | --- | --- |
| `theme_apply` | Mutation | Preview up to 128 native item, variation, or default operations. Apply requires `expected_content`. Save separately. |
| `theme_inspect` | Read-only | Bounded native items, effective expected values, Resource identities, and font probes. Fallback provenance remains qualified. |
| `ui_apply_theme_overrides` | Mutation | Preview up to 64 local set/remove operations. Apply requires the returned scene `guard` as `expected`. Undo preserves references. |
| `ui_inspect_runtime` | Read-only | Exact root/viewport scope, fixed native sections, content pages, and AnimationTree playback getters. No arbitrary getters or inspection scripts. |
| `ui_observe_runtime` | Read-only | Requires current game identity. Arms fixed receiver coverage before input. Retains process/post-draw samples and native recipient events. |
| `ui_probe_responsive` | Mutation | Requires current game identity and resize authorization. At most six cases. Locale changes require separate authorization. |

New-tool complete MCP results have a 256 KiB UTF-8 ceiling, including SDK metadata and duplicated text/structured content.
UI operations use `runtime_get_operation` and `runtime_cancel_operation` with both `operation_id` and `game_instance`.
Responsive case Controls refer to top-level target identities by `target_id`. The result retains every case outcome and conditional restoration evidence.
The four-operation registry supports concurrent UI observation, input, responsive probes, and ordinary signal observation.
An observer reports dropped records and topology changes. Missing events cannot prove action counts or input interception.
Embedded or externally sized Windows return `UNSUPPORTED`. SubViewport size/locale sweeps passed native checks.
Native GUI geometry differs from visual-only motion. Screenshots establish rendered state, not presentation latency or universal smoothness.

`resource_create` accepts structural `script_path` previews without loading or constructing the Script.
Apply requires `authorize_script_execution:true` and the preview source hash. Stale cached source rejects before native reload.
`node_set_property` and `resource_set_property` accept Script-constrained Resource values with the same explicit authorization, including native inheritance.
Script objects and default scene/property admission remain unchanged. Script execution is unsandboxed and unsafe to retry after uncertain publication.
Native null local Resource overrides remain unsupported. Use explicit removal for fallback.
Existing `scene_history` rejects scripted typed collections. Native undo evidence does not extend that route.

## Scene Expansion, 2026-09-06

The earlier scene expansion exposed the 38 additions below within its 233-tool catalog.
The separate `ui_` module owns Control and Container layout.
All 38 additions returned successful registered HTTP responses. Native domain fixtures supplement preview-only catalog checks.
The user removed `lighting_prepare_bake`. Lighting configuration remains available; the native-menu engine defect remains separate.

| Tool | Access |
| --- | --- |
| `analysis_scene_budget` | Read-only |
| `analysis_validate_scene` | Read-only |
| `batch_edit_scenes` | Mutation |
| `csg_convert_to_mesh` | Mutation |
| `curve_apply` | Mutation |
| `curve_get` | Read-only |
| `editor_frame_nodes` | Mutation |
| `editor_set_view` | Mutation |
| `import_get_options` | Read-only |
| `import_set_options` | Mutation |
| `lighting_configure` | Mutation |
| `mesh_create_collision` | Mutation |
| `mesh_library_apply` | Mutation |
| `multimesh_apply` | Mutation |
| `multimesh_get` | Read-only |
| `node_get_class_metadata` | Read-only |
| `node_get_property_metadata` | Read-only |
| `placement_resource_get` | Read-only |
| `resource_get_graph` | Read-only |
| `resource_get_preview` | Read-only |
| `resource_make_unique` | Mutation |
| `scene_align_nodes` | Mutation |
| `scene_apply_batch` | Mutation |
| `scene_close` | Mutation |
| `scene_extract_branch` | Mutation |
| `scene_extract_chunks` | Mutation |
| `scene_get_bounds` | Read-only |
| `scene_history` | Mutation |
| `scene_inspect_instances` | Read-only |
| `scene_place_nodes` | Mutation |
| `scene_query` | Read-only |
| `scene_recover` | Mutation |
| `scene_save_many` | Mutation |
| `scene_set_instance_state` | Mutation |
| `tile_set_apply` | Mutation |
| `ui_apply_layout` | Mutation |
| `ui_inspect_layout` | Read-only |
| `ui_validate_layout` | Read-only |

Mutation previews return exact scene guards. Apply requests require those guards.
Persistent outputs require explicit `save:true`, file fingerprints, and `overwrite:true` for existing destinations.
Recovery restore additionally requires `reset_history:true`. Recovery resets only the selected scene history.
Scene edits do not save automatically. Multisave reports sequential partial results, not cross-file atomicity.
Queries return bounded pages. Batches accept at most 64 operations, and scene guards cover at most 256 targets and 128 properties.
Curve and MultiMesh edits accept at most 1,024 indexed entries. Nested values retain depth and item bounds.
Persistent 2D editor views and projection changes remain unsupported. Dedicated lighting bake preparation and execution are unavailable.

## Analysis (4)

- `analysis_scene_complexity` — read-only
- `analysis_signal_flow` — read-only
- `analysis_find_unused_resources` — read-only
- `analysis_find_orphans` — read-only

## Animation (13)

- `animation_create` — mutation
- `animation_delete` — mutation
- `animation_add_track` — mutation
- `animation_remove_track` — mutation
- `animation_add_keyframe` — mutation
- `animation_set_keyframe_easing` — mutation

| Tool | Access |
| --- | --- |
| `animation_get_skeleton` | Read-only |
| `animation_list` | Read-only |
| `animation_get` | Read-only |
| `animation_get_keyframes` | Read-only |
| `animation_set_settings` | Mutation |
| `animation_set_track_settings` | Mutation |
| `animation_apply_batch` | Mutation |

Inspection pages use `offset` and `limit`, with at most 128 items.
Skeleton inspection optionally accepts `mesh_path`, `bind_offset`, and `bind_limit` for Skin mappings.
Global bone poses use skeleton coordinates. `world_pose` includes the skeleton's scene transform.
`parent_distance` measures rest translation in parent-bone coordinates, not anatomical bone length.

Clip edits use `player_path`, `library_name`, and `animation_name`.
An empty `library_name` selects the default library.
Clip and track settings use a `settings` object.
All three new edit tools reject compressed clips, more than 1024 tracks, more than 16384 total keys, or oversized key values.
Batches accept 1 through 256 ordered `operations`. Indices refer to the state at each operation.
Supported operations are `add_track`, `remove_track`, `add_keyframe`, `remove_keyframe`, `set_keyframe_easing`, `set_settings`, and `set_track_settings`.
The handler stages the complete batch before one verified UndoRedo action and preserves the original Animation resource identity.
These tools edit memory. Use `scene_save` or the appropriate resource-save workflow separately.
Keep authored clips outside imported GLB resources.
Readback values use typed output envelopes. Write payloads use the existing typed-value syntax, such as `Quaternion(0, 0, 0, 1)`.

## Animation Tree (19)

- `animation_tree_create` — mutation
- `animation_tree_set_root` — mutation
- `animation_tree_add_state` — mutation
- `animation_tree_remove_state` — mutation
- `animation_tree_add_transition` — mutation
- `animation_tree_remove_transition` — mutation
- `animation_tree_set_state` — mutation
- `animation_tree_set_blend` — mutation

| Tool | Access |
| --- | --- |
| `animation_tree_get_graph` | Read-only |
| `animation_tree_add_node` | Mutation |
| `animation_tree_remove_node` | Mutation |
| `animation_tree_connect_nodes` | Mutation |
| `animation_tree_disconnect_node` | Mutation |
| `animation_tree_add_point` | Mutation |
| `animation_tree_set_point` | Mutation |
| `animation_tree_remove_point` | Mutation |
| `animation_tree_set_graph_settings` | Mutation |
| `animation_tree_set_transition` | Mutation |
| `animation_tree_set_parameter` | Mutation |

Graph tools accept `scene_path`, `tree_path`, and optional `graph_path`.
An empty `graph_path` selects the root. Slash segments select named graph children or numeric blend-space point indices, with at most 16 segments.
Graph readback caps each collection page at 128 items and rejects collections above 1024.
The native engine can impose smaller limits, including the blend-space point limit.
Connection inputs use `input_node` and `input_index`. `output_node` supplies the connected node's output.
Occupied inputs require explicit `replace_existing=true`.
Point coordinates use a number for 1D and `{x, y}` for 2D.
Transition creation and editing support `switch_mode`: `immediate`, `sync`, or `at_end`.
Typed parameter values support numbers, booleans, and `{x, y}`. One-shot request values range from 0 through 3.
Parameter paths omit `parameters/` and use native point names, not necessarily graph point indices.
`animation_tree_set_state` supports `start` and `travel` in the editor. The response distinguishes the requested state from current playback state.

Godot 4.7.2 native save/reload drops manual BlendSpace2D triangles in both `.tres` and `.res` resources.
Automatic triangulation regenerates triangles after reload. Keep `auto_triangles=true` for persistent workflows on this engine version.
In-memory point and settings undo preserve manual triangles. This guarantee does not extend to native resource serialization.
IK setup and runtime animation diagnostics are not part of this expansion.

## Audio (16)

Godot `4.7.2.stable.official.ed1daf0bf` exposed all 16 audio tools on the disposable endpoint `127.0.0.1:25320/mcp` on 2026-09-08.
The controller's evidence uses Node 24.16.0 and CoreAudio at 44,100 Hz. Availability does not establish exhaustive verification.
Schema names below refer to `server/src/tools/audio.ts` in the source checkout. The live MCP schema remains authoritative for exact fields and defaults.

| Tool | Access | Schema pointer and key fields | Status and evidence |
| --- | --- | --- | --- |
| `audio_add_bus_effect` | Mutation | `audioAddBusEffectSchema`: bus, effect_class, position, properties?, enabled? | Available; direct call unverified. Saved Amplify evidence used the layout workflow. |
| `audio_add_player` | Mutation | `audioAddPlayerSchema`: parent_path, player_type, stream_path?, spatial fields | Native fixture verified. Authored 3D player survived scene save and restart. |
| `audio_get_bus_layout` | Read-only | `inline schema`: include_effect_metadata?, include_routing? | Native fixture verified. Three-bus layout and saved Amplify readback. |
| `audio_play` | Mutation | `audioPlaySchema`: node_path, from_position?, stream_path? | Native fixture verified for default start and stream replacement. Other play options remain unverified. |
| `audio_set_bus` | Mutation | `audioSetBusSchema`: bus and at least one bus property | Available; direct call unverified. Runtime gain/flag evidence does not verify this editor call. |
| `audio_stop` | Mutation | `audioStopSchema`: node_path | Available; direct call unverified. Monitor stop is a separate operation. |
| `audio_apply_bus_layout` | Mutation | `audioApplyBusLayoutSchema`: operations, reference_policy, preview?, expected_state? | Native fixture verified. Three buses, effect persistence, global undo and redo. |
| `audio_inspect_component` | Read-only | `audioInspectComponentSchema`: root_path, include_streams?, include_listeners?, offset?, limit? | Native fixture verified. Component and stream readback; bounded empty-scene traversal. |
| `audio_configure_component` | Mutation | `audioConfigureComponentSchema`: node_path, settings, sharing?, preview?, expected_state? | Native fixture verified. Player volume configure, undo, redo, scene save and restart. |
| `audio_configure_stream` | Mutation | `audioConfigureStreamSchema`: path, definition, assign_to?, sharing?, preview?, expected_state? | Native fixture verified. Four families, aliases, shared layers, file guards, undo/redo and reload. |
| `audio_get_player_state` | Read-only | `audioGetPlayerStateSchema`: node_path, include_spatial?, include_routing? | Native fixture verified. Actual distances, stopped-player reads, spatial tuning and restoration. |
| `audio_get_bus_levels` | Read-only | `audioGetBusLevelsSchema`: buses, duration_ms?, interval_ms? | Native fixture verified. Gain, mute, solo and effect-bypass observations. |
| `audio_start_monitor` | Mutation | `audioStartMonitorSchema`: target, mode, authorization, ttl_ms?, target-specific fields | Native fixture verified. Two simultaneous isolated monitors; sample mode rejected. |
| `audio_read_monitor` | Mutation | `audioReadMonitorSchema`: monitor_id, window_ms?, frequency_bands? | Native fixture verified. Source/sibling RMS, spatial PCM, silence, cancellation and delayed overflow evidence. |
| `audio_stop_monitor` | Mutation | `audioStopMonitorSchema`: monitor_id | Native fixture verified. TTL, idempotent stop and external-consumer conflict preservation. |
| `audio_adjust_runtime` | Mutation | `runtimeAdjustment`: target, changes, expected_state; or restore_token | Native fixture verified. Scalar/clip restoration, settled spectrum, queued cancellation and deadline recovery passed. Shutdown publication remains unverified. |

Persistent previews default to `preview:true`. Apply requires the preview's `expected_state` guard.
All audio descriptors set `openWorldHint:false`.
The complete serialized audio result has a 1 MiB UTF-8 limit, including escaped text, duplicated structured content, and SDK result type/server metadata.
Actual HTTP probes accepted exactly 1,048,576 bytes and rejected 1,048,577 bytes after correction of the initial 110-byte SDK accounting gap.
Escaped/multibyte text, valid Base64 media, domain/pipe errors, and unchanged non-audio results passed.
Response rejection does not establish native rollback.
Only the four passive reads above enter the read-only preset. Capture reads consume PCM and require mutation authorization.
Monitors require explicit effect insertion authorization. Player isolation also requires explicit temporary reroute authorization.

The isolated source changed by -6.0040112314 dB after a -6 dB adjustment. The sibling changed by -0.0057606341 dB.
Supported direct-route spatial PCM decreased from -22.1472765232 to -29.3607938375 dBFS between 10 and 20 meters.
Digital silence returns null dBFS. PCM and spectrum evidence does not establish speaker output, acoustic calibration, HRTF, or occlusion.
Clip selection and conditional restoration completed with native Sibling index 1 and Tone index 0. Restoration consumed the token.
Isolated spectrum changed from 440 Hz to 660 Hz and returned to 440 Hz after the fade settled.
Native clip selection completion does not prove fade completion.
Exclusive `changes:{clip_name}` uses an existing two-second retained operation. Ordinary scalar adjustments remain synchronous.
Use `runtime_get_operation` with the returned `operation_id` and `game_instance` to inspect completion.
Queued cancellation and expiry retain `native_work_running:true` and a conditional restoration token without automatic reversal.
After unpause, conditional restoration completed Tone selection and consumed the token in both fixtures.
Capture-only TTL and both-mode explicit stop passed. Graceful shutdown publication remains unverified because the scene-stop log contained no shutdown diagnostic.
Final Node 24 typecheck/build and corrected Godot parsing passed. Independent bounded audio evidence and documentation reviews passed.
Delayed capture under 250 ms/frame fixture load retained 18,432 frames and discarded 6,656 during a 500 ms request with a 0.1 s buffer.
The probe reported a 255,589 us maximum gap, 267,199 us uncertainty, and `discontinuity:true`. Workload restoration and monitor cleanup passed.
Editor restart preserved Layered/SharedLayer resource identity and layer 0 at -9 dB. Spatial volume -3 dB, Dialogue routing, and the tone stream persisted.
Surround capture, arbitrary area routing, and all effect types remain unverified.
Evidence: `/tmp/godot-phase1-wxjMDq/audio-native-evidence.md` and `http.jsonl` in the same directory.

## Batch Refactor (8)

- `batch_find_nodes_by_type` — read-only
- `batch_set_property` — mutation
- `batch_rename_nodes` — mutation
- `batch_replace_resource` — mutation
- `batch_update_across_scenes` — mutation
- `batch_search_text` — read-only
- `batch_get_dependencies` — read-only
- `batch_get_dependents` — read-only

## Editor (9)

- `editor_get_state` — read-only
- `editor_get_selection` — read-only
- `editor_select_node` — mutation
- `editor_capture_screenshot` — read-only
- `editor_get_errors` — read-only
- `editor_clear_errors` — mutation
- `editor_execute_script` — mutation
- `editor_reload_project` — mutation
- `editor_scan_sources` — mutation

## Export (3)

- `export_get_presets` — read-only
- `export_run` — mutation
- `export_get_template_info` — read-only

## Input (16)

| Tool | Behavior | Schema Summary | Contract | Evidence | Limit |
| --- | --- | --- | --- | --- | --- |
| `input_apply_runtime_map` | Temporarily replace selected runtime actions and conditionally restore them. | Apply actions/expected_state/ttl_ms or restore_token. Read the live strict union. | Runtime-only, 1–32 actions, four disjoint records, TTL 1–60 seconds. | Native analog/metadata/TTL/conflict/compensation/shutdown passed | Connected hardware not required |
| `input_cancel_sequence` | Cancel an input sequence through the common operation registry. | sequence_id | Same identity as operation_id. Terminal cancellation is idempotent. | Native owned-state cleanup passed | Physical attribution unavailable |
| `input_click_mouse` | Send the legacy bounded mouse press/release. | button, position, optional duration_ms | Preserves legacy modifier and ownership behavior. | Source accepted; multi-category mouse cleanup verified | Full button matrix unverified |
| `input_get_devices` | Inspect native device inventory and capabilities. | Read the live pagination/filter schema. | No fabricated hardware connection or neutral disconnected state. | Empty inventory and disconnected state verified | Connected hardware unverified |
| `input_get_map` | Inspect saved configuration and editor-effective bindings separately. | Read the live action/filter/pagination schema. | Includes per-action guarded-update digest. | Native saved/editor inspection passed | No runtime inference |
| `input_get_sequence` | Read the shared operation status and input progress. | sequence_id | No second sequence registry. Current game identity required. | Native progress/cancel/expiry/restart passed | Terminal retention is bounded |
| `input_get_state` | Inspect or sample native action/device state. | actions, include_bindings, optional bounded sampling/axis/vector/key/device fields | Raw and processed strengths remain separate; frame flags describe observed frames. | Native F and synthetic analog samples passed | Physical attribution unavailable |
| `input_move_mouse` | Send legacy absolute mouse movement. | position | Computed displacement remains compatible across coordinate extremes. | Native relative/screen-relative -65535 passed | Host OS input not injected |
| `input_press_key` | Send a legacy keyboard press. | key, optional physical | Legacy hold behavior remains compatible. | Native F movement passed | Physical attribution unavailable |
| `input_release_key` | Release a legacy owned keyboard hold. | key, optional physical | Unowned native holds remain protected. | Native key release passed | Physical attribution unavailable |
| `input_remove_action` | Remove one guarded configured action through editor history. | action, expected_action, optional preview | Rejects built-in ui_ actions. Preview performs no mutation. | Undo/redo and Resource metadata restoration passed | Persistent editor operation |
| `input_run_sequence` | Prevalidate and submit native or legacy sequence events. | events, optional execution and device_policy | 1–64 events; wait ceiling 20000 ms; start ceiling 18000 ms. | Native touch/cancel/expiry/legacy timing passed | Gesture duplicate-delivery engine limitation |
| `input_send_event` | Submit one explicit native game event. | event, optional release_after_ms/device_policy/expected_device_generation | New holds require bounded release; synthetic joypad IDs 0–4095. | Native key/axis/touch/pen metadata and cleanup passed | Synthetic events do not prove hardware |
| `input_set_feedback` | Request bounded vibration or stop owned feedback. | Start device/generation/weak/strong/duration_ms or device/stop:true | Requires connected vibration capability and unchanged ownership. | Disconnected rejection and repeated unowned stop passed | Connected request, unsupported connected device, and motors unverified |
| `input_trigger_action` | Submit a legacy native action press or release. | action, pressed, optional strength | Existing action required; preserves legacy ownership behavior. | Native action contribution cleanup passed | Physical attribution unavailable |
| `input_update_map` | Create/update configured bindings with optional preview and guard. | action, optional deadzone/events/preview/expected_action | Key/mouse/joy bindings; legacy direct form remains saved-only. | Normalization, stale guard, history, save/reopen passed | Saved, editor, and runtime maps differ |

## Input Native Evidence, 2026-09-08

The disposable endpoint `127.0.0.1:26320/mcp` reported 261 tools, including 16 input tools, on Godot 4.7.2 and Node 24.16.0.
The four input reads enter the explicit read-only preset. The preset contains 77 approved reads from 88 read-only descriptors.
All 16 input descriptors set `openWorldHint:false`. Source contracts and exact schemas reside in `server/src/tools/input.ts`.
The complete serialized input result has a 512 KiB UTF-8 limit, including escaping, duplicated structured content, media, and SDK metadata.
Actual SDK HTTP verification accepted 524288 bytes and rejected 524289 bytes. Audio and other domain bounds remained unchanged.
Response rejection does not establish native rollback.

Configured project settings, editor-effective InputMap, and runtime-effective InputMap are separate observations.
Preview and stale guarded writes made zero changes. Undo/redo/save/reopen preserved configured bindings and Resource metadata.
The F rebind drove native strength 1 and fixture velocity 100. D remained a native key press without movement.
Synthetic axis 0.5 produced raw strength 0.5 and processed strength 0.375 at deadzone 0.2.
Temporary deadzone 0.3 changed processed strength to approximately 0.285714. Fixture velocity followed both values.
Restoration returned the original response. Saved project SHA-256 remained unchanged.
Synthetic joypad events require explicit policy. They do not prove connection, mapping, calibration, physical controls, or motor movement.
New joypad injection IDs are 0–4095 because this engine packs native axis/button identity into 12 device bits.

Touch start sequences produced fixture drag distances 40 and 80 with zero remaining owned contacts.
A viewed game screenshot corroborated drag 80 and zero touches. Distinct pen/motion metadata reached the native event.
Godot 4.7.2 delivers magnify and pan gestures twice inside `Input.parse_input_event`.
One magnify factor 1.5 produced 2.25. One pan delta 25 produced 50.
Actual MCP calls and a separate native isolation probe reproduced the engine behavior. The addon preserves native dispatch.
The failed single-delivery assertion remains recorded. No factor adjustment, delta adjustment, or viewport bypass conceals the limitation.

Cancellation, standalone expiry, forced sequence expiry, invalid-final-event zero dispatch, and old-ID rejection passed native checks.
The common operation API canceled an outstanding legacy wait. The legacy 20000 ms wait completed in approximately 20080 ms.
Temporary maps passed metadata restoration, absence restoration, TTL expiry, overlap/capacity rejection, and native-deduplication compensation.
Restoration preserves application map edits and held affected actions as explicit conflicts.
A held-action conflict can leave temporary bindings intact after the token becomes terminal.
Shutdown released owned input before restoring the named runtime map, including prior Resource metadata.
An independent native file verified shutdown state with the matching game identity. This evidence does not prove generic shutdown result publication.
Final review also reproduced and corrected synchronous callback cancellation and nested Resource sharing in editor-native history publication.
Five key/click callback cases passed with exact dispatch counts, neutral owned input, and successful later requests.
External native metadata edits no longer changed retained undo/redo snapshots. Independent cumulative source re-review accepted both repairs.

Device discovery found no connected controller. Disconnected feedback returned NOT_FOUND.
Repeated stop without an owned request did not claim a native stop or motor movement.
Connected feedback success, unsupported connected-device rejection, disconnect/reconnect, physical holds, and physical motors remain unverified.
Native Input cannot reliably attribute identical physical and synthetic state. Identical external vibration requests share that attribution limit.
Evidence resides in `/tmp/godot-input-XxwzmB/`, especially `input-native-evidence.md`, `http.jsonl`, and the phase progress ledger.
This input scope does not establish full Phase 1 acceptance.

## Navigation (6)

- `navigation_add_region` — mutation
- `navigation_add_agent` — mutation
- `navigation_bake_mesh` — mutation
- `navigation_set_map` — mutation
- `navigation_set_layers` — mutation
- `navigation_get_path` — read-only

## Node (14)

- `node_get` — read-only
- `node_add` — mutation
- `node_delete` — mutation
- `node_duplicate` — mutation
- `node_reparent` — mutation
- `node_move` — mutation
- `node_rename` — mutation
- `node_get_property` — read-only
- `node_set_property` — mutation
- `node_get_properties` — read-only
- `node_connect_signal` — mutation
- `node_disconnect_signal` — mutation
- `node_add_to_group` — mutation
- `node_remove_from_group` — mutation

## Particle (19)

- `particle_add_gpu_particles` — mutation
- `particle_set_process_material` — mutation
- `particle_set_draw_pass` — mutation
- `particle_set_gradient` — mutation
- `particle_apply_preset` — mutation
- `particle_get` — read-only
- `particle_get_curve` — read-only
- `particle_get_emission_points` — read-only
- `particle_get_gradient` — read-only
- `particle_set_settings` — mutation
- `particle_set_curve` — mutation
- `particle_set_emission_shape` — mutation
- `particle_set_emission_points` — mutation
- `particle_set_turbulence` — mutation
- `particle_set_trails` — mutation
- `particle_set_sub_emitter` — mutation
- `particle_set_collision` — mutation
- `particle_set_attractor` — mutation
- `particle_apply_batch` — mutation

Particle getters return authored state, not observed GPU simulation state.
Setters support bounded native resources and explicit ownership policies. Save the scene separately to persist edits.
`particle_apply_batch` accepts 1–64 ordered setter operations within one existing `effect_root` subtree.
The batch validates the final state, supports temporary resource bindings, and publishes one undo action.
The batch excludes node creation, presets, shader operations, filesystem writes, and nested batches.
Compatibility rejects active trails, active sub-emitters, vector-field attractors, and 3D particle SDF collision.

## Physics (17)

- `physics_add_body` — mutation
- `physics_add_collision_shape` — mutation
- `physics_set_collision_layer` — mutation
- `physics_set_collision_mask` — mutation
- `physics_raycast` — read-only
- `physics_get_overlaps` — read-only
- `physics_get_component` — read-only
- `physics_add_area` — mutation
- `physics_set_settings` — mutation
- `physics_set_shape` — mutation
- `physics_add_joint` — mutation
- `physics_set_joint` — mutation
- `physics_set_exceptions` — mutation
- `physics_query_shape` — read-only
- `physics_test_motion` — read-only
- `physics_get_body_state` — mutation
- `physics_apply_force` — mutation

New authoring tools require preview/apply guards. Shape edits distinguish local duplication from shared Resource identity.
Eight joint families support native parameter and flag names. Two-dimensional joints require both endpoints. Supported three-dimensional joints permit an empty world endpoint.
Runtime calls use the current game's physics callback. Samples and force experiments accept `execution:"wait"|"start"` through existing runtime operation handles.
Passive body reads never enable contacts. Explicit sampling instrumentation restores only still-owned settings. Cancellation stops future force application, not resulting motion.
Body-state annotations remain conservative because the tool permits instrumentation. The read-only preset excludes that tool.
Complete physics results cap at 256 KiB, including duplicated structured content, escaped text, and SDK metadata.
Native scenarios A–E passed bounded independent acceptance on Godot 4.7.2 with GodotPhysics and a 1/60-second interval.
Sweeps and motion tests left native query-body positions unchanged. Both mass-two impulse checks produced delta velocity x=1.
Contact capture was nonempty in 3D. Passive prerequisites, owned restoration, external conflicts, force cancellation, expiry, and concurrent cleanup passed.
Independent bridge-exit records confirmed cleanup and continued unaccelerated motion. Operating-system termination and nonempty 2D contact capture remain unverified.

## Profiling (2)

- `profiling_get_monitors` — read-only
- `profiling_get_summary` — read-only

## Project (7)

- `project_get_info` — read-only
- `project_list_files` — read-only
- `project_search_files` — read-only
- `project_get_settings` — read-only
- `project_set_setting` — mutation
- `project_path_to_uid` — read-only
- `project_uid_to_path` — read-only

## Resource (6)

- `resource_read` — read-only
- `resource_create` — mutation
- `resource_set_property` — mutation
- `resource_save` — mutation
- `resource_add_autoload` — mutation
- `resource_remove_autoload` — mutation

## Runtime (19)

- `runtime_get_status` — read-only
- `runtime_get_scene_tree` — read-only
- `runtime_get_node` — read-only
- `runtime_get_property` — read-only
- `runtime_set_property` — mutation
- `runtime_call_method` — mutation
- `runtime_get_signals` — read-only
- `runtime_capture_screenshot` — read-only
- `runtime_start_recording` — mutation
- `runtime_stop_recording` — mutation
- `runtime_replay_recording` — mutation
- `runtime_pause` — mutation
- `runtime_resume` — mutation
- `runtime_step_frame` — mutation
- `runtime_navigate` — mutation
- `runtime_click_ui` — mutation
- `runtime_set_time_scale` — mutation
- `runtime_spawn_scene` — mutation
- `runtime_free_node` — mutation

## Scene (9)

- `scene_get_tree` — read-only
- `scene_create` — mutation
- `scene_open` — mutation
- `scene_save` — mutation
- `scene_delete` — mutation
- `scene_instantiate` — mutation
- `scene_pack_branch` — mutation
- `scene_play` — mutation
- `scene_stop` — mutation

## Scene 3D (6)

- `scene_3d_add_mesh` — mutation
- `scene_3d_add_camera` — mutation
- `scene_3d_add_light` — mutation
- `scene_3d_set_environment` — mutation
- `scene_3d_add_grid_map` — mutation
- `scene_3d_configure_grid_map` — mutation

## Script (8)

- `script_read` — read-only
- `script_create` — mutation
- `script_edit` — mutation
- `script_attach` — mutation
- `script_detach` — mutation
- `script_validate` — read-only
- `script_search` — read-only
- `script_get_symbols` — read-only

## Shader (6)

- `shader_create` — mutation
- `shader_read` — read-only
- `shader_edit` — mutation
- `shader_assign_material` — mutation
- `shader_set_parameter` — mutation
- `shader_get_parameters` — read-only

## Testing and QA (6)

- `qa_run_scene` — mutation
- `qa_assert_node` — read-only
- `qa_assert_property` — read-only
- `qa_wait_for_signal` — read-only
- `qa_capture_screenshot` — read-only
- `qa_compare_screenshot` — read-only

## Theme and UI (9)

- `ui_set_theme` — mutation
- `ui_set_theme_color` — mutation
- `ui_set_theme_font` — mutation
- `ui_set_theme_font_size` — mutation
- `ui_set_theme_constant` — mutation
- `ui_set_theme_stylebox` — mutation
- `theme_apply` — mutation
- `theme_inspect` — read-only
- `ui_apply_theme_overrides` — mutation

## Tile Map (6)

- `tilemap_get_info` — read-only
- `tilemap_set_cell` — mutation
- `tilemap_erase_cell` — mutation
- `tilemap_fill_rect` — mutation
- `tilemap_get_cells` — read-only
- `tilemap_get_tileset_info` — read-only
