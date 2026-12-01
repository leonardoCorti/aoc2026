use std::collections::HashMap;

use log::debug;

fn parse_input(input: &str) -> Vec<(u64, usize)> {
    let mut counts = HashMap::<u64, usize>::new();

    for line in input.lines() {
        if let Ok(number) = line.trim().parse::<u64>() {
            *counts.entry(number).or_insert(0) += 1;
        }
    }
    let result: Vec<_> = counts.into_iter().collect();
    result
}

pub fn part1(input: &str) -> String {
    debug!("debug in part1");

    let mut result = parse_input(input);

    result.sort_unstable_by_key(|b| std::cmp::Reverse(b.1));
    result.truncate(3);

    result
        .iter()
        .map(|(number, _count)| number)
        .product::<u64>()
        .to_string()
}

pub fn part2(input: &str) -> String {
    debug!("debug in part1");

    let mut result = parse_input(input);
    result.sort_unstable_by_key(|b| b.1);
    result.truncate(3);

    result
        .iter()
        .map(|(number, _count)| number)
        .product::<u64>()
        .to_string()
}

crate::generate_tests!(
    r#"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#,
    "186276",
    "193050"
);
