//! Replay a published version-one journal and verify its observations.

use std::process::Command;

use serde_json::{Value, json};

#[test]
fn first_edition_replay_reproduces_cascade_board_and_next_pair() {
    let replay = concat!(env!("CARGO_MANIFEST_DIR"), "/scenarios/cascade-replay.json");
    let output = Command::new(env!("CARGO_BIN_EXE_echo-well"))
        .args(["replay", replay])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let observed: Value = serde_json::from_slice(&output.stdout).unwrap();

    // Six of the eight stones cleared; both survivors rest on the bottom row.
    let mut board = [[0_u8; 6]; 12];
    board[11] = [0, 2, 2, 0, 0, 0];
    assert_eq!(observed["version"], "echo-well/1");
    assert_eq!(observed["seed"], 8);
    assert_eq!(
        observed["snapshot"],
        json!({
            "board": board,
            "active": {"id": 5, "x": 2, "y": 0, "stones": [2, 2]},
            "next": [1, 2], "score": 90, "placed": 4, "tick": 7,
            "colors": 3, "over": false, "interval": 12, "gravity_in": 12,
            "landing_y": 9
        })
    );
}

#[test]
fn first_edition_scenario_resolves_vertical_then_horizontal_wave() {
    let scenario = concat!(env!("CARGO_MANIFEST_DIR"), "/scenarios/cascade.json");
    let output = Command::new(env!("CARGO_BIN_EXE_echo-well"))
        .args(["scenario", scenario])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["ok"], true);
    assert_eq!(report["checks"], 8);
}

#[test]
fn archived_alpha_one_midfall_journal_predicts_next_lock_and_overlap() {
    // The expected values in this scenario come from the official alpha.1 Linux binary.
    let scenario = concat!(env!("CARGO_MANIFEST_DIR"), "/scenarios/overlap-resume.json");
    let output = Command::new(env!("CARGO_BIN_EXE_echo-well"))
        .args(["scenario", scenario])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
