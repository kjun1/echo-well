# Character animation in LibreSprite

The four `.ase` documents are the editable artwork for Pleatwake. Open one in [LibreSprite 1.3](https://github.com/LibreSprite/LibreSprite/releases/tag/v1.3). In the timeline, select a named tag, move between its cels, and play it to check its timing. Use the layer visibility controls to isolate the garment panels, head, or action accents. For rights to the original artwork and later additions, see the [project copyright notice](../../LICENSE). LibreSprite is an authoring tool with its [own license](https://github.com/LibreSprite/LibreSprite/blob/v1.3/LICENSE.txt); it is not needed to run the game.

| Source | Acting and editable details |
| --- | --- |
| [neri.ase](neri.ase) | The sash, jacket, profile and front hand are separate cels. Her Thread Catch draws a loose loop into the hands (`bank`), then snaps the awl and thread across the incoming strike (`parry`). The working arms and Catch silk are separate editable cels. |
| [kite_mite.ase](kite_mite.ase) | The sail hinges independently of the body and pennants. For the due-lock `tell`, the vanes cock and the mandibles open; the charged sting itself is a separate attack. |
| [hem_heron.ase](hem_heron.ase) | Stilts, rear wing, coverts and neck are separate layers. The high anticipation and low beak follow-through distinguish the signature jab from its basic attack. |
| [long_mantle.ase](long_mantle.ase) | The crown, needle hand and layers of fabric can move independently. The signature pulls out three loose threads, then lets them coil back. |

All documents use 128 × 128 RGBA cels. Neri faces right; the enemies face left. Keep the ground point at **(64, 115)**. The seven four-frame tags are `idle`, `attack`, `hit`, `guard`, `heal`, `win`, and `lose`; `technique` has six frames with distinct anticipation, impact and recovery durations. Neri also has a five-frame `bank` and six-frame `parry`; the Kite Mite has a five-frame `tell`. For Heron and Mantle, the `tell` tag uses the anticipatory first three cels of the technique and holds before the strike. Scrub them in the native timeline, or run `just preview animation neri parry` or `just preview animation mite tell` to see them at play scale. The timeline owns the durations; the engine owns when attacks land.

Each enemy rig has a dedicated `knockout` timeline and an editable **Loose selvedge** layer. The Mites fold their legs as their sails shear off (691 ms); the Heron's bill falls and its coverts lift away (740 ms); the Long Mantle opens along its center seam and leaves the crown suspended (1,040 ms). Preview with `just preview animation heron knockout` or choose the tag in LibreSprite. The rig's timing drives the visual exit, not the outcome of a battle.

## Export for the game

For each new rig, add its native document basename and stable rig ID to [rigs.tsv](rigs.tsv), separated by a tab. The shell export and frame import read the same list. Point the actor’s presentation entry at the rig ID. Save the native document, then run [the export script](../../tools/art-export.sh) from the repository root:

```sh
./tools/art-export.sh
```

If `libresprite` is not on your PATH, set `LIBRESPRITE` to its executable. For the official Linux x86_64 AppImage on a machine without FUSE, make the download executable, run it once with `--appimage-extract` in a tools directory, and use the resulting `squashfs-root/AppRun`. Check `--version` before exporting.

Commit the edited native sources and the generated PNG and JSON together. LibreSprite writes each frame rectangle and duration to `frames` and the named, inclusive ranges to `meta.frameTags`. The sheets are untrimmed. Presentation code should use the tag and frame data rather than derive a rectangle or timing from a hard-coded row number. A change to an animation never changes the authoritative combat result.

The [app icon](../../frontend/assets/pleatwake.svg) and [launch wordmark](launch.svg) are original vector artwork. Godot's boot splash takes a PNG; after editing the wordmark in a vector editor, export the 492 × 132 page to `frontend/assets/launch.png` (or run `rsvg-convert authoring/art/launch.svg -o frontend/assets/launch.png` from the repository root). The lettering is drawn as paths and requires no installed font.
