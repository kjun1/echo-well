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
| 1–4 or click | Take the corresponding reward between fights |

## Read the loom and the opponent

Link **three or more tiles of the same kind** by their sides. An L shape counts; a diagonal alone does not. All groups in a wave clear together. Tiles fall into the gaps and may clear again. The next wave multiplies the effect of each tile by its wave number.

- **Cut** strikes the enemy. A Cut clear on the due lock interrupts a forecast marked interruptible, including the Hem Heron’s **Long Lunge** and the Reef Mite’s **Surf Shear**.
- **Fold** adds guard, up to 8. Neri's **Bias Cut** also strikes for twice the wave number if Fold clears on the pair when the enemy is about to attack.
- **Bloom** mends Neri, up to 28 HP. Health carries forward, so a heal before a finishing blow can help in the next fight.

The enemy forecast counts **pairs locked**, not seconds or music beats. When it reaches the last pair, a short two-note warning and the enemy’s held preparation tell you to plan your response **before you lock**. Steering, flipping and waiting do not repeat that warning. The intent display also works with the sound off. An empty lock advances that forecast but deals **no** damage. Move and flip while looking for a guard or an interrupt. Your taps do not speed up gravity. Hold a direction to repeat; the next pair gets a fresh start rather than inheriting buffered moves. A defeated enemy cannot counterattack.

### Bank a corner, parry a strike

These two connected groups both clear and grant guard. Only the **corner** banks a Thread Catch:

```text
Corner      Straight
F .         F F F
F F
```

The corner can face any direction and can belong to a larger group. Once Neri is holding a Catch, keep a Cut setup for a **later** lock when the forecast says the enemy will strike. Clear Cut on that lock and Neri spends the Catch to cancel the entire attack, keeping her guard. Clearing Cut early does ordinary damage and leaves the Catch ready. A naturally interruptible attack such as Long Lunge does not cost the Catch.

Neri can hold one Catch. A Catch first earned on an attack lock cannot parry that same strike; ordinary Fold guard still applies. If Neri came in holding a Catch and spent it, a new corner on that lock can refill it. Both guard and Catch reset between fronts. An extra Fold/Fold entry can make a corner easier, but it also takes space in the bag that could have brought Cut.

## Tailor your pattern deck

The starting deck contains **six pairs**. Each entry is drawn once per shuffled bag, including entries with identical tile patterns; when a bag runs out it is refilled from the deck. The preview is a real draw, not a promise of a particular random color.

## Choose Neri's build

Neri celebrates after each win. At the first camp choose one reward. A relic kit adds one pair to **each future bag** and gives Neri equipment for the rest of the run. **Travel Light** instead removes the indicated pair. You can still pick a relic at a later camp if you travel light first.

| If you take… | Set up this landing | Then look for… |
| --- | --- | --- |
| **Seam Ripper** + Cut/Cut | Drop the double Cut onto a lone Cut: the vertical three clear normally and bank **Edge**. A simple L of three does damage but does not bank Edge. | Any Cut clear on a later lock spends Edge for **5 extra damage**. **Crosscut** also allows a horizontal three to bank Edge. |
| **Dew Spindle** + Bloom/Bloom | Match Bloom even when Neri is unhurt: it banks **Dew**. Resist spending a ready Fold group until you have the charge. | Clear Fold on a later lock to guard **and deal 4 damage**. A Fold corner can also prepare Thread Catch. **Rainstitch** lets a Cut clear spend Dew instead. |

Each relic holds one charge. A lock that spends it cannot recharge it, even during a cascade. The next encounter starts with the equipment and upgrades you chose, a fresh bag from the edited deck, and no banked Edge or Dew. Neri’s starting techniques remain active whichever build you choose.

At later camps you can take an offered deck edit rather than an upgrade: **Razor Pleat** adds Cut/Cut; **Dawn Patch** adds Bloom/Bloom; **Cross Stitch** changes an entry to Fold/Fold. Read the before/after pair on the offer. Adding a pair means you see it in each bag, but it takes longer to cycle through the other entries. An upgrade alone leaves the bag unchanged.

Defeat **The Long Mantle** to finish the crossing. A new run starts with the original deck and neither relic.

Music sample attributions and applicable terms are included under `licenses/music/` in the Linux package.
