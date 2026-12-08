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

        if result.len() >= start + length {
            return result[(start - 1)..(start - 1 + length)].to_string();
        }
    }
    unreachable!()
}

pub fn solve_part_2(input: &str) -> String {
    let (seed, start, length) = input.lines().collect_tuple().unwrap();
    let seed = &seed["Seed: ".len()..];
    let start = start["Password start: ".len()..].parse::<usize>().unwrap();
    let length = length["Password length: ".len()..]
        .parse::<usize>()
        .unwrap();

    //        1 2 3    4                  10      12    14 15
    //01234   5 6 7    8  9 10   11 12 13 14   15 16 17 18 19
    //xxxxxxx 0 2,1 :: 4, 3, 2 :: 6, 5, 4, 3 :: 8, 7, 6, 5, 4 :: 10,9,8,7,6,5
    //1 2,2 3,3,3 4,4,4,4
    let start_index = start + 100000000000000 - 1;

    let mut result = String::new();
    for si in start_index..start_index + length {
        let mut index = (si - seed.len() + 1) as u64;

        loop {
            let new_index = lookup(find_n(index), index);
            if new_index < seed.len() {
                result.push(seed.chars().nth(new_index).unwrap());
                break;
            }
            index = (new_index - seed.len()) as u64 + 1;
        }
    }

    return result;

    fn lookup(n: u64, index: u64) -> usize {
        let sum = (n * n + n) / 2;
        assert!(sum >= index);
        let sub_index = (n - (sum - index)) - 1;
        return ((n - 1) * 2 - sub_index) as usize;
    }

    fn find_n(sum: u64) -> u64 {
        let mut total = 0_u64;
        let mut n = 0;
        while total < sum {
            n += 1;
            total += n;
        }
        return n;
    }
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
        //assert_eq!(solve_part_2(INPUT), "dceacbed");
        assert_eq!(solve_part_2(INPUT), "edebcaac");
    }

    const INPUT: &'static str = "Seed: abcde
Password start: 60
Password length: 8";
}
