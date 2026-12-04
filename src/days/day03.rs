use log::debug;
use std::collections::HashSet;

pub fn part1(input: &str) -> String {
    debug!("debug in part1");
    let map: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    debug!("map is: {map:#?}");
    let mut counter = 0;
    let len = map.len();
    (0..len).for_each(|x| {
        debug!("entering at x:{x}");
        (0..len).for_each(|y| {
            debug!("entering at y:{y}");
            if '#' == map[x][y] {
                debug!("inspecting x:{x},y:{y}");
                debug!("found #");
                let mut d = 1;
                while (y + d < len) && (x + d < len) {
                    if map[x + d][y] == '#' && map[x][y + d] == '#' && map[x + d][y + d] == '#' {
                        debug!("a square is at x:{x},y:{y} distance {d}");
                        counter += 1;
                    }
                    d += 1;
                }
            }
        });
    });
    counter.to_string()
}

pub fn part2(input: &str) -> String {
    debug!("debug in part2");

    let map: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();

    let height = map.len();

    if height == 0 {
        return "0".to_string();
    }

    let width = map[0].len();

    let mut squares: HashSet<[(isize, isize); 4]> = HashSet::new();

    let max_delta = height.max(width) as isize - 1;

    for x in 0..height {
        for y in 0..width {
            if map[x][y] != '#' {
                continue;
            }

            let x = x as isize;
            let y = y as isize;

            for dx in -max_delta..=max_delta {
                for dy in -max_delta..=max_delta {
                    if dx == 0 && dy == 0 {
                        continue;
                    }

                    // First vertex
                    let a = (x, y);

                    // Second vertex
                    let b = (x + dx, y + dy);

                    // Third vertex (90 degree rotation)
                    let c = (x - dy, y + dx);

                    // Fourth vertex
                    let d = (x + dx - dy, y + dy + dx);

                    let vertices = [a, b, c, d];

                    let valid = vertices.iter().all(|&(row, col)| {
                        row >= 0
                            && col >= 0
                            && row < height as isize
                            && col < width as isize
                            && map[row as usize][col as usize] == '#'
                    });

                    if valid {
                        let mut square = vertices;
                        square.sort_unstable();

                        squares.insert(square);
                    }
                }
            }
        }
    }

    squares.len().to_string()
}

crate::generate_tests!(
    r#"
#####
#####
#####
#####
#####
"#,
    "30",
    "196"
);
