# Pleatwake · Player guide

Guide the cloth flock across four wind fronts. You play **Neri**, the seam-runner who cuts a path when the flock's sails catch on a folded creature. Bring down each opponent before Neri runs out of health or the loom's entrance fills.

## Start

Unpack the Linux x86_64 archive and run `./play.sh` inside it. The package includes the Rust battle runtime and the exported Godot player. No editor is needed. Use a Linux desktop with glibc 2.34 or later, libgcc_s.so.1, and graphics support for Godot's Compatibility renderer. Press **Enter** to begin.

| Input | Action |
|---|---|
| Left / Right or A / D | Move the falling pair one column |
| Up, W or X | Swap the pair's two tiles |
| Down or S | Lower the pair by one row |
| Space | Lock the pair at the landing outline |
| P or Esc | Pause / resume |
| M | Toggle music and effects |
| R | Start a fresh crossing |
| Number key or click | Take an offered deck edit between fights |

## Read the loom and the opponent

Link **three or more tiles of the same kind** by their sides. An L shape counts; a diagonal alone does not. All groups in a wave clear together. Tiles fall into the gaps and may clear again. The next wave multiplies the effect of each tile by its wave number.

- **Cut** strikes the enemy. A Cut clear on the due lock interrupts a forecast marked interruptible, including the Hem Heron’s **Long Lunge** and the Reef Mite’s **Surf Shear**.
- **Fold** adds guard, up to 8. Neri's **Bias Cut** also strikes for twice the wave number if Fold clears on the pair when the enemy is about to attack.
- **Bloom** mends Neri, up to 24 HP. Health carries forward, so a heal before a finishing blow can help in the next fight.

The enemy forecast counts **pairs locked**, not seconds or music beats. Move and flip while looking for a guard or an interrupt. After all waves, each lock also deals one point of contact damage. A defeated enemy cannot counterattack. Unspent guard absorbs incoming damage and resets when a new fight begins.

## Tailor your pattern deck

The starting deck contains **six pairs**. Each entry is drawn once per shuffled bag, including entries with identical tile patterns; when a bag runs out it is refilled from the deck. The preview is a real draw, not a promise of a particular random color.

After each victory before the Mantle Front, pick one of the edits on offer:

- **Razor Pleat** adds a Cut/Cut pair. More attack, but another entry before the bag cycles.
- **Travel Light** removes the indicated entry. The remaining pairs recur more often; check what healing you are giving up.
- **Cross Stitch** changes the indicated entry into Fold/Fold. Look for chances to block and counter with Bias Cut.
- **Dawn Patch**, offered at Breakwater Reef, adds a Bloom/Bloom entry for more opportunities to mend.

The next fight starts with an empty loom and a freshly shuffled copy of the edited deck. Bring down **The Long Mantle** to complete the crossing. A new run starts with the original deck.
