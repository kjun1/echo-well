//! A three-well design experiment. A stage owns the puzzle; the expedition owns its rewards.
use crate::model::{Action, Event, LabBuild, Snapshot};
use crate::runtime::Game;
use serde::{Deserialize, Serialize};

/// (score target, maximum pairs), indexed by stage. Score resets at each new well.
pub const STAGES: [(u64, u64); 3] = [(100, 12), (180, 14), (300, 16)];
const COLORS: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reward {
    Spool,
    Seams,
    Triads,
}

#[derive(Clone, Copy, Serialize)]
pub struct Offer {
    pub id: Reward,
    pub name: &'static str,
    pub description: &'static str,
}

impl Reward {
    const ALL: [Self; 3] = [Self::Spool, Self::Seams, Self::Triads];

    fn offer(self) -> Offer {
        let (name, description) = match self {
            Self::Spool => ("Twin Spool", "Every third pair has two matching stones."),
            Self::Seams => ("Seams", "Matching ends also echo on diagonals."),
            Self::Triads => (
                "Triads",
                "Three identical stones in a row or column also clear.",
            ),
        };
        Offer {
            id: self,
            name,
            description,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Playing,
    Reward,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StageOutcome {
    TargetReached,
    EntranceBlocked,
    PairLimit,
}

#[derive(Clone, Debug, Serialize)]
pub struct StageResult {
    pub stage: u8,
    pub score: u64,
    pub placed: u64,
    pub success: bool,
    pub outcome: StageOutcome,
}

#[derive(Serialize)]
pub struct RunView {
    pub stage: u8,
    pub stages: u8,
    pub phase: Phase,
    pub target: u64,
    pub limit: u64,
    pub build: LabBuild,
    pub owned: Vec<Offer>,
    pub offers: Vec<Offer>,
    pub summary: Vec<StageResult>,
}

pub struct Expedition {
    seed: u64,
    stage: u8,
    phase: Phase,
    acquired: Vec<Reward>,
    summary: Vec<StageResult>,
    puzzle: Game,
}

impl Expedition {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            stage: 1,
            phase: Phase::Playing,
            acquired: Vec::new(),
            summary: Vec::new(),
            puzzle: Self::start_well(seed, 1, LabBuild::default()),
        }
    }

    fn start_well(seed: u64, stage: u8, build: LabBuild) -> Game {
        // Keep the classic opening. Hash later stage keys before seeding the generator:
        // simply advancing its counter would reveal the next well's supply in this well.
        let stage_seed = if stage == 1 {
            seed
        } else {
            let key = seed ^ u64::from(stage).wrapping_mul(0xd1b5_4a32_d192_ed03);
            let mix = (key ^ (key >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            let mix = (mix ^ (mix >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            mix ^ (mix >> 31)
        };
        Game::with_build(stage_seed, COLORS, build)
            .expect("three symbols is a supported puzzle preset")
    }

    pub fn build(&self) -> LabBuild {
        LabBuild {
            spool: self.acquired.contains(&Reward::Spool),
            seams: self.acquired.contains(&Reward::Seams),
            triads: self.acquired.contains(&Reward::Triads),
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        self.puzzle.snapshot()
    }

    pub fn legal(&self) -> Vec<Action> {
        if self.phase == Phase::Playing {
            self.puzzle.legal()
        } else {
            Vec::new()
        }
    }

    pub fn observe(&self) -> RunView {
        let (target, limit) = STAGES[usize::from(self.stage - 1)];
        let offers = Reward::ALL
            .into_iter()
            .filter(|reward| self.phase == Phase::Reward && !self.acquired.contains(reward))
            .map(Reward::offer)
            .collect();
        RunView {
            stage: self.stage,
            stages: STAGES.len() as u8,
            phase: self.phase,
            target,
            limit,
            build: self.build(),
            owned: self.acquired.iter().copied().map(Reward::offer).collect(),
            offers,
            summary: self.summary.clone(),
        }
    }

    pub fn step(&mut self, action: Action) -> Result<Vec<Event>, String> {
        if self.phase != Phase::Playing {
            return Err("this stage is not accepting puzzle actions".into());
        }
        let events = self.puzzle.step(action)?;
        if events
            .iter()
            .any(|event| matches!(event, Event::Locked { .. }))
        {
            let s = self.snapshot();
            let (target, limit) = STAGES[usize::from(self.stage - 1)];
            let success = s.score >= target;
            // The final lock may clear the target on the last pair or at top-out.
            if success || s.over || s.placed >= limit {
                self.summary.push(StageResult {
                    stage: self.stage,
                    score: s.score,
                    placed: s.placed,
                    success,
                    outcome: if success {
                        StageOutcome::TargetReached
                    } else if s.over {
                        StageOutcome::EntranceBlocked
                    } else {
                        StageOutcome::PairLimit
                    },
                });
                self.phase = match (success, usize::from(self.stage) == STAGES.len()) {
                    (false, _) => Phase::Lost,
                    (true, true) => Phase::Won,
                    (true, false) => Phase::Reward,
                };
            }
        }
        Ok(events)
    }

    pub fn choose(&mut self, stage: u8, reward: Reward) -> Result<(), String> {
        if self.phase != Phase::Reward || self.stage != stage || self.acquired.contains(&reward) {
            return Err("reward is not available for that stage".into());
        }
        self.acquired.push(reward);
        self.stage += 1;
        self.puzzle = Self::start_well(self.seed, self.stage, self.build());
        self.phase = Phase::Playing;
        Ok(())
    }
}
