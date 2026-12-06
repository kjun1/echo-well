//! Echo Well observations and board rules, independent of time and I/O.

use serde::{Deserialize, Serialize};

pub const WIDTH: usize = 6;
pub const HEIGHT: usize = 12;
pub const SPAWN_X: i32 = 2;

/// Opt-in experimental rules for one game. The default reproduces echo-well/1.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabBuild {
    /// Permit different-center triples along both diagonals as well as the axes.
    pub seams: bool,
    /// Permit identical triples along the axes (never along a diagonal).
    pub triads: bool,
    /// Every third generated pair repeats its top symbol, without skipping a draw.
    pub spool: bool,
}

/// Gravity speeds up by one tick every ten placements, down to four ticks.
pub fn gravity_interval(placed: u64) -> u32 {
    12 - (placed / 10).min(8) as u32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

/// The top stone is at (x, y), measured from the upper-left corner of the well.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piece {
    pub id: u64,
    pub x: i32,
    pub y: i32,
    pub stones: [u8; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub board: Vec<Vec<u8>>,
    pub active: Option<Piece>,
    pub next: [u8; 2],
    pub score: u64,
    pub tick: u64,
    pub placed: u64,
    pub over: bool,
    pub colors: u8,
    pub landing_y: Option<i32>,
    pub interval: u32,
    pub gravity_in: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Locked {
        id: u64,
        x: i32,
        y: i32,
        stones: [u8; 2],
    },
    Clear {
        wave: u32,
        cells: Vec<[usize; 2]>,
        points: u64,
    },
    Spawned {
        id: u64,
    },
    GameOver,
}

/// Local counterfactual: no spawn, clock, score total, or next random draw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LandingPrediction {
    pub board: Vec<Vec<u8>>,
    pub events: Vec<Event>,
    pub points: u64,
}

/// Drop a supplied pair vertically from a candidate position on an observed board.
/// This does not prove the controls can reach the candidate; callers enumerate
/// reachable positions first. No reference to the live game or its RNG is needed.
pub fn predict_landing(
    snapshot: &Snapshot,
    mut piece: Piece,
    build: LabBuild,
) -> Result<LandingPrediction, String> {
    if snapshot.over
        || !(2..=4).contains(&snapshot.colors)
        || snapshot.board.len() != HEIGHT
        || piece
            .stones
            .iter()
            .any(|s| !(1..=snapshot.colors).contains(s))
    {
        return Err("invalid observation or candidate pair".into());
    }
    let mut board = Board::default();
    for (row, observed) in board.0.iter_mut().zip(&snapshot.board) {
        if observed.len() != WIDTH || observed.iter().any(|&s| s > snapshot.colors) {
            return Err("invalid board dimensions or symbols".into());
        }
        row.copy_from_slice(observed);
    }
    if !board.fits(piece.x, piece.y) {
        return Err("candidate pair does not fit the observed board".into());
    }
    piece.y = board.landing(piece);
    let mut events = Vec::new();
    let points = board.lock_and_resolve(piece, build, &mut events);
    Ok(LandingPrediction {
        board: board.0.iter().map(|r| r.to_vec()).collect(),
        events,
        points,
    })
}

#[derive(Default)]
pub(crate) struct Board(pub [[u8; WIDTH]; HEIGHT]);

impl Board {
    pub fn fits(&self, x: i32, y: i32) -> bool {
        (0..WIDTH as i32).contains(&x)
            && (0..HEIGHT as i32 - 1).contains(&y)
            && self.0[y as usize][x as usize] == 0
            && self.0[y as usize + 1][x as usize] == 0
    }

    pub fn landing(&self, piece: Piece) -> i32 {
        let mut y = piece.y;
        while self.fits(piece.x, y + 1) {
            y += 1;
        }
        y
    }

    pub fn legal(&self, piece: Piece, action: Action) -> bool {
        match action {
            Action::Left => self.fits(piece.x - 1, piece.y),
            Action::Right => self.fits(piece.x + 1, piece.y),
            Action::Flip => piece.stones[0] != piece.stones[1],
            _ => true,
        }
    }

    pub fn lock(&mut self, piece: Piece) {
        debug_assert!(self.fits(piece.x, piece.y));
        for (dy, stone) in piece.stones.into_iter().enumerate() {
            self.0[piece.y as usize + dy][piece.x as usize] = stone;
        }
    }

    /// Collect all cells before clearing; intersecting patterns share a single cell.
    fn resonances(&self, build: LabBuild) -> Vec<[usize; 2]> {
        let mut marked = [[false; WIDTH]; HEIGHT];
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let start = self.0[y][x];
                if start == 0 {
                    continue;
                }
                let directions: &[(i32, i32)] = if build.seams {
                    &[(1, 0), (0, 1), (1, 1), (-1, 1)]
                } else {
                    &[(1, 0), (0, 1)]
                };
                for &(dx, dy) in directions {
                    let end_x = x as i32 + 2 * dx;
                    let end_y = y as i32 + 2 * dy;
                    if !(0..WIDTH as i32).contains(&end_x) || end_y >= HEIGHT as i32 {
                        continue;
                    }
                    let mid_x = (x as i32 + dx) as usize;
                    let mid_y = (y as i32 + dy) as usize;
                    let middle = self.0[mid_y][mid_x];
                    let permits_identical = build.triads && (dx == 0 || dy == 0);
                    if start == self.0[end_y as usize][end_x as usize]
                        && middle != 0
                        && (start != middle || permits_identical)
                    {
                        marked[y][x] = true;
                        marked[mid_y][mid_x] = true;
                        marked[end_y as usize][end_x as usize] = true;
                    }
                }
            }
        }
        let mut cells = Vec::new();
        for (y, row) in marked.iter().enumerate() {
            for (x, marked) in row.iter().enumerate() {
                if *marked {
                    cells.push([x, y]);
                }
            }
        }
        cells
    }

    fn compact(&mut self) {
        for x in 0..WIDTH {
            let mut dest = HEIGHT;
            for y in (0..HEIGHT).rev() {
                let stone = self.0[y][x];
                if stone != 0 {
                    dest -= 1;
                    self.0[dest][x] = stone;
                }
            }
            for row in &mut self.0[..dest] {
                row[x] = 0;
            }
        }
    }

    pub fn lock_and_resolve(
        &mut self,
        piece: Piece,
        build: LabBuild,
        events: &mut Vec<Event>,
    ) -> u64 {
        self.lock(piece);
        events.push(Event::Locked {
            id: piece.id,
            x: piece.x,
            y: piece.y,
            stones: piece.stones,
        });
        self.resolve_with(build, events)
    }

    /// Mark all matches on the same board, then remove their union. A wave removes
    /// at least three stones and adds none, regardless of the active predicates.
    pub fn resolve_with(&mut self, build: LabBuild, events: &mut Vec<Event>) -> u64 {
        let mut total = 0;
        for wave in 1.. {
            let cells = self.resonances(build);
            if cells.is_empty() {
                break;
            }
            for &[x, y] in &cells {
                self.0[y][x] = 0;
            }
            let points = 10 * cells.len() as u64 * u64::from(wave);
            total += points;
            events.push(Event::Clear {
                wave,
                cells,
                points,
            });
            self.compact();
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_diagonals_and_a_monochrome_row_are_resolved_as_one_wave() {
        let mut board = Board::default();
        board.0[9][..3].copy_from_slice(&[1, 0, 1]);
        board.0[10][1] = 2;
        board.0[11][..3].copy_from_slice(&[1, 1, 1]);
        for (seams, triads, expected) in [
            (false, false, 0),
            (true, false, 5),
            (false, true, 3),
            (true, true, 6),
        ] {
            let build = LabBuild {
                seams,
                triads,
                ..LabBuild::default()
            };
            assert_eq!(board.resonances(build).len(), expected);
        }
        let both = LabBuild {
            seams: true,
            triads: true,
            spool: false,
        };
        let mut events = Vec::new();
        assert_eq!(board.resolve_with(both, &mut events), 60);
        assert_eq!(
            events,
            [Event::Clear {
                wave: 1,
                points: 60,
                cells: vec![[0, 9], [2, 9], [1, 10], [0, 11], [1, 11], [2, 11]]
            }]
        );

        // Triads never permit a *diagonal* monochrome triple, even with seams.
        board.0[9][0] = 3;
        board.0[10][1] = 3;
        board.0[11][2] = 3;
        assert!(board.resonances(both).is_empty());
    }

    #[test]
    fn corner_and_diagonal_are_not_an_echo() {
        let mut board = Board::default();
        board.0[9][0] = 1;
        board.0[10][1] = 2;
        board.0[11][2] = 1;
        board.0[11][0] = 1; // An empty center does not resonate.
        assert!(board.resonances(LabBuild::default()).is_empty());
        board.0[11][1] = 1; // Three identical stones also stay put.
        assert!(board.resonances(LabBuild::default()).is_empty());
    }

    #[test]
    fn cross_uses_five_unique_cells_and_scores_once() {
        let mut board = Board::default();
        board.0[9][1] = 1;
        board.0[10][..3].copy_from_slice(&[1, 2, 1]);
        board.0[11][1] = 1;
        let mut events = Vec::new();
        assert_eq!(board.resolve_with(LabBuild::default(), &mut events), 50);
        assert_eq!(
            events,
            [Event::Clear {
                wave: 1,
                cells: vec![[1, 9], [0, 10], [1, 10], [2, 10], [1, 11]],
                points: 50
            }]
        );
        assert_eq!(board.0, [[0; WIDTH]; HEIGHT]);
    }

    #[test]
    fn gravity_creates_a_second_wave() {
        // Clearing the bottom-left triple drops stone 3 into a new 3-1-3 pattern.
        let mut board = Board::default();
        board.0[10][2] = 3;
        board.0[11][..5].copy_from_slice(&[1, 2, 1, 1, 3]);
        let mut events = Vec::new();
        assert_eq!(board.resolve_with(LabBuild::default(), &mut events), 90);
        assert_eq!(events.len(), 2);
        assert!(matches!(
            events[1],
            Event::Clear {
                wave: 2,
                points: 60,
                ..
            }
        ));
    }
}
