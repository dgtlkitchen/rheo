//! Frozen paths and names, mirroring `frozen_names.toml` (spec §2.4, RQ-12).
//!
//! `cargo xtask check names` compares these constants with the TOML file, so a rename here or
//! there fails the check.

/// The plugin folder (`[frozen.folders] addon`).
pub const ADDON_FOLDER: &str = "addons/rheo";

/// The extension file (`[frozen.library] gdextension`).
pub const GDEXTENSION: &str = "addons/rheo/rheo.gdextension";

/// The library name (`[frozen.library] name`).
pub const LIBRARY_NAME: &str = "rheo";

/// The prefix of every global shader parameter (`[frozen.shader] global_prefix`).
pub const GLOBAL_PREFIX: &str = "rheo_";

/// The prefix of every project setting (`[provisional.settings] prefix`).
pub const SETTINGS_PREFIX: &str = "rheo/";
