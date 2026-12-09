use log::debug;

#[derive(Debug)]
struct PuzzleInput<'a> {
    seed: &'a str,
    start: usize,
    length: usize,
}

impl<'a> PuzzleInput<'a> {
    pub fn parse(input: &'a str) -> Self {
        let input: Vec<&str> = input
            .trim()
            .lines()
            .map(|l| l.split_once(":").unwrap().1.trim())
            .collect();
        assert_eq!(3, input.len());
        Self {
            seed: input[0],
            start: input[1].parse().unwrap(),
            length: input[2].parse().unwrap(),
        }
    }
}

#[allow(dead_code)] // first version
fn expand(string: &mut String, step: usize) {
    debug!("expanding, string: {string}, step: {step}");
    let pattern = &string[step - 1..step + step - 1];
    debug!("detected pattern: {pattern}");
    string.insert_str(string.len(), &pattern.chars().rev().collect::<String>());
}

pub fn part1(input: &str) -> String {
    //versione 1
    // debug!("debug in part1");
    // let input = PuzzleInput::parse(input);
    // debug!("{input:?}");
    //
    // let mut string = input.seed.to_string();
    // let mut step = 1;
    //
    // while string.len() < input.length + input.start {
    //     expand(&mut string, step);
    //     step += 1;
    // }
    //
    // string[input.start - 1..input.length - 1 + input.start].to_string()
    let input = PuzzleInput::parse(input);

    let start = input.start as u128 - 1;

    (0..input.length)
        .map(|i| get_char(input.seed, start + i as u128))
        .collect()
}

fn isqrt(n: u128) -> u128 {
    if n < 2 {
        return n;
    }

    let mut x = n;
    let mut y = x.div_ceil(2);

    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }

    x
}

fn get_char(seed: &str, mut pos: u128) -> char {
    let seed = seed.as_bytes();
    let len = seed.len() as u128;

    while pos >= len {
        let d = pos - len;

        let n = isqrt(8 * d + 1).div_ceil(2);

        let previous_len = len + n * (n - 1) / 2;

        pos = previous_len + 2 * n - 2 - pos;
    }

    seed[pos as usize] as char
}

pub fn part2(input: &str) -> String {
    let input = PuzzleInput::parse(input);

    let start = input.start as u128 - 1 + 100_000_000_000_000u128;

    (0..input.length)
        .map(|i| get_char(input.seed, start + i as u128))
        .collect()
}

crate::generate_tests!(
    r#"
Seed: abcde
Password start: 60
Password length: 8
"#,
    "dceacbed",
    "edebcaac"
);
