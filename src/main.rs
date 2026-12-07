use pleatwake::{
    content::{self, BUNDLED, Content, Launch},
    protocol::Session,
};
use std::{
    env,
    io::{self, BufRead, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    process::ExitCode,
    thread,
};
use std::{path::Path, sync::Arc};
use tungstenite::{Message, accept};

const HELP: &str = "Pleatwake — guide the flock across the front.
  pleatwake serve [PORT]   Local WebSocket (8765 by default, 0 for a free port)
  pleatwake stdio          Play through JSON Lines on standard input/output
  pleatwake validate-content [DIRECTORY]   Check definitions and references
  pleatwake presentation   List Godot rig and sound references for asset verification
  pleatwake schema          Print the JSON Schemas for the four TOML content domains
  pleatwake preview STAGE DECK [PORT] [--reward]    Start a local development server";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn selected_content() -> Result<Arc<Content>, String> {
    match env::var_os("PLEATWAKE_CONTENT_DIR") {
        Some(path) => Content::from_dir(Path::new(&path)).map(Arc::new),
        None => Ok(BUNDLED.clone()),
    }
}
fn run() -> Result<(), String> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] | ["help" | "--help" | "-h"] => println!("{HELP}"),
        ["schema"] => println!(
            "{}",
            serde_json::to_string_pretty(&content::schemas()).map_err(|e| e.to_string())?
        ),
        ["presentation"] => {
            let content = selected_content()?;
            let art = &content.presentation;
            println!(
                "{}",
                serde_json::json!({
                    "rigs": art.actors.values().map(|actor| &actor.rig).collect::<Vec<_>>(),
                    "cues": art.cues,
                })
            );
        }
        ["validate-content"] => {
            selected_content()?;
            println!("Content valid.");
        }
        ["validate-content", dir] => {
            Content::from_dir(Path::new(dir))?;
            println!("Content valid.");
        }
        ["preview", stage, deck, options @ ..] => {
            let (port, reward) = match options {
                [] => (8765, false),
                ["--reward"] => (8765, true),
                [port] => (port.parse().map_err(|_| "invalid preview port")?, false),
                [port, "--reward"] => (port.parse().map_err(|_| "invalid preview port")?, true),
                _ => return Err(HELP.into()),
            };
            return serve(
                port,
                Launch::preview(selected_content()?, stage, deck, reward)?,
            );
        }
        ["serve"] => return serve(8765, Launch::normal(selected_content()?)),
        ["serve", port] => {
            return serve(
                port.parse().map_err(|_| format!("invalid port: {port}"))?,
                Launch::normal(selected_content()?),
            );
        }
        ["stdio"] => {
            let mut game = Session::start(0, Launch::normal(selected_content()?));
            let mut out = io::stdout().lock();
            for line in io::stdin().lock().lines() {
                let reply = game.handle(&line.map_err(|e| e.to_string())?);
                writeln!(out, "{reply}")
                    .and_then(|()| out.flush())
                    .map_err(|e| e.to_string())?;
            }
        }
        _ => return Err(HELP.into()),
    }
    Ok(())
}

fn serve(port: u16, launch: Launch) -> Result<(), String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|e| e.to_string())?;
    println!("ws://{}", listener.local_addr().map_err(|e| e.to_string())?);
    io::stdout().flush().map_err(|e| e.to_string())?;
    for stream in listener.incoming() {
        let stream = stream.map_err(|e| e.to_string())?;
        let launch = launch.clone();
        thread::spawn(move || {
            if let Err(error) = connection(stream, launch) {
                eprintln!("connection: {error}");
            }
        });
    }
    Ok(())
}

fn connection(stream: TcpStream, launch: Launch) -> Result<(), String> {
    stream.set_nodelay(true).map_err(|e| e.to_string())?;
    let mut socket = accept(stream).map_err(|e| e.to_string())?;
    let mut game = Session::start(0, launch);
    loop {
        match socket.read().map_err(|e| e.to_string())? {
            Message::Text(text) => {
                let reply = game.handle(&text);
                socket
                    .send(Message::text(reply.to_string()))
                    .map_err(|e| e.to_string())?;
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
