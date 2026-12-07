//! Typed authoring data. English and renderer assets are deliberately separate
//! from the mechanics; the protocol exports their resolved values by stable ID.

use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, de::DeserializeOwned};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    sync::{Arc, LazyLock},
};

mod files;
mod routes;
pub use routes::{Expedition, Map, MapNode, NodeKind, StageCandidate, VisitChoice};

type Table<T> = BTreeMap<String, T>;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub run: Run,
    pub heroes: Table<Hero>,
    pub loadouts: Table<Loadout>,
    pub puzzles: Table<PuzzleRule>,
    pub patterns: Table<Pattern>,
    pub equipment: Equipment,
    pub abilities: Table<Ability>,
    pub decks: Table<Deck>,
    pub tiles: Table<Tile>,
    pub rewards: Table<Edit>,
    pub relics: Table<Relic>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Run {
    pub default_loadout: String,
    pub plans: Vec<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Loadout {
    pub hero: String,
    pub deck: String,
    pub start_coins: u32,
    #[serde(default)]
    pub relics: Vec<String>,
    #[serde(default)]
    pub unlock_after_runs: u32,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hero {
    #[serde(default)]
    pub unlock_after_runs: u32,
    pub puzzle: String,
    pub hp: u32,
    pub guard_cap: u32,
    pub abilities: Vec<String>,
}
#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(tag = "trigger", rename_all = "snake_case", deny_unknown_fields)]
pub enum Ability {
    FoldOnDueIntent { power: u32 },
    FoldCornerCatch {},
    CutOnFirstWave { power: u32 },
}
impl Ability {
    pub fn description(self, template: &str) -> String {
        match self {
            Self::FoldOnDueIntent { power } | Self::CutOnFirstWave { power } => {
                template.replace("{power}", &power.to_string())
            }
            Self::FoldCornerCatch {} => template.to_owned(),
        }
    }
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Deck {
    pub patterns: Vec<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PuzzleRule {
    pub match_size: u8,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Pattern {
    pub tiles: [String; 2],
    #[serde(default)]
    pub shape: crate::model::Shape,
    #[serde(default)]
    pub power: u8,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Equipment {
    pub slots: usize,
    #[serde(default)]
    pub conflicts: Vec<[String; 2]>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Tile {
    pub code: u8,
    pub effect: TileEffect,
}
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Ord, PartialOrd, serde::Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum TileEffect {
    Strike,
    Guard,
    Heal,
}
#[derive(Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Relic {
    Edge { damage: u32 },
    Dew { damage: u32 },
    Upgrade { requires: String },
}

#[derive(Deserialize, JsonSchema)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum Edit {
    Hone {
        prefer: String,
        power: u8,
    },
    Learn {
        ability: String,
    },
    Dismantle {
        relic: String,
    },
    Add {
        pattern: String,
        #[serde(default)]
        grant: Option<String>,
    },
    Upgrade {
        grant: String,
    },
    Remove {
        prefer: String,
    },
    Rebind {
        prefer: String,
        pattern: String,
    },
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Encounters {
    pub plans: Table<Expedition>,
    pub maps: Table<Map>,
    pub visits: Table<Vec<VisitChoice>>,
    pub stage_pools: Table<Vec<StageCandidate>>,
    pub reward_pools: Table<Vec<String>>,
    pub stages: Table<Stage>,
    pub enemies: Table<Enemy>,
    pub intents: Table<Attack>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub enemy: String,
    pub gravity: u32,
    pub reward_pool: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Enemy {
    pub hp: u32,
    pub intents: Vec<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Attack {
    pub damage: u32,
    pub delay: u32,
    #[serde(default)]
    pub cut_interrupt: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct English {
    pub text: Table<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Presentation {
    #[serde(default)]
    pub relics: Table<String>,
    pub actors: Table<Actor>,
    pub tiles: Table<Sigil>,
    pub rewards: Table<String>,
    pub cues: Table<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Actor {
    pub rig: String,
    pub tint: String,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Sigil {
    pub icon: String,
    pub color: String,
}

pub struct Content {
    /// Mechanics compatibility stamp for checkpoints; not an authenticity check.
    pub revision: String,
    /// A complete combat itinerary for stage-only developer rehearsals.
    preview_stages: BTreeMap<String, Vec<String>>,
    pub rules: Rules,
    pub encounters: Encounters,
    pub english: English,
    pub presentation: Presentation,
}

pub fn schemas() -> serde_json::Value {
    // A source file defines any subset of the top-level tables. The assembled
    // catalog still deserializes strictly, with all mandatory sections.
    let fragment = |schema: schemars::Schema| {
        let mut value = serde_json::to_value(schema).unwrap();
        value.as_object_mut().unwrap().remove("required");
        value
    };
    serde_json::json!({"rules":fragment(schema_for!(Rules)),"encounters":fragment(schema_for!(Encounters)),"en":fragment(schema_for!(English)),"presentation":fragment(schema_for!(Presentation))})
}

fn decode<T: DeserializeOwned>(name: &str, src: &str) -> Result<T, String> {
    toml::from_str(src).map_err(|e| format!("{name}: {e}"))
}

fn combine<T: DeserializeOwned>(domain: &str, sources: &[(&str, &str)]) -> Result<T, String> {
    let mut catalog = toml::Table::new();
    for &(name, src) in sources {
        let fragment: toml::Table = decode(name, src)?;
        for (section, value) in fragment {
            let toml::Value::Table(entries) = value else {
                return Err(format!("{name}: expected a table for {section}"));
            };
            let table = catalog
                .entry(&section)
                .or_insert_with(|| toml::Value::Table(toml::Table::new()))
                .as_table_mut()
                .expect("catalog sections are tables");
            for (id, definition) in entries {
                if table.insert(id.clone(), definition).is_some() {
                    return Err(format!("{name}: duplicate definition {section}.{id}"));
                }
            }
        }
    }
    toml::Value::Table(catalog)
        .try_into()
        .map_err(|e| format!("{domain}: {e}"))
}

pub static BUNDLED: LazyLock<Arc<Content>> = LazyLock::new(|| {
    Arc::new(
        Content::from_sources(
            include!(concat!(env!("OUT_DIR"), "/rules.rs")),
            include!(concat!(env!("OUT_DIR"), "/encounters.rs")),
            include!(concat!(env!("OUT_DIR"), "/en.rs")),
            include!(concat!(env!("OUT_DIR"), "/presentation.rs")),
        )
        .expect("bundled content must pass the release validation"),
    )
});

impl Content {
    pub fn parse(
        rules: &str,
        encounters: &str,
        en: &str,
        presentation: &str,
    ) -> Result<Self, String> {
        Self::from_sources(
            &[("rules", rules)],
            &[("encounters", encounters)],
            &[("en", en)],
            &[("presentation", presentation)],
        )
    }

    fn from_sources(
        rules: &[(&str, &str)],
        encounters: &[(&str, &str)],
        en: &[(&str, &str)],
        presentation: &[(&str, &str)],
    ) -> Result<Self, String> {
        let mut hash = 0xcbf29ce484222325u64;
        for (_, document) in rules.iter().chain(encounters) {
            for byte in (document.len() as u64)
                .to_le_bytes()
                .iter()
                .chain(document.as_bytes())
            {
                hash = (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3);
            }
        }
        let mut content = Self {
            revision: format!("m4-{hash:016x}"),
            preview_stages: BTreeMap::new(),
            rules: combine("rules", rules)?,
            encounters: combine("encounters", encounters)?,
            english: combine("en", en)?,
            presentation: combine("presentation", presentation)?,
        };
        content.validate()?;
        content.preview_stages = content.validate_routes()?;
        Ok(content)
    }
    pub fn from_dir(dir: &Path) -> Result<Self, String> {
        let fragments = |domain: &str| -> Result<Vec<(String, String)>, String> {
            let folder = dir.join(domain);
            files::paths(&folder)
                .map_err(|e| format!("{}: {e}", folder.display()))?
                .into_iter()
                .map(|path| {
                    let source = fs::read_to_string(&path)
                        .map_err(|e| format!("{}: {e}", path.display()))?;
                    Ok((path.display().to_string(), source))
                })
                .collect()
        };
        let rules = fragments("rules")?;
        let encounters = fragments("encounters")?;
        let en = fragments("en")?;
        let presentation = fragments("presentation")?;
        fn borrow(sources: &[(String, String)]) -> Vec<(&str, &str)> {
            sources
                .iter()
                .map(|(name, src)| (name.as_str(), src.as_str()))
                .collect()
        }
        Self::from_sources(
            &borrow(&rules),
            &borrow(&encounters),
            &borrow(&en),
            &borrow(&presentation),
        )
    }
    pub fn front_count(&self, map: &str) -> u8 {
        self.preview_stages[map].len() as u8
    }
    pub fn text(&self, kind: &str, id: &str) -> &str {
        &self.english.text[&format!("{kind}.{id}")]
    }
    pub fn hero(&self, hero_id: &str) -> &Hero {
        &self.rules.heroes[hero_id]
    }
    pub fn entry(&self, id: u32, pattern: &str) -> crate::model::Entry {
        let def = &self.rules.patterns[pattern];
        crate::model::Entry {
            id,
            pattern: pattern.into(),
            tiles: def.tiles.each_ref().map(|tile| self.rules.tiles[tile].code),
            shape: def.shape,
            power: def.power,
        }
    }
    pub fn entries(&self, deck: &str) -> Vec<crate::model::Entry> {
        self.rules.decks[deck]
            .patterns
            .iter()
            .enumerate()
            .map(|(i, pattern)| self.entry(i as u32 + 1, pattern))
            .collect()
    }
    pub fn relic_view(&self, id: &str) -> crate::model::RelicView {
        let base = match &self.rules.relics[id] {
            Relic::Upgrade { requires } => requires.as_str(),
            _ => id,
        };
        let damage = match &self.rules.relics[base] {
            Relic::Dew { damage } | Relic::Edge { damage } => *damage,
            Relic::Upgrade { .. } => unreachable!("validated relic family"),
        };
        crate::model::RelicView {
            style: self
                .presentation
                .relics
                .get(id)
                .or_else(|| self.presentation.relics.get(base))
                .cloned()
                .unwrap_or_else(|| "generic".into()),
            requires: (base != id).then(|| base.to_owned()),
            id: id.into(),
            name: self.text("relic", id).into(),
            description: self
                .text("relic", &format!("{id}.description"))
                .replace("{damage}", &damage.to_string()),
            bank: self.text("relic", &format!("{base}.bank")).into(),
        }
    }

    fn require_text(&self, kind: &str, id: &str) -> Result<(), String> {
        let key = format!("{kind}.{id}");
        if self
            .english
            .text
            .get(&key)
            .is_none_or(|text| text.trim().is_empty())
        {
            return Err(format!("en: missing text '{key}'"));
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), String> {
        let r = &self.rules;
        let e = &self.encounters;
        let p = &self.presentation;
        let lookup_tile = |owner: &str, id: &str| reference(&r.tiles, owner, id);
        let unique = |name: &str, values: &[String]| -> Result<(), String> {
            if values.iter().collect::<BTreeSet<_>>().len() != values.len() {
                return Err(format!("{name}: duplicate reference"));
            }
            Ok(())
        };
        for (kind, ids) in [
            ("stage", e.stages.keys().collect::<Vec<_>>()),
            ("enemy", e.enemies.keys().collect()),
            ("intent", e.intents.keys().collect()),
            ("hero", r.heroes.keys().collect()),
            ("loadout", r.loadouts.keys().collect()),
            ("run", e.plans.keys().collect()),
            ("deck", r.decks.keys().collect()),
            ("tile", r.tiles.keys().collect()),
            ("puzzle", r.puzzles.keys().collect()),
            ("ability", r.abilities.keys().collect()),
            ("reward", r.rewards.keys().collect()),
            ("relic", r.relics.keys().collect()),
        ] {
            for id in ids {
                if !valid_id(id) {
                    return Err(format!("{kind}: invalid ID '{id}'"));
                }
                self.require_text(kind, id)?;
            }
        }
        self.require_text("camp", "keep_pattern")?;
        self.require_text("camp", "keep_pattern.description")?;
        if r.rewards.contains_key("keep_pattern") {
            return Err("reward.keep_pattern is reserved for an unavailable camp selection".into());
        }
        reference(&r.loadouts, "run.default_loadout", &r.run.default_loadout)?;
        if r.run.plans.is_empty() {
            return Err("run.plans needs at least one expedition".into());
        }
        unique("run.plans", &r.run.plans)?;
        for id in &r.run.plans {
            reference(&e.plans, "run.plans", id)?;
        }
        for (id, plan) in &e.plans {
            reference(&e.maps, &format!("plan.{id}.map"), &plan.map)?;
            if !r.run.plans.contains(id) {
                return Err(format!("plan.{id} is absent from run.plans"));
            }
        }
        for (id, pool) in &e.reward_pools {
            if !valid_id(id) || pool.is_empty() {
                return Err(format!(
                    "reward_pool.{id}: expected a valid ID and nonempty pool"
                ));
            }
            unique(&format!("reward_pool.{id}"), pool)?;
            for key in pool {
                reference(&r.rewards, &format!("reward_pool.{id}"), key)?;
            }
        }
        for (id, loadout) in &r.loadouts {
            let owner = format!("loadout.{id}");
            reference(&r.heroes, &owner, &loadout.hero)?;
            reference(&r.decks, &owner, &loadout.deck)?;
            self.require_text("loadout", &format!("{id}.description"))?;
            let mut build = crate::battle::Build::default();
            for relic in &loadout.relics {
                reference(&r.relics, &owner, relic)?;
                if !build.permits(relic, self) {
                    return Err(format!("{owner}: ineligible starting relic '{relic}'"));
                }
                build.acquire(relic, self);
            }
        }
        for (id, stage) in &e.stages {
            reference(&e.enemies, &format!("stage.{id}.enemy"), &stage.enemy)?;
            if stage.gravity == 0 {
                return Err(format!("stage.{id}: gravity must be positive"));
            }
            if let Some(pool) = &stage.reward_pool {
                reference(&e.reward_pools, &format!("stage.{id}.reward_pool"), pool)?;
            }
        }
        for (id, enemy) in &e.enemies {
            if enemy.hp == 0 || enemy.intents.is_empty() {
                return Err(format!(
                    "enemy.{id}: expected positive HP and an intent cycle"
                ));
            }
            for key in &enemy.intents {
                reference(&e.intents, &format!("enemy.{id}.intents"), key)?;
            }
        }
        for (id, attack) in &e.intents {
            if attack.delay == 0 || attack.damage == 0 {
                return Err(format!("intent.{id}: delay and damage must be positive"));
            }
        }
        if !r
            .loadouts
            .values()
            .any(|kit| kit.unlock_after_runs == 0 && r.heroes[&kit.hero].unlock_after_runs == 0)
        {
            return Err("loadouts: a new profile needs an unlocked crew and kit".into());
        }
        for (id, hero) in &r.heroes {
            reference(&r.puzzles, &format!("hero.{id}.puzzle"), &hero.puzzle)?;
            if hero.hp == 0 {
                return Err(format!("hero.{id}: HP must be positive"));
            }
            unique(&format!("hero.{id}.abilities"), &hero.abilities)?;
            for key in &hero.abilities {
                reference(&r.abilities, &format!("hero.{id}.abilities"), key)?;
            }
        }
        for (id, ability) in &r.abilities {
            if let Ability::FoldOnDueIntent { power } | Ability::CutOnFirstWave { power } = *ability
                && (power == 0 || power > u32::MAX / 72)
            {
                return Err(format!("ability.{id}: power out of range"));
            }
            let label = format!("{id}.description");
            self.require_text("ability", &label)?;
            if ability
                .description(self.text("ability", &label))
                .contains(['{', '}'])
            {
                return Err(format!("ability.{id}: invalid localization placeholder"));
            }
        }
        let codes: BTreeSet<_> = r.tiles.values().map(|t| t.code).collect();
        if codes.is_empty() || codes.contains(&0) || codes.len() != r.tiles.len() {
            return Err("tiles: expected unique codes other than zero (empty cell)".into());
        }
        for id in r.tiles.keys() {
            self.require_text("tile", &format!("{id}.verb"))?;
        }
        for (id, puzzle) in &r.puzzles {
            if !(2..=crate::model::WIDTH * crate::model::HEIGHT)
                .contains(&usize::from(puzzle.match_size))
            {
                return Err(format!("puzzle.{id}: group size outside board capacity"));
            }
        }
        for (id, pattern) in &r.patterns {
            if !valid_id(id) {
                return Err(format!("pattern: invalid ID '{id}'"));
            }
            for tile in &pattern.tiles {
                lookup_tile(&format!("pattern.{id}"), tile)?;
            }
        }
        for (id, deck) in &r.decks {
            if deck.patterns.is_empty() || deck.patterns.len() > u16::MAX.into() {
                return Err(format!("deck.{id}: invalid starting size"));
            }
            for pattern in &deck.patterns {
                reference(&r.patterns, &format!("deck.{id}"), pattern)?;
            }
        }
        for pair in &r.equipment.conflicts {
            for relic in pair {
                reference(&r.relics, "equipment.conflicts", relic)?;
            }
        }
        for (id, style) in &p.relics {
            reference(&r.relics, "presentation.relics", id)?;
            if !valid_id(style) {
                return Err(format!("presentation.relics.{id}: invalid style '{style}'"));
            }
        }
        for (id, def) in &r.relics {
            self.require_text("relic", &format!("{id}.description"))?;
            match def {
                Relic::Edge { damage } | Relic::Dew { damage } => {
                    if *damage == 0 {
                        return Err(format!("relic.{id}: damage must be positive"));
                    }
                    self.require_text("relic", &format!("{id}.bank"))?;
                }
                Relic::Upgrade { requires } => {
                    reference(&r.relics, &format!("relic.{id}.requires"), requires)?;
                    if matches!(r.relics[requires], Relic::Upgrade { .. }) {
                        return Err(format!("relic.{id} requires a base relic"));
                    }
                }
            }
            if self
                .text("relic", &format!("{id}.description"))
                .replace("{damage}", "")
                .contains(['{', '}'])
            {
                return Err(format!("relic.{id}: invalid localization placeholder"));
            }
        }
        for (id, edit) in &r.rewards {
            self.require_text("reward", &format!("{id}.description"))?;
            let owner = format!("reward.{id}");
            match edit {
                Edit::Upgrade { grant } => {
                    reference(&r.relics, &owner, grant)?;
                    if !matches!(r.relics[grant], Relic::Upgrade { .. }) {
                        return Err(format!("{owner}: expected an upgrade relic"));
                    }
                }
                Edit::Add { pattern, grant } => {
                    if let Some(id) = grant {
                        reference(&r.relics, &owner, id)?;
                        if matches!(r.relics[id], Relic::Upgrade { .. }) {
                            return Err(format!("{owner}: kit needs a base relic"));
                        }
                    }
                    reference(&r.patterns, &owner, pattern)?;
                }
                Edit::Remove { prefer } => lookup_tile(&owner, prefer)?,
                Edit::Rebind { prefer, pattern } => {
                    lookup_tile(&owner, prefer)?;
                    reference(&r.patterns, &owner, pattern)?;
                }
                Edit::Hone { prefer, power } => {
                    lookup_tile(&owner, prefer)?;
                    if *power == 0 {
                        return Err(format!("{owner}: hone power must be positive"));
                    }
                }
                Edit::Learn { ability } => reference(&r.abilities, &owner, ability)?,
                Edit::Dismantle { relic } => reference(&r.relics, &owner, relic)?,
            }
            let template = self.text("reward", &format!("{id}.description"));
            let rest = match edit {
                Edit::Upgrade { .. } | Edit::Learn { .. } | Edit::Dismantle { .. } => {
                    template.to_owned()
                }
                Edit::Remove { .. } | Edit::Hone { .. } => template.replace("{entry}", ""),
                Edit::Add { .. } | Edit::Rebind { .. } => {
                    template.replace("{entry}", "").replace("{pair}", "")
                }
            };
            if rest.contains(['{', '}']) {
                return Err(format!("{owner}: invalid localization placeholder"));
            }
        }
        let color = |v: &str| {
            v.len() == 7 && v.starts_with('#') && v[1..].bytes().all(|b| b.is_ascii_hexdigit())
        };
        for id in e.enemies.keys().chain(r.heroes.keys()) {
            reference(&p.actors, "presentation.actors", id)?;
        }
        for (id, a) in &p.actors {
            if !(e.enemies.contains_key(id) || r.heroes.contains_key(id))
                || !valid_id(&a.rig)
                || !color(&a.tint)
            {
                return Err(format!(
                    "presentation.actors.{id}: invalid actor, rig or tint"
                ));
            }
        }
        for id in r.tiles.keys() {
            reference(&p.tiles, "presentation.tiles", id)?;
        }
        for (id, tile) in &p.tiles {
            reference(&r.tiles, "presentation.tiles", id)?;
            if !color(&tile.color)
                || !["slash", "chevron", "rosette", "diamond"].contains(&tile.icon.as_str())
            {
                return Err(format!("presentation.tiles.{id}: invalid icon or color"));
            }
        }
        for id in r.rewards.keys() {
            reference(&p.rewards, "presentation.rewards", id)?;
        }
        for (id, icon) in &p.rewards {
            reference(&r.rewards, "presentation.rewards", id)?;
            if !["add", "remove", "rebind", "upgrade"].contains(&icon.as_str()) {
                return Err(format!("presentation.rewards.{id}: invalid icon '{icon}'"));
            }
        }
        let sound_ids = [
            "cut",
            "fold",
            "bloom",
            "hit",
            "lock",
            "reward",
            "flip",
            "bank",
            "parry",
            "warning",
            "defeat",
            "victory",
            "edge_bank",
            "edge_spend",
            "dew_bank",
            "dew_spend",
        ];
        for cue in sound_ids.into_iter().chain(["technique", "interrupt"]) {
            reference(&p.cues, "presentation.cues", cue)?;
        }
        for (id, sound) in &p.cues {
            if !valid_id(sound) {
                return Err(format!(
                    "presentation.cues.{id}: invalid sound id '{sound}'"
                ));
            }
        }
        Ok(())
    }
}

fn valid_id(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn reference<T>(table: &Table<T>, from: &str, id: &str) -> Result<(), String> {
    if table.contains_key(id) {
        Ok(())
    } else {
        Err(format!("{from}: unknown reference '{id}'"))
    }
}

/// A validated entry point. Regular play takes the route and opening deck from
/// the run definition; the developer server can select another stage and deck.
#[derive(Clone)]
pub struct Launch {
    pub(crate) content: Arc<Content>,
    pub(crate) route: Arc<[String]>,
    pub(crate) battle: u8,
    pub(crate) deck: String,
    pub(crate) reward: bool,
    pub(crate) is_preview: bool,
}
impl Launch {
    pub fn plan_for(&self, seed: u64) -> &str {
        let plans = &self.content.rules.run.plans;
        let ticket = if self.is_preview {
            0
        } else {
            seed % plans.len() as u64
        };
        &plans[ticket as usize]
    }
    pub fn normal(content: Arc<Content>) -> Self {
        Self {
            battle: 1,
            route: content.preview_stages
                [&content.encounters.plans[&content.rules.run.plans[0]].map]
                .clone()
                .into(),
            deck: content.rules.loadouts[&content.rules.run.default_loadout]
                .deck
                .clone(),
            is_preview: false,
            reward: false,
            content,
        }
    }
    pub fn preview(
        content: Arc<Content>,
        stage: &str,
        deck: &str,
        reward: bool,
    ) -> Result<Self, String> {
        let stage_id = if content.encounters.stages.contains_key(stage) {
            stage.to_owned()
        } else {
            let mut matching = content
                .encounters
                .stages
                .iter()
                .filter(|(_, s)| s.enemy == stage);
            let (key, _) = matching
                .next()
                .ok_or_else(|| format!("unknown stage or staged enemy '{stage}'"))?;
            if matching.next().is_some() {
                return Err(format!(
                    "enemy '{stage}' has multiple stages; specify a stage ID"
                ));
            }
            key.clone()
        };
        reference(&content.rules.decks, "preview deck", deck)?;
        let normal =
            &content.preview_stages[&content.encounters.plans[&content.rules.run.plans[0]].map];
        let (route, index) = if let Some(index) = normal.iter().position(|id| id == &stage_id) {
            (normal.clone(), index)
        } else {
            // An unlisted stage can be rehearsed without inserting it into normal play.
            // If it has a camp, follow it with the real finale so the edit is playable.
            let mut route = vec![stage_id.clone()];
            if content.encounters.stages[&stage_id].reward_pool.is_some() {
                route.push(normal.last().expect("validated route").clone());
            }
            (route, 0)
        };
        if reward && index + 1 == route.len() {
            return Err("the final stage has no reward camp".into());
        }
        Ok(Self {
            battle: (index + 1) as u8,
            route: route.into(),
            deck: deck.into(),
            reward,
            is_preview: true,
            content,
        })
    }
}
