use std::{collections::HashSet, str::FromStr};

use itertools::Itertools;

pub fn solve_part_1(input: &str) -> usize {
    let commands: Vec<_> = input
        .split(" ")
        .map(|s| s.parse::<Command>().unwrap())
        .collect();

    let mut possible_values = HashSet::new();
    _solve_part_1(Some(3), &mut possible_values, &commands, 0);

    return possible_values.iter().sum();
}

fn _solve_part_1(
    level: Option<u8>,
    values: &mut HashSet<usize>,
    commands: &[Command],
    value: usize,
) {
    if level.is_some_and(|l| l == 0) {
        return;
    }

    for c in commands.iter() {
        let my_value = c.execute(value);
        if my_value > 9999 || my_value == value || values.contains(&my_value) {
            continue;
        }
        values.insert(my_value);
        _solve_part_1(level.map(|l| l - 1), values, commands, my_value);
    }
}

pub fn solve_part_2(input: &str) -> usize {
    let commands: Vec<_> = input
        .split(" ")
        .map(|s| s.parse::<Command>().unwrap())
        .collect();

    let mut possible_values = HashSet::new();
    _solve_part_1(None, &mut possible_values, &commands, 0);

    return possible_values.iter().sum();
}

#[derive(Debug)]
enum Command {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Command {
    fn execute(&self, value: usize) -> usize {
        match self {
            Command::Append(v) => value * 10 + v,
            Command::Multiply(v) => value * v,
            Command::Divide(v) => value / v,
            Command::Replace(from, to) => value.to_string().replace(from, to).parse().unwrap(),
            Command::Oct => format!("{value:o}").parse().unwrap(),
            Command::Bksp => value / 10,
        }
    }
}

impl FromStr for Command {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        let Some('[') = trimmed.chars().next() else {
            return Err(format!("Invalid start: {}, expected [", trimmed));
        };
        let Some(']') = trimmed.chars().last() else {
            return Err(format!("Invalid end: {}, expected ]", trimmed));
        };
        let middle = &trimmed[1..trimmed.len() - 1];
        if middle.starts_with("*") {
            return Ok(Command::Multiply(middle[1..].parse().unwrap()));
        }
        if middle.starts_with("/") {
            return Ok(Command::Divide(middle[1..].parse().unwrap()));
        }
        if middle.contains("->") {
            let (from, to) = middle.split("->").collect_tuple().unwrap();
            return Ok(Command::Replace(from.parse().unwrap(), to.parse().unwrap()));
        }
        if middle == "oct" {
            return Ok(Command::Oct);
        }
        if middle == "bksp" {
            return Ok(Command::Bksp);
        }
        return Ok(Command::Append(middle.parse().unwrap()));
    }
}

#[cfg(test)]
mod test {

    use crate::prob5::{solve_part_1, solve_part_2, Command};

    #[test]
    fn test_command() {
        assert_eq!(Command::Oct.execute(123), 173);
        assert_eq!(Command::Oct.execute(173), 255);

        assert_eq!(Command::Bksp.execute(1), 0);
        assert_eq!(Command::Bksp.execute(26), 2);
    }

    #[test]
    fn test() {
        let commands = [Command::Append(9), Command::Divide(2), Command::Divide(2)];
        let mut value = 0;
        for c in commands {
            value = c.execute(value);
        }
        assert_eq!(value, 2);
    }

    #[test]
    fn test_1() {
        assert_eq!(solve_part_1(INPUT), 4268);
    }

    #[test]
    fn test_2() {
        assert_eq!(solve_part_2(INPUT), 35332647);
    }

    const INPUT: &'static str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
}
