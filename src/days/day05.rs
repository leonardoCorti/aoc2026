use itertools::iproduct;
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
                let mut number = input;
                let mut result = 0;
                let mut multiplier = 1;
                while number > 0 {
                    result += (number % 8) * multiplier;
                    multiplier *= 10;
                    number /= 8;
                }
                result
            }
            Command::Bksp => input / 10,
            Command::A(number) => input * 10 + number,
            Command::XA(number) => input * number,
            Command::DA(number) => input / number,
            Command::AtoB(from, to) => {
                let mut result = 0;
                let mut divisor = 1;

                let mut remaining = input;

                while remaining > 0 {
                    let digit = remaining % 10;

                    let replacement = if digit == *from { *to } else { digit };

                    result += replacement * divisor;
                    divisor *= 10;
                    remaining /= 10;
                }

                result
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
    let commands: Vec<Command> = input.split_whitespace().map(Command::parse).collect();
    debug!("{:#?}", commands);
    let possile_numbers: HashSet<usize> = iproduct!(&commands, &commands, &commands)
        .map(|(f, s, t)| [f, s, t].into_iter().fold(0, |acc, c| c.execute(acc)))
        .collect();
    debug!("{:?}", possile_numbers);
    possile_numbers.iter().sum::<usize>().to_string()
}

fn explore_tree(already_visited: &mut [bool; 10_000], commands: &[Command], number: usize) {
    for command in commands {
        let next_number = command.execute(number);
        if next_number > 9999 || already_visited[next_number] {
            continue;
        }
        already_visited[next_number] = true;
        explore_tree(already_visited, commands, next_number);
    }
}

pub fn part2(input: &str) -> String {
    debug!("debug in part1");
    let mut possile_numbers = [false; 10_000];
    let commands: Vec<Command> = input.split_whitespace().map(Command::parse).collect();
    debug!("{:#?}", commands);
    explore_tree(&mut possile_numbers, &commands, 0);
    debug!("{:?}", possile_numbers);
    possile_numbers
        .iter()
        .enumerate()
        .filter(|(_, visited)| **visited)
        .map(|(number, _)| number)
        .sum::<usize>()
        .to_string()
}

crate::generate_tests!(r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#, "4268", "35332647");
