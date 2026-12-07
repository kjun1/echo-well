//! Authoring types and validation for the directed travel map.

use super::{Content, reference, valid_id};
use schemars::JsonSchema;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Expedition {
    pub map: String,
    pub difficulty: u8,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Map {
    pub starts: Vec<String>,
    pub nodes: BTreeMap<String, MapNode>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StageCandidate {
    pub stage: String,
    #[serde(default = "first_battle")]
    pub min_battle: u8,
    #[serde(default)]
    pub min_difficulty: u8,
}

fn first_battle() -> u8 {
    1
}

#[derive(Deserialize, JsonSchema)]
#[schemars(extend("unevaluatedProperties" = false))]
pub struct MapNode {
    pub next: Vec<String>,
    #[serde(flatten)]
    pub kind: NodeKind,
}

#[derive(Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum NodeKind {
    Battle { pool: String, coins: u32 },
    Elite { pool: String, coins: u32 },
    Boss { pool: String, coins: u32 },
    Shop { visit: String },
    Rest { visit: String },
    Event { visit: String },
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VisitChoice {
    pub id: String,
    #[serde(default)]
    pub cost: u32,
    #[serde(default)]
    pub hp_cost: u32,
    #[serde(default)]
    pub coins: u32,
    #[serde(default)]
    pub heal: u32,
    pub reward: Option<String>,
    #[serde(default)]
    pub exit: bool,
}

impl NodeKind {
    pub fn pool(&self) -> Option<&str> {
        match self {
            Self::Battle { pool, .. } | Self::Elite { pool, .. } | Self::Boss { pool, .. } => {
                Some(pool)
            }
            _ => None,
        }
    }
}

impl Content {
    /// Check every route and compute a longest combat path for stage previews.
    pub(super) fn validate_routes(&self) -> Result<BTreeMap<String, Vec<String>>, String> {
        for (id, pool) in &self.encounters.stage_pools {
            if !valid_id(id)
                || !pool
                    .iter()
                    .any(|c| c.min_battle == 1 && c.min_difficulty == 0)
            {
                return Err(format!("stage_pool.{id}: needs an unconditional candidate"));
            }
            let mut seen = BTreeSet::new();
            for candidate in pool {
                reference(
                    &self.encounters.stages,
                    &format!("stage_pool.{id}"),
                    &candidate.stage,
                )?;
                if candidate.min_battle == 0 || !seen.insert(&candidate.stage) {
                    return Err(format!("stage_pool.{id}: invalid or duplicate candidate"));
                }
            }
        }
        for (id, choices) in &self.encounters.visits {
            let owner = format!("visit.{id}");
            if !valid_id(id) || choices.is_empty() {
                return Err(format!("{owner}: empty or invalid visit"));
            }
            let mut ids = BTreeSet::new();
            for choice in choices {
                if !valid_id(&choice.id) || !ids.insert(&choice.id) {
                    return Err(format!(
                        "{owner}: invalid or duplicate choice '{}'",
                        choice.id
                    ));
                }
                self.require_text("choice", &choice.id)?;
                self.require_text("choice", &format!("{}.description", choice.id))?;
                if let Some(reward) = &choice.reward {
                    reference(&self.rules.rewards, &owner, reward)?;
                }
                if choice.exit
                    && (choice.cost != 0
                        || choice.hp_cost != 0
                        || choice.reward.is_some()
                        || choice.coins != 0
                        || choice.heal != 0)
                {
                    return Err(format!("{owner}: an unconditional exit cannot transact"));
                }
            }
            if !choices.iter().any(|c| {
                c.exit || (c.cost == 0 && c.hp_cost == 0 && c.reward.is_none() && c.coins == 0)
            }) {
                return Err(format!("{owner}: missing unconditional exit"));
            }
        }
        self.encounters
            .maps
            .iter()
            .map(|(id, map)| {
                if !valid_id(id) {
                    return Err(format!("invalid map ID '{id}'"));
                }
                self.validate_map(map)
                    .map(|stages| (id.clone(), stages))
                    .map_err(|e| format!("map.{id}: {e}"))
            })
            .collect()
    }

    fn validate_map(&self, map: &Map) -> Result<Vec<String>, String> {
        let nodes = &map.nodes;
        let starts = &map.starts;
        if starts.is_empty() {
            return Err("run.starts: the route needs an entry point".into());
        }
        let mut reachable = BTreeSet::new();
        let mut pending = VecDeque::new();
        for start in starts {
            reference(nodes, "run.starts", start)?;
            if !reachable.insert(start.as_str()) {
                return Err(format!("run.starts: duplicate entry '{start}'"));
            }
            pending.push_back(start.as_str());
        }
        let mut indegree: BTreeMap<_, usize> = nodes.keys().map(|key| (key.as_str(), 0)).collect();
        while let Some(id) = pending.pop_front() {
            let node = &nodes[id];
            let owner = format!("node.{id}");
            if !valid_id(id) {
                return Err(format!("invalid node ID '{id}'"));
            }
            self.require_text("node", id)?;
            self.require_text("node", &format!("{id}.description"))?;
            let boss = matches!(node.kind, NodeKind::Boss { .. });
            if boss != node.next.is_empty() {
                return Err(format!(
                    "{owner}: only a boss may end a route, and a boss has no exits"
                ));
            }
            if let Some(pool) = node.kind.pool() {
                reference(&self.encounters.stage_pools, &owner, pool)?;
                if boss
                    && self.encounters.stage_pools[pool]
                        .iter()
                        .any(|c| self.encounters.stages[&c.stage].reward_pool.is_some())
                {
                    return Err(format!("{owner}: boss stage cannot offer camp rewards"));
                }
            } else {
                let visit = match &node.kind {
                    NodeKind::Rest { visit }
                    | NodeKind::Event { visit }
                    | NodeKind::Shop { visit } => visit,
                    _ => unreachable!(),
                };
                reference(&self.encounters.visits, &owner, visit)?;
                if matches!(node.kind, NodeKind::Shop { .. })
                    && !self.encounters.visits[visit].iter().any(|c| c.exit)
                {
                    return Err(format!("{owner}: a shop needs an unconditional exit"));
                }
            }
            let mut exits = BTreeSet::new();
            for next in &node.next {
                reference(nodes, &owner, next)?;
                if !exits.insert(next) {
                    return Err(format!("{owner}: duplicate exit '{next}'"));
                }
                *indegree
                    .get_mut(next.as_str())
                    .expect("validated successor") += 1;
                if reachable.insert(next.as_str()) {
                    pending.push_back(next);
                }
            }
        }
        if let Some(hidden) = nodes.keys().find(|id| !reachable.contains(id.as_str())) {
            return Err(format!("node.{hidden}: unreachable from run.starts"));
        }

        // Topological order bounds work even if several branches merge. A missed
        // node here is a cycle, not an optional detour.
        pending.extend(indegree.iter().filter(|(_, n)| **n == 0).map(|(id, _)| *id));
        let mut order = Vec::new();
        while let Some(id) = pending.pop_front() {
            order.push(id);
            for next in &nodes[id].next {
                let count = indegree
                    .get_mut(next.as_str())
                    .expect("validated successor");
                *count -= 1;
                if *count == 0 {
                    pending.push_back(next);
                }
            }
        }
        if order.len() != nodes.len() {
            return Err("encounters.nodes: cycle in route".into());
        }
        let mut lengths = BTreeMap::new();
        let mut onward = BTreeMap::new();
        for id in order.into_iter().rev() {
            let node = &nodes[id];
            let best = node.next.iter().max_by_key(|next| lengths[next.as_str()]);
            let count = best.map_or(0usize, |next| lengths[next.as_str()])
                + usize::from(node.kind.pool().is_some());
            if count > u8::MAX as usize {
                return Err(format!("node.{id}: a route exceeds 255 combat encounters"));
            }
            lengths.insert(id, count);
            onward.insert(id, best.map(String::as_str));
        }
        let mut path = Vec::new();
        let mut id = starts
            .iter()
            .max_by_key(|start| lengths[start.as_str()])
            .map(String::as_str);
        while let Some(current) = id {
            if let Some(pool) = nodes[current].kind.pool() {
                let stage = self.encounters.stage_pools[pool]
                    .iter()
                    .find(|c| c.min_battle == 1 && c.min_difficulty == 0)
                    .expect("validated fallback");
                path.push(stage.stage.clone());
            }
            id = onward[current];
        }
        Ok(path)
    }
}
