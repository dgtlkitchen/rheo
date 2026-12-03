//! The extension entry point, loaded through `addons/rheo/rheo.gdextension`.
#![expect(
    unsafe_code,
    reason = "gdext requires an unsafe impl for the extension entry point"
)]

use godot::prelude::{ExtensionLibrary, gdextension};

/// The extension library.
struct RheoExtension;

#[gdextension(entry_symbol = rheo_init)]
unsafe impl ExtensionLibrary for RheoExtension {}
