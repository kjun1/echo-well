# Pleatwake character atlases

These four original RGBA pixel-art atlases were drawn specifically for Pleatwake. The silhouettes, facial features, costumes, seams, and poses were constructed from pixel-grid shapes, not traced or sampled from outside art. They use the repository's [MIT license](../../LICENSE).

| File | Character | Facing |
| --- | --- | --- |
| `neri.png` | Neri, a seam-runner with a split sash, awl, and folding guard | Right |
| `kite_mite.png` | Kite Mite, a sail-winged insect with a pennant tail | Left |
| `hem_heron.png` | Hem Heron, a long-necked wader with paper-fold plumage | Left |
| `long_mantle.png` | The Long Mantle, a crowned mask inside an open, stitched cloak | Left |

Each 512 × 896 atlas has four columns and seven rows, with no padding between cells. Select a 128 × 128 cell at `(frame × 128, row × 128)` and draw it with nearest-neighbor sampling. Use `(64, 115)` in the cell as the ground anchor; keep it fixed as limbs, cloth, and facial poses change.

Rows from top to bottom: **idle, attack, hit, guard, heal, win, lose**. Frames run left to right. Idle can loop; the last defeat pose can be held. Animation frames present a combat result; they do not trigger or determine it.

## Editing the art

The [pose tracks](../../scripts/art/poses.json) group the four keyframes by actor, joint or angle, and action. To change the reach of Neri's attack, edit her `front_hand.attack` coordinates: the third pair sets the extended wrist position. Coordinates are pixels from the cell's top left. [The painter](../../scripts/art/paint.py) defines the shared ink and cloth palette, the garment panels, joints, facial details, and drawing order for each actor.

From the repository root, regenerate a single atlas with `python3 scripts/art/paint.py --actor neri`, or omit `--actor` for all four. To preview a change without replacing the runtime files, pass `--output /tmp/pleatwake-art-preview`. The painter was verified with Pillow 13.0.0. Python and Pillow are authoring tools only; the game loads the PNGs directly, including in the Linux release.
