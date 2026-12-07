//! Authoring errors are diagnosed before opening a game or a preview socket.

use pleatwake::{
    content::{BUNDLED, Content, Launch, schemas},
    protocol::Session,
};
use serde_json::{Value, json};

const RULES: &str = include_str!("../content/rules.toml");
const FRONTS: &str = include_str!("../content/encounters.toml");
const EN: &str = include_str!("../content/en.toml");
const ART: &str = include_str!("../content/presentation.toml");

#[test]
fn catalog_rejects_broken_references_and_unusable_definitions() {
    for (file, find, replace, diagnostic) in [
        (0, "hero = \"neri\"", "hero = \"unknown\"", "run.hero"),
        (0, "deck = \"migration\"", "deck = \"missing\"", "run.deck"),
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
            "[\"cut\",\"bloom\"]",
            "[\"cut\",\"typo\"]",
            "deck.cutting",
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
        (3, "rig = \"heron\"", "rig = \"unknown\"", "invalid actor"),
        (3, "icon = \"slash\"", "icon = \"absent\"", "invalid icon"),
        (
            3,
            "interrupt = \"cut\"",
            "interrupt = \"clang\"",
            "unknown sound",
        ),
    ] {
        let mut inputs = [RULES, FRONTS, EN, ART].map(str::to_owned);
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
    let rules = RULES.replace("power = 2", "power = 3");
    let en = EN.replace("counter for {power}", "riposte for {power}");
    let content = Content::parse(&rules, FRONTS, &en, ART).unwrap();
    let mut session = Session::start(13, Launch::normal(std::sync::Arc::new(content)));
    let start = session.handle(r#"{"op":"snapshot"}"#);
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
    let fronts = FRONTS;
    let rules = RULES.replace(", \"reef\"", "");
    let content = std::sync::Arc::new(Content::parse(&rules, fronts, EN, ART).unwrap());
    let launch = Launch::preview(content.clone(), "reef_mite", "cutting", true).unwrap();
    let mut preview = Session::start(1, launch);
    let reef = preview.handle(r#"{"op":"snapshot"}"#);
    assert_eq!(reef["snapshot"]["stage_id"], "reef");
    assert_eq!(reef["snapshot"]["front_count"], 2);
    let reached = preview.handle(r#"{"op":"choose_reward","battle":1,"reward":"sun_patch"}"#);
    assert_eq!(reached["snapshot"]["stage_id"], "mantle_front");
    let regular = Session::start(1, Launch::normal(content)).handle(r#"{"op":"snapshot"}"#);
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
        assert!(RULES.contains(from));
        let reason = Content::parse(&RULES.replace(from, to), FRONTS, EN, ART)
            .err()
            .unwrap();
        assert!(reason.contains(diagnostic), "{reason}");
    }
    let en = EN.replace(
        "Upgrade Dew Spindle without changing the deck.",
        "Upgrade {pair}.",
    );
    assert!(
        Content::parse(RULES, FRONTS, &en, ART)
            .err()
            .unwrap()
            .contains("placeholder")
    );
}

#[test]
fn camp_with_only_ineligible_upgrades_can_continue_without_changing_the_build() {
    let fronts = FRONTS.replace(
        "[\"seam_ripper\",\"dew_spindle\",\"remove_entry\"]",
        "[\"rainstitch\"]",
    );
    let content = std::sync::Arc::new(Content::parse(RULES, &fronts, EN, ART).unwrap());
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
