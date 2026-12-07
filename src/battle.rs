//! The caravan's route, combat resolution, and finite supply deck.

use crate::content::{Ability, Content, Edit, Enemy, Relic, TileEffect};
use crate::model::{Board, Entry, Event, Intent, Offer, Piece};

use std::collections::{BTreeMap, BTreeSet};

impl Enemy {
    pub(crate) fn intent(&self, placed: u64, content: &Content) -> Intent {
        let intents = &content.encounters.intents;
        let cycle: u64 = self
            .intents
            .iter()
            .map(|id| u64::from(intents[id].delay))
            .sum();
        let mut beat = placed % cycle;
        for id in &self.intents {
            let attack = &intents[id];
            if beat < u64::from(attack.delay) {
                return Intent {
                    id: id.to_owned(),
                    name: content.text("intent", id).into(),
                    damage: attack.damage,
                    cut_interrupt: attack.cut_interrupt,
                    in_pairs: attack.delay - beat as u32,
                };
            }
            beat -= u64::from(attack.delay);
        }
        unreachable!("validated nonempty, positive intent cycle")
    }
}

/// Run-owned equipment and techniques. Acquisition order breaks ties between effects.
#[derive(Default)]
pub(crate) struct Build {
    pub relics: Vec<String>,
    pub abilities: Vec<String>,
}
impl Build {
    pub fn permits(&self, id: &str, content: &Content) -> bool {
        let rules = &content.rules;
        if self.relics.iter().any(|r| r == id)
            || rules.equipment.conflicts.iter().any(|pair| {
                (pair[0] == id && self.relics.contains(&pair[1]))
                    || (pair[1] == id && self.relics.contains(&pair[0]))
            })
        {
            return false;
        }
        match &rules.relics[id] {
            Relic::Upgrade { requires } => self.relics.contains(requires),
            _ => {
                self.relics
                    .iter()
                    .filter(|r| !matches!(rules.relics[*r], Relic::Upgrade { .. }))
                    .count()
                    < rules.equipment.slots
            }
        }
    }
    pub fn acquire(&mut self, id: &str, content: &Content) {
        debug_assert!(self.permits(id, content));
        self.relics.push(id.into());
    }
    pub fn dismantle(&mut self, id: &str, content: &Content) {
        self.relics.retain(|r| r != id && !matches!(&content.rules.relics[r], Relic::Upgrade { requires } if requires == id));
    }
    fn extended(&self, id: &str, content: &Content) -> bool {
        self.relics.iter().any(
            |r| matches!(&content.rules.relics[r], Relic::Upgrade { requires } if requires == id),
        )
    }
}

pub(crate) struct Health {
    pub hero_id: String,
    pub hp: u32,
    pub max_hp: u32,
    pub guard: u32,
    pub catch_ready: bool,
    pub charged: BTreeSet<String>,
    pub enemy_hp: u32,
}

fn effect(events: &mut Vec<Event>, source: &str, target: &str, kind: &str, wave: u32, amount: u32) {
    if amount != 0 {
        events.push(Event::Effect {
            source: source.into(),
            target: target.into(),
            kind: kind.into(),
            wave,
            amount,
        });
    }
}

impl Health {
    fn strike(&mut self, events: &mut Vec<Event>, source: &str, wave: u32, power: u32) {
        let damage = power.min(self.enemy_hp);
        self.enemy_hp -= damage;
        effect(events, source, "enemy", "damage", wave, damage);
    }

    /// One lock is one beat. Resolve every clear before retaliation. Only a Catch
    /// held before this lock can pay for a parry; a new corner is banked last.
    pub fn resolve(
        &mut self,
        board: &mut Board,
        piece: Piece,
        intent: &Intent,
        content: &Content,
        build: &Build,
        events: &mut Vec<Event>,
    ) {
        board.lock(piece);
        events.push(Event::Locked {
            id: piece.id,
            entry_id: piece.entry_id,
            shape: piece.shape,
            x: piece.x,
            y: piece.y,
            tiles: piece.tiles,
        });
        let hero = content.hero(&self.hero_id);
        let match_size = content.rules.puzzles[&hero.puzzle].match_size;
        let catch_id = build
            .abilities
            .iter()
            .find(|id| matches!(content.rules.abilities[*id], Ability::FoldCornerCatch {}));
        let started_charged = self.charged.clone();
        let mut earned = BTreeMap::new();
        let mut corner_wave = None;
        let mut cut_wave = None;
        for wave in 1.. {
            let Some(clear) = board.clear_wave(match_size) else {
                break;
            };
            let mut matched = BTreeSet::new();
            let mut cut_lines = (false, false);
            let mut cut_source = None;
            let counts = clear
                .tiles
                .iter()
                .fold(BTreeMap::new(), |mut totals, &code| {
                    *totals.entry(code).or_insert(0u32) += wave;
                    totals
                });
            events.push(Event::Clear {
                wave,
                cells: clear.cells,
                tiles: clear.tiles,
            });
            for (id, tile) in &content.rules.tiles {
                let Some(&amount) = counts.get(&tile.code) else {
                    continue;
                };
                matched.insert(tile.effect);
                match tile.effect {
                    TileEffect::Strike => {
                        self.strike(events, id, wave, amount);
                        cut_source.get_or_insert(id);
                        cut_lines.0 |= clear.verticals.contains(&tile.code);
                        cut_lines.1 |= clear.horizontals.contains(&tile.code);
                    }
                    TileEffect::Guard => {
                        let gained = amount.min(hero.guard_cap - self.guard);
                        self.guard += gained;
                        effect(events, id, "hero", "guard", wave, gained);
                        if clear.corners.contains(&tile.code) {
                            corner_wave.get_or_insert(wave);
                        }
                    }
                    TileEffect::Heal => {
                        let healed = amount.min(self.max_hp - self.hp);
                        self.hp += healed;
                        effect(events, id, "hero", "heal", wave, healed);
                    }
                }
            }
            if let Some(id) = cut_source {
                cut_wave.get_or_insert((wave, id));
            }
            let strike = matched.contains(&TileEffect::Strike);
            let guard = matched.contains(&TileEffect::Guard);
            if wave == 1 && piece.power > 0 {
                self.strike(events, "honed_pattern", wave, u32::from(piece.power));
            }
            for id in &build.abilities {
                match content.rules.abilities[id] {
                    Ability::CutOnFirstWave { power } if strike && wave == 1 => {
                        self.strike(events, id, wave, power)
                    }
                    Ability::FoldOnDueIntent { power } if guard && intent.in_pairs == 1 => {
                        self.strike(events, id, wave, power * wave)
                    }
                    _ => {}
                }
            }
            for id in &build.relics {
                let extended = build.extended(id, content);
                let (charge, spend, damage) = match content.rules.relics[id] {
                    Relic::Edge { damage } => {
                        (cut_lines.0 || extended && cut_lines.1, strike, damage)
                    }
                    Relic::Dew { damage } => (
                        matched.contains(&TileEffect::Heal),
                        guard || extended && strike,
                        damage,
                    ),
                    Relic::Upgrade { .. } => continue,
                };
                if charge {
                    earned.entry(id).or_insert(wave);
                }
                if spend && self.enemy_hp > 0 && self.charged.remove(id) {
                    self.strike(events, id, wave, damage);
                }
            }
        }
        if self.enemy_hp == 0 {
            return;
        }
        if intent.in_pairs == 1 {
            match (cut_wave, catch_id) {
                (Some((wave, cut_id)), _) if intent.cut_interrupt => {
                    effect(events, cut_id, "enemy", "interrupt", wave, intent.damage);
                }
                (Some((wave, _)), Some(id)) if self.catch_ready => {
                    self.catch_ready = false;
                    effect(events, id, "enemy", "parry", wave, intent.damage);
                }
                _ => {
                    let block = intent.damage.min(self.guard);
                    self.guard -= block;
                    effect(events, "intent", "hero", "block", 0, block);
                    let damage = (intent.damage - block).min(self.hp);
                    self.hp -= damage;
                    effect(events, "intent", "hero", "damage", 0, damage);
                }
            }
        }
        if self.hp > 0
            && !self.catch_ready
            && let (Some(wave), Some(id)) = (corner_wave, catch_id)
        {
            self.catch_ready = true;
            effect(events, id, "hero", "prime", wave, 1);
        }
        // Neither a later cascade nor a matching shape on the spending wave
        // refills the bank until another lock. Full HP does not suppress Bloom.
        if self.hp > 0 {
            for id in &build.relics {
                if !started_charged.contains(id)
                    && let Some(&wave) = earned.get(id)
                {
                    self.charged.insert(id.clone());
                    effect(events, id, "hero", "charge", wave, 1);
                }
            }
        }
    }
}

#[derive(Clone)]
pub(crate) struct Supply {
    pub entries: Vec<Entry>,
    bag: Vec<Entry>,
    random: u64,
}

pub(crate) fn mix(mut n: u64) -> u64 {
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    n ^ (n >> 31)
}

impl Supply {
    pub fn new(entries: Vec<Entry>, seed: u64, battle: u8) -> Self {
        let random = mix(seed ^ (u64::from(battle).wrapping_mul(0xd1b5_4a32_d192_ed03)));
        Self {
            entries,
            bag: Vec::new(),
            random,
        }
    }

    pub fn draw(&mut self) -> Entry {
        if self.bag.is_empty() {
            self.bag.clone_from(&self.entries);
            for i in (1..self.bag.len()).rev() {
                self.random = self.random.wrapping_add(0x9e37_79b9_7f4a_7c15);
                let j = ((u128::from(mix(self.random)) * (i as u128 + 1)) >> 64) as usize;
                self.bag.swap(i, j);
            }
        }
        self.bag.pop().expect("supply contains at least one entry")
    }

    pub fn remaining(&self) -> u32 {
        self.bag.len() as u32
    }

    pub fn offer(&self, id: &str, next_id: u32, content: &Content, build: &Build) -> Option<Offer> {
        let edit = &content.rules.rewards[id];
        let grant = match edit {
            Edit::Add { grant, .. } => grant.as_deref(),
            Edit::Upgrade { grant } => Some(grant.as_str()),
            _ => None,
        };
        if grant.is_some_and(|id| !build.permits(id, content)) {
            return None;
        }
        let mut after = self.entries.clone();
        let (entry_id, pattern) = match edit {
            Edit::Upgrade { .. } => (None, None),
            Edit::Learn { ability } => {
                if build.abilities.contains(ability) {
                    return None;
                }
                (None, None)
            }
            Edit::Dismantle { relic } => {
                if !build.relics.contains(relic) {
                    return None;
                }
                (None, None)
            }
            Edit::Add { pattern, .. } => {
                after.push(content.entry(next_id, pattern));
                (Some(next_id), Some(pattern))
            }
            Edit::Remove { prefer } => {
                if after.len() < 2 {
                    return None;
                }
                let code = content.rules.tiles[prefer].code;
                let i = after
                    .iter()
                    .position(|e| e.tiles == [code; 2])
                    .or_else(|| after.iter().position(|e| e.tiles.contains(&code)))?;
                (Some(after.remove(i).id), None)
            }
            Edit::Rebind { prefer, pattern } => {
                let code = content.rules.tiles[prefer].code;
                let entry = after
                    .iter_mut()
                    .find(|e| e.tiles.contains(&code) && &e.pattern != pattern)?;
                *entry = content.entry(entry.id, pattern);
                (Some(entry.id), Some(pattern))
            }
            Edit::Hone { prefer, power } => {
                let code = content.rules.tiles[prefer].code;
                let entry = after
                    .iter_mut()
                    .find(|e| e.tiles.contains(&code) && e.power.checked_add(*power).is_some())?;
                entry.power += power;
                (Some(entry.id), None)
            }
        };
        let mut description = content
            .text("reward", &format!("{id}.description"))
            .to_owned();
        if let Some(n) = entry_id {
            description = description.replace("{entry}", &n.to_string());
        }
        if let Some(pattern) = pattern {
            let ids = &content.rules.patterns[pattern].tiles;
            description = description.replace(
                "{pair}",
                &format!(
                    "{} / {}",
                    content.text("tile", &ids[0]),
                    content.text("tile", &ids[1])
                ),
            );
        }
        Some(Offer {
            grant: grant.map(|id| content.relic_view(id)),
            id: id.to_owned(),
            name: content.text("reward", id).into(),
            icon: content.presentation.rewards[id].clone(),
            description,
            deck_after: after,
        })
    }

    pub fn offers(
        &self,
        next_id: u32,
        stage: &crate::content::Stage,
        content: &Content,
        build: &Build,
    ) -> Vec<Offer> {
        let mut offers: Vec<_> = stage
            .reward_pool
            .iter()
            .flat_map(|pool| &content.encounters.reward_pools[pool])
            .filter_map(|id| self.offer(id, next_id, content, build))
            .collect();

        if offers.is_empty() {
            // Custom stages may offer only inapplicable edits or another family's
            // upgrades. Keep the *actual* deck intact instead of stranding a run.
            offers.push(Offer {
                id: "keep_pattern".into(),
                name: content.text("camp", "keep_pattern").into(),
                description: content.text("camp", "keep_pattern.description").into(),
                grant: None,
                icon: "keep".into(),
                deck_after: self.entries.clone(),
            });
        }
        offers
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::BUNDLED;
    fn neri_build() -> Build {
        Build {
            abilities: BUNDLED.hero("neri").abilities.clone(),
            ..Default::default()
        }
    }
    const CUT: u8 = 1;
    const FOLD: u8 = 2;
    const BLOOM: u8 = 3; // Fixed input fixture codes from the bundled campaign.
    #[test]
    fn each_bag_contains_each_owned_id_once_and_edits_persist() {
        let supply = Supply::new(BUNDLED.entries("migration"), 4, 1);
        for offer in supply.offers(
            7,
            &BUNDLED.encounters.stages["shoal"],
            &BUNDLED,
            &neri_build(),
        ) {
            let entries = offer.deck_after;
            let mut bag = Supply::new(entries.clone(), 4, 2);
            let mut target: Vec<_> = entries.iter().map(|e| e.id).collect();
            target.sort();
            for _ in 0..4 {
                let mut drawn = Vec::new();
                for _ in 0..entries.len() {
                    let item = bag.draw();
                    assert!(entries.contains(&item));
                    drawn.push(item.id);
                }
                drawn.sort();
                assert_eq!(drawn, target);
                assert_eq!(bag.remaining(), 0);
            }
        }
    }

    #[test]
    fn guard_riposte_and_actual_damage_are_capped_and_ordered() {
        let mut board = Board::default();
        board.0[11][0] = FOLD;
        board.0[11][1] = FOLD;
        let mut hp = Health {
            hero_id: "neri".into(),
            catch_ready: false,
            charged: BTreeSet::new(),
            hp: 1,
            max_hp: 24,
            guard: 7,
            enemy_hp: 20,
        };
        let mut events = Vec::new();
        hp.resolve(
            &mut board,
            Piece {
                shape: crate::model::Shape::Column,
                power: 0,
                id: 4,
                entry_id: 2,
                x: 2,
                y: 10,
                tiles: [CUT, FOLD],
            },
            &Intent {
                id: "test".into(),
                name: "test".into(),
                cut_interrupt: false,
                damage: 12,
                in_pairs: 1,
            },
            &BUNDLED,
            &neri_build(),
            &mut events,
        );
        assert_eq!((hp.hp, hp.guard, hp.enemy_hp), (0, 0, 18));
        let effects: Vec<_> = events
            .iter()
            .filter_map(|e| {
                if let Event::Effect {
                    source,
                    kind,
                    wave,
                    amount,
                    ..
                } = e
                {
                    Some((source.as_str(), kind.as_str(), *wave, *amount))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(
            effects,
            [
                ("fold", "guard", 1, 1),
                ("bias_cut", "damage", 1, 2),
                ("intent", "block", 0, 8),
                ("intent", "damage", 0, 1)
            ]
        );
    }

    #[test]
    fn falling_cut_group_interrupts_the_announced_lunge_on_wave_two() {
        let mut board = Board::default();
        board.0[11][..5].copy_from_slice(&[BLOOM, BLOOM, 0, CUT, CUT]);
        let mut hp = Health {
            hero_id: "neri".into(),
            catch_ready: false,
            charged: BTreeSet::new(),
            hp: 23,
            max_hp: 24,
            guard: 2,
            enemy_hp: 24,
        };
        let intent = BUNDLED.encounters.enemies["hem_heron"].intent(5, &BUNDLED);
        assert_eq!(
            (
                intent.name.as_str(),
                intent.damage,
                intent.in_pairs,
                intent.cut_interrupt
            ),
            ("Long Lunge", 8, 1, true)
        );
        let mut events = Vec::new();
        hp.resolve(
            &mut board,
            Piece {
                shape: crate::model::Shape::Column,
                power: 0,
                id: 6,
                entry_id: 3,
                x: 2,
                y: 10,
                tiles: [CUT, BLOOM],
            },
            &intent,
            &BUNDLED,
            &neri_build(),
            &mut events,
        );
        assert_eq!((hp.hp, hp.guard, hp.enemy_hp), (24, 2, 18));
        let waves: Vec<_> = events
            .iter()
            .filter_map(|e| {
                if let Event::Clear { cells, tiles, wave } = e {
                    Some((*wave, cells.clone(), tiles.clone()))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(
            waves,
            [
                (1, vec![[0, 11], [1, 11], [2, 11]], vec![BLOOM; 3]),
                (2, vec![[2, 11], [3, 11], [4, 11]], vec![CUT; 3])
            ]
        );
        assert!(
            matches!(events.last(),Some(Event::Effect{kind,wave:2,amount:8,..}) if kind=="interrupt")
        );
        assert_eq!(board.0, [[0; 6]; 12]);
    }

    #[test]
    fn a_corner_can_refresh_a_spent_catch_but_cannot_pay_for_its_own_lock() {
        // Both halves matter: the lower Fold completes an elbow, pulling the
        // upper Cut down beside the two Cut tiles for a second-wave strike.
        for (ready, natural, expected_modes, expected_hp, expected_guard) in [
            (false, false, vec!["prime"], 21, 0),
            (true, false, vec!["parry", "prime"], 24, 3),
            (true, true, vec!["interrupt"], 24, 3),
        ] {
            let mut board = Board::default();
            board.0[11][1..5].copy_from_slice(&[FOLD, FOLD, CUT, CUT]);
            let mut hp = Health {
                hero_id: "neri".into(),
                hp: 24,
                max_hp: 24,
                guard: 0,
                catch_ready: ready,
                charged: BTreeSet::new(),
                enemy_hp: 24,
            };
            let mut events = Vec::new();
            hp.resolve(
                &mut board,
                Piece {
                    shape: crate::model::Shape::Column,
                    power: 0,
                    id: 4,
                    entry_id: 1,
                    x: 2,
                    y: 9,
                    tiles: [CUT, FOLD],
                },
                &Intent {
                    id: "test".into(),
                    name: "test".into(),
                    damage: 6,
                    cut_interrupt: natural,
                    in_pairs: 1,
                },
                &BUNDLED,
                &neri_build(),
                &mut events,
            );
            let modes: Vec<_> = events
                .iter()
                .filter_map(|e| match e {
                    Event::Effect {
                        kind,
                        source,
                        target,
                        amount,
                        wave,
                        ..
                    } if kind == "parry" => {
                        assert_eq!(
                            (source.as_str(), target.as_str(), *amount, *wave),
                            ("thread_catch", "enemy", 6, 2)
                        );
                        Some(kind.as_str())
                    }
                    Event::Effect {
                        kind,
                        source,
                        target,
                        amount,
                        wave,
                        ..
                    } if kind == "prime" => {
                        assert_eq!(
                            (source.as_str(), target.as_str(), *amount, *wave),
                            ("thread_catch", "hero", 1, 1)
                        );
                        Some(kind.as_str())
                    }
                    Event::Effect { kind, .. } if kind == "interrupt" => Some(kind.as_str()),
                    _ => None,
                })
                .collect();
            assert_eq!(modes, expected_modes);
            assert_eq!(
                (hp.hp, hp.guard, hp.enemy_hp, hp.catch_ready),
                (expected_hp, expected_guard, 16, true)
            );
        }
    }

    #[test]
    fn two_disconnected_fold_lines_do_not_prime_a_catch() {
        let mut board = Board::default();
        board.0[11][..3].fill(FOLD);
        for row in &mut board.0[9..] {
            row[5] = FOLD;
        }
        let clear = board.clear_wave(3).unwrap();
        assert_eq!(clear.tiles, vec![FOLD; 6]);
        assert!(!clear.corners.contains(&FOLD));
    }

    fn resolve_relic_fixture(
        board: Board,
        pair: [u8; 2],
        grants: &[&str],
        charged: bool,
        enemy_hp: u32,
        due: bool,
    ) -> (Health, Vec<Event>) {
        let mut build = neri_build();
        for id in grants {
            build.acquire(id, &BUNDLED);
        }
        let mut health = Health {
            hero_id: "neri".into(),
            hp: 28,
            max_hp: 28,
            enemy_hp,
            guard: 0,
            catch_ready: false,
            charged: if charged {
                BTreeSet::from([grants[0].to_owned()])
            } else {
                BTreeSet::new()
            },
        };
        let mut board = board;
        let mut piece = Piece {
            shape: crate::model::Shape::Column,
            power: 0,
            id: 6,
            entry_id: 1,
            x: 2,
            y: 0,
            tiles: pair,
        };
        piece.y = board.landing(piece);
        let intent = Intent {
            id: "test".into(),
            name: "test".into(),
            damage: 6,
            in_pairs: if due { 1 } else { 2 },
            cut_interrupt: false,
        };
        let mut events = Vec::new();
        health.resolve(&mut board, piece, &intent, &BUNDLED, &build, &mut events);
        (health, events)
    }

    fn relic_effects<'a>(events: &'a [Event], id: &str) -> Vec<(&'a str, u32, u32)> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Effect {
                    source,
                    kind,
                    wave,
                    amount,
                    ..
                } if source == id => Some((kind.as_str(), *wave, *amount)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn seam_ripper_needs_a_straight_triple_and_crosscut_extends_its_axis() {
        let mut vertical = Board::default();
        vertical.0[11][2] = CUT;
        let (new, events) =
            resolve_relic_fixture(vertical, [CUT, CUT], &["seam_ripper"], false, 24, false);
        assert!(!new.charged.is_empty());
        assert_eq!(new.enemy_hp, 21);
        assert_eq!(relic_effects(&events, "seam_ripper"), [("charge", 1, 1)]);

        for (family, ready, expected) in [
            (vec!["seam_ripper"], false, vec![]),
            (
                vec!["seam_ripper", "crosscut"],
                false,
                vec![("charge", 1, 1)],
            ),
            (
                vec!["seam_ripper", "crosscut"],
                true,
                vec![("damage", 1, 5)],
            ),
        ] {
            let mut horizontal = Board::default();
            horizontal.0[11][..2].fill(CUT);
            let (end, events) =
                resolve_relic_fixture(horizontal, [BLOOM, CUT], &family, ready, 24, false);
            assert_eq!(relic_effects(&events, "seam_ripper"), expected);
            assert_eq!(!end.charged.is_empty(), expected == [("charge", 1, 1)]);
        }
        let mut elbow = Board::default();
        elbow.0[11][1] = CUT;
        let (end, _) = resolve_relic_fixture(
            elbow,
            [CUT, CUT],
            &["seam_ripper", "crosscut"],
            false,
            24,
            false,
        );
        assert!(
            end.charged.is_empty(),
            "a connected Cut elbow alone is not a straight run"
        );
    }

    #[test]
    fn dew_charges_at_full_health_but_never_spends_from_an_earlier_wave_of_the_same_lock() {
        for charged in [false, true] {
            // Bloom from the lower half clears on wave one; Fold above it drops
            // into a second-wave clear on the announced attack lock.
            let mut b = Board::default();
            b.0[11][..5].copy_from_slice(&[BLOOM, BLOOM, 0, FOLD, FOLD]);
            let (end, events) =
                resolve_relic_fixture(b, [FOLD, BLOOM], &["dew_spindle"], charged, 24, true);
            assert_eq!(end.hp, 28);
            assert!(
                !events
                    .iter()
                    .any(|e| matches!(e,Event::Effect{kind,..}if kind=="heal"))
            );
            assert_eq!(!end.charged.is_empty(), !charged);
            assert_eq!(
                relic_effects(&events, "dew_spindle"),
                if charged {
                    vec![("damage", 2, 4)]
                } else {
                    vec![("charge", 1, 1)]
                }
            );
        }
        for (family, damage) in [
            (vec!["dew_spindle"], 0),
            (vec!["dew_spindle", "rainstitch"], 2),
        ] {
            let mut b = Board::default();
            b.0[11][..2].fill(CUT);
            let (end, events) = resolve_relic_fixture(b, [BLOOM, CUT], &family, true, 5, true);
            // Normal Cut hits for three. Advanced Dew can spend on Cut and is
            // capped at the remaining two HP, before the enemy can retaliate.
            assert_eq!(end.enemy_hp, 2 - damage);
            assert_eq!(!end.charged.is_empty(), damage == 0);
            assert_eq!(end.hp, if damage == 0 { 22 } else { 28 });
            assert_eq!(
                relic_effects(&events, "dew_spindle"),
                if damage == 0 {
                    vec![]
                } else {
                    vec![("damage", 1, 2)]
                }
            );
        }
    }

    #[test]
    fn two_equipped_relics_bank_and_spend_independently_on_a_split_row() {
        let mut build = neri_build();
        for id in ["seam_ripper", "dew_spindle", "rainstitch"] {
            build.acquire(id, &BUNDLED);
        }
        let mut hp = Health {
            hero_id: "neri".into(),
            hp: 28,
            max_hp: 28,
            enemy_hp: 30,
            guard: 0,
            catch_ready: false,
            charged: BTreeSet::new(),
        };
        let intent = BUNDLED.encounters.enemies["kite_mite"].intent(0, &BUNDLED);
        let mut board = Board::default();
        let mut resolve = |other, hp: &mut Health| {
            board.0[11][2] = CUT;
            board.0[10][2] = CUT;
            board.0[11][3..5].fill(other);
            let mut piece = Piece {
                shape: crate::model::Shape::Row,
                power: 0,
                id: 1,
                entry_id: 1,
                x: 2,
                y: 0,
                tiles: [CUT, other],
            };
            piece.y = board.landing(piece);
            let mut events = Vec::new();
            hp.resolve(&mut board, piece, &intent, &BUNDLED, &build, &mut events);
            events
        };
        let first = resolve(BLOOM, &mut hp);
        assert_eq!(relic_effects(&first, "seam_ripper"), [("charge", 1, 1)]);
        assert_eq!(relic_effects(&first, "dew_spindle"), [("charge", 1, 1)]);
        let second = resolve(FOLD, &mut hp);
        assert_eq!(relic_effects(&second, "seam_ripper"), [("damage", 1, 5)]);
        assert_eq!(relic_effects(&second, "dew_spindle"), [("damage", 1, 4)]);
        assert!(hp.charged.is_empty());
        assert_eq!(hp.enemy_hp, 15);
        build.dismantle("dew_spindle", &BUNDLED);
        assert_eq!(build.relics, ["seam_ripper"]);
    }

    #[test]
    fn lethal_hit_prevents_retaliation() {
        let mut board = Board::default();
        board.0[11][..2].fill(CUT);
        let mut hp = Health {
            hero_id: "neri".into(),
            catch_ready: true,
            charged: BTreeSet::new(),
            hp: 1,
            max_hp: 24,
            guard: 0,
            enemy_hp: 1,
        };
        let mut events = Vec::new();
        hp.resolve(
            &mut board,
            Piece {
                shape: crate::model::Shape::Column,
                power: 0,
                id: 3,
                entry_id: 2,
                x: 2,
                y: 10,
                tiles: [BLOOM, CUT],
            },
            &Intent {
                id: "test".into(),
                name: "test".into(),
                cut_interrupt: false,
                damage: 12,
                in_pairs: 1,
            },
            &BUNDLED,
            &neri_build(),
            &mut events,
        );
        assert_eq!((hp.hp, hp.enemy_hp, hp.catch_ready), (1, 0, true));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e,Event::Effect{source,..} if source=="intent"))
        );
    }
}
