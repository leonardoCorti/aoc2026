use log::debug;

#[derive(Debug)]
struct Map {
    pointer: usize,
    map: Vec<char>,
}

impl Map {
    fn new() -> Self {
        Self {
            pointer: 0,
            map: "roygbv".chars().collect(),
        }
    }

    fn steps(&mut self, next_character: char) -> usize {
        debug!("map: {self:?}, next_character: {next_character}");
        let mut pointer = (self.pointer + 1) % 6;
        let mut steps: usize = 1;

        while &next_character
            != self
                .map
                .get(pointer)
                .expect("using module, should not exit")
        {
            steps += 1;
            pointer = (pointer + 1) % 6;
        }

        if steps > 6 {
            log::error!("{steps} steps!!")
        }
        self.pointer = pointer;
        debug!("now map is {self:?}, steps taken are {steps}");
        steps
    }
}

// the map is roygbv repeted
pub fn part1(input: &str) -> String {
    debug!("debug in part1");
    let program: Vec<char> = input.trim().chars().collect();
    debug!("{program:?}");
    let mut map = Map::new();
    let mut counter: usize = 0;
    for next_character in program {
        counter += map.steps(next_character);
    }
    counter.to_string()
}

pub fn part2(input: &str) -> String {
    debug!("debug in part2");
    let mut frequencies = [0usize; 6];
    for character in input.trim().chars() {
        let i = "roygbv"
            .find(character)
            .expect("did not found program character in map");
        frequencies[i] += 1;
    }
    let mut map = Map::new();
    let mut counter: usize = 0;

    for _ in 0..input.trim().len() {
        let mut best_color = 0;
        let mut best_distance = 0;

        for (i, &frequency) in frequencies.iter().enumerate() {
            if frequency == 0 {
                continue;
            }

            let distance = ((i + 6 - map.pointer - 1) % 6) + 1;
            if distance > best_distance {
                best_distance = distance;
                best_color = i;
            }
        }

        counter += best_distance;
        frequencies[best_color] -= 1;

        map.pointer = best_color;
    }

    counter.to_string()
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
    const EXAMPLE: &str = r#"obbvb"#;
    #[test]
    fn part1_example() {
        init_logger();
        let result = part1(EXAMPLE.trim());
        assert_eq!(result, "16");
    }
    #[test]
    fn part2_example() {
        init_logger();
        let result = part2("rybryb".trim());
        assert_eq!(result, "32");
    }
}
