#![allow(dead_code)]

use log::debug;

#[derive(Debug)]
enum Operation {
    Sum(i128),  // acc + number
    Sub(i128),  // acc - number
    Sub2(i128), // number - acc
}

impl Operation {
    pub fn apply(&self, acc: i128) -> i128 {
        match *self {
            Operation::Sum(n) => acc + n,
            Operation::Sub(n) => acc - n,
            Operation::Sub2(n) => n - acc,
        }
    }
}

#[derive(Debug)]
enum Conditional {
    Gt(i128),
    Lt(i128),
}

impl Conditional {
    pub fn check(&self, acc: i128) -> bool {
        match *self {
            Conditional::Gt(n) => acc > n,
            Conditional::Lt(n) => acc < n,
        }
    }
}

#[derive(Debug)]
struct Line {
    op: Operation,
    con: Option<Conditional>,
}

impl Line {
    pub fn parse(input: &str) -> Self {
        let input = &input[6..];

        let (operation, condition) = match input.split_once(" if ") {
            Some((op, con)) => (op, Some(con)),
            None => (input, None),
        };

        let op = if let Some(value) = operation.strip_prefix("acc + ") {
            Operation::Sum(value.parse().unwrap())
        } else if let Some(value) = operation.strip_prefix("acc - ") {
            Operation::Sub(value.parse().unwrap())
        } else if let Some(value) = operation.strip_suffix(" - acc") {
            Operation::Sub2(value.parse().unwrap())
        } else {
            panic!("invalid operations: {operation}")
        };

        let con = condition.map(|condition| {
            if let Some(value) = condition.strip_prefix("acc < ") {
                Conditional::Lt(value.parse().unwrap())
            } else if let Some(value) = condition.strip_prefix("acc > ") {
                Conditional::Gt(value.parse().unwrap())
            } else {
                panic!("invalid condition: {condition}");
            }
        });

        Self { op, con }
    }
}

pub fn part1(input: &str) -> String {
    debug!("debug in part1");
    let operations: Vec<Line> = input.lines().map(Line::parse).collect();
    debug!("{operations:?}");

    let mut acc = 2026;

    for op in operations {
        if op.con.is_none_or(|con| con.check(acc)) {
            acc = op.op.apply(acc);
        }
    }

    acc.to_string()
}

pub fn part2(input: &str) -> String {
    let operations: Vec<Line> = input.lines().map(Line::parse).collect();
    let mut intervals = vec![(2026, 2026)];

    for line in operations.iter().rev() {
        let mut next = Vec::new();

        for (lo, hi) in intervals {
            let (mut a, mut b) = match line.op {
                Operation::Sum(n) => (lo - n, hi - n),
                Operation::Sub(n) => (lo + n, hi + n),
                Operation::Sub2(n) => (n - hi, n - lo),
            };

            match line.con {
                Some(Conditional::Lt(n)) => b = b.min(n - 1),
                Some(Conditional::Gt(n)) => a = a.max(n + 1),
                None => {}
            }

            if a <= b {
                next.push((a, b));
            }

            if let Some(con) = &line.con {
                let (a, b) = match con {
                    Conditional::Lt(n) => (lo.max(*n), hi),
                    Conditional::Gt(n) => (lo, hi.min(*n)),
                };

                if a <= b {
                    next.push((a, b));
                }
            }
        }

        intervals = normalize(next);
    }

    debug!("{intervals:?}");

    intervals
        .iter()
        .map(|(lo, hi)| hi - lo + 1)
        .sum::<i128>()
        .to_string()
}

fn normalize(mut intervals: Vec<(i128, i128)>) -> Vec<(i128, i128)> {
    intervals.sort_unstable();

    let mut result: Vec<(i128, i128)> = Vec::new();

    for (lo, hi) in intervals {
        if let Some(last) = result.last_mut()
            && lo <= last.1 + 1
        {
            last.1 = last.1.max(hi);
        } else {
            result.push((lo, hi));
        }
    }

    result
}

crate::generate_tests!(
    r#"
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"#,
    "3545",
    "40"
);
