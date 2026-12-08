use itertools::Itertools;

pub fn solve_part_1(input: &str) -> String {
    let (seed, start, length) = input.lines().collect_tuple().unwrap();
    let seed = &seed["Seed: ".len()..];
    let start = start["Password start: ".len()..].parse::<usize>().unwrap();
    let length = length["Password length: ".len()..]
        .parse::<usize>()
        .unwrap();
    let mut result = seed.to_string();
    for i in 0.. {
        let slice = result[i..=(i + i)].to_string();
        for c in slice.chars().rev() {
            result.push(c);
        }

        if result.len() >= dbg!(start) + dbg!(length) {
            println!("{}", result);
            return result[(start - 1)..(start - 1 + length)].to_string();
        }
    }
    unreachable!()
}

pub fn solve_part_2(_input: &str) -> usize {
    todo!()
}

#[cfg(test)]
mod test {
    use crate::prob8::{solve_part_1, solve_part_2};

    #[test]
    fn test_1() {
        assert_eq!(solve_part_1(INPUT), "dceacbed");
    }

    #[test]
    fn test_2() {
        assert_eq!(solve_part_2(INPUT), 0);
    }

    const INPUT: &'static str = "Seed: abcde
Password start: 60
Password length: 8";
}
