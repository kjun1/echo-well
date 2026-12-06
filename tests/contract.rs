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
