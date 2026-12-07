# Authoring a route, a loadout, or a battle

The Rust runtime loads TOML fragments in four directories **as one catalog**. You can add a front, an attack pattern, a starting deck or a camp edit by combining the implemented mechanics; an entirely new mechanic still belongs in Rust.

| Directory | What to author |
| --- | --- |
| [rules](rules/) | Starting crew, puzzle rules, pattern definitions and decks; abilities, equipment and inventory edits. |
| [encounters](encounters/) | Expedition plans select a map and difficulty. Maps link nodes to stage pools or visits. Stages bind one enemy, gravity and a reward pool. Enemies reference ordered intent cycles (delays count locked pieces). |
| [en](en/) | Localized text keyed by stable IDs. Use the same key for the same meaning across maps, independently of table order. |
| [presentation](presentation/) | Rig IDs and tints, tile sigils, relic visual families, reward icons and sound cues used by the Godot player. |

Each direct `*.toml` child contributes definitions. Within a domain, table entries merge by ID: a second definition of the same entry is an error, not an override. A new file can contribute another hero, enemy, stage, map or translation without registering its path. The fragment schemas allow partial top-level sections; the runtime validates the assembled catalog, references and localized names before play.

**Example: Breakwater Reef.** In [the combat library](encounters/combat.toml), `stages.reef` refers to `reef_mite`, whose first intent is `surf_shear` (7 damage after four locks, interruptible by Cut). The stage's camp includes `sun_patch` from the reward definitions: it adds a Bloom/Bloom pair. Its display text lives under `reward.sun_patch`; its edit icon is `add`. The mint-tinted Mite rig is reused rather than creating a second gameplay implementation. The Signal Kite can lead to this elite encounter or directly to the Thread Market.

To add another front:

1. Give the stage and enemy lowercase stable IDs. Create or reference the enemy's intents; list them in the desired order. Define the stage's gravity interval and optional reward pool ID. A named pool lists one or more reward IDs. If a particular deck and owned build cannot take any of them, the camp offers Keep Pattern and preserves the inventory.
2. Add `stage.<id>`, `enemy.<id>` and any new `intent.<id>` English lines. Map the enemy to an existing rig and a six-digit hex tint. A deck lists pattern IDs in initial inventory order and has a `deck.<id>` name. A new reward reuses `add`, `remove` or `rebind`; its `{entry}` placeholder is the affected inventory ID, and `{pair}` is the localized replacement pair for add/rebind.
3. Check the definitions and try the new front with the real runtime and presentation. You can preview a stage before adding it to the map. To make it reachable in normal play, add a `battle`, `elite` or `boss` node that names a stage pool containing it, and connect it through a predecessor's `next` list or the map's `starts`. The boss has neither a camp nor an exit.

```sh
cargo run --locked -- validate-content content
PLEATWAKE_CONTENT_DIR=content cargo run --locked -- preview reef cutting 8765
```

Adding or reordering a table is not a shuffle. A deck's pattern list sets the initial entry IDs; shuffled bags contain one copy of each owned entry. Removing a pair never deletes the last entry, and a rebind with no eligible entry is not offered. At a new front, HP, deck edits and acquired relics carry forward; the board, guard, Catch, and relic charges reset, and the edited inventory supplies a fresh shuffled bag. The tile codes sent to clients are numeric; their authored IDs, labels, sigils and colors travel in the same snapshot.

## Loadouts and travel

The opening screen reads the eligible loadouts from `[loadouts.<id>]`. A kit's stats and abilities come from its `hero`; its draw bag comes from its `deck`, not from the hero's display name. Neri starts with the six-entry Migration Pack, 28 HP, 8 maximum guard, Thread Catch and Bias Cut. Lio starts with the five-entry Cutter's Pack, 24 HP, 6 maximum guard and First Shear. The shared runner rig has a separate palette for Lio. Lio starts with a Dew Spindle; Outrider unlocks after one finished voyage and equips a different pack and relic.

The hero selects a puzzle rule: Neri’s Threadwork clears connected groups of at least three, and Lio’s Quick Stitch clears groups of two. In [patterns.toml](rules/patterns.toml), each pattern defines two tile IDs, a shape (`column` or `row`) and optional first-wave damage (`power`). Flip swaps the tiles; a row separates on landing to fill its columns. Tiles can reuse a strike, guard or heal effect with their own match identity and any unique nonzero byte code. For example, Wing carries a Gale strike tile, which does not match a neighboring Cut. Rebinding an entry replaces its pattern and power; honing one changes its power without changing other copies.

Thread Catch banks a parry for a Fold corner; a Cut on a later attack lock can spend it. A natural interrupt or killing blow takes precedence. Bias Cut uses `fold_on_due_intent` and its authored power. First Shear uses `cut_on_first_wave`: a Cut match on the first clear wave strikes once for its authored power. A hero without the listed ability does not gain it from an animation or tile icon.

In `[maps.<map>.nodes.<id>]`, `next` lists the offered destinations. Starting choices come from that map's `starts`. Each expedition plan names one map and a difficulty; the crew picker can choose the plan or let the seed select from `run.plans`. The Leeward Passage opens with an outfitter and a wandering patrol instead of the Migration's Shoal fight. Travel runs forward: every map node must be reachable, and every branch must eventually end at a boss. Stages can exist outside the map for rehearsals.

| Node kind | Data and decision |
| --- | --- |
| `battle`, `elite`, `boss` | Name a stage pool and the coins awarded for winning. Eligible candidates satisfy the plan difficulty and battle number (`min_difficulty`, `min_battle`). A node-specific seeded draw picks one; every pool needs an unconditional candidate. An elite can have its own risk and payout; it is not a hidden universal stat multiplier. A boss has an empty `next` list. |
| `rest`, `event`, `shop` | Reference a list of named visit choices. `cost` spends coins, `hp_cost` spends HP, `coins` adds coins, `heal` restores up to missing HP, and `reward` applies an eligible deck/relic edit. Unspecified amounts are zero. Every visit must be passable with no money and only 1 HP. |

For example, after Shoal the flock can take a free five-HP patch in the Mending Loft instead of challenging the Hem Heron for three coins and a camp pick. At the Signal Kite it can trade three HP for four coins or drift past; paying HP must leave at least one HP. At the next fork, skip the five-coin Reef fight if the accumulated purse already covers the intended purchase. The Thread Market stocks each product once. Purchases stay sold when resuming; a separate, free `exit = true` choice returns the visitor to the map, with or without a purchase.

Node and choice display strings use `node.<id>`, `choice.<id>`, and their `.description` companions. Write descriptions about the trade-off; the runtime supplies actual amounts, affordability and deck previews.

## Reward builds

A starter package combines an `add` operation with a `grant` ID. The equipment policy sets the base slot count and any forbidden ID pairs. The current policy allows both base relics. A later `upgrade` operation grants an improvement that names its required base; its `deck_after` is unchanged. Players can skip the starter package, specialize at a later camp or keep making ordinary edits.

| Build | Bank on a clear | Spend on a different lock | Optional upgrade |
| --- | --- | --- | --- |
| Seam Ripper: Cut/Cut entry | Three consecutive Cut tiles in a column (a bent triple alone does not count) | Any Cut clear deals 5 extra damage | Crosscut also banks a horizontal triple |
| Dew Spindle: Bloom/Bloom entry | Any Bloom clear, even when the hero is at full HP | A Fold clear deals 4 damage | Rainstitch can also spend on Cut |

A `learn` reward adds a technique the crew does not yet own. A `dismantle` reward removes a relic and any upgrades requiring it. A `hone` reward raises the power of one eligible owned pattern. Each relic stores at most one charge. A bonus strike applies after the wave's tile effects, piece power and crew techniques, in equipment acquisition order, before the enemy acts. A lethal normal hit leaves no target and does not spend the charge. The wave that earned it and later waves from the same lock cannot spend it, nor can a spending lock refill it. New charges are credited after retaliation if both fighters are still alive. `snapshot.relics` lists acquired relics and upgrades, `charged_relics` lists occupied fight-local banks, and each `offer.grant` is its prospective relic or null. Events use the base relic's ID as source: `charge` to `hero` for a bank, `damage` to `enemy` for the actual bonus (capped at remaining HP).

## Validation and schemas

Each TOML file starts with a schema annotation for compatible editors. [The schemas](schemas/) describe the serialized Rust types. `validate-content` uses those same types to read the files and also checks references, locale keys, allowable rig/icon/sound keys, tile codes, placeholders and gameplay constraints such as a positive intent delay. Errors name the offending file or definition.

When changing a structural type in [content.rs](../src/content.rs), regenerate the checked-in schemas from Rust and run the content tests. No network service or schema registry is required. The checkpoint compatibility stamp covers the exact rules and encounters documents; changing English or a tint alone does not invalidate a saved run. This stamp is not a security signature.

```sh
cargo run --quiet --locked -- schema | python3 -c 'import json,pathlib,sys; [pathlib.Path("content/schemas",name+".schema.json").write_text(json.dumps(schema,indent=2,ensure_ascii=False)+"\n",encoding="utf-8") for name,schema in json.load(sys.stdin).items()]'
cargo test --locked --test content
```

The application embeds the validated catalog for distribution. Use `PLEATWAKE_CONTENT_DIR` with the catalog root containing the four domain directories to preview edits without rebuilding. See [the wire contract](../docs/protocol.md) for reward previews and what the window can observe.
