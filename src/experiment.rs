//! Matched-seed comparisons of public placement decisions, supply, and expedition drafts.

use crate::bots::{Decisions, Strategy, plan, ranked_placements};
use crate::expedition::{Expedition, Phase, Reward, STAGES, StageOutcome};
use crate::model::{Action, Event, LabBuild, Snapshot, WIDTH};
use crate::runtime::Game;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const SEEDS: u64 = 32;
const CAP: u64 = 64;
const COLORS: u8 = 3;
const POLICIES: [(&str, Strategy); 3] = [
    ("random", Strategy::Random),
    ("heuristic", Strategy::Heuristic),
    ("search", Strategy::Search),
];

const fn build(seams: bool, triads: bool, spool: bool) -> LabBuild {
    LabBuild {
        seams,
        triads,
        spool,
    }
}

const BUILDS: [(&str, LabBuild); 8] = [
    ("echo", build(false, false, false)),
    ("seams", build(true, false, false)),
    ("triads", build(false, true, false)),
    ("seams+triads", build(true, true, false)),
    ("spool", build(false, false, true)),
    ("seams+spool", build(true, false, true)),
    ("triads+spool", build(false, true, true)),
    ("seams+triads+spool", build(true, true, true)),
];

#[derive(Default, Serialize)]
struct PlayStats {
    pieces: u64,
    points: u64,
    chains: u64,
    clears: u64,
    max_wave: u32,
    equal_pairs: u64,
    columns: [u64; WIDTH],
}

impl PlayStats {
    fn record(&mut self, events: &[Event]) {
        for event in events {
            match event {
                Event::Locked { x, stones, .. } => {
                    self.pieces += 1;
                    self.equal_pairs += u64::from(stones[0] == stones[1]);
                    self.columns[*x as usize] += 1;
                }
                Event::Clear { wave, points, .. } => {
                    self.points += points;
                    self.clears += u64::from(*wave == 1);
                    self.chains += u64::from(*wave == 2);
                    self.max_wave = self.max_wave.max(*wave);
                }
                _ => {}
            }
        }
    }
}

fn percentile(sorted: &[u64], percent: usize) -> u64 {
    sorted[(sorted.len() * percent).div_ceil(100) - 1]
}

/// Play every combination on the same raw supply streams and board-policy seeds.
fn boards(start: u64) -> Result<(Value, Value), String> {
    let mut cells = Vec::new();
    let mut seed_scores = BTreeMap::new();
    for (name, rules) in BUILDS {
        for (policy, strategy) in POLICIES {
            let mut total = PlayStats::default();
            let mut scores = Vec::new();
            let mut short_scores = Vec::new();
            let mut top_outs = 0;
            for seed in start..start + SEEDS {
                let mut game = Game::with_build(seed, COLORS, rules)?;
                let mut rng = Decisions(seed ^ 0x5ca1_ab1e_ecc0_1101);
                loop {
                    let snapshot = game.snapshot();
                    if snapshot.placed == 12 {
                        short_scores.push(snapshot.score);
                    }
                    if snapshot.over || snapshot.placed == CAP {
                        if snapshot.placed < 12 {
                            short_scores.push(snapshot.score);
                        }
                        scores.push(snapshot.score);
                        top_outs += u64::from(snapshot.over);
                        break;
                    }
                    let (placement, _) = plan(&snapshot, strategy, rules, &mut rng)?;
                    for action in placement.commands {
                        total.record(&game.step(action)?);
                    }
                }
            }
            short_scores.sort_unstable();
            seed_scores.insert((name, policy), scores.clone());
            scores.sort_unstable();
            cells.push(json!({
                "build":name,"policy":policy,"top_outs":top_outs,"score_median_first_12":percentile(&short_scores,50),
                "score":{"p10":percentile(&scores,10),"p50":percentile(&scores,50),"p90":percentile(&scores,90)},
                "play":total,
            }));
        }
    }
    let mut contrasts = Vec::new();
    for (policy, _) in POLICIES {
        let scores = |name| &seed_scores[&(name, policy)];
        let paired: Vec<i64> = (0..SEEDS as usize)
            .map(|i| {
                scores("triads+spool")[i] as i64
                    - scores("spool")[i] as i64
                    - scores("triads")[i] as i64
                    + scores("echo")[i] as i64
            })
            .collect();
        let positive = paired.iter().filter(|&&d| d > 0).count();
        let tied = paired.iter().filter(|&&d| d == 0).count();
        let n = paired.len();
        contrasts.push(
            json!({"policy":policy,"contrast":"triads+spool - spool - triads + echo",
            "mean":paired.iter().sum::<i64>() as f64/n as f64, "positive":positive,"zero":tied,
            "negative":n-positive-tied,"deltas_in_seed_order":paired}),
        );
    }
    Ok((json!(cells), json!(contrasts)))
}

fn rolled_game(seed: u64, rules: LabBuild, actions: &[Action]) -> Result<Game, String> {
    let mut game = Game::with_build(seed, COLORS, rules)?;
    for &action in actions {
        game.step(action)?;
    }
    Ok(game)
}

/// Find a strict reversal in immediate points, not a difference in a tie-break or multiplier.
/// Every starting state and every compared move is reproduced through the live public actions.
fn witness(variant: usize) -> Result<Value, String> {
    for seed in 0..256 {
        let mut worlds = BUILDS[..4]
            .iter()
            .map(|(_, rules)| Game::with_build(seed, COLORS, *rules))
            .collect::<Result<Vec<_>, _>>()?;
        let mut prefix = Vec::new();
        let mut rng = Decisions(seed ^ 0xacc0_7501);
        for _ in 0..18 {
            let before = worlds[0].snapshot();
            if before.over || worlds.iter().any(|world| world.snapshot() != before) {
                break;
            }
            let candidates = ranked_placements(&before, Strategy::Random, LabBuild::default())?;
            let mut gains = Vec::new();
            for (_, rules) in &BUILDS[..4] {
                let mut row = Vec::new();
                for (candidate, _) in &candidates {
                    let mut probe = rolled_game(seed, *rules, &prefix)?;
                    for &action in &candidate.commands {
                        probe.step(action)?;
                    }
                    row.push(probe.snapshot().score - before.score);
                }
                gains.push(row);
            }
            let best_base = gains[0].iter().max().copied().unwrap_or(0);
            let best_variant = gains[variant].iter().max().copied().unwrap_or(0);
            let overlap = (0..candidates.len())
                .any(|i| gains[0][i] == best_base && gains[variant][i] == best_variant);
            if best_base > 0 && !overlap {
                let mut alternatives = Vec::new();
                for (index, (candidate, _)) in candidates.iter().enumerate() {
                    alternatives.push(json!({
                        "column":candidate.piece.x,"stones":candidate.piece.stones,"commands":candidate.commands,
                        "points_by_build":gains.iter().map(|r|r[index]).collect::<Vec<_>>()
                    }));
                }
                return Ok(json!({
                    "seed":seed,"prefix":prefix,"before":before,"comparison":BUILDS[variant].0,
                    "build_order":BUILDS[..4].iter().map(|(name,_)|name).collect::<Vec<_>>(),
                    "alternatives":alternatives,
                }));
            }
            let (selected, _) = &candidates[rng.pick(candidates.len())];
            for &action in &selected.commands {
                for game in &mut worlds {
                    game.step(action)?;
                }
                prefix.push(action);
            }
        }
    }
    Err(format!(
        "no reproducible strict reversal for {}",
        BUILDS[variant].0
    ))
}

fn slot(reward: Reward) -> usize {
    match reward {
        Reward::Seams => 0,
        Reward::Triads => 1,
        Reward::Spool => 2,
    }
}

#[derive(Default, Serialize)]
struct Encounter {
    started: u64,
    won: u64,
    eliminated: u64,
    entrance_blocked: u64,
    pair_limit: u64,
    offered: [u64; 3],
    taken: [u64; 3],
    play: PlayStats,
}

#[derive(Clone, Copy)]
enum Draft {
    Uniform,
    LastEncounter,
    Order([Reward; 3]),
}

/// Include all ordered two-reward paths: the full combination is not granted at run start.
const DRAFTS: [(&str, Draft); 8] = [
    ("uniform", Draft::Uniform),
    ("last_encounter", Draft::LastEncounter),
    (
        "seams>triads",
        Draft::Order([Reward::Seams, Reward::Triads, Reward::Spool]),
    ),
    (
        "triads>seams",
        Draft::Order([Reward::Triads, Reward::Seams, Reward::Spool]),
    ),
    (
        "seams>spool",
        Draft::Order([Reward::Seams, Reward::Spool, Reward::Triads]),
    ),
    (
        "spool>seams",
        Draft::Order([Reward::Spool, Reward::Seams, Reward::Triads]),
    ),
    (
        "triads>spool",
        Draft::Order([Reward::Triads, Reward::Spool, Reward::Seams]),
    ),
    (
        "spool>triads",
        Draft::Order([Reward::Spool, Reward::Triads, Reward::Seams]),
    ),
];

/// Prefer the offer with the highest sum of one-pair scores on previously observed positions.
/// This is a counterfactual estimate on old boards, not a replay or a peek at the next well.
fn choose_from_history(
    offers: &[Reward],
    owned: LabBuild,
    history: &[Snapshot],
    rng: &mut Decisions,
) -> Result<Reward, String> {
    let mut best = i64::MIN;
    let mut winners = Vec::new();
    for &reward in offers {
        let mut candidate = owned;
        match reward {
            Reward::Seams => candidate.seams = true,
            Reward::Triads => candidate.triads = true,
            Reward::Spool => candidate.spool = true,
        }
        let mut value = 0;
        for previous in history {
            let mut probe = previous.clone();
            if reward == Reward::Spool
                && let Some(piece) = probe.active.as_mut()
                && piece.id.is_multiple_of(3)
            {
                piece.stones[1] = piece.stones[0];
            }
            value += ranked_placements(&probe, Strategy::Heuristic, candidate)?
                .into_iter()
                .map(|(_, utility)| utility)
                .max()
                .ok_or("no placement in history")?;
        }
        if value > best {
            best = value;
            winners.clear();
        }
        if value == best {
            winners.push(reward);
        }
    }
    Ok(winners[rng.pick(winners.len())])
}

fn runs(start: u64) -> Result<Value, String> {
    let mut cells = Vec::new();
    for (policy, strategy) in POLICIES {
        for (draft_name, draft) in DRAFTS {
            let mut stages: [Encounter; 3] = Default::default();
            let mut paths = BTreeMap::new();
            let mut wins = 0;
            for seed in start..start + SEEDS {
                let mut run = Expedition::new(seed);
                let mut reward_rng = Decisions(seed ^ 0xaddb_c024);
                let mut board_rng = Decisions(0);
                let mut path = String::new();
                let mut entered = 0;
                let mut history = Vec::new();
                loop {
                    let view = run.observe();
                    let stage = &mut stages[usize::from(view.stage) - 1];
                    if entered != view.stage {
                        stage.started += 1;
                        entered = view.stage;
                        history.clear();
                        board_rng =
                            Decisions(seed ^ (u64::from(view.stage) << 32) ^ 0x5ca1_ab1e_ecc0_1101);
                    }
                    match view.phase {
                        Phase::Playing => {
                            let public = run.snapshot();
                            let (placement, _) =
                                plan(&public, strategy, view.build, &mut board_rng)?;
                            if matches!(draft, Draft::LastEncounter) {
                                history.push(public);
                            }
                            for action in placement.commands {
                                stage.play.record(&run.step(action)?);
                            }
                        }
                        Phase::Reward => {
                            let offers =
                                view.offers.iter().map(|offer| offer.id).collect::<Vec<_>>();
                            for &reward in &offers {
                                stage.offered[slot(reward)] += 1;
                            }
                            if offers.is_empty() {
                                return Err("no reward in an open offer".into());
                            }
                            let chosen = match draft {
                                Draft::Uniform => offers[reward_rng.pick(offers.len())],
                                Draft::LastEncounter => choose_from_history(
                                    &offers,
                                    view.build,
                                    &history,
                                    &mut reward_rng,
                                )?,
                                Draft::Order(order) => order
                                    .into_iter()
                                    .find(|r| offers.contains(r))
                                    .ok_or("no known legal reward")?,
                            };
                            stage.won += 1;
                            stage.taken[slot(chosen)] += 1;
                            if !path.is_empty() {
                                path.push('>');
                            }
                            path.push_str(["seams", "triads", "spool"][slot(chosen)]);
                            run.choose(view.stage, chosen)?;
                        }
                        Phase::Won | Phase::Lost => {
                            if matches!(view.phase, Phase::Won) {
                                wins += 1;
                                stage.won += 1;
                            } else {
                                stage.eliminated += 1;
                                match view.summary.last().ok_or("missing stage result")?.outcome {
                                    StageOutcome::EntranceBlocked => stage.entrance_blocked += 1,
                                    StageOutcome::PairLimit => stage.pair_limit += 1,
                                    StageOutcome::TargetReached => {
                                        return Err("lost stage reported success".into());
                                    }
                                }
                            }
                            if path.is_empty() {
                                path.push_str("no_reward");
                            }
                            *paths.entry(path).or_insert(0u64) += 1;
                            break;
                        }
                    }
                }
            }
            cells.push(json!({"board_policy":policy,"draft_policy":draft_name,"run_wins":wins,"stages":stages,"paths":paths}));
        }
    }
    Ok(json!(cells))
}

/// Measure the baseline, isolated changes, combined changes, and actual expedition outcomes.
pub fn evaluate() -> Result<Value, String> {
    let mut splits = Vec::new();
    for (split, start) in [
        ("development", 0),
        ("holdout", 10000),
        ("confirmation", 30000),
    ] {
        let (cells, contrasts) = boards(start)?;
        splits.push(json!({"split":split,"start_seed":start,"boards":cells,"paired_score_interaction":contrasts,"expeditions":runs(start)?}));
    }
    Ok(json!({
        "schema":"echo-build-study/1",
        "package_version":env!("CARGO_PKG_VERSION"),
        "baseline_version":crate::protocol::VERSION,"run_version":crate::protocol::EXPEDITION_VERSION,
        "stages":STAGES.map(|(target,limit)|json!({"score_target":target,"pair_limit":limit})),
        "method":{
            "board_policies":{"random":"uniform distinct reachable landing", "heuristic":"one-pair points and height cost","search":"same utility, including the visible next pair"},
            "draft_policies":"uniform; last_encounter: maximize summed greedy utility on the preceding stage's observed boards, substituting the visible top stone for every third pair's bottom when testing Spool; X>Y: prefer X then Y when offered",
            "split_usage":"development = tuning; holdout = reused historical regression cohort; confirmation = separate final validation cohort",
            "chooser_limit":"last_encounter can credit a new rule for patterns already present on old boards and cannot reconstruct boards the alternative supply would have created",
            "matching":"fixed seeds per split; independent decision and reward random streams; fixed board-policy seed per encounter; Spool substitutes a symbol without skipping a draw",
            "builds":{"echo":"horizontal/vertical ABA, A != B","seams":"also match diagonal ABA","triads":"also match straight horizontal/vertical AAA","spool":"repeat the top stone every third supplied pair; no finite bag"},
            "chains":"number of placements reaching a second or later clear wave, counted once",
            "strict_reversals":"all four boards share the same snapshot after the recorded public actions; maximizing immediate points yields disjoint best placements",
        },
        "seeds_per_cell":SEEDS,"single_board_pair_cap":CAP,"colors":COLORS,
        "reward_count_order":["seams","triads","spool"],
        "strict_reversals":[witness(1)?,witness(2)?],"splits":splits
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reachable_boards_have_disjoint_best_moves_without_changing_the_score_formula() {
        for variant in [1, 2] {
            let w = witness(variant).unwrap();
            let choices = w["alternatives"].as_array().unwrap();
            let best = |i: usize| {
                choices
                    .iter()
                    .map(|x| x["points_by_build"][i].as_u64().unwrap())
                    .max()
                    .unwrap()
            };
            assert!(best(0) > 0 && best(variant) > 0);
            assert!(!choices.iter().any(|x| x["points_by_build"][0] == best(0)
                && x["points_by_build"][variant] == best(variant)));
        }
    }
}
