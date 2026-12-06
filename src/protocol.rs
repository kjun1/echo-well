//! One request contract for stdio and WebSocket. Journals contain only accepted inputs.

use crate::expedition::{Expedition, Reward};
use crate::model::{Action, Event, Snapshot};
use crate::runtime::Game;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

pub const DEFAULT_COLORS: u8 = 3;
pub const VERSION: &str = "echo-well/1";
pub const EXPEDITION_VERSION: &str = "echo-expedition/1";

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum RunInput {
    Step { action: Action },
    ChooseReward { stage: u8, reward: Reward },
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "version", deny_unknown_fields)]
pub enum Journal {
    #[serde(rename = "echo-well/1")]
    Classic {
        seed: u64,
        colors: u8,
        actions: Vec<Action>,
    },
    #[serde(rename = "echo-expedition/1")]
    Expedition { seed: u64, inputs: Vec<RunInput> },
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    New {
        seed: Option<u64>,
        colors: Option<u8>,
    },
    NewRun {
        seed: Option<u64>,
    },
    Snapshot,
    Legal,
    Events,
    Step {
        action: Action,
    },
    ChooseReward {
        stage: u8,
        reward: Reward,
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

enum Play {
    Classic {
        game: Game,
        colors: u8,
        actions: Vec<Action>,
    },
    Expedition {
        run: Expedition,
        inputs: Vec<RunInput>,
    },
}

pub struct Session {
    play: Play,
    seed: u64,
    last_events: Vec<Event>,
    ended: bool,
}

impl Session {
    pub fn new(seed: u64, colors: u8) -> Result<Self, String> {
        Ok(Self {
            play: Play::Classic {
                game: Game::new(seed, colors)?,
                colors,
                actions: Vec::new(),
            },
            seed,
            last_events: Vec::new(),
            ended: false,
        })
    }

    fn new_run(seed: u64) -> Self {
        Self {
            play: Play::Expedition {
                run: Expedition::new(seed),
                inputs: Vec::new(),
            },
            seed,
            last_events: Vec::new(),
            ended: false,
        }
    }

    pub fn restore(journal: Journal) -> Result<Self, String> {
        match journal {
            Journal::Classic {
                seed,
                colors,
                actions,
            } => {
                let mut session = Self::new(seed, colors)?;
                for (index, action) in actions.into_iter().enumerate() {
                    session
                        .apply(action)
                        .map_err(|reason| format!("journal action {index}: {reason}"))?;
                }
                Ok(session)
            }
            Journal::Expedition { seed, inputs } => {
                let mut session = Self::new_run(seed);
                for (index, input) in inputs.into_iter().enumerate() {
                    match input {
                        RunInput::Step { action } => session.apply(action).map(|_| ()),
                        RunInput::ChooseReward { stage, reward } => session.choose(stage, reward),
                    }
                    .map_err(|reason| format!("run input {index}: {reason}"))?;
                }
                Ok(session)
            }
        }
    }

    pub fn ended(&self) -> bool {
        self.ended
    }

    fn snapshot(&self) -> Snapshot {
        match &self.play {
            Play::Classic { game, .. } => game.snapshot(),
            Play::Expedition { run, .. } => run.snapshot(),
        }
    }

    fn legal(&self) -> Vec<Action> {
        match &self.play {
            Play::Classic { game, .. } => game.legal(),
            Play::Expedition { run, .. } => run.legal(),
        }
    }

    fn journal(&self) -> Journal {
        match &self.play {
            Play::Classic {
                colors, actions, ..
            } => Journal::Classic {
                seed: self.seed,
                colors: *colors,
                actions: actions.clone(),
            },
            Play::Expedition { inputs, .. } => Journal::Expedition {
                seed: self.seed,
                inputs: inputs.clone(),
            },
        }
    }

    fn apply(&mut self, action: Action) -> Result<Vec<Event>, String> {
        match &mut self.play {
            Play::Classic { game, actions, .. } => {
                let events = game.step(action)?;
                actions.push(action);
                Ok(events)
            }
            Play::Expedition { run, inputs } => {
                let events = run.step(action)?;
                inputs.push(RunInput::Step { action });
                Ok(events)
            }
        }
    }

    fn choose(&mut self, stage: u8, reward: Reward) -> Result<(), String> {
        let Play::Expedition { run, inputs } = &mut self.play else {
            return Err("reward choices require an expedition".into());
        };
        run.choose(stage, reward)?;
        inputs.push(RunInput::ChooseReward { stage, reward });
        Ok(())
    }

    fn observation(&self, events: &[Event]) -> Value {
        let mut response = json!({"ok":true,"version":VERSION,"seed":self.seed,"snapshot":self.snapshot(),
               "legal":self.legal(),"events":events});
        if let Play::Expedition { run, .. } = &self.play {
            response["version"] = json!(EXPEDITION_VERSION);
            response["run"] = json!(run.observe());
        }
        response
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
            Request::NewRun { seed } => *self = Self::new_run(seed.unwrap_or_else(fresh_seed)),
            Request::Snapshot | Request::Legal => return Ok(self.observation(&[])),
            Request::Events => return Ok(self.observation(&self.last_events)),
            Request::Text => return Ok(json!({"ok":true,"text":board_text(&self.snapshot())})),
            Request::Save => return Ok(json!({"ok":true,"journal":self.journal()})),
            Request::Load { journal } => {
                *self = Self::restore(journal)?;
                return Ok(self.observation(&[]));
            }
            Request::Step { action } => self.last_events = self.apply(action)?,
            Request::ChooseReward { stage, reward } => {
                self.choose(stage, reward)?;
                self.last_events.clear();
            }
            Request::Advance { to } => {
                let current = self.snapshot().tick;
                if to < current || to - current > 10000 {
                    return Err(
                        "advance must target the next 0..=10000 ticks; repeat for longer runs"
                            .into(),
                    );
                }
                self.last_events.clear();
                for _ in current..to {
                    if self.legal().is_empty() {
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
