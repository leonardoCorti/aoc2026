#![allow(dead_code)]

use std::fmt::Display;

use log::{debug, trace};

#[derive(Debug, PartialEq, Clone)]
struct Board(Vec<Vec<Tile>>);

impl Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.0 {
            for tile in row {
                write!(f, "{tile}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl Board {
    fn height(&self) -> usize {
        self.0.len()
    }

    fn width(&self, row: usize) -> usize {
        self.0.get(row).map_or(0, |r| r.len())
    }

    fn get(&self, row: usize, col: usize) -> Option<Tile> {
        self.0.get(row)?.get(col).copied()
    }

    fn neighbor(&self, row: usize, col: usize, dr: isize, dc: isize) -> Option<Tile> {
        let nr = row as isize + dr;
        let nc = col as isize + dc;

        if nr < 0 || nc < 0 {
            return None;
        }

        self.get(nr as usize, nc as usize)
    }

    fn get_directions(&self, row: usize, col: usize) -> Direction {
        let can_connect = |neighbor: Option<Tile>, opposite: fn(Direction) -> bool| match neighbor {
            None | Some(Tile::Obstacle) => false,
            Some(Tile::Damaged) => true,
            Some(tile) => tile.connections().is_some_and(opposite),
        };

        Direction {
            up: can_connect(self.neighbor(row, col, -1, 0), |d| d.down),
            down: can_connect(self.neighbor(row, col, 1, 0), |d| d.up),
            left: can_connect(self.neighbor(row, col, 0, -1), |d| d.right),
            right: can_connect(self.neighbor(row, col, 0, 1), |d| d.left),
        }
    }

    fn get_required_directions(&self, row: usize, col: usize) -> Direction {
        let requires = |neighbor: Option<Tile>, opposite: fn(Direction) -> bool| match neighbor {
            Some(tile) => tile.connections().is_some_and(opposite),
            None => false,
        };

        Direction {
            up: requires(self.neighbor(row, col, -1, 0), |d| d.down),
            down: requires(self.neighbor(row, col, 1, 0), |d| d.up),
            left: requires(self.neighbor(row, col, 0, -1), |d| d.right),
            right: requires(self.neighbor(row, col, 0, 1), |d| d.left),
        }
    }

    pub fn calculate_cost(original: &Board, reconstructed: &Board) -> usize {
        assert_eq!(
            original.height(),
            reconstructed.height(),
            "Boards must have the same height"
        );

        let mut total = 0;

        for (row, (original_row, reconstructed_row)) in
            original.0.iter().zip(&reconstructed.0).enumerate()
        {
            assert_eq!(
                original_row.len(),
                reconstructed_row.len(),
                "Boards must have the same width"
            );

            for (col, (&original_tile, &reconstructed_tile)) in
                original_row.iter().zip(reconstructed_row).enumerate()
            {
                if original_tile == Tile::Obstacle
                    || reconstructed_tile == Tile::Obstacle
                    || reconstructed_tile == Tile::Damaged
                {
                    continue;
                }

                let cost = reconstructed_tile
                    .cost()
                    .expect("A known trace must have a cost");

                let position_factor = 1 + row + 1000 * col;

                total += cost * position_factor;
            }
        }

        total
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstacle,   // #
    Damaged,    // .
    Vertical,   // |
    Horizontal, // -
    DownRight,  // F
    DownLeft,   // 7
    UpRight,    // L
    UpLeft,     // J
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_char())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Direction {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}

impl Direction {
    fn allows(self, other: Direction) -> bool {
        (!other.up || self.up)
            && (!other.down || self.down)
            && (!other.left || self.left)
            && (!other.right || self.right)
    }

    fn contains(self, other: Direction) -> bool {
        (!other.up || self.up)
            && (!other.down || self.down)
            && (!other.left || self.left)
            && (!other.right || self.right)
    }
}

impl Tile {
    pub const fn connections(self) -> Option<Direction> {
        let (up, down, left, right) = match self {
            Self::Obstacle | Self::Damaged => return None,
            Self::Vertical => (true, true, false, false),
            Self::Horizontal => (false, false, true, true),
            Self::DownRight => (false, true, false, true),
            Self::DownLeft => (false, true, true, false),
            Self::UpRight => (true, false, false, true),
            Self::UpLeft => (true, false, true, false),
        };

        Some(Direction {
            up,
            down,
            left,
            right,
        })
    }

    pub const fn cost(self) -> Option<usize> {
        match self {
            Tile::Obstacle | Tile::Damaged => None,
            Tile::Vertical => Some(2),
            Tile::Horizontal => Some(3),
            Tile::DownRight => Some(5),
            Tile::DownLeft => Some(7),
            Tile::UpRight => Some(11),
            Tile::UpLeft => Some(13),
        }
    }

    pub const fn to_char(self) -> char {
        match self {
            Self::Obstacle => '#',
            Self::Damaged => '.',
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::DownRight => 'F',
            Self::DownLeft => '7',
            Self::UpRight => 'L',
            Self::UpLeft => 'J',
        }
    }
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '#' => Tile::Obstacle,
            '.' => Tile::Damaged,
            '|' => Tile::Vertical,
            '-' => Tile::Horizontal,
            'F' => Tile::DownRight,
            '7' => Tile::DownLeft,
            'L' => Tile::UpRight,
            'J' => Tile::UpLeft,
            _ => panic!("Unknown tile: {}", c),
        }
    }
}

pub fn part1(input: &str) -> String {
    debug!("debug in part1");
    trace!("\n{input}");
    let mut board: Board = Board(
        input
            .lines()
            .map(|l| l.chars().map(Tile::from).collect())
            .collect(),
    );
    let og_board = board.clone();
    debug!("\n{board}");
    while regenerate(&mut board) {
        trace!("\n{board}")
    }
    debug!("\n{board}");
    Board::calculate_cost(&og_board, &board).to_string()
}
fn regenerate(board: &mut Board) -> bool {
    const CANDIDATES: [Tile; 6] = [
        Tile::Vertical,
        Tile::Horizontal,
        Tile::DownRight,
        Tile::DownLeft,
        Tile::UpRight,
        Tile::UpLeft,
    ];

    let mut updates = Vec::new();

    for row in 0..board.height() {
        for col in 0..board.width(row) {
            if board.get(row, col) != Some(Tile::Damaged) {
                continue;
            }

            let available = board.get_directions(row, col);
            let required = board.get_required_directions(row, col);

            let mut valid = CANDIDATES.iter().copied().filter(|tile| {
                let directions = tile.connections().unwrap();

                available.allows(directions) && directions.contains(required)
            });

            let Some(candidate) = valid.next() else {
                continue;
            };

            if valid.next().is_none() {
                updates.push((row, col, candidate));
            }
        }
    }

    if updates.is_empty() {
        return false;
    }

    for (row, col, tile) in updates {
        board.0[row][col] = tile;
    }

    true
}

pub fn part2(input: &str) -> String {
    debug!("debug in part1");
    trace!("\n{input}");
    let mut board: Board = Board(
        input
            .lines()
            .map(|l| l.chars().map(Tile::from).collect())
            .collect(),
    );
    let og_board = board.clone();
    debug!("\n{board}");
    while regenerate(&mut board) {
        trace!("\n{board}")
    }
    debug!("\n{board}");
    debug!(
        "damaged traces left are: {}",
        board
            .0
            .iter()
            .flatten()
            .filter(|c| **c == Tile::Damaged)
            .count()
    );
    Board::calculate_cost(&og_board, &board).to_string()
}

crate::generate_tests!(
    r#"
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"#,
    "1853455",
    "2663193"
);
