#![allow(dead_code)]
use std::{collections::VecDeque, fmt::Display};

use log::debug;

#[derive(Debug, PartialEq, Clone)]
struct Region(Vec<Vec<Tile>>);

impl Region {
    pub fn robot_positions(&self) -> Vec<(usize, usize)> {
        self.0
            .iter()
            .enumerate()
            .flat_map(|(row, tiles)| {
                tiles
                    .iter()
                    .enumerate()
                    .filter_map(move |(col, tile)| (*tile == Tile::Robot).then_some((row, col)))
            })
            .collect()
    }

    pub fn bfs(&self, start: (usize, usize)) -> Option<usize> {
        let rows = self.0.len();
        let cols = self.0.first()?.len();

        let mut visited = vec![vec![false; cols]; rows];
        let mut queue = VecDeque::new();

        queue.push_back((start.0, start.1, 0));
        visited[start.0][start.1] = true;

        let directions: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

        while let Some((row, col, distance)) = queue.pop_front() {
            for (dr, dc) in directions {
                let next_row = row as isize + dr;
                let next_col = col as isize + dc;

                // Controllo i limiti della regione
                if next_row < 0
                    || next_col < 0
                    || next_row >= rows as isize
                    || next_col >= cols as isize
                {
                    continue;
                }

                let next_row = next_row as usize;
                let next_col = next_col as usize;

                if visited[next_row][next_col] {
                    continue;
                }

                match self.0[next_row][next_col] {
                    Tile::Shelter => {
                        return Some(distance + 1);
                    }

                    Tile::Path => {
                        visited[next_row][next_col] = true;
                        queue.push_back((next_row, next_col, distance + 1));
                    }

                    _ => continue,
                }
            }
        }

        None
    }
}

impl Display for Region {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_char())
    }
}

impl Tile {
    pub const fn to_char(self) -> char {
        match self {
            Tile::Path => '.',
            Tile::Crystal => '#',
            Tile::Robot => '@',
            Tile::Shelter => 'S',
        }
    }
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Tile::Path,
            '#' => Tile::Crystal,
            '@' => Tile::Robot,
            'S' => Tile::Shelter,
            _ => panic!("Unknown tile: {}", c),
        }
    }
}

pub fn part1(input: &str) -> String {
    debug!("debug in part1");
    input
        .trim()
        .split("\n\n")
        .map(|map| {
            Region(
                map.lines()
                    .map(|line| line.chars().map(Tile::from).collect())
                    .collect(),
            )
        })
        .inspect(|r| debug!("\n{r}"))
        .map(|region| {
            let sum: usize = region
                .robot_positions()
                .iter()
                .filter_map(|&position| region.bfs(position))
                .inspect(|r| debug!("{r}"))
                .sum();
            debug!("region robot distances sum: {sum}");
            sum
        })
        .product::<usize>()
        .to_string()
}

pub fn part2(input: &str) -> String {
    debug!("debug in part2");
    // std::thread::sleep(std::time::Duration::from_secs(1));
    input.len().to_string()
}

crate::generate_tests!(
    r#"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"#,
    "48384",
    "17"
);
