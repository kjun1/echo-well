//! Exercise the complete campaign at its public request boundary.

use pleatwake::protocol::Session;
use serde_json::{Value, json};

fn send(game: &mut Session, request: Value) -> Value {
    let reply = game.handle(&request.to_string());
    assert_eq!(reply["ok"], true, "{request}: {reply}");
    reply
}

fn save(game: &mut Session) -> String {
    send(game, json!({"op":"save"}))["checkpoint"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn snapshot(game: &mut Session) -> Value {
    send(game, json!({"op":"snapshot"}))["snapshot"].take()
}

fn check_resume(game: &mut Session) -> Session {
    let checkpoint = save(game);
    let mut fresh = Session::new(99999);
    let restored = send(&mut fresh, json!({"op":"load","checkpoint":checkpoint}));
    assert_eq!(restored["snapshot"], snapshot(game));
    assert_eq!(restored["events"], json!([]));
    assert_eq!(save(&mut fresh), checkpoint);
    fresh
}

fn rejected(game: &mut Session, request: Value) {
    let prior = save(game);
    let state = snapshot(game);
    assert_eq!(game.handle(&request.to_string())["ok"], false, "{request}");
    assert_eq!(save(game), prior);
    assert_eq!(snapshot(game), state);
}

fn stage_commands(route: &[&str]) -> Vec<Value> {
    let mut actions = Vec::new();
    for steering in route {
        for key in steering.chars() {
            actions.push(json!({"op":"step","action":match key {'L'=>"left",'R'=>"right",'F'=>"flip",_=>unreachable!()}}));
        }
        actions.push(json!({"op":"step","action":"hard_drop"}));
    }
    actions
}

#[test]
fn a_checkpoint_resumes_the_bank_preview_and_rng_without_replaying_visible_effects() {
    let mut game = Session::new(u64::MAX);
    send(
        &mut game,
        json!({"op":"new","run":"migration","seed":u64::MAX}),
    );
    let start = snapshot(&mut game);
    assert_eq!(start["phase"], "map");
    assert_eq!(start["loadout_id"], "neri");
    assert!(start["loadouts"].as_array().unwrap().len() >= 2);
    rejected(&mut game, json!({"op":"choose_node","node":"mantle_front"}));
    rejected(
        &mut game,
        json!({"op":"choose_reward","battle":1,"reward":"seam_ripper"}),
    );
    rejected(&mut game, json!({"op":"new","loadout":"missing","seed":7}));
    send(&mut game, json!({"op":"choose_node","node":"shoal"}));
    for _ in 0..7 {
        send(&mut game, json!({"op":"step","action":"wait"}));
    }
    send(&mut game, json!({"op":"step","action":"left"}));
    let mut restored = check_resume(&mut game);
    let saved: Value = serde_json::from_str(&save(&mut game)).unwrap();
    assert_eq!(saved["seed"], u64::MAX);
    assert!(
        saved["groups"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["count"] == 7)
    );
    for action in [
        "right",
        "wait",
        "hard_drop",
        "left",
        "hard_drop",
        "hard_drop",
    ] {
        let request = json!({"op":"step","action":action});
        assert_eq!(
            send(&mut game, request.clone()),
            send(&mut restored, request)
        );
    }

    for (key, bad) in [
        ("version", json!("future-format")),
        ("content_revision", json!("other-content")),
        ("loadout", json!("unavailable")),
        (
            "preview",
            json!({"stage":"shoal","deck":"migration","reward":false}),
        ),
        (
            "groups",
            json!([{"count":200001,"input":{"op":"step","action":"wait"}}]),
        ),
        (
            "groups",
            json!([{"count":0,"input":{"op":"choose_node","node":"shoal"}}]),
        ),
        (
            "groups",
            json!([{"count":2,"input":{"op":"choose_node","node":"shoal"}}]),
        ),
    ] {
        let mut corrupt = saved.clone();
        corrupt[key] = bad;
        rejected(
            &mut game,
            json!({"op":"load","checkpoint":corrupt.to_string()}),
        );
    }
    rejected(&mut game, json!({"op":"load","checkpoint":"not JSON"}));
    rejected(
        &mut game,
        json!({"op":"load","checkpoint":"x".repeat(2*1024*1024+1)}),
    );
}

#[test]
fn map_rewards_services_and_paid_inventory_survive_until_boss_victory() {
    let mut game = Session::new(3);
    send(&mut game, json!({"op":"new","run":"migration","seed":3}));
    let run = |game: &mut Session, requests: Vec<Value>| {
        // Resume in a fresh process-equivalent session at each route boundary.
        let mut resumed = check_resume(game);
        for r in requests {
            assert_eq!(send(game, r.clone()), send(&mut resumed, r));
        }
        assert_eq!(save(game), save(&mut resumed));
        snapshot(game)
    };
    let go = |s| json!({"op":"choose_node","node":s});
    let visit = |n, c| json!({"op":"choose_visit","node":n,"choice":c});
    run(&mut game, vec![go("shoal")]);
    let camp = run(
        &mut game,
        stage_commands(&[
            "LL", "L", "L", "LL", "L", "L", "", "R", "RR", "RRR", "", "R", "L",
        ]),
    );
    assert_eq!(
        (camp["coins"].as_u64(), camp["hp"].as_u64()),
        (Some(4), Some(24))
    );
    assert_eq!(camp["phase"], "reward");
    run(
        &mut game,
        vec![json!({"op":"choose_reward","battle":1,"reward":"seam_ripper"})],
    );
    rejected(&mut game, go("shoal"));
    rejected(&mut game, go("reef"));
    run(&mut game, vec![go("mending_loft")]);
    let healed = run(&mut game, vec![visit("mending_loft", "patch_cloak")]);
    assert_eq!(healed["hp"], 28);
    rejected(&mut game, visit("mending_loft", "patch_cloak"));
    run(&mut game, vec![go("signal_kite")]);
    rejected(&mut game, visit("mending_loft", "deep_mend"));
    let traded = run(&mut game, vec![visit("signal_kite", "salvage_spool")]);
    assert_eq!(traded["hp"], 25);
    assert_eq!(traded["coins"], 8);
    run(&mut game, vec![go("reef")]);
    run(
        &mut game,
        stage_commands(&["LL", "L", "LF", "L", "L", "LL"]),
    );
    run(
        &mut game,
        vec![
            json!({"op":"choose_reward","battle":2,"reward":"crosscut"}),
            go("thread_market"),
        ],
    );
    let shop = snapshot(&mut game);
    let purchase = shop["visit_choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["id"] == "buy_razor")
        .unwrap();
    assert_eq!(purchase["cost"], 7);
    assert_eq!(purchase["enabled"], true);
    let bought = run(&mut game, vec![visit("thread_market", "buy_razor")]);
    assert_eq!(bought["deck"], purchase["offer"]["deck_after"]);
    assert_eq!(bought["relics"].as_array().unwrap().len(), 2);
    assert_eq!(bought["coins"], 6);
    assert!(bought["visit_log"][2]["deck_edit"].is_string());
    for node in bought["map_nodes"].as_array().unwrap() {
        assert_eq!(node["reachable"], node["id"] == "mantle_front");
    }
    let ids: std::collections::BTreeSet<_> = bought["deck"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_u64().unwrap())
        .collect();
    assert_eq!(ids.len(), bought["deck"].as_array().unwrap().len());
    rejected(&mut game, visit("thread_market", "buy_razor"));
    assert_eq!(bought["phase"], "shop");
    run(
        &mut game,
        vec![visit("thread_market", "leave_market"), go("mantle_front")],
    );
    let victory = run(
        &mut game,
        stage_commands(&["LL", "L", "R", "LLF", "RR", "RR", "LL", "L", "L"]),
    );
    assert_eq!(victory["phase"], "won");
    assert_eq!(victory["hp"], 24);
    assert_eq!(victory["summary"].as_array().unwrap().len(), 3);
    assert_eq!(victory["visit_log"].as_array().unwrap().len(), 3);
    assert!(
        victory["map_nodes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|n| n["available"] == false)
    );
    rejected(&mut game, json!({"op":"step","action":"wait"}));
    check_resume(&mut game);
}

#[test]
fn lios_deck_and_first_shear_come_from_its_selected_loadout() {
    let mut game = Session::new(22);
    let r = send(
        &mut game,
        json!({"op":"new","loadout":"lio","seed":0,"run":"migration"}),
    );
    let start = &r["snapshot"];
    assert_eq!(start["deck"].as_array().unwrap().len(), 5);
    assert_eq!(start["hero_name"], "Lio");
    assert_eq!(start["match_size"], 2);
    assert_eq!(start["relics"][0]["id"], "dew_spindle");
    assert!(
        start["deck"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["shape"] == "row" && p["power"] == 1)
    );
    assert_eq!(start["max_hp"], 24);
    assert_eq!(start["abilities"].as_array().unwrap().len(), 1);
    assert_eq!(start["abilities"][0]["id"], "first_shear");
    send(&mut game, json!({"op":"choose_node","node":"shoal"}));
    let mut ability_hits = 0;
    for act in stage_commands(&["", "", "L", "", "F"]) {
        let result = send(&mut game, act);
        for e in result["events"].as_array().unwrap() {
            if e["source"] == "first_shear" {
                ability_hits += 1;
                assert_eq!(e["wave"], 1);
                assert_eq!(e["amount"], 1);
            }
            assert_ne!(e["source"], "bias_cut");
            assert_ne!(e["source"], "thread_catch");
        }
    }
    assert!(ability_hits > 0);
    assert_eq!(snapshot(&mut game)["phase"], "reward");
    check_resume(&mut game);
}

#[test]
fn an_unaffordable_shop_choice_or_a_lost_fight_cannot_advance_the_map() {
    let mut game = Session::new(0);
    send(
        &mut game,
        json!({"op":"new","seed":0,"loadout":"lio","run":"migration"}),
    );
    let node = |id| json!({"op":"choose_node","node":id});
    send(&mut game, node("shoal"));
    for req in stage_commands(&["", "", "L", "", "F"]) {
        send(&mut game, req);
    }
    send(
        &mut game,
        json!({"op":"choose_reward","battle":1,"reward":"seam_ripper"}),
    );
    send(&mut game, node("reach"));
    for req in stage_commands(&["", "", "", "RF", "R", "", "L"]) {
        send(&mut game, req);
    }
    send(
        &mut game,
        json!({"op":"choose_reward","battle":2,"reward":"rainstitch"}),
    );
    send(&mut game, node("signal_kite"));
    let changed = send(
        &mut game,
        json!({"op":"choose_visit","node":"signal_kite","choice":"lash_rigging"}),
    );
    assert_eq!(changed["snapshot"]["coins"], 5);
    let shop = send(&mut game, node("thread_market"))["snapshot"].take();
    let price = shop["visit_choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "buy_razor")
        .unwrap();
    assert_eq!(price["cost"], 7);
    assert_eq!(price["enabled"], false);
    rejected(
        &mut game,
        json!({"op":"choose_visit","node":"thread_market","choice":"buy_razor"}),
    );
    rejected(&mut game, node("mantle_front"));
    let heal = send(
        &mut game,
        json!({"op":"choose_visit","node":"thread_market","choice":"buy_mend"}),
    );
    assert_eq!(heal["snapshot"]["coins"], 1);
    assert_eq!(heal["snapshot"]["hp"], 23);

    send(
        &mut game,
        json!({"op":"new","seed":1,"loadout":"neri","run":"migration"}),
    );
    send(&mut game, node("shoal"));
    for _ in 0..6 {
        send(&mut game, json!({"op":"step","action":"hard_drop"}));
    }
    let dead = snapshot(&mut game);
    assert_eq!(dead["phase"], "lost");
    assert_eq!(dead["coins"], 2);
    assert_eq!(dead["summary"].as_array().unwrap().len(), 1);
    assert!(
        dead["map_nodes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|site| site["available"] == false)
    );
    rejected(&mut game, node("reach"));
    rejected(
        &mut game,
        json!({"op":"choose_reward","battle":1,"reward":"dew_spindle"}),
    );
    check_resume(&mut game);
}

#[test]
fn expedition_selection_and_seeded_patrols_survive_a_stocked_shop() {
    use std::collections::BTreeSet;
    let mut plans = BTreeSet::new();
    let mut enemies = BTreeSet::new();
    for seed in 0..16 {
        let mut game = Session::new(seed);
        let start = snapshot(&mut game);
        plans.insert(start["run_id"].as_str().unwrap().to_owned());
        if start["run_id"] == "migration" {
            assert!(
                start["map_nodes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|n| n["id"] != "lee_outfitters")
            );
            continue;
        }
        send(
            &mut game,
            json!({"op":"choose_node","node":"lee_outfitters"}),
        );
        let buy = |id: &str| json!({"op":"choose_visit","node":"lee_outfitters","choice":id});
        let sale = send(&mut game, buy("shear_lesson"));
        assert!(
            sale["snapshot"]["abilities"]
                .as_array()
                .unwrap()
                .iter()
                .any(|a| a["id"] == "first_shear")
        );
        let stock = &sale["snapshot"]["visit_choices"];
        assert_eq!(
            stock
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["id"] == "shear_lesson")
                .unwrap()["purchased"],
            true
        );
        rejected(&mut game, buy("shear_lesson"));
        let mut resumed = check_resume(&mut game);
        for request in [
            buy("hone_at_loom"),
            buy("leave_market"),
            json!({"op":"choose_node","node":"flock_watch"}),
        ] {
            assert_eq!(
                send(&mut game, request.clone()),
                send(&mut resumed, request)
            );
        }
        let patrol = snapshot(&mut game);
        assert_eq!(patrol["coins"], 0);
        assert_eq!(patrol["visit_log"].as_array().unwrap().len(), 2);
        enemies.insert(patrol["enemy_id"].as_str().unwrap().to_owned());
    }
    assert_eq!(
        plans,
        BTreeSet::from(["migration".into(), "lee_passage".into()])
    );
    // The Reef patrol requires the second battle. Either of the other two can appear first.
    assert_eq!(
        enemies,
        BTreeSet::from(["kite_mite".into(), "hem_heron".into()])
    );
}
