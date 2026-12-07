# Authoring a route, a loadout, or a battle

The Rust runtime loads the four TOML documents **as one catalog**. You can add a front, an attack pattern, a starting deck or a camp edit by combining the implemented mechanics; an entirely new mechanic still belongs in Rust.

| File | What to author |
| --- | --- |
| [rules.toml](rules.toml) | Map entrance IDs and default loadout. Loadouts bind a hero, starting deck and coin purse. Hero stats and abilities, tile effects, decks, camp edits and relics live here. |
| [encounters.toml](encounters.toml) | Travel nodes and their exits, visit choices and combat coin awards; fronts, per-front gravity and camp offers, enemies and their ordered intent cycles. A delay is measured in locked pairs, not input ticks or animation frames. |
| [en.toml](en.toml) | English names, tile verbs, ability explanations and reward descriptions. Use a stable table ID in references; a display name can change without changing behavior. |
| [presentation.toml](presentation.toml) | Actor rig keys and tints, tile icons and colors, camp icons, and semantic sound cue mappings. These select renderable assets; they are not rules or file paths supplied to the client. |

**Example: Breakwater Reef.** In the encounter file, `stages.reef` refers to `reef_mite`, whose first intent is `surf_shear` (7 damage after four locks, interruptible by Cut). The stage's camp includes `sun_patch` from the rules file: it adds a Bloom/Bloom pair. Its display text lives under `reward.sun_patch`; its edit icon is `add`. The mint-tinted Mite rig is reused rather than creating a second gameplay implementation. The Signal Kite can lead to this elite encounter or directly to the Thread Market.

To add another front:

1. Give the stage and enemy lowercase stable IDs. Create or reference the enemy's intents; list them in the desired order. Define the stage's gravity interval and camp IDs. A non-final camp lists one or more reward IDs. If a particular deck and owned build cannot take any of them, the camp offers Keep Pattern and preserves the inventory.
2. Add `stage.<id>`, `enemy.<id>` and any new `intent.<id>` English lines. Map the enemy to an existing rig and a six-digit hex tint. A new deck goes under `[decks.<id>]` with a nonempty list of ordered top/bottom tile ID pairs and a `deck.<id>` name. A new reward reuses `add`, `remove` or `rebind`; its `{entry}` placeholder is the affected inventory ID, and `{pair}` is the localized replacement pair for add/rebind.
3. Check the definitions and try the new front with the real runtime and presentation. You can preview a stage before adding it to the map. To make it reachable in normal play, add a `battle`, `elite` or `boss` node that names the stage, and connect it through a predecessor's `next` list or the run's `starts`. The boss has neither a camp nor an exit.

```sh
cargo run --locked -- validate-content content
PLEATWAKE_CONTENT_DIR=content cargo run --locked -- preview reef cutting 8765
```

Adding or reordering a table is not a shuffle. A deck's pair list sets the initial entry IDs; shuffled bags contain one copy of each owned entry. Removing a pair never deletes the last entry, and a rebind with no eligible entry is not offered. At a new front, HP, deck edits and acquired relics carry forward; the board, guard, Catch, and relic charges reset, and the edited inventory supplies a fresh shuffled bag. The tile codes sent to clients are numeric; their authored IDs, labels, sigils and colors travel in the same snapshot.

## Loadouts and travel

The opening screen reads the eligible loadouts from `[loadouts.<id>]`. A kit's stats and abilities come from its `hero`; its draw bag comes from its `deck`, not from the hero's display name. Neri starts with the six-entry Migration Pack, 28 HP, 8 maximum guard, Thread Catch and Bias Cut. Lio starts with the five-entry Cutter's Pack, 24 HP, 6 maximum guard and First Shear. The shared runner rig has a separate palette for Lio. Either can acquire a relic later.

Thread Catch banks a parry for a Fold corner; a Cut on a later attack lock can spend it. A natural interrupt or killing blow takes precedence. Bias Cut uses `fold_on_due_intent` and its authored power. First Shear uses `cut_on_first_wave`: a Cut match on the first clear wave strikes once for its authored power. A hero without the listed ability does not gain it from an animation or tile icon.

In `[nodes.<id>]`, `next` lists the offered destinations in display order. The starting choices come from `run.starts`. Travel runs forward: every map node must be reachable, and every branch must eventually end at a boss. Stages can exist outside the map for rehearsals.

| Node kind | Data and decision |
| --- | --- |
| `battle`, `elite`, `boss` | Name a stage and the coins awarded for winning. An elite can have its own risk and payout; it is not a hidden universal stat multiplier. A boss has an empty `next` list. |
| `rest`, `event`, `shop` | Offer named choices. `cost` spends coins, `hp_cost` spends HP, `coins` adds coins, `heal` restores up to missing HP, and `reward` applies an eligible deck/relic edit. Unspecified amounts are zero. Every visit must be passable with no money and only 1 HP. |

For example, after Shoal the flock can take a free five-HP patch in the Mending Loft instead of challenging the Hem Heron for three coins and a camp pick. At the Signal Kite it can trade three HP for four coins or drift past; paying HP must leave at least one HP. At the next fork, skip the five-coin Reef fight if the accumulated purse already covers the intended purchase. The Thread Market offers **one** transaction before the Long Mantle; leaving without a purchase is legal.

Node and choice display strings use `node.<id>`, `choice.<id>`, and their `.description` companions. Write descriptions about the trade-off; the runtime supplies actual amounts, affordability and deck previews.

## Reward builds

A starter package combines an `add` operation with a `grant` ID. A player can take only one base relic. A later `upgrade` operation grants an improvement that names its required base; its `deck_after` is unchanged. Players can skip the starter package, specialize at a later camp or keep making ordinary edits.

| Build | Bank on a clear | Spend on a different lock | Optional upgrade |
| --- | --- | --- | --- |
| Seam Ripper: Cut/Cut entry | Three consecutive Cut tiles in a column (a bent triple alone does not count) | Any Cut clear deals 5 extra damage | Crosscut also banks a horizontal triple |
| Dew Spindle: Bloom/Bloom entry | Any Bloom clear, even when the hero is at full HP | A Fold clear deals 4 damage | Rainstitch can also spend on Cut |

A build adds to the selected hero's starting abilities; it does not grant the other hero's kit. Each relic stores at most one charge. A bonus strike applies after the wave's normal tile effects and Bias Cut, before the enemy acts. A lethal normal hit leaves no target and does not spend the charge. The wave that earned it and later waves from the same lock cannot spend it, nor can a spending lock refill it. New charges are credited after retaliation if both fighters are still alive. `snapshot.relics` lists acquired relics and upgrades, `edge_ready` / `dew_ready` describe fight-local banks, and each `offer.grant` is its prospective relic or null. Events use the base relic's ID as source: `charge` to `hero` for a bank, `damage` to `enemy` for the actual bonus (capped at remaining HP).

## Validation and schemas

Each TOML file starts with a schema annotation for compatible editors. [The schemas](schemas/) describe the serialized Rust types. `validate-content` uses those same types to read the files and also checks references, locale keys, allowable rig/icon/sound keys, tile codes, placeholders and gameplay constraints such as a positive intent delay. Errors name the offending file or definition.

When changing a structural type in [content.rs](../src/content.rs), regenerate the checked-in schemas from Rust and run the content tests. No network service or schema registry is required. The checkpoint compatibility stamp covers the exact rules and encounters documents; changing English or a tint alone does not invalidate a saved run. This stamp is not a security signature.

```sh
cargo run --quiet --locked -- schema | python3 -c 'import json,pathlib,sys; [pathlib.Path("content/schemas",name+".schema.json").write_text(json.dumps(schema,indent=2,ensure_ascii=False)+"\n",encoding="utf-8") for name,schema in json.load(sys.stdin).items()]'
cargo test --locked --test content
```

The application embeds the validated catalog for distribution. Use `PLEATWAKE_CONTENT_DIR` with a directory containing all four source documents to preview edits without rebuilding. See [the wire contract](../docs/protocol.md) for reward previews and what the window can observe.
