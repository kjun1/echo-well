//! The caravan's route, combat resolution, and finite supply deck.

use crate::content::{Ability, Content, Edit, Enemy, Relic, TileEffect};
use crate::model::{Board, Entry, Event, Intent, Offer, Piece};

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

/// The camp can grant one base relic and one matching upgrade. Ownership is
/// campaign state; its one stored charge belongs to the current encounter.
#[derive(Default)]
pub(crate) struct Build {
    pub base: Option<String>,
    pub upgrade: Option<String>,
}
impl Build {
    pub fn permits(&self, id: &str, content: &Content) -> bool {
        match &content.rules.relics[id] {
            Relic::Upgrade { requires } => {
                self.base.as_ref() == Some(requires) && self.upgrade.is_none()
            }
            Relic::Edge { .. } | Relic::Dew { .. } => self.base.is_none(),
        }
    }
    pub fn acquire(&mut self, id: &str, content: &Content) {
        debug_assert!(self.permits(id, content));
        match &content.rules.relics[id] {
            Relic::Upgrade { .. } => self.upgrade = Some(id.into()),
            _ => self.base = Some(id.into()),
        }
    }

    pub fn flags(&self, charged: bool, content: &Content) -> (bool, bool) {
        match self.base.as_ref().map(|id| &content.rules.relics[id]) {
            Some(Relic::Edge { .. }) => (charged, false),
            Some(Relic::Dew { .. }) => (false, charged),
            _ => (false, false),
        }
    }
}

pub(crate) struct Health {
    pub hero_id: String,
    pub hp: u32,
    pub max_hp: u32,
    pub guard: u32,
    pub catch_ready: bool,
    pub relic_ready: bool,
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
            x: piece.x,
            y: piece.y,
            tiles: piece.tiles,
        });
        let tile_source = |effect| {
            content
                .rules
                .tiles
                .iter()
                .find(|(_, t)| t.effect == effect)
                .expect("validated tile effect")
        };
        let (cut_id, cut) = tile_source(TileEffect::Strike);
        let (fold_id, fold) = tile_source(TileEffect::Guard);
        let (bloom_id, bloom) = tile_source(TileEffect::Heal);
        let hero = content.hero(&self.hero_id);
        let catch_id = hero
            .abilities
            .iter()
            .find(|id| matches!(content.rules.abilities[*id], Ability::FoldCornerCatch {}));
        let relic = build
            .base
            .as_deref()
            .map(|id| (id, &content.rules.relics[id]));
        let extended = build.upgrade.is_some();
        let started_charged = self.relic_ready;
        let mut earn_wave = None;
        let mut corner_wave = None;
        let mut cut_wave = None;
        for wave in 1.. {
            let Some(clear) = board.clear_wave(fold.code, cut.code) else {
                break;
            };
            let mut totals = [0u32; 4];
            if clear.fold_corner && corner_wave.is_none() {
                corner_wave = Some(wave);
            }
            for &tile in &clear.tiles {
                totals[usize::from(tile)] += wave;
            }
            let matched_cut = totals[cut.code as usize] > 0;
            let matched_fold = totals[fold.code as usize] > 0;
            let matched_bloom = totals[bloom.code as usize] > 0;
            let (earns, bonus) = match relic {
                Some((_, Relic::Edge { damage })) => (
                    clear.vertical_cut || extended && clear.horizontal_cut,
                    matched_cut.then_some(*damage),
                ),
                Some((_, Relic::Dew { damage })) => (
                    matched_bloom,
                    (matched_fold || extended && matched_cut).then_some(*damage),
                ),
                _ => (false, None),
            };
            if earns && earn_wave.is_none() {
                earn_wave = Some(wave);
            }
            events.push(Event::Clear {
                wave,
                cells: clear.cells,
                tiles: clear.tiles,
            });
            self.strike(events, cut_id, wave, totals[cut.code as usize]);
            if wave == 1 && matched_cut {
                for id in &hero.abilities {
                    if let Ability::CutOnFirstWave { power } = content.rules.abilities[id] {
                        self.strike(events, id, wave, power);
                    }
                }
            }
            if totals[cut.code as usize] > 0 && cut_wave.is_none() {
                cut_wave = Some(wave);
            }
            let gained = totals[fold.code as usize].min(hero.guard_cap - self.guard);
            self.guard += gained;
            effect(events, fold_id, "hero", "guard", wave, gained);
            let healed = totals[bloom.code as usize].min(self.max_hp - self.hp);
            self.hp += healed;
            effect(events, bloom_id, "hero", "heal", wave, healed);
            if totals[fold.code as usize] > 0 && intent.in_pairs == 1 {
                for id in &hero.abilities {
                    let ability = &content.rules.abilities[id];
                    if let Ability::FoldOnDueIntent { power } = *ability {
                        self.strike(events, id, wave, power * wave);
                    }
                }
            }
            // Never spend a charge first earned on this lock. If normal combat
            // already killed the enemy there is no bonus hit to apply.
            if self.relic_ready
                && self.enemy_hp > 0
                && let (Some((id, _)), Some(damage)) = (relic, bonus)
            {
                self.relic_ready = false;
                self.strike(events, id, wave, damage);
            }
        }
        if self.enemy_hp == 0 {
            return;
        }
        if intent.in_pairs == 1 {
            match (cut_wave, catch_id) {
                (Some(wave), _) if intent.cut_interrupt => {
                    effect(events, cut_id, "enemy", "interrupt", wave, intent.damage);
                }
                (Some(wave), Some(id)) if self.catch_ready => {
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
        if self.hp > 0
            && !started_charged
            && let (Some((id, _)), Some(wave)) = (relic, earn_wave)
        {
            self.relic_ready = true;
            effect(events, id, "hero", "charge", wave, 1);
        }
    }
}

#[derive(Clone)]
pub(crate) struct Supply {
    pub entries: Vec<Entry>,
    bag: Vec<Entry>,
    random: u64,
}

fn mix(mut n: u64) -> u64 {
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
        let (entry_id, pair) = match edit {
            Edit::Upgrade { .. } => (None, None),
            Edit::Add { pair, .. } => {
                let entry_id = next_id;
                after.push(Entry {
                    id: entry_id,
                    tiles: content.pair(pair),
                });
                (Some(entry_id), Some(pair))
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
            Edit::Rebind { prefer, pair } => {
                let code = content.rules.tiles[prefer].code;
                let replacement = content.pair(pair);
                let entry = after
                    .iter_mut()
                    .find(|e| e.tiles.contains(&code) && e.tiles != replacement)?;
                entry.tiles = replacement;
                (Some(entry.id), Some(pair))
            }
        };
        let mut description = content
            .text("reward", &format!("{id}.description"))
            .to_owned();
        if let Some(n) = entry_id {
            description = description.replace("{entry}", &n.to_string());
        }
        if let Some(ids) = pair {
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
            .rewards
            .iter()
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
            &Build::default(),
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
            relic_ready: false,
            hp: 1,
            max_hp: 24,
            guard: 7,
            enemy_hp: 20,
        };
        let mut events = Vec::new();
        hp.resolve(
            &mut board,
            Piece {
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
            &Build::default(),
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
            relic_ready: false,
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
                id: 6,
                entry_id: 3,
                x: 2,
                y: 10,
                tiles: [CUT, BLOOM],
            },
            &intent,
            &BUNDLED,
            &Build::default(),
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
                relic_ready: false,
                enemy_hp: 24,
            };
            let mut events = Vec::new();
            hp.resolve(
                &mut board,
                Piece {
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
                &Build::default(),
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
        let clear = board.clear_wave(FOLD, CUT).unwrap();
        assert_eq!(clear.tiles, vec![FOLD; 6]);
        assert!(!clear.fold_corner);
    }

    fn resolve_relic_fixture(
        board: Board,
        pair: [u8; 2],
        grants: &[&str],
        charged: bool,
        enemy_hp: u32,
        due: bool,
    ) -> (Health, Vec<Event>) {
        let mut build = Build::default();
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
            relic_ready: charged,
        };
        let mut board = board;
        let mut piece = Piece {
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
        assert!(new.relic_ready);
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
            assert_eq!(end.relic_ready, expected == [("charge", 1, 1)]);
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
            !end.relic_ready,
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
            assert_eq!(end.relic_ready, !charged);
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
            assert_eq!(end.relic_ready, damage == 0);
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
    fn lethal_hit_prevents_retaliation() {
        let mut board = Board::default();
        board.0[11][..2].fill(CUT);
        let mut hp = Health {
            hero_id: "neri".into(),
            catch_ready: true,
            relic_ready: false,
            hp: 1,
            max_hp: 24,
            guard: 0,
            enemy_hp: 1,
        };
        let mut events = Vec::new();
        hp.resolve(
            &mut board,
            Piece {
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
            &Build::default(),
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
