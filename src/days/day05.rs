use std::collections::HashSet;

use log::debug;

#[derive(Debug, PartialEq)]
enum Command {
    Oct,
    Bksp,
    A(usize),
    XA(usize),
    DA(usize),
    AtoB(usize, usize),
}

impl Command {
    pub fn execute(&self, input: usize) -> usize {
        match self {
            Command::Oct => {
                let number_oct = format!("{:o}", input);
                number_oct
                    .parse::<usize>()
                    .expect("could not convert from oct")
            }
            Command::Bksp => input / 10,
            Command::A(number) => input * 10 + number,
            Command::XA(number) => input * number,
            Command::DA(number) => input / number,
            Command::AtoB(number, second_number) => {
                let string_representation = input.to_string();
                let replaced_string =
                    string_representation.replace(&number.to_string(), &second_number.to_string());
                replaced_string
                    .parse::<usize>()
                    .expect("could not parse A-B")
            }
        }
    }

    fn parse(input: &str) -> Self {
        let input_clean = &input[1..input.len() - 1];
        if input_clean == "oct" {
            return Command::Oct;
        } else if input_clean == "bksp" {
            return Command::Bksp;
        }

        if input_clean.contains("*") {
            return Command::XA(
                input_clean[1..input_clean.len()]
                    .parse::<usize>()
                    .expect("could not read after *"),
            );
        }

        if input_clean.contains("/") {
            return Command::DA(
                input_clean[1..input_clean.len()]
                    .parse::<usize>()
                    .expect("could not read after /"),
            );
        }

        if input_clean.contains("->") {
            return Command::AtoB(
                input_clean[0..1]
                    .parse::<usize>()
                    .expect("could not parse before ->"),
                input_clean[input_clean.len() - 1..input_clean.len()]
                    .parse::<usize>()
                    .expect("could not parse after ->"),
            );
        }

        Command::A(input_clean.parse::<usize>().expect("could not parse A"))
    }
}

pub fn part1(input: &str) -> String {
    debug!("debug in part1");
    let mut possile_numbers: HashSet<usize> = HashSet::new();
    let commands: Vec<Command> = input.split_whitespace().map(Command::parse).collect();
    debug!("{:#?}", commands);
    for first in &commands {
        for second in &commands {
            for third in &commands {
                possile_numbers.insert(first.execute(second.execute(third.execute(0))));
            }
        }
    }
    debug!("{:?}", possile_numbers);
    possile_numbers.iter().sum::<usize>().to_string()
}

fn explore_tree(already_visited: &mut HashSet<usize>, commands: &Vec<Command>, number: usize) {
    for command in commands {
        let next_number = command.execute(number);
        if next_number > 9999 {
            continue;
        }
        let newly_inserted = already_visited.insert(next_number);
        if newly_inserted {
            explore_tree(already_visited, commands, next_number);
        }
    }
}

pub fn part2(input: &str) -> String {
    debug!("debug in part1");
    let mut possile_numbers: HashSet<usize> = HashSet::new();
    let commands: Vec<Command> = input.split_whitespace().map(Command::parse).collect();
    debug!("{:#?}", commands);
    explore_tree(&mut possile_numbers, &commands, 0);
    debug!("{:?}", possile_numbers);
    possile_numbers.iter().sum::<usize>().to_string()
}

crate::generate_tests!(r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#, "4268", "35332647");
