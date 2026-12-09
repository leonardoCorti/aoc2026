use std::{
    collections::{HashMap, VecDeque},
    fmt::format,
};

use log::debug;

fn input_to_graph(input: &str) -> HashMap<usize, Vec<usize>> {
    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();

    input.lines().for_each(|l| {
        let (node_str, neighboors_str) = l.split_once("-").expect("invalid input");

        let node = node_str
            .parse::<usize>()
            .expect("could not parse node number");
        let neighbors: Vec<usize> = neighboors_str
            .split(",")
            .map(|n| n.parse::<usize>().expect("could not parse node number"))
            .collect();

        for neighbor in neighbors {
            connections.entry(node).or_default().push(neighbor);
            connections.entry(neighbor).or_default().push(node);
        }
    });
    connections
}

fn bfs(graph: &HashMap<usize, Vec<usize>>, start: usize) -> HashMap<usize, usize> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    distances.insert(start, 0);
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        let distance = distances[&node];

        for &neighbor in &graph[&node] {
            if let std::collections::hash_map::Entry::Vacant(entry) = distances.entry(neighbor) {
                entry.insert(distance + 1);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

pub fn part1(input: &str) -> String {
    debug!("debug in part1");
    let connections = input_to_graph(input);
    debug!("{connections:?}");

    let corners: Vec<usize> = connections
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(n, _)| *n)
        .collect();
    assert_eq!(corners.len(), 4);

    let distances: Vec<_> = corners
        .iter()
        .map(|&corner| bfs(&connections, corner))
        .collect();

    let center: Vec<usize> = connections
        .keys()
        .copied()
        .filter(|node| {
            let Some(&distance) = distances[0].get(node) else {
                return false;
            };

            distances.iter().all(|d| d.get(node) == Some(&distance))
        })
        .collect();

    center[0].to_string()
}

fn trilaterazione(
    a: (f64, f64),
    b: (f64, f64),
    c: (f64, f64),
    r1: f64,
    r2: f64,
    r3: f64,
) -> Option<(f64, f64)> {
    let (x1, y1) = a;
    let (x2, y2) = b;
    let (x3, y3) = c;

    // Matrice del sistema
    let m11 = 2.0 * (x2 - x1);
    let m12 = 2.0 * (y2 - y1);
    let m21 = 2.0 * (x3 - x1);
    let m22 = 2.0 * (y3 - y1);

    // Termine noto
    let b1 = r1.powi(2) - r2.powi(2) + x2.powi(2) - x1.powi(2) + y2.powi(2) - y1.powi(2);

    let b2 = r1.powi(2) - r3.powi(2) + x3.powi(2) - x1.powi(2) + y3.powi(2) - y1.powi(2);

    // Determinante
    let det = m11 * m22 - m12 * m21;

    if det.abs() < 1e-10 {
        return None; // Punti allineati o quasi
    }

    // Risoluzione del sistema 2x2
    let x = (b1 * m22 - m12 * b2) / det;
    let y = (m11 * b2 - b1 * m21) / det;

    Some((x, y))
}

pub fn part2(input: &str) -> String {
    debug!("debug in part2");
    let connections = input_to_graph(input);
    debug!("{connections:?}");

    let max = connections.keys().max_by(|a, b| a.cmp(b)).unwrap();
    debug!("max is : {max}");

    let distances_1 = bfs(&connections, 1);
    let distances_2 = bfs(&connections, 2);
    let distances_3 = bfs(&connections, 3);
    let r1 = distances_1.get(&2026).unwrap();
    let r2 = distances_2.get(&2026).unwrap();
    let r3 = distances_3.get(&2026).unwrap();
    let result = trilaterazione(
        (47.0, 30.0),
        (29.0, 59.0),
        (56.0, 35.0),
        *r1 as f64,
        *r2 as f64,
        *r3 as f64,
    );

    format!("{},{}", result.unwrap().0, result.unwrap().1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Once;
    static INIT: Once = Once::new();
    fn init_logger() {
        INIT.call_once(|| {
            env_logger::builder().is_test(true).try_init().ok();
        });
    }
    const EXAMPLE: &str = r#"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#;
    #[test]
    fn part1_example() {
        init_logger();
        let result = part1(EXAMPLE.trim());
        assert_eq!(result, "6");
    }
    #[test]
    fn part2_example() {
        init_logger();
        let result = part2(EXAMPLE.trim());
        assert_eq!(result, "17");
    }
}
