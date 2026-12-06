use echo_well::protocol::{DEFAULT_COLORS, Session};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
};

fn send(session: &mut Session, request: Value) -> Value {
    session.handle(&request.to_string())
}

#[test]
fn journal_restores_pending_gravity_and_future_random_draws() {
    let mut original = Session::new(u64::MAX, 4).unwrap();
    for action in ["left", "hard_drop", "wait", "right", "soft_drop"] {
        assert_eq!(
            send(&mut original, json!({"op":"step","action":action}))["ok"],
            true
        );
    }
    let journal = send(&mut original, json!({"op":"save"}))["journal"].clone();
    let mut copy = Session::new(0, 2).unwrap();
    let restore = send(&mut copy, json!({"op":"load","journal":journal}));
    assert_eq!(restore, send(&mut original, json!({"op":"snapshot"})));
    for action in ["hard_drop", "wait", "right", "hard_drop", "hard_drop"] {
        let req = json!({"op":"step","action":action});
        assert_eq!(send(&mut copy, req.clone()), send(&mut original, req));
    }
}

#[test]
fn bad_journal_or_request_is_atomic() {
    let mut session = Session::new(42, DEFAULT_COLORS).unwrap();
    let snapshot = send(&mut session, json!({"op":"snapshot"}));
    let base = send(&mut session, json!({"op":"save"}))["journal"].clone();
    for (field, bad) in [
        ("version", json!("echo-well/100")),
        ("colors", json!(8)),
        ("actions", json!(["left", "left", "left"])),
    ] {
        let mut journal = base.clone();
        journal[field] = bad;
        assert_eq!(
            send(&mut session, json!({"op":"load","journal":journal}))["ok"],
            false
        );
        assert_eq!(send(&mut session, json!({"op":"snapshot"})), snapshot);
    }
    assert_eq!(session.handle("not json")["ok"], false);
    assert_eq!(
        send(&mut session, json!({"op":"advance","to":10001}))["ok"],
        false
    );
    assert_eq!(send(&mut session, json!({"op":"snapshot"})), snapshot);
}

#[test]
fn advance_matches_wait_and_stops_at_top_out() {
    let mut a = Session::new(27, 4).unwrap();
    let mut b = Session::new(27, 4).unwrap();
    let mut events = Vec::new();
    let bulk = send(&mut a, json!({"op":"advance","to":10000}));
    assert_eq!(bulk["snapshot"]["over"], true);
    for _ in 0..bulk["snapshot"]["tick"].as_u64().unwrap() {
        let r = send(&mut b, json!({"op":"step","action":"wait"}));
        events.extend(r["events"].as_array().unwrap().clone());
    }
    assert_eq!(bulk["events"], json!(events));
    assert_eq!(
        bulk["snapshot"],
        send(&mut b, json!({"op":"snapshot"}))["snapshot"]
    );
    assert_eq!(bulk["legal"], json!([]));
}

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn websocket_clients_have_independent_worlds_and_match_stdio_contract() {
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_echo-well"))
            .args(["serve", "0"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut addr = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut addr)
        .unwrap();
    let mut a = tungstenite::connect(addr.trim()).unwrap().0;
    let mut b = tungstenite::connect(addr.trim()).unwrap().0;
    let mut expected = Session::new(0, DEFAULT_COLORS).unwrap();
    for req in [
        json!({"op":"new","seed":8}),
        json!({"op":"step","action":"hard_drop"}),
        json!({"op":"events"}),
        json!({"op":"end"}),
    ] {
        a.send(tungstenite::Message::text(req.to_string())).unwrap();
        let reply: Value = serde_json::from_str(a.read().unwrap().to_text().unwrap()).unwrap();
        assert_eq!(reply, send(&mut expected, req));
    }
    b.send(tungstenite::Message::text(r#"{"op":"snapshot"}"#))
        .unwrap();
    let before: Value = serde_json::from_str(b.read().unwrap().to_text().unwrap()).unwrap();
    assert_eq!(before["snapshot"]["tick"], 0);
}
