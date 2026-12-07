//! The sole owner of a campaign: one deterministic Bevy World with no renderer or wall clock.

use crate::battle::{Build, Health, Supply};
use crate::content::NodeKind;
use crate::content::{BUNDLED, Content, Enemy, Launch};
use crate::model::{AbilityView, Intent, LoadoutView, NodeView, TileView, VisitResult, VisitView};
use crate::model::{
    Action, Board, Entry, Event, FightResult, Offer, Phase, Piece, SPAWN_X, Snapshot,
};
use bevy_ecs::{prelude::*, schedule::ExecutorKind};
use std::{collections::BTreeSet, sync::Arc};

#[derive(Component)]
struct Chute(Option<Piece>);

#[derive(Resource, Default)]
struct Loom(Board);

#[derive(Resource)]
struct Campaign {
    content: Arc<Content>,
    route: Arc<[String]>,
    deck_id: String,
    next_entry_id: u32,
    loadout: String,
    run_id: String,
    dev_preview: bool,
    stage_id: Option<String>,
    node: Option<String>,
    visited: Vec<String>,
    visit_log: Vec<VisitResult>,
    coins: u32,
    seed: u64,
    battle: u8,
    phase: Phase,
    tick: u64,
    placed: u64,
    draw_id: u64,
    gravity_in: u32,
    health: Health,
    build: Build,
    supply: Supply,
    preview: Option<Entry>,
    offers: Vec<Offer>,
    summary: Vec<FightResult>,
}

impl Campaign {
    fn new(seed: u64, launch: &Launch, loadout: &str, run_id: &str) -> Result<Self, String> {
        let content = launch.content.clone();
        if !content.encounters.plans.contains_key(run_id) {
            return Err(format!("unknown expedition '{run_id}'"));
        }
        let kit = content
            .rules
            .loadouts
            .get(loadout)
            .ok_or_else(|| format!("unknown loadout '{loadout}'"))?;
        let deck_id = if launch.is_preview {
            launch.deck.clone()
        } else {
            kit.deck.clone()
        };
        let entries = content.entries(&deck_id);
        let max_hp = content.hero(&kit.hero).hp;
        let mut campaign = Self {
            seed,
            battle: 0,
            phase: Phase::Map,
            tick: 0,
            placed: 0,
            draw_id: 0,
            gravity_in: 0,
            build: Build {
                abilities: content.hero(&kit.hero).abilities.clone(),
                relics: kit.relics.clone(),
            },
            health: Health {
                hero_id: kit.hero.clone(),
                charged: BTreeSet::new(),
                catch_ready: false,
                hp: max_hp,
                max_hp,
                guard: 0,
                enemy_hp: 0,
            },
            next_entry_id: entries.len() as u32 + 1,
            supply: Supply::new(entries, seed, 0),
            preview: None,
            offers: Vec::new(),
            summary: Vec::new(),
            route: launch.route.clone(),
            deck_id,
            loadout: loadout.into(),
            run_id: run_id.into(),
            coins: kit.start_coins,
            dev_preview: launch.is_preview,
            stage_id: None,
            node: None,
            visited: Vec::new(),
            visit_log: Vec::new(),
            content,
        };
        if launch.is_preview {
            let stage = &launch.route[usize::from(launch.battle - 1)];
            campaign.begin_fight(stage, launch.battle);
        }
        Ok(campaign)
    }
    fn stage(&self) -> &crate::content::Stage {
        &self.content.encounters.stages[self.stage_id.as_ref().expect("active fight has a stage")]
    }
    fn foe_id(&self) -> &str {
        &self.stage().enemy
    }
    fn foe(&self) -> &Enemy {
        &self.content.encounters.enemies[self.foe_id()]
    }
    fn interval(&self) -> u32 {
        self.stage().gravity
    }
    fn begin_fight(&mut self, stage: &str, index: u8) {
        self.stage_id = Some(stage.to_owned());
        self.battle = index;
        self.phase = Phase::Playing;
        self.placed = 0;
        self.health.guard = 0;
        self.health.catch_ready = false;
        self.health.charged.clear();
        self.health.enemy_hp = self.foe().hp;
        self.supply = Supply::new(self.supply.entries.clone(), self.seed, index);
        self.preview = None;
    }
    fn return_to_map(&mut self) {
        self.phase = Phase::Map;
        self.stage_id = None;
        self.placed = 0;
        self.gravity_in = 0;
        self.preview = None;
        self.health.guard = 0;
        self.health.catch_ready = false;
        self.health.charged.clear();
        self.health.enemy_hp = 0;
    }
    fn map(&self) -> &crate::content::Map {
        &self.content.encounters.maps[&self.content.encounters.plans[&self.run_id].map]
    }

    fn select_stage(&self, pool: &str, node: &str) -> String {
        let difficulty = self.content.encounters.plans[&self.run_id].difficulty;
        let battle = self.battle + 1;
        let eligible: Vec<_> = self.content.encounters.stage_pools[pool]
            .iter()
            .filter(|entry| entry.min_difficulty <= difficulty && entry.min_battle <= battle)
            .collect();
        // Salt each stop independently: visiting a shop never consumes a combat draw.
        let ticket = node.bytes().fold(self.seed, |value, byte| {
            (value ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        });
        eligible[(crate::battle::mix(ticket) % eligible.len() as u64) as usize]
            .stage
            .clone()
    }

    fn destinations(&self) -> &[String] {
        if self.dev_preview || self.phase != Phase::Map {
            return &[];
        }
        match &self.node {
            None => &self.map().starts,
            Some(id) => &self.map().nodes[id].next,
        }
    }
    fn reachable_stops(&self) -> BTreeSet<&str> {
        let mut reachable = BTreeSet::new();
        if self.dev_preview || matches!(self.phase, Phase::Won | Phase::Lost) {
            return reachable;
        }
        let exits = match &self.node {
            Some(id) => &self.map().nodes[id].next,
            None => &self.map().starts,
        };
        let mut pending: Vec<_> = exits.iter().map(String::as_str).collect();
        while let Some(id) = pending.pop() {
            if reachable.insert(id) {
                pending.extend(self.map().nodes[id].next.iter().map(String::as_str));
            }
        }
        reachable
    }
    fn choose_node(&mut self, id: &str) -> Result<Option<Piece>, String> {
        if !self.destinations().iter().any(|next| next == id)
            || self.visited.iter().any(|v| v == id)
        {
            return Err("node is not an available destination".into());
        }
        self.node = Some(id.to_owned());
        self.visited.push(id.to_owned());
        match &self.map().nodes[id].kind {
            NodeKind::Battle { pool, .. }
            | NodeKind::Elite { pool, .. }
            | NodeKind::Boss { pool, .. } => {
                let stage = self.select_stage(pool, id);
                self.begin_fight(&stage, self.battle + 1);
                Ok(Some(self.spawn()))
            }
            NodeKind::Shop { .. } => {
                self.phase = Phase::Shop;
                Ok(None)
            }
            NodeKind::Rest { .. } => {
                self.phase = Phase::Rest;
                Ok(None)
            }
            NodeKind::Event { .. } => {
                self.phase = Phase::Event;
                Ok(None)
            }
        }
    }
    fn visit_choices(&self) -> Vec<VisitView> {
        if !matches!(self.phase, Phase::Shop | Phase::Rest | Phase::Event) {
            return Vec::new();
        }
        let visit = match &self.map().nodes[self.node.as_ref().unwrap()].kind {
            NodeKind::Shop { visit } | NodeKind::Rest { visit } | NodeKind::Event { visit } => {
                visit
            }
            _ => return Vec::new(),
        };
        self.content.encounters.visits[visit]
            .iter()
            .map(|choice| {
                let offer = choice.reward.as_ref().and_then(|id| {
                    self.supply
                        .offer(id, self.next_entry_id, &self.content, &self.build)
                });
                let payable = self
                    .coins
                    .checked_sub(choice.cost)
                    .and_then(|v| v.checked_add(choice.coins))
                    .is_some()
                    && self.health.hp > choice.hp_cost;
                let heal = choice
                    .heal
                    .min(self.health.max_hp - self.health.hp.saturating_sub(choice.hp_cost));
                let purchased = self.phase == Phase::Shop
                    && self.visit_log.iter().any(|purchase| {
                        self.node.as_ref() == Some(&purchase.node) && purchase.choice == choice.id
                    });
                VisitView {
                    purchased,
                    exit: choice.exit,
                    id: choice.id.clone(),
                    name: self.content.text("choice", &choice.id).into(),
                    description: self
                        .content
                        .text("choice", &format!("{}.description", choice.id))
                        .into(),
                    enabled: !purchased
                        && payable
                        && (choice.reward.is_none() || offer.is_some())
                        && (choice.cost == 0
                            || choice.heal == 0
                            || heal > 0
                            || offer.is_some()
                            || choice.coins > 0),
                    cost: choice.cost,
                    coins: choice.coins,
                    hp_cost: choice.hp_cost,
                    heal,
                    offer,
                }
            })
            .collect()
    }
    fn choose_visit(&mut self, node: &str, id: &str) -> Result<(), String> {
        if self.node.as_deref() != Some(node) {
            return Err("visit belongs to a different node".into());
        }
        let choice = self
            .visit_choices()
            .into_iter()
            .find(|v| v.id == id && v.enabled)
            .ok_or("choice is unavailable")?;
        let hp_delta = i64::from(choice.heal) - i64::from(choice.hp_cost);
        let coin_delta = i64::from(choice.coins) - i64::from(choice.cost);
        self.health.hp = self.health.hp - choice.hp_cost + choice.heal;
        self.coins = self.coins - choice.cost + choice.coins;
        let deck_edit = choice.offer.as_ref().map(|offer| offer.description.clone());
        if let Some(offer) = choice.offer {
            self.accept_offer(offer);
        }
        if self.phase == Phase::Shop && choice.exit {
            self.return_to_map();
            return Ok(());
        }
        self.visit_log.push(VisitResult {
            node: node.into(),
            choice: id.into(),
            name: choice.name,
            deck_edit,
            hp_delta,
            coin_delta,
        });
        if self.phase != Phase::Shop {
            self.return_to_map();
        }
        Ok(())
    }
    fn accept_offer(&mut self, offer: Offer) {
        if offer.deck_after.len() > self.supply.entries.len() {
            self.next_entry_id += 1;
        }
        self.supply.entries = offer.deck_after;
        match self.content.rules.rewards.get(&offer.id) {
            Some(crate::content::Edit::Learn { ability }) => {
                self.build.abilities.push(ability.clone())
            }
            Some(crate::content::Edit::Dismantle { relic }) => {
                self.build.dismantle(relic, &self.content)
            }
            _ => {}
        }
        if let Some(grant) = offer.grant {
            self.build.acquire(&grant.id, &self.content);
        }
    }
    fn spawn(&mut self) -> Piece {
        let entry = self.preview.take().unwrap_or_else(|| self.supply.draw());
        self.preview = Some(self.supply.draw());
        self.draw_id += 1;
        self.gravity_in = self.interval();
        Piece {
            id: self.draw_id,
            entry_id: entry.id,
            shape: entry.shape,
            power: entry.power,
            x: SPAWN_X,
            y: 0,
            tiles: entry.tiles,
        }
    }

    fn finish(&mut self, won: bool) {
        self.summary.push(FightResult {
            battle: self.battle,
            enemy: self.content.text("enemy", self.foe_id()).into(),
            placed: self.placed,
            hp: self.health.hp,
            won,
        });
        let boss = if self.dev_preview {
            usize::from(self.battle) == self.route.len()
        } else {
            matches!(
                self.map().nodes[self.node.as_ref().unwrap()].kind,
                NodeKind::Boss { .. }
            )
        };
        if won && let Some(node) = &self.node {
            self.coins = self
                .coins
                .saturating_add(node_kind(&self.map().nodes[node].kind).1);
        }
        self.phase = if !won {
            Phase::Lost
        } else if boss {
            Phase::Won
        } else {
            Phase::Reward
        };
        self.preview = None;
        self.gravity_in = 0;
        if self.phase == Phase::Reward {
            self.offers =
                self.supply
                    .offers(self.next_entry_id, self.stage(), &self.content, &self.build);
        }
    }
    fn choose(&mut self, battle: u8, id: &str) -> Result<Option<Piece>, String> {
        if self.phase != Phase::Reward || self.battle != battle {
            return Err("no reward pending for that battle".into());
        }
        let offer = self
            .offers
            .iter()
            .find(|o| o.id == id)
            .cloned()
            .ok_or("unknown camp offer")?;
        self.accept_offer(offer);
        self.offers.clear();
        if self.dev_preview {
            let stage = self.route[usize::from(battle)].clone();
            self.begin_fight(&stage, battle + 1);
            Ok(Some(self.spawn()))
        } else {
            self.return_to_map();
            Ok(None)
        }
    }
}

fn node_kind(kind: &NodeKind) -> (&'static str, u32) {
    match kind {
        NodeKind::Boss { coins, .. } => ("boss", *coins),
        NodeKind::Battle { coins, .. } => ("battle", *coins),
        NodeKind::Elite { coins, .. } => ("elite", *coins),
        NodeKind::Rest { .. } => ("rest", 0),
        NodeKind::Shop { .. } => ("shop", 0),
        NodeKind::Event { .. } => ("event", 0),
    }
}

fn ability_views(content: &Content, abilities: &[String]) -> Vec<AbilityView> {
    abilities
        .iter()
        .map(|id| AbilityView {
            banks_catch: matches!(
                content.rules.abilities[id],
                crate::content::Ability::FoldCornerCatch {}
            ),
            id: id.clone(),
            name: content.text("ability", id).into(),
            description: content.rules.abilities[id]
                .description(content.text("ability", &format!("{id}.description"))),
        })
        .collect()
}

#[derive(Resource)]
struct Turn {
    action: Action,
    lock: bool,
    events: Vec<Event>,
}

pub struct Game {
    world: World,
    chute: Entity,
    schedule: Schedule,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        Self::start(seed, &Launch::normal(BUNDLED.clone()))
    }

    pub fn start(seed: u64, launch: &Launch) -> Self {
        Self::start_with_loadout(
            seed,
            launch,
            &launch.content.rules.run.default_loadout,
            launch.plan_for(seed),
        )
        .expect("validated default loadout")
    }

    pub fn start_with_loadout(
        seed: u64,
        launch: &Launch,
        loadout: &str,
        run: &str,
    ) -> Result<Self, String> {
        let mut world = World::new();
        let mut run = Campaign::new(seed, launch, loadout, run)?;
        let piece = if launch.reward {
            run.health.enemy_hp = 0;
            run.finish(true);
            None
        } else if launch.is_preview {
            Some(run.spawn())
        } else {
            None
        };
        let chute = world.spawn(Chute(piece)).id();
        world.insert_resource(run);
        world.insert_resource(Loom::default());
        world.insert_resource(Turn {
            action: Action::Wait,
            lock: false,
            events: Vec::new(),
        });
        let mut schedule = Schedule::default();
        schedule.set_executor_kind(ExecutorKind::SingleThreaded);
        schedule.add_systems((advance, settle).chain());
        Ok(Self {
            world,
            chute,
            schedule,
        })
    }

    fn active(&self) -> Option<Piece> {
        self.world
            .get::<Chute>(self.chute)
            .expect("permanent chute")
            .0
    }

    pub fn snapshot(&self) -> Snapshot {
        let c = self.world.resource::<Campaign>();
        let board = &self.world.resource::<Loom>().0;
        let active = self.active();
        let cdata = &c.content;
        let stage_id = c.stage_id.as_deref().unwrap_or("");
        let foe_id = if stage_id.is_empty() { "" } else { c.foe_id() };
        let hero_id = &c.health.hero_id;
        let mut tiles: Vec<_> = cdata
            .rules
            .tiles
            .iter()
            .map(|(id, t)| {
                let view = &cdata.presentation.tiles[id];
                TileView {
                    effect: t.effect,
                    id: id.clone(),
                    code: t.code,
                    name: cdata.text("tile", id).into(),
                    verb: cdata.text("tile", &format!("{id}.verb")).into(),
                    icon: view.icon.clone(),
                    color: view.color.clone(),
                }
            })
            .collect();
        tiles.sort_by_key(|t| t.code);
        let puzzle_id = &cdata.hero(hero_id).puzzle;
        let reachable = c.reachable_stops();
        Snapshot {
            puzzle_name: cdata.text("puzzle", puzzle_id).into(),
            match_size: cdata.rules.puzzles[puzzle_id].match_size,
            loadout_id: c.loadout.clone(),
            coins: c.coins,
            node_id: c.node.clone(),
            visit_choices: c.visit_choices(),
            visit_log: c.visit_log.clone(),
            map_nodes: c
                .map()
                .nodes
                .iter()
                .map(|(id, node)| {
                    let (kind, coins) = node_kind(&node.kind);
                    NodeView {
                        id: id.clone(),
                        name: cdata.text("node", id).into(),
                        description: cdata.text("node", &format!("{id}.description")).into(),
                        kind: kind.into(),
                        coins,
                        next: node.next.clone(),
                        visited: c.visited.contains(id),
                        reachable: reachable.contains(id.as_str()),
                        available: c.destinations().contains(id) && !c.visited.contains(id),
                    }
                })
                .collect(),
            loadouts: cdata
                .rules
                .loadouts
                .iter()
                .map(|(id, kit)| LoadoutView {
                    id: id.clone(),
                    name: cdata.text("loadout", id).into(),
                    description: cdata.text("loadout", &format!("{id}.description")).into(),
                    hero_id: kit.hero.clone(),
                    hero_name: cdata.text("hero", &kit.hero).into(),
                    hero_actor: cdata.presentation.actors[&kit.hero].rig.clone(),
                    hero_tint: cdata.presentation.actors[&kit.hero].tint.clone(),
                    deck_id: kit.deck.clone(),
                    deck_name: cdata.text("deck", &kit.deck).into(),
                    max_hp: cdata.hero(&kit.hero).hp,
                    guard_cap: cdata.hero(&kit.hero).guard_cap,
                    start_coins: kit.start_coins,
                    deck: cdata.entries(&kit.deck),
                    abilities: ability_views(cdata, &cdata.hero(&kit.hero).abilities),
                    puzzle_name: cdata.text("puzzle", &cdata.hero(&kit.hero).puzzle).into(),
                    match_size: cdata.rules.puzzles[&cdata.hero(&kit.hero).puzzle].match_size,
                    hero_unlock_after_runs: cdata.hero(&kit.hero).unlock_after_runs,
                    unlock_after_runs: kit.unlock_after_runs,
                    relics: kit.relics.iter().map(|id| cdata.relic_view(id)).collect(),
                })
                .collect(),
            charged_relics: c.health.charged.iter().cloned().collect(),
            relics: c
                .build
                .relics
                .iter()
                .map(|id| cdata.relic_view(id))
                .collect(),
            runs: cdata
                .rules
                .run
                .plans
                .iter()
                .map(|id| crate::model::RunView {
                    id: id.clone(),
                    name: cdata.text("run", id).into(),
                })
                .collect(),
            run_id: c.run_id.clone(),
            run_name: cdata.text("run", &c.run_id).into(),
            deck_name: cdata.text("deck", &c.deck_id).into(),
            hero_tint: cdata.presentation.actors[hero_id].tint.clone(),
            deck_id: c.deck_id.clone(),
            front_count: if c.dev_preview {
                c.route.len() as u8
            } else {
                cdata.front_count(&cdata.encounters.plans[&c.run_id].map)
            },
            stage_id: stage_id.into(),
            stage_name: if stage_id.is_empty() {
                String::new()
            } else {
                cdata.text("stage", stage_id).into()
            },
            hero_id: hero_id.clone(),
            hero_name: cdata.text("hero", hero_id).into(),
            hero_actor: cdata.presentation.actors[hero_id].rig.clone(),
            enemy_id: foe_id.into(),
            enemy_actor: cdata
                .presentation
                .actors
                .get(foe_id)
                .map(|a| a.rig.clone())
                .unwrap_or_default(),
            enemy_tint: cdata
                .presentation
                .actors
                .get(foe_id)
                .map(|a| a.tint.clone())
                .unwrap_or_else(|| "#ffffff".into()),
            tiles,
            abilities: ability_views(cdata, &c.build.abilities),
            cues: cdata.presentation.cues.clone(),
            board: board.rows(),
            active,
            next: c.preview.clone(),
            landing_y: active.map(|p| board.landing(p)),
            tick: c.tick,
            placed: c.placed,
            interval: if stage_id.is_empty() { 0 } else { c.interval() },
            gravity_in: c.gravity_in,
            battle: c.battle,
            phase: c.phase,
            hp: c.health.hp,
            max_hp: c.health.max_hp,
            guard: c.health.guard,
            catch_ready: c.health.catch_ready,
            enemy: if foe_id.is_empty() {
                String::new()
            } else {
                cdata.text("enemy", foe_id).into()
            },
            enemy_hp: c.health.enemy_hp,
            enemy_max_hp: cdata.encounters.enemies.get(foe_id).map_or(0, |e| e.hp),
            intent: if foe_id.is_empty() {
                Intent {
                    id: String::new(),
                    name: String::new(),
                    damage: 0,
                    in_pairs: 0,
                    cut_interrupt: false,
                }
            } else {
                c.foe().intent(c.placed, &c.content)
            },
            deck: c.supply.entries.clone(),
            remaining: c.supply.remaining(),
            offers: c.offers.clone(),
            summary: c.summary.clone(),
        }
    }

    pub fn legal(&self) -> Vec<Action> {
        let Some(piece) = self.active() else {
            return Vec::new();
        };
        let board = &self.world.resource::<Loom>().0;
        Action::ALL
            .into_iter()
            .filter(|&a| board.legal(piece, a))
            .collect()
    }

    pub fn step(&mut self, action: Action) -> Result<Vec<Event>, String> {
        let piece = self
            .active()
            .ok_or("battle is not accepting puzzle actions")?;
        if !self.world.resource::<Loom>().0.legal(piece, action) {
            return Err("action is not legal at this position".into());
        }
        self.world.resource_mut::<Turn>().action = action;
        self.schedule.run(&mut self.world);
        Ok(std::mem::take(
            &mut self.world.resource_mut::<Turn>().events,
        ))
    }

    pub fn choose(&mut self, battle: u8, reward: &str) -> Result<(), String> {
        let piece = self
            .world
            .resource_mut::<Campaign>()
            .choose(battle, reward)?;
        self.reset_loom(piece);
        Ok(())
    }

    pub fn choose_node(&mut self, node: &str) -> Result<(), String> {
        let piece = self.world.resource_mut::<Campaign>().choose_node(node)?;
        self.reset_loom(piece);
        Ok(())
    }

    pub fn choose_visit(&mut self, node: &str, choice: &str) -> Result<(), String> {
        self.world
            .resource_mut::<Campaign>()
            .choose_visit(node, choice)
    }

    fn reset_loom(&mut self, piece: Option<Piece>) {
        self.world.insert_resource(Loom::default());
        self.world
            .get_mut::<Chute>(self.chute)
            .expect("permanent chute")
            .0 = piece;
    }
}

fn advance(
    mut chute: Single<&mut Chute>,
    loom: Res<Loom>,
    mut c: ResMut<Campaign>,
    mut turn: ResMut<Turn>,
) {
    let p = chute.0.as_mut().expect("accepted input has an active pair");
    match turn.action {
        Action::Left => p.x -= 1,
        Action::Right => p.x += 1,
        Action::Flip => p.tiles.swap(0, 1),
        Action::HardDrop => {
            p.y = loom.0.landing(*p);
            turn.lock = true;
        }
        Action::SoftDrop | Action::Wait => {
            if turn.action == Action::Wait {
                c.tick += 1;
                c.gravity_in -= 1;
                if c.gravity_in > 0 {
                    return;
                }
                c.gravity_in = c.interval();
            }
            if loom.0.fits(p.x, p.y + 1, p.shape) {
                p.y += 1;
            } else {
                turn.lock = true;
            }
        }
    }
}

fn settle(
    mut chute: Single<&mut Chute>,
    mut loom: ResMut<Loom>,
    mut c: ResMut<Campaign>,
    mut turn: ResMut<Turn>,
) {
    if !turn.lock {
        return;
    }
    turn.lock = false;
    let p = chute.0.take().expect("only active pairs lock");
    let intent = c.foe().intent(c.placed, &c.content);
    c.placed += 1;
    let c = &mut *c;
    c.health.resolve(
        &mut loom.0,
        p,
        &intent,
        &c.content,
        &c.build,
        &mut turn.events,
    );
    let reason = if c.health.enemy_hp == 0 {
        Some("foe_defeated")
    } else if c.health.hp == 0 {
        Some("hero_down")
    } else if !loom.0.fits(
        SPAWN_X,
        0,
        c.preview.as_ref().expect("playing has a preview").shape,
    ) {
        Some("entrance_blocked")
    } else {
        None
    };
    if let Some(reason) = reason {
        let won = c.health.enemy_hp == 0;
        c.finish(won);
        turn.events.push(Event::BattleEnd {
            won,
            reason: reason.into(),
        });
    } else {
        let next = c.spawn();
        chute.0 = Some(next);
        turn.events.push(Event::Spawned { id: next.id });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_time_and_immediate_inputs_are_independent() {
        let mut g = Game::new(0);
        g.choose_node("shoal").unwrap();
        for _ in 0..11 {
            g.step(Action::Wait).unwrap();
        }
        g.step(Action::SoftDrop).unwrap();
        assert_eq!(g.active().unwrap().y, 1);
        g.step(Action::Left).unwrap();
        g.step(Action::Left).unwrap();
        let snapshot = g.snapshot();
        assert!(g.step(Action::Left).is_err());
        assert!(g.choose(1, "add_cut").is_err());
        assert_eq!(g.snapshot(), snapshot);
        assert_eq!(snapshot.tick, 11);
        assert_eq!(snapshot.gravity_in, 1);
        g.step(Action::Wait).unwrap();
        assert_eq!(g.snapshot().tick, 12);
        assert_eq!(g.active().unwrap().y, 2);
        assert_eq!(snapshot.intent.in_pairs, 4);
    }

    #[test]
    fn victory_precedes_a_blocked_entrance_and_edits_are_applied_only_once() {
        for edit in ["seam_ripper", "remove_entry", "dew_spindle"] {
            let mut game = Game::new(80);
            game.choose_node("shoal").unwrap();
            // A solid alternating column reaches the lip without any connected triple.
            for y in 2..crate::model::HEIGHT {
                let row = &mut game.world.resource_mut::<Loom>().0.0[y];
                row[SPAWN_X as usize] = 2 - (y % 2) as u8;
                row[SPAWN_X as usize + 1] = 1 + (y % 2) as u8;
            }
            game.world.resource_mut::<Loom>().0.0[1][SPAWN_X as usize + 1] = 1;
            game.world
                .get_mut::<Chute>(game.chute)
                .unwrap()
                .0
                .as_mut()
                .unwrap()
                .tiles = [3, 1];
            {
                let mut campaign = game.world.resource_mut::<Campaign>();
                campaign.health.enemy_hp = 1;
                campaign.health.catch_ready = true;
            }
            let events = game.step(Action::HardDrop).unwrap();
            assert!(matches!(
                events.last(),
                Some(Event::BattleEnd { won: true, .. })
            ));
            let pending = game.snapshot();
            assert_eq!(pending.phase, Phase::Reward);
            assert!(pending.catch_ready);
            assert!(pending.active.is_none());
            assert!(game.legal().is_empty());
            assert_eq!(pending.board[1][SPAWN_X as usize], 3);
            let deck = pending
                .offers
                .iter()
                .find(|o| o.id == edit)
                .unwrap()
                .deck_after
                .clone();
            assert!(game.choose(2, edit).is_err());
            assert!(game.choose(1, "missing").is_err());
            assert!(game.step(Action::Wait).is_err());
            assert_eq!(game.snapshot(), pending);
            game.choose(1, edit).unwrap();
            assert_eq!(game.snapshot().phase, Phase::Map);
            game.choose_node("reach").unwrap();
            let fresh = game.snapshot();
            assert_eq!(fresh.battle, 2);
            assert!(!fresh.catch_ready);
            assert_eq!(fresh.hp, pending.hp);
            assert_eq!(fresh.deck, deck);
            assert!(fresh.board.iter().flatten().all(|&t| t == 0));
            assert!(game.choose(1, edit).is_err());
            assert_eq!(game.snapshot(), fresh);
        }
    }

    #[test]
    fn same_inputs_preserve_geometry_and_reproduce_every_observation_and_effect() {
        for seed in 0..24 {
            let mut game = Game::new(seed);
            let mut copy = Game::new(seed);
            for turn in 0..120 {
                let seen = game.snapshot();
                assert_eq!(seen, copy.snapshot());
                if seen.phase == Phase::Reward {
                    let choice = &seen.offers[(turn + seed as usize) % seen.offers.len()];
                    game.choose(seen.battle, &choice.id).unwrap();
                    copy.choose(seen.battle, &choice.id).unwrap();
                    assert_eq!(game.snapshot().deck, choice.deck_after);
                    assert_eq!(game.snapshot().hp, seen.hp);
                    assert_eq!(game.snapshot().guard, 0);
                    assert_eq!(game.snapshot().placed, 0);
                    continue;
                }
                if seen.phase == Phase::Map {
                    let next = seen.map_nodes.iter().find(|n| n.available).unwrap();
                    game.choose_node(&next.id).unwrap();
                    copy.choose_node(&next.id).unwrap();
                    continue;
                }
                if matches!(seen.phase, Phase::Shop | Phase::Rest | Phase::Event) {
                    let pick = seen.visit_choices.iter().find(|c| c.enabled).unwrap();
                    let site = seen.node_id.as_ref().unwrap();
                    game.choose_visit(site, &pick.id).unwrap();
                    copy.choose_visit(site, &pick.id).unwrap();
                    continue;
                }
                if seen.active.is_none() {
                    assert!(game.legal().is_empty());
                    break;
                };
                let lateral = if turn % 2 == 0 {
                    Action::Left
                } else {
                    Action::Right
                };
                if game.legal().contains(&lateral) {
                    assert_eq!(game.step(lateral), copy.step(lateral));
                }
                let before = game.snapshot();
                let events = game.step(Action::HardDrop).unwrap();
                assert_eq!(copy.step(Action::HardDrop).unwrap(), events);
                let after = game.snapshot();
                let mut hp = before.hp;
                let mut guard = before.guard;
                let mut enemy_hp = before.enemy_hp;
                for event in &events {
                    if let Event::Effect {
                        kind,
                        target,
                        amount,
                        ..
                    } = event
                    {
                        match (target.as_str(), kind.as_str()) {
                            ("enemy", "damage") => enemy_hp -= amount,
                            ("hero", "damage") => hp -= amount,
                            ("hero", "heal") => hp += amount,
                            ("hero", "guard") => guard += amount,
                            ("hero", "block") => guard -= amount,
                            ("enemy", "interrupt" | "parry") | ("hero", "prime" | "charge") => {}
                            event => panic!("unknown combat effect: {event:?}"),
                        }
                    }
                }
                assert_eq!(
                    (hp, guard, enemy_hp),
                    (after.hp, after.guard, after.enemy_hp)
                );
                let cleared: usize = events
                    .iter()
                    .filter_map(|e| {
                        if let Event::Clear { cells, .. } = e {
                            Some(cells.len())
                        } else {
                            None
                        }
                    })
                    .sum();
                let count = |s: &Snapshot| s.board.iter().flatten().filter(|&&v| v != 0).count();
                assert_eq!(count(&before) + 2, count(&after) + cleared);
                for x in 0..after.board[0].len() {
                    let mut filled = false;
                    for row in &after.board {
                        let tile = row[x];
                        assert!(!filled || tile != 0);
                        filled |= tile != 0;
                    }
                }
            }
        }
    }
}
