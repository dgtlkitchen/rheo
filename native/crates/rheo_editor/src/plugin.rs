//! `RheoEditorPlugin`: registers globals, settings, the studio, the panel, the inspector plugin and gizmos.

use godot::classes::EditorPlugin;
use godot::prelude::{Gd, GodotClass, godot_api, godot_print};

/// Called by `addons/rheo/plugin.gd` when the plugin is enabled or disabled (RQ-29).
#[derive(GodotClass)]
#[class(tool, init, base = RefCounted)]
pub struct RheoEditorPlugin;

#[godot_api]
impl RheoEditorPlugin {
    /// Registers globals, settings, the studio, the panel, the inspector plugin and gizmos.
    #[func]
    #[expect(clippy::unused_self, reason = "stub until its task fills it in")]
    fn enable(&mut self, _plugin: Gd<EditorPlugin>) {
        godot_print!("Rheo: editor plugin enabled");
    }

    /// Removes what `enable` added, but nothing a project still uses.
    #[func]
    #[expect(clippy::unused_self, reason = "stub until its task fills it in")]
    fn disable(&mut self, _plugin: Gd<EditorPlugin>) {
        godot_print!("Rheo: editor plugin disabled");
    }
}
