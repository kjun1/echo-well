//! Authoring types and validation for the directed travel map.

use super::{Content, reference, valid_id};
use schemars::JsonSchema;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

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
    Battle { stage: String, coins: u32 },
    Elite { stage: String, coins: u32 },
    Boss { stage: String, coins: u32 },
    Shop { choices: Vec<VisitChoice> },
    Rest { choices: Vec<VisitChoice> },
    Event { choices: Vec<VisitChoice> },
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
}

impl NodeKind {
    pub fn stage(&self) -> Option<&str> {
        match self {
            Self::Battle { stage, .. } | Self::Elite { stage, .. } | Self::Boss { stage, .. } => {
                Some(stage)
            }
            _ => None,
        }
    }
}

impl Content {
    /// Check every route and compute a longest combat path for stage previews.
    pub(super) fn validate_routes(&self) -> Result<Vec<String>, String> {
        let nodes = &self.encounters.nodes;
        let starts = &self.rules.run.starts;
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
            self.require_text("node", &format!("{id}.description"))?;
            let boss = matches!(node.kind, NodeKind::Boss { .. });
            if boss != node.next.is_empty() {
                return Err(format!(
                    "{owner}: only a boss may end a route, and a boss has no exits"
                ));
            }
            if let Some(stage_id) = node.kind.stage() {
                reference(&self.encounters.stages, &owner, stage_id)?;
                if boss && !self.encounters.stages[stage_id].rewards.is_empty() {
                    return Err(format!("{owner}: boss stage cannot offer camp rewards"));
                }
            } else {
                let choices = match &node.kind {
                    NodeKind::Rest { choices }
                    | NodeKind::Event { choices }
                    | NodeKind::Shop { choices } => choices,
                    _ => unreachable!(),
                };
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
                }
                if !choices
                    .iter()
                    .any(|c| c.cost == 0 && c.hp_cost == 0 && c.reward.is_none() && c.coins == 0)
                {
                    return Err(format!(
                        "{owner}: provide an unconditional exit for a visitor without coins or spare HP"
                    ));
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
                + usize::from(node.kind.stage().is_some());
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
            if let Some(stage) = nodes[current].kind.stage() {
                path.push(stage.to_owned());
            }
            id = onward[current];
        }
        Ok(path)
    }
}
