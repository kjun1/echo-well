//! One request contract for the game window and CLI. Checkpoints contain only
//! accepted commands; restoring reconstructs a candidate before replacing a run.

use crate::content::{BUNDLED, Launch};
use crate::{
    model::{Action, Event},
    runtime::Game,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

pub const VERSION: &str = "pleatwake/3";
const CHECKPOINT_VERSION: &str = "pleatwake-checkpoint/3";
const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_COMMANDS: usize = 200_000;
const MAX_GROUPS: usize = 16_384;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    New {
        seed: Option<u64>,
        loadout: Option<String>,
        run: Option<String>,
    },
    Snapshot,
    Step {
        action: Action,
    },
    ChooseReward {
        battle: u8,
        reward: String,
    },
    ChooseNode {
        node: String,
    },
    ChooseVisit {
        node: String,
        choice: String,
    },
    Save,
    Load {
        checkpoint: String,
    },
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Input {
    Step { action: Action },
    ChooseReward { battle: u8, reward: String },
    ChooseNode { node: String },
    ChooseVisit { node: String, choice: String },
}
impl Input {
    fn apply(&self, game: &mut Game) -> Result<Vec<Event>, String> {
        match self {
            Self::Step { action } => return game.step(*action),
            Self::ChooseReward { battle, reward } => game.choose(*battle, reward)?,
            Self::ChooseNode { node } => game.choose_node(node)?,
            Self::ChooseVisit { node, choice } => game.choose_visit(node, choice)?,
        }
        Ok(Vec::new())
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Group {
    count: u32,
    input: Input,
}
#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct PreviewOrigin {
    stage: String,
    deck: String,
    reward: bool,
}
impl PreviewOrigin {
    fn of(launch: &Launch) -> Option<Self> {
        launch.is_preview.then(|| Self {
            stage: launch.route[usize::from(launch.battle - 1)].clone(),
            deck: launch.deck.clone(),
            reward: launch.reward,
        })
    }
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    version: String,
    content_revision: String,
    seed: u64,
    loadout: String,
    run: String,
    preview: Option<PreviewOrigin>,
    groups: Vec<Group>,
}

pub struct Session {
    launch: Launch,
    seed: u64,
    loadout: String,
    run: String,
    game: Game,
    groups: Vec<Group>,
    commands: usize,
    too_long: bool,
}

impl Session {
    pub fn new(seed: u64) -> Self {
        Self::start(seed, Launch::normal(BUNDLED.clone()))
    }
    pub fn start(seed: u64, launch: Launch) -> Self {
        let loadout = launch.content.rules.run.default_loadout.clone();
        let run = launch.plan_for(seed).to_owned();
        Self::from_loadout(seed, launch, loadout, run).expect("validated default loadout")
    }
    fn from_loadout(
        seed: u64,
        launch: Launch,
        loadout: String,
        run: String,
    ) -> Result<Self, String> {
        let game = Game::start_with_loadout(seed, &launch, &loadout, &run)?;
        Ok(Self {
            launch,
            seed,
            loadout,
            run,
            game,
            groups: Vec::new(),
            commands: 0,
            too_long: false,
        })
    }
    pub fn handle(&mut self, line: &str) -> Value {
        serde_json::from_str(line)
            .map_err(|e| e.to_string())
            .and_then(|req| self.execute(req))
            .unwrap_or_else(|error| json!({"ok":false,"error":error}))
    }
    fn run_input(&mut self, input: Input) -> Result<Vec<Event>, String> {
        let events = input.apply(&mut self.game)?;
        // A pathological session can keep playing without growing its journal
        // indefinitely; a save then reports the size limit instead of truncating.
        if !self.too_long {
            self.commands += 1;
            if self.commands > MAX_COMMANDS {
                self.too_long = true;
            } else if let Some(last) = self.groups.last_mut()
                && last.input == input
            {
                last.count += 1;
            } else if self.groups.len() >= MAX_GROUPS {
                self.too_long = true;
            } else {
                self.groups.push(Group { input, count: 1 });
            }
        }
        Ok(events)
    }
    fn save(&self) -> Result<String, String> {
        if self.too_long {
            return Err("run exceeds the checkpoint replay limit".into());
        }
        let j = Journal {
            version: CHECKPOINT_VERSION.into(),
            content_revision: self.launch.content.revision.clone(),
            seed: self.seed,
            loadout: self.loadout.clone(),
            run: self.run.clone(),
            preview: PreviewOrigin::of(&self.launch),
            groups: self.groups.clone(),
        };
        let text = serde_json::to_string(&j).map_err(|e| e.to_string())?;
        if text.len() > MAX_BYTES {
            return Err("checkpoint exceeds 2 MiB".into());
        }
        Ok(text)
    }
    fn load(&mut self, text: &str) -> Result<(), String> {
        if text.len() > MAX_BYTES {
            return Err("checkpoint exceeds 2 MiB".into());
        }
        let j: Journal =
            serde_json::from_str(text).map_err(|e| format!("invalid checkpoint: {e}"))?;
        if j.version != CHECKPOINT_VERSION || j.content_revision != self.launch.content.revision {
            return Err("checkpoint version or content revision does not match this game".into());
        }
        if j.preview != PreviewOrigin::of(&self.launch) {
            return Err("checkpoint belongs to a different launch".into());
        }
        if j.groups.len() > MAX_GROUPS {
            return Err("too many checkpoint command groups".into());
        }
        let mut total = 0usize;
        for group in &j.groups {
            if group.count == 0 || group.count as usize > MAX_COMMANDS - total {
                return Err("invalid checkpoint command count".into());
            }
            total += group.count as usize;
        }
        let mut candidate = Self::from_loadout(j.seed, self.launch.clone(), j.loadout, j.run)?;
        for (index, group) in j.groups.iter().enumerate() {
            for _ in 0..group.count {
                group
                    .input
                    .apply(&mut candidate.game)
                    .map_err(|e| format!("checkpoint group {index}: {e}"))?;
            }
        }
        candidate.groups = j.groups;
        candidate.commands = total;
        *self = candidate;
        Ok(())
    }
    fn execute(&mut self, request: Request) -> Result<Value, String> {
        let events = match request {
            Request::New { seed, loadout, run } => {
                let seed = seed.unwrap_or_else(|| {
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_nanos() as u64
                        & ((1 << 52) - 1)
                });
                let id = loadout
                    .unwrap_or_else(|| self.launch.content.rules.run.default_loadout.clone());
                let run = run.unwrap_or_else(|| self.launch.plan_for(seed).to_owned());
                *self = Self::from_loadout(seed, self.launch.clone(), id, run)?;
                vec![]
            }
            Request::Snapshot => vec![],
            Request::Step { action } => self.run_input(Input::Step { action })?,
            Request::ChooseReward { battle, reward } => {
                self.run_input(Input::ChooseReward { battle, reward })?
            }
            Request::ChooseNode { node } => self.run_input(Input::ChooseNode { node })?,
            Request::ChooseVisit { node, choice } => {
                self.run_input(Input::ChooseVisit { node, choice })?
            }
            Request::Save => {
                return Ok(json!({"ok":true,"version":VERSION,"checkpoint":self.save()?}));
            }
            Request::Load { checkpoint } => {
                self.load(&checkpoint)?;
                vec![]
            }
        };
        Ok(
            json!({"ok":true,"version":VERSION,"seed":self.seed,"snapshot":self.game.snapshot(),"legal":self.game.legal(),"events":events}),
        )
    }
}
