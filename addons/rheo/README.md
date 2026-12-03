# addons/rheo

Rheo's addon folder. This is what a game installs and what the VERSION tree hash covers.

- `rheo.gdextension` loads `librheo` from `bin/<debug|release>/`. Build it with `cargo xtask build` (or `--release`).
- `plugin.cfg` and `plugin.gd` switch the editor side on and off.
- `shaders/` holds the Godot shaders and GLSL compute kernels. Global shader parameters use the `rheo_` prefix.
- `textures/noise/` and `audio/` are written by `cargo xtask gen`; nothing in them is downloaded.

## Vendoring a release

The release zip (`cargo xtask package`) unpacks into a project root and holds this folder with both library folders:

- `bin/release/`: without editor code. Exported games use these.
- `bin/debug/`: the same optimised build with the editor classes. The Godot editor loads these. They are outside the VERSION tree hash; `SHA256SUMS`, which the package writes into this folder, lists them with every other file (check from the project root: `shasum -a 256 -c addons/rheo/SHA256SUMS`). The list is outside the tree hash too.

A game that vendors this folder needs `* text=auto eol=lf` for it in its `.gitattributes`, or the tree hash differs on a CRLF checkout.

Layout and rules: `docs/plans/repository_layout.md` in the Rheo repository. Licence: Apache-2.0 (`LICENSE`, `NOTICE`).
