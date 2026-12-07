//! Play the bundled camp branches through the same commands as the game window.

use pleatwake::protocol::Session;
use serde_json::{Value, json};

fn send(game: &mut Session, input: Value) -> Value {
    let response = game.handle(&input.to_string());
    assert_eq!(response["ok"], true, "{input}: {response}");
    response
}

fn travel(game: &mut Session, id: &str) -> Value {
    send(game, json!({"op":"choose_node","node":id}))["snapshot"].take()
}

fn reach_reef(game: &mut Session) -> Value {
    travel(game, "signal_kite");
    send(
        game,
        json!({"op":"choose_visit","node":"signal_kite","choice":"let_it_pass"}),
    );
    travel(game, "reef")
}

fn steer(game: &mut Session, route: &[&str]) -> Value {
    let mut last = Value::Null;
    for controls in route {
        for control in controls.chars() {
            let action = match control {
                'L' => "left",
                'R' => "right",
                'F' => "flip",
                _ => panic!("bad fixture"),
            };
            send(game, json!({"op":"step","action":action}));
        }
        last = send(game, json!({"op":"step","action":"hard_drop"}));
    }
    last["snapshot"].take()
}

const SHOAL: &[&str] = &["LL", "L", "L", "LL", "L", "L", "L"];

fn choose(game: &mut Session, battle: u8, reward: &str) -> Value {
    send(
        game,
        json!({"op":"choose_reward","battle":battle,"reward":reward}),
    )["snapshot"]
        .take()
}

fn reject(game: &mut Session, battle: u8, reward: &str) {
    let before = send(game, json!({"op":"snapshot"}));
    assert_eq!(
        game.handle(&json!({"op":"choose_reward","battle":battle,"reward":reward}).to_string())["ok"],
        false
    );
    assert_eq!(send(game, json!({"op":"snapshot"})), before);
}

fn contains_offer(state: &Value, id: &str) -> bool {
    state["offers"]
        .as_array()
        .unwrap()
        .iter()
        .any(|o| o["id"] == id)
}

#[test]
fn both_kit_edits_and_their_own_upgrades_apply_once_on_the_normal_route() {
    for (base, upgrade, other_upgrade, pair, heron) in [
        (
            "seam_ripper",
            "crosscut",
            "rainstitch",
            [1, 1],
            &["LL", "LL", "L", "L", "L", "L", "LL", "L", "L"][..],
        ),
        (
            "dew_spindle",
            "rainstitch",
            "crosscut",
            [3, 3],
            &[
                "LL", "L", "LL", "LF", "R", "LL", "R", "LL", "LLF", "RR", "RRR", "",
            ][..],
        ),
    ] {
        let mut game = Session::new(4);
        travel(&mut game, "shoal");
        let camp = steer(&mut game, SHOAL);
        assert_eq!(camp["phase"], "reward");
        let offer = camp["offers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["id"] == base)
            .unwrap();
        assert_eq!(offer["grant"]["id"], base);
        assert_eq!(
            offer["deck_after"].as_array().unwrap().last().unwrap()["tiles"],
            json!(pair)
        );
        reject(&mut game, 1, upgrade);
        let start = choose(&mut game, 1, base);
        assert_eq!(start["relics"], json!([offer["grant"]]));
        assert_eq!(start["deck"], offer["deck_after"]);
        reject(&mut game, 1, base);
        travel(&mut game, "reach");
        let camp = steer(&mut game, heron);
        assert_eq!(camp["phase"], "reward");
        assert!(contains_offer(&camp, upgrade));
        assert!(!contains_offer(&camp, base));
        assert!(!contains_offer(&camp, other_upgrade));
        reject(&mut game, 1, upgrade);
        reject(&mut game, 2, other_upgrade);
        choose(&mut game, 2, upgrade);
        let next = reach_reef(&mut game);
        assert_eq!(next["stage_id"], "reef");
        assert_eq!(next["relics"][0]["id"], base);
        assert_eq!(next["relics"][1]["id"], upgrade);
        assert_eq!(next["deck"], camp["deck"]);
        assert_eq!(next["edge_ready"], false);
        assert_eq!(next["dew_ready"], false);
        reject(&mut game, 2, upgrade);
    }
}

#[test]
fn declining_a_kit_does_not_exclude_both_families_from_later_camps() {
    let mut game = Session::new(4);
    travel(&mut game, "shoal");
    steer(&mut game, SHOAL);
    let neutral = choose(&mut game, 1, "remove_entry");
    assert_eq!(neutral["relics"], json!([]));
    travel(&mut game, "reach");
    let camp = steer(
        &mut game,
        &[
            "LL", "L", "L", "R", "", "", "L", "L", "LLF", "R", "RR", "R", "R", "RRR", "RRRF", "LL",
            "LL",
        ],
    );
    assert_eq!(camp["phase"], "reward");
    assert!(contains_offer(&camp, "seam_ripper") && contains_offer(&camp, "dew_spindle"));
    assert!(!contains_offer(&camp, "crosscut") && !contains_offer(&camp, "rainstitch"));
    choose(&mut game, 2, "dew_spindle");
    let start = reach_reef(&mut game);
    assert_eq!(start["battle"], 3);
    assert_eq!(start["relics"][0]["id"], "dew_spindle");
}

#[test]
fn identical_heron_board_and_preview_offer_different_charging_placements() {
    let mut positions = Vec::new();
    for kit in ["seam_ripper", "dew_spindle"] {
        for steering in ["LL", "F"] {
            let mut game = Session::new(18);
            travel(&mut game, "shoal");
            steer(
                &mut game,
                &["LL", "L", "R", "L", "", "L", "L", "LL", "RR", "R", ""],
            );
            choose(&mut game, 1, kit);
            travel(&mut game, "reach");
            let before = steer(&mut game, &["L", "LL", ""]);
            let context = json!([
                before["board"],
                before["active"],
                before["next"],
                before["hp"],
                before["enemy_hp"],
                before["intent"],
                before["guard"]
            ]);
            positions.push(context);
            assert_eq!(
                (
                    before["edge_ready"].as_bool(),
                    before["dew_ready"].as_bool()
                ),
                (Some(false), Some(false))
            );
            let after = steer(&mut game, &[steering]);
            let cut = steering == "LL";
            // Left twice completes the vertical Cut triple. Flipping in the
            // spawn column instead makes a Bloom group. Neither outcome consumes
            // the new charge before control passes to the next pair.
            assert_eq!(after["edge_ready"], cut && kit == "seam_ripper");
            assert_eq!(after["dew_ready"], !cut && kit == "dew_spindle");
            assert_eq!(after["enemy_hp"], if cut { 12 } else { 15 });
            assert_eq!(after["hp"], if cut { 21 } else { 24 });
        }
    }
    assert!(positions.windows(2).all(|pair| pair[0] == pair[1]));
}
