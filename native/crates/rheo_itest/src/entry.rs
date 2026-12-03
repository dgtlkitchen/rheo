//! The extension entry point, loaded through `tests/itest/rheo_itest.gdextension`.
#![expect(
    unsafe_code,
    reason = "gdext requires an unsafe impl for the extension entry point"
)]

use godot::prelude::{ExtensionLibrary, gdextension};

/// The extension library.
struct RheoItestExtension;

#[gdextension(entry_symbol = rheo_itest_init)]
unsafe impl ExtensionLibrary for RheoItestExtension {}
