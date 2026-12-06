use pleatwake::protocol::Session;
use std::{
    env,
    io::{self, BufRead, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    process::ExitCode,
    thread,
};
use tungstenite::{Message, accept};

const HELP: &str = "Pleatwake — guide the flock across the front.
  pleatwake serve [PORT]   Local WebSocket (8765 by default, 0 for a free port)
  pleatwake stdio          Play through JSON Lines on standard input/output";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] | ["help" | "--help" | "-h"] => println!("{HELP}"),
        ["serve"] => return serve(8765),
        ["serve", port] => {
            return serve(port.parse().map_err(|_| format!("invalid port: {port}"))?);
        }
        ["stdio"] => {
            let mut game = Session::new(0);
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
    let mut game = Session::new(0);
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
