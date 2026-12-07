//! Verify the interface the game window actually uses, including rejected reward edits.
use pleatwake::protocol::Session;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
};

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn the_window_and_headless_implement_the_same_fight() {
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_pleatwake"))
            .args(["serve", "0"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut address = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut address)
        .unwrap();
    let mut socket = tungstenite::connect(address.trim()).unwrap().0;
    let mut expected = Session::new(0);
    for request in [
        json!({"op":"new","seed":42}),
        json!({"op":"choose_node","node":"shoal"}),
        json!({"op":"step","action":"left"}),
        json!({"op":"step","action":"hard_drop"}),
        json!({"op":"snapshot"}),
    ] {
        let wire = request.to_string();
        socket.send(tungstenite::Message::text(&wire)).unwrap();
        let reply: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
        assert_eq!(reply["ok"], true);
        assert_eq!(reply, expected.handle(&wire));
    }
}

#[test]
fn an_early_deck_edit_leaves_the_fight_unchanged() {
    let mut session = Session::new(123);
    let observe = r#"{"op":"snapshot"}"#;
    let before = session.handle(observe);
    assert_eq!(
        session.handle(r#"{"op":"choose_reward","battle":1,"reward":"invalid"}"#)["ok"],
        false
    );
    assert_eq!(session.handle(observe), before);
}

#[test]
fn preview_socket_loads_authored_sources_and_preserves_its_camp_on_restart() {
    let content_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/content");
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_pleatwake"))
            .env("PLEATWAKE_CONTENT_DIR", content_dir)
            .args(["preview", "reef_mite", "cutting", "0", "--reward"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut address = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut address)
        .unwrap();
    let mut socket = tungstenite::connect(address.trim()).unwrap().0;
    for request in [json!({"op":"snapshot"}), json!({"op":"new","seed":80})] {
        socket
            .send(tungstenite::Message::text(request.to_string()))
            .unwrap();
        let response: Value =
            serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
        assert_eq!(response["ok"], true);
        assert_eq!(response["snapshot"]["stage_id"], "reef");
        assert_eq!(response["snapshot"]["phase"], "reward");
        assert_eq!(response["snapshot"]["deck_id"], "cutting");
        assert_eq!(response["snapshot"]["offers"][0]["id"], "sun_patch");
    }
}

#[test]
fn the_same_telegraph_can_be_parried_or_taken_by_changing_one_landing() {
    // Front one of seed six. L = one column left, F = flip. Each route ends in a hard drop.
    let land = |s: &mut Session, route: &str| {
        for key in route.chars() {
            let action = match key {
                'L' => "left",
                'F' => "flip",
                _ => unreachable!(),
            };
            let r = s.handle(&json!({"op":"step","action":action}).to_string());
            assert_eq!(r["ok"], true);
        }
        s.handle(r#"{"op":"step","action":"hard_drop"}"#)
    };
    let mut take = Session::new(6);
    let mut parry = Session::new(6);
    for game in [&mut take, &mut parry] {
        assert_eq!(
            game.handle(r#"{"op":"choose_node","node":"shoal"}"#)["ok"],
            true
        );
    }
    for steering in ["LL", "L", "LL"] {
        assert_eq!(land(&mut take, steering), land(&mut parry, steering));
    }
    let before = take.handle(r#"{"op":"snapshot"}"#)["snapshot"].take();
    assert_eq!(before["catch_ready"], true);
    assert_eq!(before["guard"], 3);
    assert_eq!(before["intent"]["in_pairs"], 1);
    assert_eq!(before["intent"]["cut_interrupt"], false);

    let blocked = land(&mut parry, "LF");
    let hit = land(&mut take, "LL");
    assert!(
        blocked["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["kind"] == "parry" && e["amount"] == 4)
    );
    assert_eq!(blocked["snapshot"]["catch_ready"], false);
    assert_eq!(blocked["snapshot"]["hp"], before["hp"]);
    assert_eq!(blocked["snapshot"]["guard"], before["guard"]);
    assert_eq!(hit["snapshot"]["enemy_hp"], before["enemy_hp"]);
    assert_eq!(
        hit["snapshot"]["hp"].as_u64(),
        Some(before["hp"].as_u64().unwrap() - 1)
    );
    assert_eq!(hit["snapshot"]["catch_ready"], true);
    assert_eq!(hit["snapshot"]["tick"], 0);
    assert_eq!(blocked["snapshot"]["tick"], 0);
}
