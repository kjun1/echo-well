use echo_well::{
    bots,
    protocol::{DEFAULT_COLORS, Journal, Session},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, BufRead, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    process::ExitCode,
    thread,
};
use tungstenite::{Message, accept};

const HELP: &str = "Echo Well — deterministic resonance puzzle
  echo-well stdio                             JSON Lines: one request per line
  echo-well serve [PORT]                      local WebSocket, default 8765; 0 = free port
  echo-well replay JOURNAL.json                print final observation
  echo-well scenario SCENARIO.json             run requests and check JSON pointers
  echo-well experiment                         compare supply, placement rules and reward paths
  echo-well batch STRATEGY START GAMES CAP COLORS
                                                random | heuristic | search";

fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn value<T: std::str::FromStr>(input: &str, name: &str) -> Result<T, String> {
    input
        .parse()
        .map_err(|_| format!("invalid {name}: {input}"))
}

fn read_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
    let file = fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
    serde_json::from_reader(io::BufReader::new(file)).map_err(|e| format!("{path}: {e}"))
}

fn session() -> Session {
    Session::new(0, DEFAULT_COLORS).expect("valid built-in preset")
}

fn run(args: &[String]) -> Result<(), String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] | ["help" | "--help" | "-h"] => println!("{HELP}"),
        ["stdio"] => {
            let mut session = session();
            let mut out = io::stdout().lock();
            for line in io::stdin().lock().lines() {
                let reply = session.handle(&line.map_err(|e| e.to_string())?);
                writeln!(out, "{reply}")
                    .and_then(|()| out.flush())
                    .map_err(|e| e.to_string())?;
                if session.ended() {
                    break;
                }
            }
        }
        ["serve"] => return serve(8765),
        ["serve", port] => return serve(value(port, "port")?),
        ["replay", path] => {
            let journal: Journal = read_json(path)?;
            let mut game = Session::restore(journal)?;
            println!("{}", game.handle(r#"{"op":"snapshot"}"#));
        }
        ["scenario", path] => return scenario(path),
        ["experiment"] => println!("{}", echo_well::experiment::evaluate()?),
        ["batch", strategy, start, count, cap, colors] => println!(
            "{}",
            bots::batch(
                strategy,
                value(start, "seed")?,
                value(count, "games")?,
                value(cap, "cap")?,
                value(colors, "colors")?
            )?
        ),
        _ => return Err(HELP.into()),
    }
    Ok(())
}

fn serve(port: u16) -> Result<(), String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|e| e.to_string())?;
    println!("ws://{}", listener.local_addr().map_err(|e| e.to_string())?);
    io::stdout().flush().map_err(|e| e.to_string())?;
    for stream in listener.incoming() {
        let stream = stream.map_err(|e| e.to_string())?;
        thread::spawn(move || {
            if let Err(error) = connection(stream) {
                eprintln!("connection: {error}");
            }
        });
    }
    Ok(())
}

fn connection(stream: TcpStream) -> Result<(), String> {
    stream.set_nodelay(true).map_err(|e| e.to_string())?;
    let mut socket = accept(stream).map_err(|e| e.to_string())?;
    let mut game = session();
    loop {
        match socket.read().map_err(|e| e.to_string())? {
            Message::Text(text) => {
                let reply = game.handle(&text);
                socket
                    .send(Message::text(reply.to_string()))
                    .map_err(|e| e.to_string())?;
                if game.ended() {
                    socket.close(None).map_err(|e| e.to_string())?;
                    break;
                }
            }
            Message::Close(_) => {
                let _ = socket.flush();
                break;
            }
            Message::Ping(_) => socket.flush().map_err(|e| e.to_string())?,
            Message::Binary(_) => {
                socket
                    .send(Message::text(
                        r#"{"ok":false,"error":"expected JSON text"}"#,
                    ))
                    .map_err(|e| e.to_string())?;
            }
            _ => {}
        }
    }
    Ok(())
}

#[derive(Deserialize)]
struct Scenario {
    name: String,
    steps: Vec<Check>,
}

#[derive(Deserialize)]
struct Check {
    request: Value,
    #[serde(default)]
    expect: std::collections::BTreeMap<String, Value>,
}

fn scenario(path: &str) -> Result<(), String> {
    let scenario: Scenario = read_json(path)?;
    let mut game = session();
    for (index, check) in scenario.steps.iter().enumerate() {
        let reply = game.handle(&check.request.to_string());
        if !check.expect.contains_key("/ok") && reply["ok"] != true {
            return Err(format!("step {index}: {reply}"));
        }
        for (pointer, expected) in &check.expect {
            if reply.pointer(pointer) != Some(expected) {
                return Err(format!(
                    "step {index}, {pointer}: expected {expected}; got {reply}"
                ));
            }
        }
    }
    println!(
        "{}",
        json!({"ok":true,"scenario":scenario.name,"checks":scenario.steps.len()})
    );
    Ok(())
}
