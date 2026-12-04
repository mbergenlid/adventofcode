pub fn solve_part_1(input: &str) -> usize {
    input.trim().lines().map(|line| solve_bar_code(line)).sum()
}

fn solve_bar_code(input: &str) -> usize {
    for count in 1..(input.len() + 1) {
        if possible_with(count, input) {
            return count;
        }
    }
    println!("No solution found: {}", input);
    unreachable!()
}

fn possible_with(count: usize, input: &str) -> bool {
    for i in 0..count {
        let mut c = input.chars().nth(i).expect("Range already checked");
        let mut next_i = i;
        loop {
            next_i += count;
            if next_i >= input.len() {
                //Success
                break;
            }
            let next_char = input.chars().nth(next_i).expect("Range already checked");
            if c == '?' {
                c = next_char;
            }

            if next_char == c || next_char == '?' {
                //Try next
                continue;
            } else {
                return false;
            }
        }
    }
    return true;
}

pub fn solve_part_2(input: &str) -> usize {
    let single_line = input.trim().replace("\n", "");
    solve_bar_code(&single_line)
}

#[cfg(test)]
mod test {
    use crate::prob4::{solve_bar_code, solve_part_1, solve_part_2};

    #[test]
    fn test_1() {
        assert_eq!(solve_bar_code("?rv"), 2);
        assert_eq!(solve_bar_code("o??v???y"), 5);
        assert_eq!(solve_bar_code("??bg?v??"), 4);
        assert_eq!(solve_part_1(INPUT), 16);
    }

    #[test]
    fn test_2() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(solve_part_2(input), 16);
    }

    const INPUT: &'static str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
}
