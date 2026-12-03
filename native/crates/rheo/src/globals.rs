//! The `rheo_*` global shader parameters (spec §5.9, E8).
//!
//! When the plugin is enabled, each global is added to the project (`shader_globals/<name>` in
//! `project.godot`) if it is missing, and to the `RenderingServer` so shaders compile at once.
//! Disabling the plugin removes nothing: materials in the project may still read the globals.

use godot::builtin::{GString, StringName, VarDictionary, Variant};
use godot::classes::rendering_server::GlobalShaderParameterType;
use godot::classes::{Engine, ProjectSettings, RenderingServer};
use godot::global::{Error, godot_error};
use godot::meta::ToGodot;
use godot::obj::Singleton;

use crate::frozen::GLOBAL_PREFIX;

/// One global shader parameter.
pub struct Global {
    /// The name, starting with `rheo_`.
    pub name: &'static str,
    /// The type as the `RenderingServer` knows it.
    pub kind: GlobalShaderParameterType,
    /// The type as `project.godot` writes it.
    pub type_name: &'static str,
}

/// The per-view state texture: one `RGBA32F` row block per view slot holding the window origin,
/// cell size, interpolation, time, sun and wind (spec §5.9, §10). WT-078 fills it each frame.
pub const VIEW_STATE: &str = "rheo_view_state";

/// Every global Rheo registers. Each name is listed in `frozen_names.toml`.
pub const GLOBALS: [Global; 1] = [Global {
    name: VIEW_STATE,
    kind: GlobalShaderParameterType::SAMPLER2D,
    type_name: "sampler2D",
}];

/// The project setting that stores a global.
#[must_use]
pub fn setting_name(global: &Global) -> String {
    format!("shader_globals/{}", global.name)
}

/// Adds every missing global to the project settings and the `RenderingServer`.
///
/// Returns whether the project settings changed. In the editor a change is saved to
/// `project.godot`; outside the editor (tests, games) nothing is written to disk.
pub fn register() -> bool {
    let mut project = ProjectSettings::singleton();
    let mut server = RenderingServer::singleton();
    let present = server.global_shader_parameter_get_list();
    let mut changed = false;
    for global in &GLOBALS {
        debug_assert!(global.name.starts_with(GLOBAL_PREFIX));
        let setting = setting_name(global);
        if !project.has_setting(&setting) {
            let mut value = VarDictionary::new();
            value.set("type", &GString::from(global.type_name).to_variant());
            value.set("value", &GString::new().to_variant());
            project.set_setting(&setting, &value.to_variant());
            changed = true;
        }
        if !present.contains(&StringName::from(global.name)) {
            server.global_shader_parameter_add(global.name, global.kind, &Variant::nil());
        }
    }
    if changed && Engine::singleton().is_editor_hint() {
        let error = project.save();
        if error != Error::OK {
            godot_error!("Rheo: cannot save the project settings: {error:?}");
        }
    }
    changed
}
