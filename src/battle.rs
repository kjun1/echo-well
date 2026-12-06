//! The caravan's route, combat resolution, and finite supply deck.

use crate::content::{Content, Edit, Enemy, TileEffect, Trigger};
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
                    id: id.clone(),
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

pub(crate) struct Health {
    pub hp: u32,
    pub max_hp: u32,
    pub guard: u32,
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

    /// One lock is one beat: resolve all groups in wave order; deliver a
    /// contact strike; then (only if still alive and due) let the enemy attack.
    pub fn resolve(
        &mut self,
        board: &mut Board,
        piece: Piece,
        intent: &Intent,
        content: &Content,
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
        let hero = content.hero();
        let mut cut_wave = None;
        for wave in 1.. {
            let Some((cells, tiles)) = board.clear_wave() else {
                break;
            };
            let mut totals = [0u32; 4];
            for &tile in &tiles {
                totals[usize::from(tile)] += wave;
            }
            events.push(Event::Clear { wave, cells, tiles });
            self.strike(events, cut_id, wave, totals[cut.code as usize]);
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
                    if ability.trigger == Trigger::FoldOnDueIntent {
                        self.strike(events, id, wave, ability.power * wave);
                    }
                }
            }
        }
        for id in &hero.abilities {
            let ability = &content.rules.abilities[id];
            if ability.trigger == Trigger::AfterLock {
                self.strike(events, id, 0, ability.power);
            }
        }
        if self.enemy_hp > 0 && intent.in_pairs == 1 {
            if intent.cut_interrupt
                && let Some(wave) = cut_wave
            {
                effect(events, cut_id, "enemy", "interrupt", wave, intent.damage);
                return;
            }
            let block = intent.damage.min(self.guard);
            self.guard -= block;
            effect(events, "intent", "hero", "block", 0, block);
            let damage = (intent.damage - block).min(self.hp);
            self.hp -= damage;
            effect(events, "intent", "hero", "damage", 0, damage);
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

    pub fn offers(
        &self,
        battle: u8,
        first_new_id: u32,
        stage: &crate::content::Stage,
        content: &Content,
    ) -> Vec<Offer> {
        stage
            .rewards
            .iter()
            .filter_map(|id| {
                let mut after = self.entries.clone();
                let (entry_id, pair) = match &content.rules.rewards[id] {
                    Edit::Add { pair } => {
                        let entry_id = first_new_id + u32::from(battle) - 1;
                        after.push(Entry {
                            id: entry_id,
                            tiles: content.pair(pair),
                        });
                        (entry_id, Some(pair))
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
                        (after.remove(i).id, None)
                    }
                    Edit::Rebind { prefer, pair } => {
                        let code = content.rules.tiles[prefer].code;
                        let replacement = content.pair(pair);
                        let entry = after
                            .iter_mut()
                            .find(|e| e.tiles.contains(&code) && e.tiles != replacement)?;
                        entry.tiles = replacement;
                        (entry.id, Some(pair))
                    }
                };
                let mut description = content
                    .text("reward", &format!("{id}.description"))
                    .replace("{entry}", &entry_id.to_string());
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
                    id: id.clone(),
                    name: content.text("reward", id).into(),
                    icon: content.presentation.rewards[id].clone(),
                    description,
                    deck_after: after,
                })
            })
            .collect()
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
        for offer in supply.offers(1, 7, &BUNDLED.encounters.stages["shoal"], &BUNDLED) {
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
            &mut events,
        );
        assert_eq!((hp.hp, hp.guard, hp.enemy_hp), (0, 0, 17));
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
                ("scout_strike", "damage", 0, 1),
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
            &mut events,
        );
        assert_eq!((hp.hp, hp.guard, hp.enemy_hp), (24, 2, 17));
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
    fn lethal_hit_prevents_retaliation() {
        let mut board = Board::default();
        let mut hp = Health {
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
            &mut events,
        );
        assert_eq!((hp.hp, hp.enemy_hp), (1, 0));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e,Event::Effect{source,..} if source=="intent"))
        );
    }
}
