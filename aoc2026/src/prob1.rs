use std::cmp::Ordering;

use itertools::Itertools;

pub fn solve_part_1(input: &str) -> usize {
    solve(input, |v1, v2| v1.cmp(v2).reverse())
}

pub fn solve_part_2(input: &str) -> usize {
    solve(input, usize::cmp)
}

//fn reverse<F>(mut cmp: F) -> Ordering where F: FnMut(&usize, &usize) {
//    cmp.rev
//}

fn solve<F>(input: &str, mut cmp: F) -> usize
where
    F: FnMut(&usize, &usize) -> Ordering,
{
    let counts = input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .counts();

    return counts
        .iter()
        .sorted_by(|(_, v1), (_, v2)| cmp(v1, v2))
        .map(|(k, _)| k)
        .take(3)
        .product();
}

#[cfg(test)]
mod test {
    use crate::prob1::{solve_part_1, solve_part_2};

    #[test]
    fn test_1() {
        assert_eq!(solve_part_1(INPUT), 186276);
    }

    #[test]
    fn test_2() {
        assert_eq!(solve_part_2(INPUT), 193050);
    }

    const INPUT: &'static str = "57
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
76";
}
