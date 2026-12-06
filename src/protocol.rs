//! JSON transport contract. A session owns its runtime and its accepted input journal.

use crate::model::{Action, Event, Snapshot};
use crate::runtime::Game;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

pub const DEFAULT_COLORS: u8 = 3;
pub const VERSION: &str = "echo-well/1";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Journal {
    version: String,
    seed: u64,
    colors: u8,
    actions: Vec<Action>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    New {
        seed: Option<u64>,
        colors: Option<u8>,
    },
    Snapshot,
    Legal,
    Events,
    Step {
        action: Action,
    },
    Advance {
        to: u64,
    },
    Text,
    Save,
    Load {
        journal: Journal,
    },
    End,
}

pub struct Session {
    game: Game,
    journal: Journal,
    last_events: Vec<Event>,
    ended: bool,
}

impl Session {
    pub fn new(seed: u64, colors: u8) -> Result<Self, String> {
        Ok(Self {
            game: Game::new(seed, colors)?,
            journal: Journal {
                version: VERSION.into(),
                seed,
                colors,
                actions: Vec::new(),
            },
            last_events: Vec::new(),
            ended: false,
        })
    }

    pub fn restore(journal: Journal) -> Result<Self, String> {
        if journal.version != VERSION {
            return Err("unsupported journal version".into());
        }
        let mut session = Self::new(journal.seed, journal.colors)?;
        for (index, action) in journal.actions.into_iter().enumerate() {
            session
                .apply(action)
                .map_err(|reason| format!("journal action {index}: {reason}"))?;
        }
        Ok(session)
    }

    pub fn ended(&self) -> bool {
        self.ended
    }

    fn apply(&mut self, action: Action) -> Result<Vec<Event>, String> {
        let events = self.game.step(action)?;
        self.journal.actions.push(action);
        Ok(events)
    }

    fn observation(&self, events: &[Event]) -> Value {
        json!({"ok":true,"version":VERSION,"seed":self.journal.seed,"snapshot":self.game.snapshot(),
               "legal":self.game.legal(),"events":events})
    }

    pub fn handle(&mut self, input: &str) -> Value {
        let result = serde_json::from_str(input)
            .map_err(|e| e.to_string())
            .and_then(|request| self.dispatch(request));
        result.unwrap_or_else(|error| json!({"ok":false,"error":error}))
    }

    fn dispatch(&mut self, request: Request) -> Result<Value, String> {
        if self.ended {
            return Err("session ended".into());
        }
        match request {
            Request::New { seed, colors } => {
                *self = Self::new(
                    seed.unwrap_or_else(fresh_seed),
                    colors.unwrap_or(DEFAULT_COLORS),
                )?;
            }
            Request::Snapshot | Request::Legal => return Ok(self.observation(&[])),
            Request::Events => return Ok(self.observation(&self.last_events)),
            Request::Text => {
                return Ok(json!({"ok":true,"text":board_text(&self.game.snapshot())}));
            }
            Request::Save => return Ok(json!({"ok":true,"journal":self.journal})),
            Request::Load { journal } => {
                *self = Self::restore(journal)?;
                return Ok(self.observation(&[]));
            }
            Request::Step { action } => self.last_events = self.apply(action)?,
            Request::Advance { to } => {
                let current = self.game.snapshot().tick;
                if to < current || to - current > 10000 {
                    return Err(
                        "advance must target the next 0..=10000 ticks; repeat for longer runs"
                            .into(),
                    );
                }
                self.last_events.clear();
                for _ in current..to {
                    if self.game.snapshot().over {
                        break;
                    }
                    let events = self.apply(Action::Wait)?;
                    self.last_events.extend(events);
                }
            }
            Request::End => {
                self.ended = true;
                return Ok(json!({"ok":true,"ended":true}));
            }
        }
        Ok(self.observation(&self.last_events))
    }
}

fn fresh_seed() -> u64 {
    // Keep generated seeds exactly representable in clients that parse JSON numbers as doubles.
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
        & ((1 << 52) - 1)
}

fn board_text(s: &Snapshot) -> String {
    let mut rows: Vec<Vec<char>> = s
        .board
        .iter()
        .map(|row| {
            row.iter()
                .map(|&v| ['.', 'A', 'B', 'C', 'D'][v as usize])
                .collect()
        })
        .collect();
    if let Some(piece) = &s.active {
        for (dy, &stone) in piece.stones.iter().enumerate() {
            rows[piece.y as usize + dy][piece.x as usize] = (b'a' + stone - 1) as char;
        }
    }
    rows.into_iter()
        .map(|row| row.into_iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
