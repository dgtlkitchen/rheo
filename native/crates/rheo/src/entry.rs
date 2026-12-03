//! The extension entry point, loaded through `addons/rheo/rheo.gdextension`.
#![expect(
    unsafe_code,
    reason = "gdext requires an unsafe impl for the extension entry point"
)]

use godot::init::InitStage;
use godot::prelude::{ExtensionLibrary, gdextension};

use crate::{rig, settings};

/// The extension library.
struct RheoExtension;

#[gdextension(entry_symbol = rheo_init)]
unsafe impl ExtensionLibrary for RheoExtension {
    fn on_stage_init(stage: InitStage) {
        // At the scene stage, so the `Rheo` singleton exists before any script is compiled.
        if stage == InitStage::Scene {
            settings::register();
            rig::autoload::install();
            #[cfg(feature = "editor")]
            rheo_editor::plugin::install_project_hooks(rheo_editor::plugin::ProjectHooks {
                register: register_project,
            });
        }
    }

    fn on_stage_deinit(stage: InitStage) {
        if stage == InitStage::Scene {
            rig::autoload::uninstall();
        }
    }
}

/// What the editor plugin registers when it is enabled: the settings and the global shader
/// parameters. Returns whether the project settings changed.
#[cfg(feature = "editor")]
fn register_project() -> bool {
    settings::register();
    crate::globals::register()
}
