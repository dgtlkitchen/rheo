// Rheo global shader parameters (rheo_* names are frozen, spec §2.4). Filled in by WT-001 and module tasks.
// Each name is registered by the plugin (rheo::globals) and listed in frozen_names.toml.

// Per-view state: one row block per view slot (window origin, cell size, interpolation, time, sun, wind).
global uniform sampler2D rheo_view_state;
