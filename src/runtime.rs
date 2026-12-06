//! Each game owns a Bevy World and a fixed-order Schedule that advances one tick.

use bevy_ecs::{prelude::*, schedule::ExecutorKind};

use crate::model::{Action, Board, Event, LabBuild, Piece, SPAWN_X, Snapshot, gravity_interval};

#[derive(Component)]
struct Chute(Option<Piece>);

#[derive(Resource, Default)]
struct Well(Board);

#[derive(Resource)]
struct Run {
    tick: u64,
    score: u64,
    placed: u64,
    gravity_in: u32,
    colors: u8,
    build: LabBuild,
    next: [u8; 2],
    random: StoneGenerator,
}

impl Run {
    fn interval(&self) -> u32 {
        gravity_interval(self.placed)
    }
}

/// SplitMix64 keeps the stone sequence independent of OS randomness and default hashers.
struct StoneGenerator(u64);

impl StoneGenerator {
    fn draw(&mut self, colors: u8) -> u8 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut n = self.0;
        n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (((n ^ (n >> 31)) % u64::from(colors)) + 1) as u8
    }

    /// Pair IDs are one-based. Spool modifies pairs 3, 6, ... after drawing
    /// both symbols, including when the pair is first shown in the preview.
    fn pair(&mut self, colors: u8, id: u64, spool: bool) -> [u8; 2] {
        let top = self.draw(colors);
        let bottom = self.draw(colors);
        [
            top,
            if spool && id.is_multiple_of(3) {
                top
            } else {
                bottom
            },
        ]
    }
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
    pub fn new(seed: u64, colors: u8) -> Result<Self, String> {
        Self::with_build(seed, colors, LabBuild::default())
    }

    /// Start a local puzzle with explicit rule modifiers. No flags are encoded
    /// into the version-one journal or its public snapshot.
    pub fn with_build(seed: u64, colors: u8, build: LabBuild) -> Result<Self, String> {
        if !(2..=4).contains(&colors) {
            return Err("colors must be 2, 3, or 4".into());
        }
        let mut random = StoneGenerator(seed);
        let piece = Piece {
            id: 1,
            x: SPAWN_X,
            y: 0,
            stones: random.pair(colors, 1, build.spool),
        };
        let next = random.pair(colors, 2, build.spool);
        let mut world = World::new();
        let chute = world.spawn(Chute(Some(piece))).id();
        world.insert_resource(Well::default());
        world.insert_resource(Run {
            tick: 0,
            score: 0,
            placed: 0,
            gravity_in: gravity_interval(0),
            colors,
            build,
            next,
            random,
        });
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
            .expect("chute entity exists throughout a run")
            .0
    }

    pub fn snapshot(&self) -> Snapshot {
        let active = self.active();
        let board = &self.world.resource::<Well>().0;
        let run = self.world.resource::<Run>();
        Snapshot {
            board: board.0.iter().map(|row| row.to_vec()).collect(),
            active,
            next: run.next,
            score: run.score,
            tick: run.tick,
            placed: run.placed,
            over: active.is_none(),
            colors: run.colors,
            landing_y: active.map(|piece| board.landing(piece)),
            interval: run.interval(),
            gravity_in: run.gravity_in,
        }
    }

    pub fn legal(&self) -> Vec<Action> {
        let Some(piece) = self.active() else {
            return Vec::new();
        };
        let board = &self.world.resource::<Well>().0;
        Action::ALL
            .into_iter()
            .filter(|&action| board.legal(piece, action))
            .collect()
    }

    pub fn step(&mut self, action: Action) -> Result<Vec<Event>, String> {
        let piece = self.active().ok_or("game is over")?;
        if !self.world.resource::<Well>().0.legal(piece, action) {
            return Err("action is not legal in the current position".into());
        }
        self.world.resource_mut::<Turn>().action = action;
        self.schedule.run(&mut self.world);
        Ok(std::mem::take(
            &mut self.world.resource_mut::<Turn>().events,
        ))
    }
}

fn advance(
    mut chute: Single<&mut Chute>,
    well: Res<Well>,
    mut run: ResMut<Run>,
    mut turn: ResMut<Turn>,
) {
    let piece = chute
        .0
        .as_mut()
        .expect("legal actions have a falling piece");
    run.tick += 1;
    run.gravity_in -= 1;
    let due = run.gravity_in == 0;
    if due {
        run.gravity_in = run.interval();
    }
    match turn.action {
        Action::Left => piece.x -= 1,
        Action::Right => piece.x += 1,
        Action::Flip => piece.stones.swap(0, 1),
        Action::HardDrop => {
            piece.y = well.0.landing(*piece);
            turn.lock = true;
            return;
        }
        Action::SoftDrop | Action::Wait => {}
    }
    // A soft drop on a gravity tick still moves the pair only one row.
    if due || turn.action == Action::SoftDrop {
        if well.0.fits(piece.x, piece.y + 1) {
            piece.y += 1;
        } else {
            turn.lock = true;
        }
    }
}

fn settle(
    mut chute: Single<&mut Chute>,
    mut well: ResMut<Well>,
    mut run: ResMut<Run>,
    mut turn: ResMut<Turn>,
) {
    if !turn.lock {
        return;
    }
    turn.lock = false;
    let piece = chute.0.take().expect("only active pieces lock");
    run.placed += 1;
    run.score += well.0.lock_and_resolve(piece, run.build, &mut turn.events);
    if well.0.fits(SPAWN_X, 0) {
        let piece = Piece {
            id: run.placed + 1,
            x: SPAWN_X,
            y: 0,
            stones: run.next,
        };
        let colors = run.colors;
        let spool = run.build.spool;
        run.next = run.random.pair(colors, piece.id + 1, spool);
        chute.0 = Some(piece);
        run.gravity_in = run.interval();
        turn.events.push(Event::Spawned { id: piece.id });
    } else {
        run.gravity_in = 0;
        turn.events.push(Event::GameOver);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{HEIGHT, WIDTH, predict_landing};

    #[test]
    fn spool_edits_every_third_preview_without_shifting_later_draws() {
        let mut changed = false;
        for seed in 0..8 {
            let mut plain = Game::new(seed, 3).unwrap();
            let mut lab = Game::with_build(
                seed,
                3,
                LabBuild {
                    spool: true,
                    ..Default::default()
                },
            )
            .unwrap();
            for id in 1u64..=12 {
                let reference = plain.snapshot();
                let spool = lab.snapshot();
                for (n, raw, effective) in [
                    (
                        id,
                        reference.active.unwrap().stones,
                        spool.active.unwrap().stones,
                    ),
                    (id + 1, reference.next, spool.next),
                ] {
                    let expected = if n.is_multiple_of(3) {
                        [raw[0]; 2]
                    } else {
                        raw
                    };
                    assert_eq!(effective, expected);
                    changed |= raw != effective;
                }
                let column = ((id - 1) % WIDTH as u64) as i32;
                for game in [&mut plain, &mut lab] {
                    for _ in 0..column.abs_diff(SPAWN_X) {
                        game.step(if column < SPAWN_X {
                            Action::Left
                        } else {
                            Action::Right
                        })
                        .unwrap();
                    }
                    game.step(Action::HardDrop).unwrap();
                }
                assert_eq!(lab.snapshot().active.unwrap().stones, spool.next);
            }
        }
        assert!(changed, "the test must include a non-double third raw draw");
    }

    #[test]
    fn build_predictions_match_live_outcomes_and_resolve_within_the_stone_budget() {
        for flags in 0..8 {
            let build = LabBuild {
                seams: flags & 1 != 0,
                triads: flags & 2 != 0,
                spool: flags & 4 != 0,
            };
            let mut game = Game::with_build(71, 3, build).unwrap();
            for turn in 0..64 {
                if game.snapshot().over {
                    break;
                }
                let side = if turn % 3 == 0 {
                    Action::Left
                } else {
                    Action::Right
                };
                if game.legal().contains(&side) {
                    game.step(side).unwrap();
                }
                let before = game.snapshot();
                let piece = before.active.unwrap();
                let stones = 2 + before.board.iter().flatten().filter(|&&s| s != 0).count();
                let expected = predict_landing(&before, piece, build).unwrap();
                assert_eq!(game.snapshot(), before);
                let actual = game.step(Action::HardDrop).unwrap();
                assert_eq!(expected.events, actual[..actual.len() - 1]);
                assert_eq!(expected.board, game.snapshot().board);
                assert_eq!(expected.points, game.snapshot().score - before.score);
                assert!(expected.events.len() - 1 <= stones / 3);
                assert!(matches!(
                    actual.last(),
                    Some(Event::Spawned { .. } | Event::GameOver)
                ));
            }
        }
    }

    #[test]
    fn invalid_inputs_never_change_state_or_time() {
        assert!(Game::new(1, 1).is_err());
        assert!(Game::new(1, 5).is_err());
        let mut game = Game::new(1, 3).unwrap();
        game.step(Action::Left).unwrap();
        game.step(Action::Left).unwrap();
        let before = game.snapshot();
        assert!(game.step(Action::Left).is_err());
        assert_eq!(before, game.snapshot());
    }

    #[test]
    fn countdown_and_soft_drop_move_one_cell_together() {
        let mut game = Game::new(8, 3).unwrap();
        for _ in 0..11 {
            game.step(Action::Wait).unwrap();
        }
        assert_eq!(game.snapshot().active.unwrap().y, 0);
        game.step(Action::SoftDrop).unwrap();
        let observed = game.snapshot();
        assert_eq!(observed.active.unwrap().y, 1);
        assert_eq!(observed.gravity_in, 12);
    }

    #[test]
    fn blocked_mouth_ends_game_after_final_settlement() {
        let mut game = Game::new(99, 3).unwrap();
        // Locking a matching pair onto a ten-stone tower fills the spawn cells.
        for y in 2..HEIGHT {
            game.world.resource_mut::<Well>().0.0[y][SPAWN_X as usize] = 1;
        }
        game.world
            .get_mut::<Chute>(game.chute)
            .unwrap()
            .0
            .as_mut()
            .unwrap()
            .stones = [1, 1];
        let events = game.step(Action::HardDrop).unwrap();
        assert!(matches!(
            events.as_slice(),
            [Event::Locked { .. }, Event::GameOver]
        ));
        let final_state = game.snapshot();
        assert!(final_state.over);
        assert_eq!(final_state.gravity_in, 0);
        assert!(game.legal().is_empty());
        assert!(game.step(Action::Wait).is_err());
        assert_eq!(final_state, game.snapshot());
    }

    #[test]
    fn random_command_traces_preserve_mass_determinism_and_geometry() {
        for seed in 0..24 {
            let colors = 2 + (seed % 3) as u8;
            let mut first = Game::new(seed, colors).unwrap();
            let mut second = Game::new(seed, colors).unwrap();
            let mut rng = StoneGenerator(seed + 99);
            let mut cleared = 0;
            let mut points = 0;
            for tick in 1..=350 {
                let legal = first.legal();
                if legal.is_empty() {
                    break;
                }
                let index = rng.draw(legal.len() as u8) - 1;
                let action = legal[index as usize];
                let events = first.step(action).unwrap();
                assert_eq!(events, second.step(action).unwrap());
                for event in events {
                    if let Event::Clear {
                        wave,
                        cells,
                        points: increment,
                    } = event
                    {
                        assert!(cells.len() >= 3);
                        assert_eq!(increment, 10 * u64::from(wave) * cells.len() as u64);
                        cleared += cells.len() as u64;
                        points += increment;
                    }
                }
                let seen = first.snapshot();
                assert_eq!(seen, second.snapshot());
                assert_eq!(seen.tick, tick);
                assert_eq!(seen.score, points);
                let mut count = 0;
                for x in 0..WIDTH {
                    let mut filled = false;
                    for row in &seen.board {
                        assert!(!(row[x] == 0 && filled));
                        assert!(row[x] <= colors);
                        if row[x] != 0 {
                            filled = true;
                            count += 1;
                        }
                    }
                }
                assert_eq!(seen.placed * 2, count + cleared);
                if let Some(piece) = seen.active {
                    assert!(first.world.resource::<Well>().0.fits(piece.x, piece.y));
                    assert!(seen.landing_y.unwrap() >= piece.y);
                    assert_eq!(piece.id, seen.placed + 1);
                }
            }
        }
    }
}
