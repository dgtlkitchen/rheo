//! `RheoEditorPlugin`: registers globals, settings, the studio, the panel, the inspector plugin and gizmos.
//!
//! This crate cannot depend on `rheo` (that would be a cycle), so `rheo` hands its registration
//! function over when the library loads (`install_project_hooks`, called from `rheo`'s entry).

use std::sync::OnceLock;

use godot::classes::EditorPlugin;
use godot::prelude::{Gd, GodotClass, godot_api, godot_error};

/// The functions `rheo` provides to the editor plugin.
pub struct ProjectHooks {
    /// Registers Rheo's project settings and `rheo_*` global shader parameters, adding only what
    /// is missing. Returns whether the project settings changed.
    pub register: fn() -> bool,
}

static HOOKS: OnceLock<ProjectHooks> = OnceLock::new();

/// Hands `rheo`'s registration functions to the plugin. Later calls are ignored.
pub fn install_project_hooks(hooks: ProjectHooks) {
    // A second call (a hot reload keeps the first) changes nothing, so its result is not needed.
    let _ = HOOKS.set(hooks);
}

/// Called by `addons/rheo/plugin.gd` when the plugin is enabled or disabled (RQ-29).
///
/// `plugin` is the `EditorPlugin` of `plugin.gd`. It may be null so tests outside the editor can
/// run the same registration.
#[derive(GodotClass)]
#[class(tool, init, base = RefCounted)]
pub struct RheoEditorPlugin;

#[godot_api]
impl RheoEditorPlugin {
    /// Registers the project settings and the `rheo_*` global shader parameters. Returns whether
    /// the project settings changed. The studio, panel, inspector plugin and gizmos join with
    /// their tasks.
    #[func]
    #[expect(
        clippy::unused_self,
        reason = "editor parts that need state join with their tasks"
    )]
    fn enable(&mut self, _plugin: Option<Gd<EditorPlugin>>) -> bool {
        if let Some(hooks) = HOOKS.get() {
            (hooks.register)()
        } else {
            godot_error!("Rheo: the runtime library did not hand over its project hooks");
            false
        }
    }

    /// Removes what `enable` added, but nothing a project still uses. The settings and global
    /// shader parameters stay, because scenes and materials may read them; editor parts that
    /// `enable` adds later are removed here.
    #[func]
    #[expect(
        clippy::unused_self,
        reason = "editor parts that need state join with their tasks"
    )]
    fn disable(&mut self, _plugin: Option<Gd<EditorPlugin>>) {}
}
