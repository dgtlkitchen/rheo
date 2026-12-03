# addons/rheo

Rheo's addon folder. This is what a game installs and what the VERSION tree hash covers.

- `rheo.gdextension` loads `librheo` from `bin/<debug|release>/`. Build it with `cargo xtask build` (or `--release`).
- `plugin.cfg` and `plugin.gd` switch the editor side on and off.
- `shaders/` holds the Godot shaders and GLSL compute kernels. Global shader parameters use the `rheo_` prefix.
- `textures/noise/` and `audio/` are written by `cargo xtask gen`; nothing in them is downloaded.

Layout and rules: `docs/plans/repository_layout.md` in the Rheo repository. Licence: Apache-2.0 (`LICENSE`, `NOTICE`).
