//! Bots choose placements from public observations and send the same actions as a human.

use serde::Serialize;
use serde_json::{Value, json};

use crate::model::{Action, Board, Event, HEIGHT, LabBuild, Piece, SPAWN_X, Snapshot, WIDTH};
use crate::runtime::Game;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Strategy {
    Random,
    Heuristic,
    Search,
}

/// SplitMix64 for decisions; search never reads the stone generator.
pub(crate) struct Decisions(pub(crate) u64);

impl Decisions {
    pub(crate) fn pick(&mut self, count: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut word = self.0;
        word = (word ^ (word >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        word = (word ^ (word >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((u128::from(word ^ (word >> 31)) * count as u128) >> 64) as usize
    }
}

fn visible_board(snapshot: &Snapshot) -> Board {
    let mut board = Board::default();
    for (row, visible) in board.0.iter_mut().zip(&snapshot.board) {
        row.copy_from_slice(visible);
    }
    board
}

pub(crate) struct Placement {
    pub(crate) piece: Piece,
    pub(crate) commands: Vec<Action>,
}

/// Take the shortest path to the column, flip if needed, and stop if gravity locks the pair.
fn route(
    board: &Board,
    mut piece: Piece,
    x: i32,
    flip: bool,
    mut gravity: u32,
    interval: u32,
) -> Option<Placement> {
    let distance = x.abs_diff(piece.x) as usize;
    let direction = if x < piece.x {
        Action::Left
    } else {
        Action::Right
    };
    let mut commands = Vec::with_capacity(distance + 2);
    for index in 0..distance + usize::from(flip) {
        let action = if index < distance {
            direction
        } else {
            Action::Flip
        };
        if !board.legal(piece, action) {
            return None;
        }
        match action {
            Action::Left => piece.x -= 1,
            Action::Right => piece.x += 1,
            Action::Flip => piece.stones.swap(0, 1),
            _ => unreachable!(),
        }
        commands.push(action);
        gravity -= 1;
        if gravity == 0 {
            if !board.fits(piece.x, piece.y + 1) {
                return (commands.len() == distance + usize::from(flip))
                    .then_some(Placement { piece, commands });
            }
            piece.y += 1;
            gravity = interval;
        }
    }
    piece.y = board.landing(piece);
    commands.push(Action::HardDrop);
    Some(Placement { piece, commands })
}

fn choices(board: &Board, piece: Piece, gravity: u32, interval: u32) -> Vec<Placement> {
    let mut placements = Vec::with_capacity(WIDTH * 2);
    for x in 0..WIDTH as i32 {
        for flip in [false, true] {
            if let Some(placement) = route(board, piece, x, flip, gravity, interval) {
                placements.push(placement);
            }
        }
    }
    placements
}

/// Predict locks and clears on a local copy using the game's board rules.
fn try_placement(board: &Board, piece: Piece, build: LabBuild) -> (Board, i64) {
    let mut after = Board(board.0);
    after.lock(piece);
    let points = after.resolve_with(build, &mut Vec::new());
    (after, points as i64)
}

fn shape_value(board: &Board) -> i64 {
    if !board.fits(SPAWN_X, 0) {
        return -100_000;
    }
    let mut cost = 0;
    for x in 0..WIDTH {
        let first = board.0.iter().position(|row| row[x] != 0).unwrap_or(HEIGHT);
        let height = (HEIGHT - first) as i64;
        cost += height * height;
        if x == SPAWN_X as usize {
            cost += 2 * height * height;
        }
    }
    -cost
}

/// Evaluate legal destinations from the public snapshot, never from future draws.
pub(crate) fn ranked_placements(
    snapshot: &Snapshot,
    strategy: Strategy,
    build: LabBuild,
) -> Result<Vec<(Placement, i64)>, String> {
    let board = visible_board(snapshot);
    let piece = snapshot.active.ok_or("no active pair to place")?;
    let mut scored = Vec::new();
    for placement in choices(&board, piece, snapshot.gravity_in, snapshot.interval) {
        let value = if strategy == Strategy::Random {
            0
        } else {
            let (after, points) = try_placement(&board, placement.piece, build);
            let continuation = if strategy == Strategy::Search && after.fits(SPAWN_X, 0) {
                let next = Piece {
                    id: 0,
                    x: SPAWN_X,
                    y: 0,
                    stones: snapshot.next,
                };
                let interval = crate::model::gravity_interval(snapshot.placed + 1);
                choices(&after, next, interval, interval)
                    .iter()
                    .map(|reply| {
                        let (result, additional) = try_placement(&after, reply.piece, build);
                        4 * additional + shape_value(&result)
                    })
                    .max()
                    .expect("a spawned pair can always drop straight down")
            } else {
                shape_value(&after)
            };
            4 * points + continuation
        };
        scored.push((placement, value));
    }
    if scored.is_empty() {
        return Err("running game has no legal landing".into());
    }
    Ok(scored)
}

pub(crate) fn plan(
    snapshot: &Snapshot,
    strategy: Strategy,
    build: LabBuild,
    rng: &mut Decisions,
) -> Result<(Placement, usize), String> {
    let mut scored = ranked_placements(snapshot, strategy, build)?;
    let count = scored.len();
    if strategy == Strategy::Random {
        return Ok((scored.swap_remove(rng.pick(count)).0, count));
    }
    let mut best_value = i64::MIN;
    let mut best = 0;
    let mut ties = 0;
    for (index, (_, value)) in scored.iter().enumerate() {
        if *value > best_value {
            best_value = *value;
            best = index;
            ties = 1;
        } else if *value == best_value {
            ties += 1;
            if rng.pick(ties) == 0 {
                best = index;
            }
        }
    }
    Ok((scored.swap_remove(best).0, count))
}

#[derive(Default, Serialize)]
struct Run {
    seed: u64,
    points: u64,
    pieces: u64,
    ticks: u64,
    top_out: bool,
    clear_turns: u64,
    chain_turns: u64,
    max_wave: u32,
    columns: [u64; WIDTH],
    choices_total: u64,
    distinct_targets_min: usize,
}

fn play(strategy: Strategy, seed: u64, cap: u32, colors: u8) -> Result<Run, String> {
    let mut game = Game::new(seed, colors)?;
    let mut rng = Decisions(seed ^ 0x5ca1_ab1e_ecc0_1101);
    let mut run = Run {
        seed,
        distinct_targets_min: usize::MAX,
        ..Run::default()
    };
    loop {
        let snapshot = game.snapshot();
        if snapshot.over || snapshot.placed >= u64::from(cap) {
            run.points = snapshot.score;
            run.pieces = snapshot.placed;
            run.ticks = snapshot.tick;
            run.top_out = snapshot.over;
            return Ok(run);
        }
        let (plan, count) = plan(&snapshot, strategy, LabBuild::default(), &mut rng)?;
        run.choices_total += count as u64;
        run.distinct_targets_min = run.distinct_targets_min.min(count);
        let mut locked = false;
        for action in &plan.commands {
            if locked {
                return Err("previous command already locked the piece".into());
            }
            for event in game.step(*action)? {
                match event {
                    Event::Locked { id, x, y, stones } => {
                        if (id, x, y, stones)
                            != (plan.piece.id, plan.piece.x, plan.piece.y, plan.piece.stones)
                        {
                            return Err(format!(
                                "placement prediction mismatch at seed={seed} tick={}",
                                snapshot.tick
                            ));
                        }
                        locked = true;
                        run.columns[x as usize] += 1;
                    }
                    Event::Clear { wave, .. } => {
                        run.clear_turns += u64::from(wave == 1);
                        run.chain_turns += u64::from(wave == 2);
                        run.max_wave = run.max_wave.max(wave);
                    }
                    _ => {}
                }
            }
        }
        if !locked {
            return Err("placement did not lock".into());
        }
    }
}

fn distribution(mut values: Vec<u64>) -> Value {
    values.sort_unstable();
    // Nearest-rank quantiles. Capped games contribute a lower bound on survival.
    let quantile = |percent: usize| values[(percent * values.len()).div_ceil(100) - 1];
    json!({"min": values[0], "p10":quantile(10),"p50":quantile(50),"p90":quantile(90),"max":values.last()})
}

/// Run one game per seed in a contiguous range; return the aggregate and individual results.
pub fn batch(
    strategy: &str,
    start: u64,
    games: u32,
    cap: u32,
    colors: u8,
) -> Result<Value, String> {
    let policy = match strategy {
        "random" => Strategy::Random,
        "heuristic" => Strategy::Heuristic,
        "search" => Strategy::Search,
        _ => return Err("strategy must be random, heuristic, or search".into()),
    };
    if games == 0 || cap == 0 {
        return Err("games and cap must be positive".into());
    }
    let last = start
        .checked_add(u64::from(games - 1))
        .ok_or("seed range overflow")?;
    let mut runs = Vec::new();
    let mut columns = [0; WIDTH];
    for seed in start..=last {
        let run = play(policy, seed, cap, colors)?;
        for (count, hits) in columns.iter_mut().zip(run.columns) {
            *count += hits;
        }
        runs.push(run);
    }
    let pieces = runs.iter().map(|r| r.pieces).sum::<u64>();
    let points = runs.iter().map(|r| r.points).sum::<u64>();
    let clear_turns = runs.iter().map(|r| r.clear_turns).sum::<u64>();
    let chain_turns = runs.iter().map(|r| r.chain_turns).sum::<u64>();
    let choices_total = runs.iter().map(|r| r.choices_total).sum::<u64>();
    Ok(json!({
        "strategy": strategy, "start":start,"games":games,"cap":cap,"colors":colors,
        "summary": {
            "points":distribution(runs.iter().map(|r| r.points).collect()),
            "pieces":distribution(runs.iter().map(|r| r.pieces).collect()),
            "pieces_total":pieces,"points_per_100_pieces":100. * points as f64 / pieces as f64,
            "capped":runs.iter().filter(|r| !r.top_out).count(),
            "clear_turns":clear_turns,"chain_turns":chain_turns,
            "chain_turns_per_100_pieces":100. * chain_turns as f64 / pieces as f64,
            "max_wave":runs.iter().map(|r|r.max_wave).max(),
            "mean_distinct_targets":choices_total as f64/pieces as f64,
            "min_distinct_targets":runs.iter().map(|r|r.distinct_targets_min).min(),
            "columns":columns,
        }, "runs":runs
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_stones_have_only_one_orientation_and_walls_block_routes() {
        let mut board = Board::default();
        for row in &mut board.0 {
            row[1] = 2;
        }
        let piece = Piece {
            id: 1,
            x: SPAWN_X,
            y: 0,
            stones: [1, 1],
        };
        let targets = choices(&board, piece, 1, 1);
        assert_eq!(targets.len(), WIDTH - 2);
        assert!(targets.iter().all(|target| target.piece.x >= SPAWN_X));
    }

    #[test]
    fn batch_output_is_repeatable_and_every_landing_is_counted() {
        for policy in ["random", "heuristic", "search"] {
            let first = batch(policy, 2, 3, 15, 3).unwrap();
            assert_eq!(first, batch(policy, 2, 3, 15, 3).unwrap());
            for run in first["runs"].as_array().unwrap() {
                let counts: u64 = run["columns"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|c| c.as_u64().unwrap())
                    .sum();
                assert_eq!(counts, run["pieces"].as_u64().unwrap());
            }
        }
        assert!(batch("search", u64::MAX, 2, 15, 3).is_err());
    }
}
