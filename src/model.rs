//! Public combat observations and pure rules for locking and resolving cloth tiles.

use serde::{Deserialize, Serialize};

pub const WIDTH: usize = 6;
pub const HEIGHT: usize = 12;
pub const SPAWN_X: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Left,
    Right,
    Flip,
    SoftDrop,
    HardDrop,
    Wait,
}

impl Action {
    pub const ALL: [Self; 6] = [
        Self::Left,
        Self::Right,
        Self::Flip,
        Self::SoftDrop,
        Self::HardDrop,
        Self::Wait,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Map,
    Shop,
    Rest,
    Event,
    Playing,
    Reward,
    Won,
    Lost,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    #[default]
    Column,
    Row,
}

impl Shape {
    fn offset(self) -> (i32, i32) {
        match self {
            Self::Column => (0, 1),
            Self::Row => (1, 0),
        }
    }
}

/// An inventory ID identifies the same entry across repeated draws or a rebind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub pattern: String,
    pub shape: Shape,
    pub power: u8,
    pub id: u32,
    pub tiles: [u8; 2],
}

/// The pair's top tile is at (x,y). Its draw ID is unique within the campaign.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piece {
    pub shape: Shape,
    pub power: u8,
    pub id: u64,
    pub entry_id: u32,
    pub x: i32,
    pub y: i32,
    pub tiles: [u8; 2],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Intent {
    pub id: String,
    pub name: String,
    pub damage: u32,
    pub cut_interrupt: bool,
    pub in_pairs: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    pub grant: Option<RelicView>,
    pub icon: String,
    pub id: String,
    pub name: String,
    pub description: String,
    pub deck_after: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FightResult {
    pub battle: u8,
    pub enemy: String,
    pub placed: u64,
    pub hp: u32,
    pub won: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbilityView {
    pub banks_catch: bool,
    pub id: String,
    pub name: String,
    pub description: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelicView {
    pub style: String,
    pub requires: Option<String>,
    pub id: String,
    pub name: String,
    pub description: String,
    pub bank: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileView {
    pub effect: crate::content::TileEffect,
    pub id: String,
    pub code: u8,
    pub name: String,
    pub verb: String,
    pub icon: String,
    pub color: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoadoutView {
    pub hero_unlock_after_runs: u32,
    pub puzzle_name: String,
    pub match_size: u8,
    pub unlock_after_runs: u32,
    pub relics: Vec<RelicView>,
    pub id: String,
    pub name: String,
    pub description: String,
    pub hero_id: String,
    pub hero_name: String,
    pub hero_actor: String,
    pub hero_tint: String,
    pub deck_id: String,
    pub deck_name: String,
    pub max_hp: u32,
    pub guard_cap: u32,
    pub start_coins: u32,
    pub deck: Vec<Entry>,
    pub abilities: Vec<AbilityView>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunView {
    pub id: String,
    pub name: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeView {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub description: String,
    pub next: Vec<String>,
    pub visited: bool,
    pub reachable: bool,
    pub available: bool,
    pub coins: u32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisitView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub cost: u32,
    pub hp_cost: u32,
    pub heal: u32,
    pub coins: u32,
    pub enabled: bool,
    pub purchased: bool,
    pub exit: bool,
    pub offer: Option<Offer>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisitResult {
    pub node: String,
    pub choice: String,
    pub name: String,
    pub deck_edit: Option<String>,
    pub hp_delta: i64,
    pub coin_delta: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub puzzle_name: String,
    pub match_size: u8,
    pub loadout_id: String,
    pub loadouts: Vec<LoadoutView>,
    pub coins: u32,
    pub map_nodes: Vec<NodeView>,
    pub node_id: Option<String>,
    pub visit_choices: Vec<VisitView>,
    pub visit_log: Vec<VisitResult>,
    pub runs: Vec<RunView>,
    pub run_id: String,
    pub run_name: String,
    pub deck_name: String,
    pub hero_tint: String,
    pub deck_id: String,
    pub front_count: u8,
    pub stage_id: String,
    pub stage_name: String,
    pub hero_id: String,
    pub hero_name: String,
    pub hero_actor: String,
    pub enemy_id: String,
    pub enemy_actor: String,
    pub enemy_tint: String,
    pub tiles: Vec<TileView>,
    pub abilities: Vec<AbilityView>,
    pub cues: std::collections::BTreeMap<String, String>,
    pub board: Vec<Vec<u8>>,
    pub active: Option<Piece>,
    pub next: Option<Entry>,
    pub landing_y: Option<i32>,
    pub tick: u64,
    pub placed: u64,
    pub interval: u32,
    pub gravity_in: u32,
    pub battle: u8,
    pub phase: Phase,
    pub hp: u32,
    pub max_hp: u32,
    pub guard: u32,
    pub catch_ready: bool,
    pub charged_relics: Vec<String>,
    pub relics: Vec<RelicView>,
    pub enemy: String,
    pub enemy_hp: u32,
    pub enemy_max_hp: u32,
    pub intent: Intent,
    pub deck: Vec<Entry>,
    pub remaining: u32,
    pub offers: Vec<Offer>,
    pub summary: Vec<FightResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Locked {
        id: u64,
        entry_id: u32,
        shape: Shape,
        x: i32,
        y: i32,
        tiles: [u8; 2],
    },
    Clear {
        wave: u32,
        cells: Vec<[usize; 2]>,
        tiles: Vec<u8>,
    },
    Effect {
        source: String,
        target: String,
        kind: String,
        wave: u32,
        amount: u32,
    },
    Spawned {
        id: u64,
    },
    BattleEnd {
        won: bool,
        reason: String,
    },
}

#[derive(Default)]
pub(crate) struct Board(pub [[u8; WIDTH]; HEIGHT]);

pub(crate) struct ClearedWave {
    pub cells: Vec<[usize; 2]>,
    pub tiles: Vec<u8>,
    pub corners: Vec<u8>,
    pub verticals: Vec<u8>,
    pub horizontals: Vec<u8>,
}

impl Board {
    pub fn rows(&self) -> Vec<Vec<u8>> {
        self.0.iter().map(|r| r.to_vec()).collect()
    }

    pub fn fits(&self, x: i32, y: i32, shape: Shape) -> bool {
        let (dx, dy) = shape.offset();
        [(x, y), (x + dx, y + dy)].into_iter().all(|(x, y)| {
            (0..WIDTH as i32).contains(&x)
                && (0..HEIGHT as i32).contains(&y)
                && self.0[y as usize][x as usize] == 0
        })
    }

    pub fn landing(&self, piece: Piece) -> i32 {
        let mut y = piece.y;
        while self.fits(piece.x, y + 1, piece.shape) {
            y += 1;
        }
        y
    }

    pub fn legal(&self, piece: Piece, action: Action) -> bool {
        match action {
            Action::Left => self.fits(piece.x - 1, piece.y, piece.shape),
            Action::Right => self.fits(piece.x + 1, piece.y, piece.shape),
            Action::Flip => piece.tiles[0] != piece.tiles[1],
            _ => true,
        }
    }

    pub fn lock(&mut self, piece: Piece) {
        debug_assert!(self.fits(piece.x, piece.y, piece.shape));
        let (dx, dy) = piece.shape.offset();
        self.0[piece.y as usize][piece.x as usize] = piece.tiles[0];
        self.0[(piece.y + dy) as usize][(piece.x + dx) as usize] = piece.tiles[1];
        // A row straddling an uneven stack splits on lock, before the first match.
        if piece.shape == Shape::Row {
            self.compact();
        }
    }

    /// Mark connected components before clearing anything. Output is row-major so
    /// multiple components and branching groups have a stable, unique cell order.
    fn clearable(&self, match_size: u8) -> Vec<[usize; 2]> {
        let mut seen = [[false; WIDTH]; HEIGHT];
        let mut marked = [[false; WIDTH]; HEIGHT];
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let tile = self.0[y][x];
                if tile == 0 || seen[y][x] {
                    continue;
                }
                seen[y][x] = true;
                let mut group = vec![[x, y]];
                let mut index = 0;
                while index < group.len() {
                    let [cx, cy] = group[index];
                    index += 1;
                    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                        let nx = cx as i32 + dx;
                        let ny = cy as i32 + dy;
                        if !(0..WIDTH as i32).contains(&nx) || !(0..HEIGHT as i32).contains(&ny) {
                            continue;
                        }
                        let (nx, ny) = (nx as usize, ny as usize);
                        if !seen[ny][nx] && self.0[ny][nx] == tile {
                            seen[ny][nx] = true;
                            group.push([nx, ny]);
                        }
                    }
                }
                if group.len() >= usize::from(match_size) {
                    for [gx, gy] in group {
                        marked[gy][gx] = true;
                    }
                }
            }
        }
        let mut result = Vec::new();
        for (y, row) in marked.iter().enumerate() {
            for (x, &clear) in row.iter().enumerate() {
                if clear {
                    result.push([x, y]);
                }
            }
        }
        result
    }

    fn compact(&mut self) {
        for x in 0..WIDTH {
            let mut dest = HEIGHT;
            for y in (0..HEIGHT).rev() {
                let tile = self.0[y][x];
                if tile != 0 {
                    dest -= 1;
                    self.0[dest][x] = tile;
                }
            }
            for row in &mut self.0[..dest] {
                row[x] = 0;
            }
        }
    }

    /// Consume one wave; resolution terminates because it adds no tiles and
    /// every nonempty wave removes tiles.
    pub fn clear_wave(&mut self, match_size: u8) -> Option<ClearedWave> {
        let cells = self.clearable(match_size);
        if cells.is_empty() {
            return None;
        }
        // Inspect the intact board: after compaction these coordinates can refer to other tiles.
        let mut corners = Vec::new();
        let mut verticals = Vec::new();
        let mut horizontals = Vec::new();
        for &[x, y] in &cells {
            let code = self.0[y][x];
            let left = x > 0 && self.0[y][x - 1] == code;
            let right = x + 1 < WIDTH && self.0[y][x + 1] == code;
            let up = y > 0 && self.0[y - 1][x] == code;
            let down = y + 1 < HEIGHT && self.0[y + 1][x] == code;
            if (left || right) && (up || down) {
                corners.push(code);
            }
            if left && right {
                horizontals.push(code);
            }
            if up && down {
                verticals.push(code);
            }
        }
        let tiles = cells
            .iter()
            .map(|&[x, y]| std::mem::take(&mut self.0[y][x]))
            .collect();
        self.compact();
        Some(ClearedWave {
            cells,
            tiles,
            corners,
            verticals,
            horizontals,
        })
    }
}
