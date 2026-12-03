# EX-nnn · Title

- **Family:** nnn · Family name
- **Scene:** `examples/<family>/ex_nnn_<slug>.tscn`
- **Built in:** WT-nnn
- **Test:** image test (always), cost scene (if marked **cost** in the catalogue)

## What it shows

## Nodes and settings

## Cost budgets

Only for an example marked **cost**. One row per tier: the p50 budget of the scene's pass groups. `cargo xtask bench --example <id> --tier <tier>` prints each group's ratio to it. Figures from the Mac are MoltenVK figures, relative, never a Steam Deck result (TQ-05, TQ-26).

| Tier | Budget |
|---|---|
| `low` | ms |
| `medium` | ms |
| `high` | ms |
| `very_high` | ms |
| `ultra` | ms |

## How to copy it

1. Install the Rheo addon into `addons/rheo/` and enable it.
2. Copy `examples/<family>/`, `examples/_template/` and `examples/shared/` into your project, at the same `res://` paths, with their `.uid` and `.import` files.
3. Open the scene and run it.
