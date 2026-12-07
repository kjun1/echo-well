# Pleatwake · Player guide

Bring the cloth flock safely past the Long Mantle. You choose who leads it and which stops to visit; health, coins, deck changes and equipment travel with you. If the drop field fills or the leader runs out of health, the journey ends.

## Start

Unpack the Linux x86_64 archive and run `./play.sh` inside it. The package includes the Rust battle runtime and the exported Godot player. No editor is needed. Use a Linux desktop with glibc 2.34 or later, libgcc_s.so.1, and graphics support for Godot's Compatibility renderer. At the title, start a new crossing or continue the saved one.

| Input | Action |
|---|---|
| Left / Right or A / D | Move the falling pair one column |
| Up, W or X | Swap the pair's two tiles |
| Down or S | Lower the pair by one row |
| Space | Lock the pair at the landing outline |
| P or Esc | Pause / resume |
| M | Toggle music and effects |
| B | Inspect your build from the chart or pause menu |
| 1–4 or click | Take the corresponding reward between fights |

On a controller, use the D-pad to navigate menus, **A** to select and **B** to go back. On the chart the D-pad cycles between open destinations, **Y** inspects the build and **A** travels. In combat, steer with left/right, lower with down, flip with **X** and lock with **A**. Press **Start** to pause.

## Choose a crew and plot a route

- **Neri · Seam-runner** starts with 28 HP, room for 8 guard, the six-pair Migration Pack, Thread Catch and Bias Cut. Fold corners give her a way to prepare for a later attack.
- **Lio · Sail-cutter** starts with 24 HP, room for 6 guard and the five-piece Cutter’s Pack, including a horizontal wing, and a Dew Spindle. First Shear adds 1 damage when an attack tile clears in the first wave of a lock. Lio does not start with Neri’s parry.

Neri and Lio start with 2 coins. Choose a chart on the crew picker, or leave **Chart by seed** selected. On the windward chart, the opening fight at Selvedge Shoal leads to the Mending Loft or Crossgrain Reach. The lee passage starts with an outfitter, then a patrol whose opponent can vary. On either chart, select a connected destination and travel to it. Your route determines which enemies, rewards and services you see.

An enemy defeat pays once. A rest or event resolves once. In a shop, each purchase marks that item sold; choose Leave when you are ready to travel. Look at the build and your current health before committing. Winning the final encounter or losing a fight brings you to results. Retry to begin fresh, or return to title.

## Suspend and change settings

Use **Save & return to title** or **Save & quit** in the pause menu to suspend a crossing. **Continue** reopens that checkpoint; a mid-battle save resumes paused. Choosing **Set out** with a checkpoint already present asks before replacing it. Incompatible checkpoints stay on disk until you discard or replace them.

Under **Voyage log & checkpoint** on the title screen, you can review wins and losses, see available crew and kits, or discard an unfinished crossing without erasing history. If the profile cannot be read, this screen offers a separate **Back up & reset unreadable profile** action. It keeps the original in the same directory and starts fresh voyage records without touching your checkpoint or settings. Finish one voyage, win or lose, to unlock Lio’s Outrider kit. **Retry** starts a fresh crossing with the same chart and kit, not the previous build.

Open **Settings** from the title or pause menu. Change the master, music and effects levels; the bottom of each slider switches that channel off. Choose a window size or turn fullscreen on. To rebind a combat action, select its key, then press the replacement; Esc cancels. Restoring the default keys also restores the alternate keyboard bindings.

On Linux, `journey.save` (the active run), `profile.json` (completed voyages and unlocks) and `preferences.cfg` are in Godot’s Pleatwake user directory, normally `~/.local/share/godot/app_userdata/Pleatwake/`.

## Read the loom and the opponent

Link tiles of the same kind by their sides: **three** with Neri’s Threadwork rule, **two** with Lio’s Quick Stitch. An L shape counts; a diagonal alone does not. All groups in a wave clear together. Tiles fall into the gaps and may clear again. The next wave multiplies the effect of each tile by its wave number.

- **Cut** and **Gale** strike the enemy. Each matches only its own kind. Clearing either on the due lock interrupts a forecast marked interruptible, including the Hem Heron’s **Long Lunge** and the Reef Mite’s **Surf Shear**.
- **Fold** adds guard, up to the leader’s limit. Neri's **Bias Cut** also strikes for twice the wave number if Fold clears on the pair when the enemy is about to attack.
- **Bloom** mends the leader, up to their starting maximum HP. Health carries forward, so a heal before a finishing blow can help in the next fight.

The enemy forecast counts **pairs locked**, not seconds or music beats. When it reaches the last pair, a short two-note warning and the enemy’s held preparation tell you to plan your response **before you lock**. Steering, flipping and waiting do not repeat that warning. The intent display also works with the sound off. An empty lock advances that forecast but deals **no** damage. Move and flip while looking for a guard or an interrupt. Your taps do not speed up gravity. Hold a direction to repeat; the next pair gets a fresh start rather than inheriting buffered moves. A defeated enemy cannot counterattack.

### Bank a corner, parry a strike

These two connected groups both clear and grant guard. Only the **corner** banks a Thread Catch:

```text
Corner      Straight
F .         F F F
F F
```

The corner can face any direction and can belong to a larger group. Once Neri is holding a Catch, keep a Cut setup for a **later** lock when the forecast says the enemy will strike. Clear Cut on that lock and Neri spends the Catch to cancel the entire attack, keeping her guard. Clearing Cut early does ordinary damage and leaves the Catch ready. A naturally interruptible attack such as Long Lunge does not cost the Catch.

Only Neri starts with Thread Catch. She can hold one Catch. A Catch first earned on an attack lock cannot parry that same strike; ordinary Fold guard still applies. If Neri came in holding a Catch and spent it, a new corner on that lock can refill it. Both guard and Catch reset between fronts. An extra Fold/Fold entry can make a corner easier, but it also takes space in the bag that could have brought Cut.

## Tailor your pattern deck

Each crew has its own starting deck. Each entry is drawn once per shuffled bag, including entries with identical tile patterns; when a bag runs out it is refilled from the deck. The preview shows the committed next draw and its shape. Most patterns fall in a column. Lio’s Wing carries Gale and Bloom side by side: flip swaps left and right, and each tile settles onto its own column at lock. Wing also strikes for 1 bonus damage if its landing starts a clear.

## Choose a build

The crew celebrates after each win. At the first camp choose one reward. A relic kit adds one pair to **each future bag** and gives the leader equipment for the rest of the run. **Travel Light** instead removes the indicated pair. You can still pick a relic at a later camp if you travel light first.

| If you take… | Set up this landing | Then look for… |
| --- | --- | --- |
| **Seam Ripper** + Cut/Cut | Drop the double Cut onto a lone Cut: the vertical three clear normally and bank **Edge**. A simple L of three does damage but does not bank Edge. | Any Cut clear on a later lock spends Edge for **5 extra damage**. **Crosscut** also allows a horizontal three to bank Edge. |
| **Dew Spindle** + Bloom/Bloom | Match Bloom even at full health: it banks **Dew**. Resist spending a ready Fold group until you have the charge. | Clear Fold on a later lock to guard **and deal 4 damage**. With Neri, a Fold corner can also prepare Thread Catch. **Rainstitch** lets a Cut clear spend Dew instead. |

Each relic holds one charge. A lock that spends it cannot recharge it, even during a cascade. The next encounter starts with the equipment and upgrades you chose, a fresh bag from the edited deck, and no banked Edge or Dew. Your crew’s starting techniques remain active whichever build you choose.

At later camps you can take an offered deck edit rather than an upgrade: **Razor Pleat** adds Cut/Cut; **Dawn Patch** adds Bloom/Bloom; **Cross Stitch** changes an entry to Fold/Fold. Read the before/after pair on the offer. Adding a pair means you see it in each bag, but it takes longer to cycle through the other entries. An upgrade alone leaves the bag unchanged.

Defeat **The Long Mantle** to finish the crossing. A new run starts with the selected kit’s original deck and relics. Two base relics can be held together; each banks and spends its own charge. At the lee outfitter, honing one owned pattern adds 2 damage on its first-wave clear without changing other copies. The outfitter also offers First Shear to crews that have not learned it. At the ferry crossing, you can trade away Dew Spindle and its attached upgrade for coins.

Music sample attributions and applicable terms are included under `licenses/music/` in the Linux package.
