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

type Table<T> = BTreeMap<String, T>;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub run: Run,
    pub heroes: Table<Hero>,
    pub abilities: Table<Ability>,
    pub decks: Table<Deck>,
    pub tiles: Table<Tile>,
    pub rewards: Table<Edit>,
    pub relics: Table<Relic>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Run {
    pub id: String,
    pub hero: String,
    pub deck: String,
    pub stages: Vec<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hero {
    pub hp: u32,
    pub guard_cap: u32,
    pub abilities: Vec<String>,
}
#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(tag = "trigger", rename_all = "snake_case", deny_unknown_fields)]
pub enum Ability {
    FoldOnDueIntent { power: u32 },
    FoldCornerCatch {},
}
impl Ability {
    pub fn description(self, template: &str) -> String {
        match self {
            Self::FoldOnDueIntent { power } => template.replace("{power}", &power.to_string()),
            Self::FoldCornerCatch {} => template.to_owned(),
        }
    }
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Deck {
    pub pairs: Vec<[String; 2]>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Tile {
    pub code: u8,
    pub effect: TileEffect,
}
#[derive(Clone, Copy, PartialEq, Eq, Ord, PartialOrd, Deserialize, JsonSchema)]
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
    Add {
        pair: [String; 2],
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
        pair: [String; 2],
    },
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Encounters {
    pub stages: Table<Stage>,
    pub enemies: Table<Enemy>,
    pub intents: Table<Attack>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub enemy: String,
    pub gravity: u32,
    pub rewards: Vec<String>,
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
    pub rules: Rules,
    pub encounters: Encounters,
    pub english: English,
    pub presentation: Presentation,
}

pub fn schemas() -> serde_json::Value {
    serde_json::json!({"rules":schema_for!(Rules),"encounters":schema_for!(Encounters),"en":schema_for!(English),"presentation":schema_for!(Presentation)})
}

fn decode<T: DeserializeOwned>(name: &str, src: &str) -> Result<T, String> {
    toml::from_str(src).map_err(|e| format!("{name}: {e}"))
}

pub static BUNDLED: LazyLock<Arc<Content>> = LazyLock::new(|| {
    Arc::new(
        Content::parse(
            include_str!("../content/rules.toml"),
            include_str!("../content/encounters.toml"),
            include_str!("../content/en.toml"),
            include_str!("../content/presentation.toml"),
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
        let content = Self {
            rules: decode("rules.toml", rules)?,
            encounters: decode("encounters.toml", encounters)?,
            english: decode("en.toml", en)?,
            presentation: decode("presentation.toml", presentation)?,
        };
        content.validate()?;
        Ok(content)
    }
    pub fn from_dir(dir: &Path) -> Result<Self, String> {
        let read = |name: &str| {
            fs::read_to_string(dir.join(name))
                .map_err(|e| format!("{}: {e}", dir.join(name).display()))
        };
        Self::parse(
            &read("rules.toml")?,
            &read("encounters.toml")?,
            &read("en.toml")?,
            &read("presentation.toml")?,
        )
    }
    pub fn text(&self, kind: &str, id: &str) -> &str {
        &self.english.text[&format!("{kind}.{id}")]
    }
    pub fn hero(&self) -> &Hero {
        &self.rules.heroes[&self.rules.run.hero]
    }
    pub fn pair(&self, ids: &[String; 2]) -> [u8; 2] {
        ids.each_ref().map(|id| self.rules.tiles[id].code)
    }
    pub fn entries(&self, deck: &str) -> Vec<crate::model::Entry> {
        self.rules.decks[deck]
            .pairs
            .iter()
            .enumerate()
            .map(|(i, ids)| crate::model::Entry {
                id: i as u32 + 1,
                tiles: self.pair(ids),
            })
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
            id: id.into(),
            name: self.text("relic", id).into(),
            description: self
                .text("relic", &format!("{id}.description"))
                .replace("{damage}", &damage.to_string()),
            bank: self.text("relic", &format!("{base}.bank")).into(),
        }
    }

    fn validate(&self) -> Result<(), String> {
        let r = &self.rules;
        let e = &self.encounters;
        let p = &self.presentation;
        let translated = |kind: &str, id: &str| -> Result<(), String> {
            let key = format!("{kind}.{id}");
            if self
                .english
                .text
                .get(&key)
                .is_none_or(|v| v.trim().is_empty())
            {
                return Err(format!("en.toml: missing text '{key}'"));
            }
            Ok(())
        };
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
            ("deck", r.decks.keys().collect()),
            ("tile", r.tiles.keys().collect()),
            ("ability", r.abilities.keys().collect()),
            ("reward", r.rewards.keys().collect()),
            ("relic", r.relics.keys().collect()),
            ("run", vec![&r.run.id]),
        ] {
            for id in ids {
                if id.is_empty()
                    || !id.starts_with(|c: char| c.is_ascii_lowercase())
                    || !id
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
                {
                    return Err(format!("{kind}: invalid ID '{id}'"));
                }
                translated(kind, id)?;
            }
        }
        translated("camp", "keep_pattern")?;
        translated("camp", "keep_pattern.description")?;
        if r.rewards.contains_key("keep_pattern") {
            return Err("reward.keep_pattern is reserved for an unavailable camp selection".into());
        }
        reference(&r.heroes, "run.hero", &r.run.hero)?;
        reference(&r.decks, "run.deck", &r.run.deck)?;
        if !(1..=255).contains(&r.run.stages.len()) {
            return Err("run.stages: expected 1 to 255 fronts".into());
        }
        unique("run.stages", &r.run.stages)?;
        for (i, id) in r.run.stages.iter().enumerate() {
            reference(&e.stages, "run.stages", id)?;
            let stage = &e.stages[id];
            if i + 1 == r.run.stages.len() {
                if !stage.rewards.is_empty() {
                    return Err(format!("stage.{id}: final front cannot offer camp edits"));
                }
            } else if stage.rewards.is_empty() {
                return Err(format!(
                    "stage.{id}: a non-final camp needs authored reward choices"
                ));
            }
        }
        for (id, stage) in &e.stages {
            reference(&e.enemies, &format!("stage.{id}.enemy"), &stage.enemy)?;
            if stage.gravity == 0 {
                return Err(format!("stage.{id}: gravity must be positive"));
            }
            unique(&format!("stage.{id}.rewards"), &stage.rewards)?;
            for key in &stage.rewards {
                reference(&r.rewards, &format!("stage.{id}.rewards"), key)?;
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
        for (id, hero) in &r.heroes {
            if hero.hp == 0 {
                return Err(format!("hero.{id}: HP must be positive"));
            }
            unique(&format!("hero.{id}.abilities"), &hero.abilities)?;
            for key in &hero.abilities {
                reference(&r.abilities, &format!("hero.{id}.abilities"), key)?;
            }
        }
        for (id, ability) in &r.abilities {
            if let Ability::FoldOnDueIntent { power } = *ability
                && (power == 0 || power > u32::MAX / 72)
            {
                return Err(format!("ability.{id}: power out of range"));
            }
            let label = format!("{id}.description");
            translated("ability", &label)?;
            if ability
                .description(self.text("ability", &label))
                .contains(['{', '}'])
            {
                return Err(format!("ability.{id}: invalid localization placeholder"));
            }
        }
        if r.tiles.values().map(|t| t.code).collect::<BTreeSet<_>>() != BTreeSet::from([1, 2, 3])
            || r.tiles.len() != 3
            || r.tiles
                .values()
                .map(|t| t.effect)
                .collect::<BTreeSet<_>>()
                .len()
                != 3
        {
            return Err(
                "tiles: this ruleset needs one strike, guard and heal tile, with unique codes 1–3"
                    .into(),
            );
        }
        for id in r.tiles.keys() {
            translated("tile", &format!("{id}.verb"))?;
        }
        for (id, deck) in &r.decks {
            if deck.pairs.is_empty() || deck.pairs.len() > u16::MAX.into() {
                return Err(format!("deck.{id}: invalid starting size"));
            }
            for k in deck.pairs.iter().flatten() {
                lookup_tile(&format!("deck.{id}"), k)?;
            }
        }
        for (id, def) in &r.relics {
            translated("relic", &format!("{id}.description"))?;
            match def {
                Relic::Edge { damage } | Relic::Dew { damage } => {
                    if *damage == 0 {
                        return Err(format!("relic.{id}: damage must be positive"));
                    }
                    translated("relic", &format!("{id}.bank"))?;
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
            translated("reward", &format!("{id}.description"))?;
            let owner = format!("reward.{id}");
            match edit {
                Edit::Upgrade { grant } => {
                    reference(&r.relics, &owner, grant)?;
                    if !matches!(r.relics[grant], Relic::Upgrade { .. }) {
                        return Err(format!("{owner}: expected an upgrade relic"));
                    }
                }
                Edit::Add { pair, grant } => {
                    if let Some(id) = grant {
                        reference(&r.relics, &owner, id)?;
                        if matches!(r.relics[id], Relic::Upgrade { .. }) {
                            return Err(format!("{owner}: kit needs a base relic"));
                        }
                    }
                    for k in pair {
                        lookup_tile(&owner, k)?
                    }
                }
                Edit::Remove { prefer } => lookup_tile(&owner, prefer)?,
                Edit::Rebind { prefer, pair } => {
                    lookup_tile(&owner, prefer)?;
                    for k in pair {
                        lookup_tile(&owner, k)?
                    }
                }
            }
            let template = self.text("reward", &format!("{id}.description"));
            let rest = match edit {
                Edit::Upgrade { .. } => template.to_owned(),
                Edit::Remove { .. } => template.replace("{entry}", ""),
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
                || !["neri", "mite", "heron", "mantle"].contains(&a.rig.as_str())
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
            if !color(&tile.color) || !["slash", "chevron", "rosette"].contains(&tile.icon.as_str())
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
            if !sound_ids.contains(&sound.as_str()) {
                return Err(format!("presentation.cues.{id}: unknown sound '{sound}'"));
            }
        }
        Ok(())
    }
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
}
impl Launch {
    pub fn normal(content: Arc<Content>) -> Self {
        Self {
            battle: 1,
            route: content.rules.run.stages.clone().into(),
            deck: content.rules.run.deck.clone(),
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
        let normal = &content.rules.run.stages;
        let (route, index) = if let Some(index) = normal.iter().position(|id| id == &stage_id) {
            (normal.clone(), index)
        } else {
            // An unlisted stage can be rehearsed without inserting it into normal play.
            // If it has a camp, follow it with the real finale so the edit is playable.
            let mut route = vec![stage_id.clone()];
            if !content.encounters.stages[&stage_id].rewards.is_empty() {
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
            content,
        })
    }
}
