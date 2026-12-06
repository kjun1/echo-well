//! The caravan's route, combat resolution, and finite supply deck.

use crate::model::{BLOOM, Board, CUT, Entry, Event, FOLD, Intent, Offer, Piece};

pub const MAX_HP: u32 = 24;
pub const GUARD_CAP: u32 = 8;

pub(crate) struct Enemy {
    pub name: &'static str,
    pub hp: u32,
    // Name, damage, delay in pairs, and whether Cut can interrupt the strike.
    attacks: &'static [(&'static str, u32, u32, bool)],
}

pub(crate) const ROUTE: [Enemy; 3] = [
    Enemy {
        name: "Kite Mite",
        hp: 15,
        attacks: &[("Wing Prick", 4, 4, false), ("Crosswind", 5, 3, false)],
    },
    Enemy {
        name: "Hem Heron",
        hp: 24,
        attacks: &[("Needle Peck", 4, 2, false), ("Long Lunge", 8, 4, true)],
    },
    Enemy {
        name: "The Long Mantle",
        hp: 28,
        attacks: &[
            ("Trailing Edge", 4, 2, false),
            ("Sail Sweep", 6, 3, false),
            ("Full Unfurl", 9, 4, false),
        ],
    },
];

impl Enemy {
    pub fn intent(&self, placed: u64) -> Intent {
        let cycle: u64 = self.attacks.iter().map(|p| u64::from(p.2)).sum();
        let mut beat = (placed % cycle) as u32;
        for &(name, damage, delay, cut_interrupt) in self.attacks {
            if beat < delay {
                return Intent {
                    name: name.into(),
                    damage,
                    cut_interrupt,
                    in_pairs: delay - beat,
                };
            }
            beat -= delay;
        }
        unreachable!("each attack cycle has nonzero length")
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
            self.strike(events, "cut", wave, totals[CUT as usize]);
            if totals[CUT as usize] > 0 && cut_wave.is_none() {
                cut_wave = Some(wave);
            }
            let gained = totals[FOLD as usize].min(GUARD_CAP - self.guard);
            self.guard += gained;
            effect(events, "fold", "hero", "guard", wave, gained);
            let healed = totals[BLOOM as usize].min(self.max_hp - self.hp);
            self.hp += healed;
            effect(events, "bloom", "hero", "heal", wave, healed);
            if totals[FOLD as usize] > 0 && intent.in_pairs == 1 {
                self.strike(events, "bias_cut", wave, 2 * wave);
            }
        }
        self.strike(events, "scout_strike", 0, 1);
        if self.enemy_hp > 0 && intent.in_pairs == 1 {
            if intent.cut_interrupt
                && let Some(wave) = cut_wave
            {
                effect(events, "cut", "enemy", "interrupt", wave, intent.damage);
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
    pub fn starter() -> Vec<Entry> {
        [
            [CUT, FOLD],
            [FOLD, BLOOM],
            [BLOOM, CUT],
            [CUT, CUT],
            [FOLD, FOLD],
            [BLOOM, BLOOM],
        ]
        .into_iter()
        .enumerate()
        .map(|(i, tiles)| Entry {
            id: i as u32 + 1,
            tiles,
        })
        .collect()
    }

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

    pub fn offers(&self, battle: u8) -> Vec<Offer> {
        let make = |id: &str, name: &str, description: String, deck_after| Offer {
            id: id.into(),
            name: name.into(),
            description,
            deck_after,
        };
        let mut add = self.entries.clone();
        // Earned IDs depend on the reward boundary, not on whether an earlier ID was removed.
        let new_id = 6 + u32::from(battle);
        add.push(Entry {
            id: new_id,
            tiles: [CUT, CUT],
        });
        let mut thin = self.entries.clone();
        let remove = thin
            .iter()
            .position(|e| e.tiles == [BLOOM, BLOOM])
            .or_else(|| thin.iter().position(|e| e.tiles.contains(&BLOOM)))
            .unwrap_or(0);
        let removed = thin.remove(remove);
        let mut rebound = self.entries.clone();
        let entry = rebound
            .iter_mut()
            .find(|e| e.tiles.contains(&CUT))
            .expect("two reward boundaries cannot exhaust all cut entries");
        let rebound_id = entry.id;
        entry.tiles = [FOLD, FOLD];
        vec![
            make(
                "add_cut",
                "Razor Pleat",
                format!("Add Cut / Cut as entry #{new_id}."),
                add,
            ),
            make(
                "remove_entry",
                "Travel Light",
                format!("Remove entry #{} from every bag.", removed.id),
                thin,
            ),
            make(
                "rebind_fold",
                "Cross Stitch",
                format!("Rebind entry #{rebound_id} to Fold / Fold."),
                rebound,
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_bag_contains_each_owned_id_once_and_edits_persist() {
        let supply = Supply::new(Supply::starter(), 4, 1);
        for offer in supply.offers(1) {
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
                name: "test".into(),
                cut_interrupt: false,
                damage: 12,
                in_pairs: 1,
            },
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
        let intent = ROUTE[1].intent(5);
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
                name: "test".into(),
                cut_interrupt: false,
                damage: 12,
                in_pairs: 1,
            },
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
