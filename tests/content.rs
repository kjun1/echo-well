//! Authoring errors are diagnosed before opening a game or a preview socket.

use pleatwake::{
    content::{BUNDLED, Content, Launch, schemas},
    protocol::Session,
};
use serde_json::{Value, json};

// Keep mutation fixtures as authored text (including invalid keys and placeholders).
macro_rules! fixture {
    ($name:ident, $file:literal) => {
        fn $name() -> &'static str {
            static SOURCE: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
                let parts: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), $file));
                parts
                    .iter()
                    .map(|(_, source)| *source)
                    .collect::<Vec<_>>()
                    .join("\n")
            });
            &SOURCE
        }
    };
}
fixture!(rules_source, "/rules.rs");
fixture!(front_source, "/encounters.rs");
fixture!(en_source, "/en.rs");
fixture!(art_source, "/presentation.rs");

#[test]
fn catalog_rejects_broken_references_and_unusable_definitions() {
    for (file, find, replace, diagnostic) in [
        (0, "hero = \"neri\"", "hero = \"unknown\"", "loadout.neri"),
        (
            0,
            "deck = \"migration\"",
            "deck = \"missing\"",
            "loadout.neri",
        ),
        (0, "code = 3", "code = 1", "unique codes"),
        (0, "power = 2", "poewr = 2", "unknown field"),
        (
            0,
            "fold_corner_catch\"",
            "fold_corner_catch\"\npower = 9",
            "power",
        ),
        (
            0,
            "trigger = \"fold_corner_catch\"",
            "trigger = \"on_music\"",
            "on_music",
        ),
        (
            0,
            "tiles = [\"gale\",\"bloom\"]",
            "tiles = [\"gale\",\"typo\"]",
            "pattern.wing",
        ),
        (
            1,
            "enemy = \"hem_heron\"",
            "enemy = \"missing\"",
            "stage.reach.enemy",
        ),
        (
            1,
            "[\"wing_prick\",\"crosswind\"]",
            "[\"unwritten\"]",
            "enemy.kite_mite.intents",
        ),
        (1, "gravity = 10", "gravity = 0", "gravity must be positive"),
        (1, "delay = 4", "delay = 0", "delay and damage"),
        (
            2,
            "\"stage.shoal\" =",
            "\"other.shoal\" =",
            "missing text 'stage.shoal'",
        ),
        (
            2,
            "Remove entry #{entry}",
            "Remove entry #{pair}",
            "placeholder",
        ),
        (3, "#78d8ca", "#xxxdca", "tint"),
        (3, "rig = \"heron\"", "rig = \"bad/path\"", "invalid actor"),
        (3, "icon = \"slash\"", "icon = \"absent\"", "invalid icon"),
        (
            3,
            "interrupt = \"cut\"",
            "interrupt = \"../clang\"",
            "invalid sound id",
        ),
    ] {
        let mut inputs =
            [rules_source(), front_source(), en_source(), art_source()].map(str::to_owned);
        assert!(inputs[file].contains(find));
        inputs[file] = inputs[file].replace(find, replace);
        let failure = Content::parse(&inputs[0], &inputs[1], &inputs[2], &inputs[3])
            .err()
            .unwrap();
        assert!(
            failure.contains(diagnostic),
            "expected {diagnostic}; got {failure}"
        );
    }
}

#[test]
fn checked_in_schemas_are_generated_from_the_deserializers() {
    let generated = schemas();
    for (key, raw) in [
        (
            "rules",
            include_str!("../content/schemas/rules.schema.json"),
        ),
        (
            "encounters",
            include_str!("../content/schemas/encounters.schema.json"),
        ),
        ("en", include_str!("../content/schemas/en.schema.json")),
        (
            "presentation",
            include_str!("../content/schemas/presentation.schema.json"),
        ),
    ] {
        let expected: Value = serde_json::from_str(raw).unwrap();
        assert_eq!(generated[key], expected, "regenerate the {key} schema");
    }
}

#[test]
fn reef_preview_resets_to_the_selected_stage_and_applies_its_authored_edit() {
    let content = BUNDLED.clone();
    assert!(Launch::preview(content.clone(), "mantle_front", "migration", true).is_err());
    assert!(Launch::preview(content.clone(), "typo", "migration", false).is_err());
    assert!(Launch::preview(content.clone(), "reef", "typo", false).is_err());
    let mut session = Session::start(
        3,
        Launch::preview(content, "reef", "cutting", true).unwrap(),
    );
    let view = session.handle(r#"{"op":"new","seed":80}"#)["snapshot"].take();
    assert_eq!(view["stage_name"], "Breakwater Reef");
    assert_eq!(view["enemy_id"], "reef_mite");
    assert_eq!(view["enemy_actor"], "mite");
    assert_eq!(view["deck"].as_array().unwrap().len(), 5);
    assert_eq!(view["phase"], "reward");
    let add = &view["offers"][0];
    assert_eq!(add["id"], "sun_patch");
    assert_eq!(add["icon"], "add");
    assert_eq!(add["name"], "Dawn Patch");
    let reply = session.handle(r#"{"op":"choose_reward","battle":3,"reward":"sun_patch"}"#);
    assert_eq!(reply["ok"], true);
    let next = &reply["snapshot"];
    assert_eq!(next["deck"], add["deck_after"]);
    assert_eq!(next["deck"][5]["tiles"], json!([3, 3]));
    assert_eq!(next["stage_id"], "mantle_front");
    assert_eq!(next["battle"], next["front_count"]);
}

#[test]
fn mechanics_and_visible_metadata_change_together_when_authored_values_change() {
    let rules = rules_source().replace("power = 2", "power = 3");
    let en = en_source().replace("counter for {power}", "riposte for {power}");
    let content = Content::parse(&rules, front_source(), &en, art_source()).unwrap();
    let mut session = Session::start(13, Launch::normal(std::sync::Arc::new(content)));
    session.handle(r#"{"op":"new","seed":13,"run":"migration"}"#);
    let start = session.handle(r#"{"op":"choose_node","node":"shoal"}"#);
    assert_eq!(start["ok"], true);
    let mut reply = Value::Null;
    for _ in 0..4 {
        reply = session.handle(r#"{"op":"step","action":"hard_drop"}"#);
    }
    assert_eq!(
        start["snapshot"]["enemy_hp"].as_u64().unwrap() - 3,
        reply["snapshot"]["enemy_hp"]
    );
    assert!(
        reply["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["source"] == "bias_cut" && e["amount"] == 3)
    );
    assert!(
        reply["snapshot"]["abilities"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["description"].as_str().unwrap().contains("riposte for 3"))
    );
}

#[test]
fn preview_can_play_unlisted_content_without_changing_the_normal_route() {
    // This candidate exists in the encounters library but is not part of the
    // authored run yet. Its normal reward can still be exercised before inclusion.
    let (before, reef_and_after) = front_source()
        .split_once("[maps.windward.nodes.reef]")
        .unwrap();
    let (_, after) = reef_and_after
        .split_once("[maps.windward.nodes.thread_market]")
        .unwrap();
    let fronts = format!("{before}[maps.windward.nodes.thread_market]{after}").replace(
        "next = [\"reef\", \"thread_market\"]",
        "next = [\"thread_market\"]",
    );
    let content = std::sync::Arc::new(
        Content::parse(rules_source(), &fronts, en_source(), art_source()).unwrap(),
    );
    let launch = Launch::preview(content.clone(), "reef_mite", "cutting", true).unwrap();
    let mut preview = Session::start(1, launch);
    let reef = preview.handle(r#"{"op":"snapshot"}"#);
    assert_eq!(reef["snapshot"]["stage_id"], "reef");
    assert_eq!(reef["snapshot"]["front_count"], 2);
    let reached = preview.handle(r#"{"op":"choose_reward","battle":1,"reward":"sun_patch"}"#);
    assert_eq!(reached["snapshot"]["stage_id"], "mantle_front");
    let regular = Session::start(2, Launch::normal(content)).handle(r#"{"op":"snapshot"}"#);
    assert_eq!(regular["snapshot"]["front_count"], 3);
}

#[test]
fn rejects_unknown_and_mismatched_relic_grants_and_invalid_upgrades() {
    for (from, to, diagnostic) in [
        (
            "grant = \"seam_ripper\"",
            "grant = \"missing\"",
            "unknown reference",
        ),
        (
            "grant = \"seam_ripper\"",
            "grant = \"crosscut\"",
            "kit needs a base",
        ),
        (
            "grant = \"crosscut\"",
            "grant = \"seam_ripper\"",
            "expected an upgrade",
        ),
        (
            "requires = \"dew_spindle\"",
            "requires = \"crosscut\"",
            "requires a base",
        ),
        ("damage = 5", "damage = 0", "damage must be positive"),
    ] {
        assert!(rules_source().contains(from));
        let reason = Content::parse(
            &rules_source().replace(from, to),
            front_source(),
            en_source(),
            art_source(),
        )
        .err()
        .unwrap();
        assert!(reason.contains(diagnostic), "{reason}");
    }
    let en = en_source().replace(
        "Upgrade Dew Spindle without changing the deck.",
        "Upgrade {pair}.",
    );
    assert!(
        Content::parse(rules_source(), front_source(), &en, art_source())
            .err()
            .unwrap()
            .contains("placeholder")
    );
}

#[test]
fn camp_with_only_ineligible_upgrades_can_continue_without_changing_the_build() {
    let fronts = front_source().replace(
        "[\"seam_ripper\",\"dew_spindle\",\"remove_entry\"]",
        "[\"rainstitch\"]",
    );
    let content = std::sync::Arc::new(
        Content::parse(rules_source(), &fronts, en_source(), art_source()).unwrap(),
    );
    let mut game = Session::start(
        3,
        Launch::preview(content, "shoal", "migration", true).unwrap(),
    );
    let before = game.handle(r#"{"op":"snapshot"}"#)["snapshot"].take();
    assert_eq!(before["offers"].as_array().unwrap().len(), 1);
    assert_eq!(before["offers"][0]["id"], "keep_pattern");
    let after = game.handle(r#"{"op":"choose_reward","battle":1,"reward":"keep_pattern"}"#);
    assert_eq!(after["snapshot"]["deck"], before["deck"]);
    assert_eq!(after["snapshot"]["relics"], before["relics"]);
    assert_eq!(after["snapshot"]["battle"], 2);
}

#[test]
fn catalog_requires_reachable_terminating_routes_and_affordable_exits() {
    for (from, to, message) in [
        (
            "next = [\"mending_loft\", \"reach\"]",
            "next = [\"lost_moor\", \"reach\"]",
            "unknown reference 'lost_moor'",
        ),
        (
            "next = [\"mending_loft\", \"reach\"]",
            "next = [\"reach\", \"reach\"]",
            "duplicate exit",
        ),
        (
            "next = [\"mending_loft\", \"reach\"]",
            "next = [\"reach\"]",
            "unreachable",
        ),
        (
            "next = [\"signal_kite\"]",
            "next = [\"shoal\", \"signal_kite\"]",
            "cycle",
        ),
        ("next = [\"signal_kite\"]", "next = []", "only a boss"),
        (
            "coins = 0\nnext = []",
            "coins = 0\nnext = [\"shoal\"]",
            "boss has no exits",
        ),
        (
            "stage = \"reach\"",
            "stage = \"nowhere\"",
            "unknown reference 'nowhere'",
        ),
        (
            "{ id = \"leave_market\", exit = true }",
            "{ id = \"leave_market\", cost = 1, exit = true }",
            "unconditional exit",
        ),
        (
            "{ id = \"let_it_pass\" }",
            "{ id = \"salvage_spool\" }",
            "duplicate choice",
        ),
        (
            "{ id = \"leave_market\", exit = true }",
            "{ id = \"bad id\" }",
            "invalid or duplicate choice",
        ),
        (
            "{ id = \"buy_bloom\", cost = 6, reward = \"sun_patch\" }",
            "{ id = \"buy_bloom\", reward = \"missing_edit\" }",
            "unknown reference 'missing_edit'",
        ),
        (
            "kind = \"battle\"\npool = \"shoal\"",
            "kind = \"battle\"\ncoinns = 99\npool = \"shoal\"",
            "unknown field",
        ),
    ] {
        assert!(front_source().contains(from));
        let reason = Content::parse(
            rules_source(),
            &front_source().replacen(from, to, 1),
            en_source(),
            art_source(),
        )
        .err()
        .unwrap();
        assert!(reason.contains(message), "{message}: {reason}");
    }
    let wrong = rules_source().replace(
        "default_loadout = \"neri\"",
        "default_loadout = \"missing\"",
    );
    assert!(
        Content::parse(&wrong, front_source(), en_source(), art_source())
            .err()
            .unwrap()
            .contains("run.default_loadout")
    );
}

#[test]
fn checkpoint_content_stamp_tracks_rules_and_encounters_but_not_display_text() {
    let content =
        Content::parse(rules_source(), front_source(), en_source(), art_source()).unwrap();
    let cosmetic = Content::parse(
        rules_source(),
        front_source(),
        &en_source().replace("First Shear", "First Cut"),
        &art_source().replace("#a7d8ff", "#bad8ff"),
    )
    .unwrap();
    assert_eq!(content.revision, cosmetic.revision);
    for edit in [
        Content::parse(
            &rules_source().replace("hp = 24", "hp = 25"),
            front_source(),
            en_source(),
            art_source(),
        )
        .unwrap(),
        Content::parse(
            rules_source(),
            &front_source().replace("coins = 5", "coins = 6"),
            en_source(),
            art_source(),
        )
        .unwrap(),
    ] {
        assert_ne!(content.revision, edit.revision);
    }
}

#[test]
fn selected_loadout_uses_its_own_stats_deck_and_ability() {
    let mut game = Session::new(10);
    for (id, deck, hp, count, power) in [
        ("neri", "migration", 28, 6, "thread_catch"),
        ("lio", "cutting", 24, 5, "first_shear"),
    ] {
        let reply = game.handle(&json!({"op":"new","seed":10,"loadout":id}).to_string());
        assert_eq!(reply["ok"], true);
        let view = &reply["snapshot"];
        assert_eq!(view["phase"], "map");
        assert_eq!(view["hero_id"], id);
        assert_eq!(view["deck_id"], deck);
        assert_eq!(view["hp"], hp);
        assert_eq!(view["deck"].as_array().unwrap().len(), count);
        assert!(
            view["abilities"]
                .as_array()
                .unwrap()
                .iter()
                .any(|a| a["id"] == power)
        );
    }
}

#[test]
fn live_fragments_match_the_release_and_reject_duplicate_definitions() {
    let content_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("content");
    let live = Content::from_dir(&content_dir).unwrap();
    assert_eq!(live.revision, BUNDLED.revision);
    let temp = std::env::temp_dir().join(format!("pleatwake-duplicate-{}", std::process::id()));
    std::fs::create_dir_all(&temp).unwrap();
    for domain in ["rules", "encounters", "en", "presentation"] {
        let dest = temp.join(domain);
        std::fs::create_dir_all(&dest).unwrap();
        for entry in std::fs::read_dir(content_dir.join(domain)).unwrap() {
            let entry = entry.unwrap();
            std::fs::copy(entry.path(), dest.join(entry.file_name())).unwrap();
        }
    }
    std::fs::write(
        temp.join("en/zz-duplicate.toml"),
        "text.'run.migration' = 'duplicate'",
    )
    .unwrap();
    let message = Content::from_dir(&temp).err().unwrap();
    std::fs::remove_dir_all(&temp).unwrap();
    assert!(
        message.contains("duplicate definition text.run.migration"),
        "{message}"
    );
}

#[test]
fn relic_presentation_can_change_without_changing_the_build_or_checkpoint() {
    let art = art_source()
        .replace("seam_ripper = \"edge\"", "seam_ripper = \"dew\"")
        .replace("dew_spindle = \"dew\"", "");
    let changed = Content::parse(rules_source(), front_source(), en_source(), &art).unwrap();
    let baseline =
        Content::parse(rules_source(), front_source(), en_source(), art_source()).unwrap();
    assert_eq!(changed.revision, baseline.revision);
    assert_eq!(changed.relic_view("crosscut").style, "dew");
    assert_eq!(changed.relic_view("dew_spindle").style, "generic");
    assert_eq!(
        changed.relic_view("seam_ripper").bank,
        baseline.relic_view("seam_ripper").bank
    );
}

#[test]
fn a_fresh_profile_needs_a_crew_and_kit_available_together() {
    let rules = rules_source().replace("[heroes.neri]", "[heroes.neri]\nunlock_after_runs = 3");
    let content = Content::parse(&rules, front_source(), en_source(), art_source()).unwrap();
    let mut game = Session::start(0, Launch::normal(std::sync::Arc::new(content)));
    let opened = game.handle(r#"{"op":"new","loadout":"lio","run":"migration","seed":10}"#);
    assert_eq!(opened["ok"], true);
    let options = opened["snapshot"]["loadouts"].as_array().unwrap();
    let kit = |id: &str| options.iter().find(|item| item["id"] == id).unwrap();
    assert_eq!(kit("neri")["hero_unlock_after_runs"], 3);
    assert_eq!(kit("neri")["unlock_after_runs"], 0);
    assert_eq!(kit("lio")["hero_unlock_after_runs"], 0);
    assert_eq!(kit("lio")["unlock_after_runs"], 0);
    assert_eq!(kit("outrider")["hero_unlock_after_runs"], 0);
    assert_eq!(kit("outrider")["unlock_after_runs"], 1);

    // Neri's kit and Lio are individually open, but none of Lio's kits are.
    let closed = rules.replace("[loadouts.lio]", "[loadouts.lio]\nunlock_after_runs = 1");
    let error = Content::parse(&closed, front_source(), en_source(), art_source())
        .err()
        .unwrap();
    assert!(
        error.contains("a new profile needs an unlocked crew and kit"),
        "{error}"
    );
}
