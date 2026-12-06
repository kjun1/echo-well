//! Expedition compatibility at the JSON command boundary, including the shipped CLI.

use echo_well::protocol::Session;
use serde_json::{Value, json};
use std::process::Command;

const RUN_REPLAY: &str = include_str!("../scenarios/expedition-replay.json");

fn session() -> Session {
    Session::new(0, 3).unwrap()
}

fn send(session: &mut Session, request: &Value) -> Value {
    session.handle(&request.to_string())
}

fn accepted(session: &mut Session, request: &Value) -> Value {
    let response = send(session, request);
    assert_eq!(
        response["ok"], true,
        "request: {request}; response: {response}"
    );
    response
}

fn snapshot(session: &mut Session) -> Value {
    accepted(session, &json!({"op":"snapshot"}))
}

fn journal(session: &mut Session) -> Value {
    accepted(session, &json!({"op":"save"}))["journal"].take()
}

fn reject_without_effect(session: &mut Session, request: &Value) {
    let before = snapshot(session);
    let saved = journal(session);
    let events = accepted(session, &json!({"op":"events"}));
    assert_eq!(
        send(session, request)["ok"],
        false,
        "unexpected success: {request}"
    );
    assert_eq!(snapshot(session), before);
    assert_eq!(journal(session), saved);
    assert_eq!(accepted(session, &json!({"op":"events"})), events);
}

fn restore(session: &mut Session) -> Session {
    let saved = journal(session);
    let mut copy = self::session();
    let restored = accepted(&mut copy, &json!({"op":"load","journal":saved}));
    assert_eq!(restored, snapshot(session));
    assert_eq!(journal(&mut copy), saved);
    copy
}

fn reward(stage: u64, name: &str) -> Value {
    json!({"op":"choose_reward","stage":stage,"reward":name})
}

#[test]
fn reward_requests_are_atomic_and_choices_survive_restart_on_either_side() {
    let trace: Value = serde_json::from_str(RUN_REPLAY).unwrap();
    let mut live = session();
    accepted(&mut live, &json!({"op":"new_run","seed":trace["seed"]}));
    reject_without_effect(&mut live, &reward(1, "spool"));
    let mut replays = Vec::new();
    for input in trace["inputs"].as_array().unwrap() {
        let choosing = input["op"] == "choose_reward";
        if choosing {
            let stage = input["stage"].as_u64().unwrap();
            let state = snapshot(&mut live);
            assert_eq!(state["run"]["phase"], "reward");
            assert_eq!(state["legal"], json!([]));
            assert_eq!(
                state["run"]["summary"].as_array().unwrap().len() as u64,
                stage
            );
            assert!(
                state["run"]["offers"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|offer| offer["id"] == input["reward"])
            );
            // Keep a clean copy before each rejected input to detect a hidden RNG advance.
            replays.push(restore(&mut live));
            reject_without_effect(&mut live, &json!({"op":"step","action":"wait"}));
            reject_without_effect(&mut live, &reward(stage + 1, "triads"));
            reject_without_effect(&mut live, &reward(stage, "unknown_reward"));
            if stage == 2 {
                reject_without_effect(&mut live, &reward(1, "triads"));
                reject_without_effect(&mut live, &reward(2, "seams"));
                assert!(
                    state["run"]["offers"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .all(|offer| offer["id"] != "seams")
                );
            }
        }
        let result = accepted(&mut live, input);
        for copy in &mut replays {
            assert_eq!(accepted(copy, input), result);
        }
        if choosing {
            assert_eq!(result["run"]["phase"], "playing");
            assert_eq!(result["snapshot"]["tick"], 0);
            assert_eq!(result["snapshot"]["score"], 0);
            assert_eq!(result["snapshot"]["placed"], 0);
            assert_eq!(
                result["run"]["build"][input["reward"].as_str().unwrap()],
                true
            );
            replays.push(restore(&mut live));
            reject_without_effect(&mut live, input);
            // A failed load that replays a valid prefix and then a duplicate must not replace the current run.
            let mut bad = journal(&mut live);
            bad["inputs"].as_array_mut().unwrap().push(input.clone());
            reject_without_effect(&mut live, &json!({"op":"load","journal":bad}));
        }
    }
    assert_eq!(replays.len(), 4);
    let final_state = snapshot(&mut live);
    assert_eq!(final_state["run"]["phase"], "won");
    assert_eq!(final_state["legal"], json!([]));
    assert_eq!(final_state["run"]["offers"], json!([]));
    assert_eq!(journal(&mut live), trace);
    reject_without_effect(&mut live, &json!({"op":"step","action":"hard_drop"}));
    reject_without_effect(&mut live, &reward(3, "spool"));
    for copy in &mut replays {
        assert_eq!(journal(copy), trace);
        assert_eq!(snapshot(copy), final_state);
    }
}

#[test]
fn cli_replays_both_rewards_to_the_recorded_victory() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/scenarios/expedition-replay.json"
    );
    let output = Command::new(env!("CARGO_BIN_EXE_echo-well"))
        .args(["replay", path])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["version"], "echo-expedition/1");
    assert_eq!(result["seed"], 4);
    assert_eq!(result["run"]["phase"], "won");
    assert_eq!(
        result["run"]["build"],
        json!({"spool":false,"seams":true,"triads":true})
    );
    assert_eq!(
        result["run"]["summary"],
        json!([
            {"stage":1,"score":120,"placed":11,"success":true,"outcome":"target_reached"},
            {"stage":2,"score":200,"placed":8,"success":true,"outcome":"target_reached"},
            {"stage":3,"score":300,"placed":16,"success":true,"outcome":"target_reached"}
        ])
    );
    let mut board = [[0; 6]; 12];
    board[10] = [0, 3, 0, 1, 0, 0];
    board[11] = [0, 3, 1, 1, 0, 0];
    assert_eq!(result["snapshot"]["board"], json!(board));
    assert_eq!(result["snapshot"]["score"], 300);
    assert_eq!(result["snapshot"]["tick"], 26);
    assert_eq!(result["snapshot"]["next"], json!([1, 3]));
}

#[test]
fn cap_and_top_out_produce_distinct_losses_and_no_extra_turns() {
    for top_out in [false, true] {
        let mut game = session();
        let mut seen = accepted(&mut game, &json!({"op":"new_run","seed":0}));
        let limit = seen["run"]["limit"].as_u64().unwrap();
        for turn in 0..limit {
            if !top_out {
                let side = [None, Some("left"), Some("right")][turn as usize % 3];
                if let Some(action) = side {
                    accepted(&mut game, &json!({"op":"step","action":action}));
                }
            }
            seen = accepted(&mut game, &json!({"op":"step","action":"hard_drop"}));
            if seen["run"]["phase"] != "playing" {
                break;
            }
        }
        assert_eq!(seen["run"]["phase"], "lost");
        assert_eq!(seen["snapshot"]["over"], top_out);
        let placed = seen["snapshot"]["placed"].as_u64().unwrap();
        if top_out {
            assert!(placed < limit);
        } else {
            assert_eq!(placed, limit);
        }
        assert_eq!(
            seen["run"]["summary"],
            json!([{"stage":1,"score":seen["snapshot"]["score"],"placed":placed,"success":false,"outcome":if top_out {"entrance_blocked"} else {"pair_limit"}}])
        );
        assert_eq!(seen["legal"], json!([]));
        assert_eq!(seen["run"]["offers"], json!([]));
        reject_without_effect(&mut game, &reward(1, "spool"));
        reject_without_effect(&mut game, &json!({"op":"step","action":"soft_drop"}));
        let mut copy = restore(&mut game);
        assert_eq!(snapshot(&mut copy), snapshot(&mut game));
    }
}

#[test]
fn switching_game_modes_never_imports_the_other_modes_progress() {
    let mut game = session();
    accepted(&mut game, &json!({"op":"new","seed":8}));
    accepted(&mut game, &json!({"op":"step","action":"left"}));
    let classic = snapshot(&mut game);
    let classic_journal = journal(&mut game);
    let trace: Value = serde_json::from_str(RUN_REPLAY).unwrap();
    let run = accepted(&mut game, &json!({"op":"load","journal":trace}));
    assert_eq!(run["version"], "echo-expedition/1");
    assert_eq!(run["run"]["phase"], "won");
    let restored = accepted(&mut game, &json!({"op":"load","journal":classic_journal}));
    assert_eq!(restored, classic);
    assert!(restored.get("run").is_none());
    reject_without_effect(&mut game, &reward(1, "spool"));
    let restarted = accepted(&mut game, &json!({"op":"new_run","seed":trace["seed"]}));
    assert_eq!(
        restarted["run"]["build"],
        json!({"spool":false,"seams":false,"triads":false})
    );
    assert_eq!(restarted["run"]["summary"], json!([]));
    assert_eq!(journal(&mut game)["inputs"], json!([]));
    let fresh = accepted(&mut game, &json!({"op":"new","seed":8}));
    assert_eq!(fresh["version"], "echo-well/1");
    assert!(fresh.get("run").is_none());
    assert_eq!(journal(&mut game)["actions"], json!([]));
}

#[test]
fn stage_supply_is_not_the_previous_stream_shifted_by_one_draw() {
    let trace: Value = serde_json::from_str(RUN_REPLAY).unwrap();
    let mut game = session();
    let mut opening = accepted(&mut game, &json!({"op":"new_run","seed":4}));
    let mut pairs = vec![opening["snapshot"]["active"]["stones"].clone()];
    for input in trace["inputs"].as_array().unwrap() {
        let reply = accepted(&mut game, input);
        if input["op"] == "choose_reward" {
            let previous = &opening["snapshot"];
            // A one-draw shift would make the new pair straddle the old pair and old preview.
            let shifted = json!([previous["active"]["stones"][1], previous["next"][0]]);
            let next_opening_pair = &reply["snapshot"]["active"]["stones"];
            assert_ne!(next_opening_pair, &shifted);
            pairs.push(next_opening_pair.clone());
            opening = reply;
        }
    }
    assert_eq!(pairs, vec![json!([2, 2]), json!([2, 2]), json!([2, 3])]);
}
