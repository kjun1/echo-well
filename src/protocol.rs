//! The CLI and game window talk to the same battle through JSON requests.
use crate::content::{BUNDLED, Launch};
use crate::{model::Action, runtime::Game};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    New { seed: Option<u64> },
    Snapshot,
    Step { action: Action },
    ChooseReward { battle: u8, reward: String },
}

pub struct Session {
    launch: Launch,
    seed: u64,
    game: Game,
}

impl Session {
    pub fn new(seed: u64) -> Self {
        Self::start(seed, Launch::normal(BUNDLED.clone()))
    }
    pub fn start(seed: u64, launch: Launch) -> Self {
        Self {
            seed,
            game: Game::start(seed, &launch),
            launch,
        }
    }

    pub fn handle(&mut self, line: &str) -> Value {
        let result = serde_json::from_str(line)
            .map_err(|error| error.to_string())
            .and_then(|request| self.execute(request));
        result.unwrap_or_else(|error| json!({"ok":false,"error":error}))
    }

    fn execute(&mut self, request: Request) -> Result<Value, String> {
        let events = match request {
            Request::New { seed } => {
                // Restrict generated seeds to the exact integer range of JSON/double clients.
                let seed = seed.unwrap_or_else(|| {
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_nanos() as u64
                        & ((1 << 52) - 1)
                });
                self.seed = seed;
                self.game = Game::start(seed, &self.launch);
                Vec::new()
            }
            Request::Snapshot => Vec::new(),
            Request::Step { action } => self.game.step(action)?,
            Request::ChooseReward { battle, reward } => {
                self.game.choose(battle, &reward)?;
                Vec::new()
            }
        };
        Ok(json!({
            "ok":true, "version":"pleatwake/1", "seed":self.seed,
            "snapshot":self.game.snapshot(), "legal":self.game.legal(), "events":events
        }))
    }
}
