use aoc_lib::grid::{Grid, Pos};

pub fn solve_part_1(input: &str) -> usize {
    let grid: Vec<_> = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect();

    let mut squares = 0;
    for row_i in 0..grid.len() {
        let row = &grid[row_i];
        for col_i in 0..row.len() {
            let tile = row[col_i];
            if tile == '#' {
                for right_corner_i in (col_i + 1)..row.len() {
                    if row[right_corner_i] == '#' {
                        let side_len = right_corner_i - col_i;
                        let bottom_row_i = row_i + side_len;
                        if grid.len() > bottom_row_i
                            && grid[bottom_row_i][col_i] == '#'
                            && grid[bottom_row_i][right_corner_i] == '#'
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }
    squares
}

pub fn solve_part_2(input: &str) -> usize {
    let grid = input.parse::<Grid<char>>().unwrap();
    let all_trees = grid
        .iter()
        .filter(|p| p.value == '#')
        .map(|p| p.pos)
        .collect::<Vec<_>>();

    let mut squares = 0;
    for corner_1 in all_trees.iter() {
        for corner_2 in all_trees.iter() {
            if corner_1.row() <= corner_2.row() && corner_1.col() < corner_2.col() {
                let row_delta = corner_2.row() - corner_1.row();
                let col_delta = corner_2.col() - corner_1.col();

                let corner_3 = Pos::new(
                    corner_1.row() + col_delta,
                    corner_1.col().wrapping_sub(row_delta),
                );
                let corner_4 = Pos::new(
                    corner_2.row() + col_delta,
                    corner_2.col().wrapping_sub(row_delta),
                );

                if grid.get(corner_3).is_some_and(|&c| c == '#')
                    && grid.get(corner_4).is_some_and(|&c| c == '#')
                {
                    //println!(
                    //    "Found for: {:?} and {:?} -> ({:?}, {:?})",
                    //    corner_1, corner_2, corner_3, corner_4
                    //);
                    squares += 1;
                }
            }
        }
    }
    squares
}

#[cfg(test)]
mod test {
    use crate::prob3::{solve_part_1, solve_part_2};

    #[test]
    fn test_1() {
        assert_eq!(solve_part_1(INPUT), 5);
    }

    #[test]
    fn test_2() {
        //        assert_eq!(
        //            solve_part_2(
        //                ".#...
        //....#
        //.....
        //#....
        //...#."
        //            ),
        //            1
        //        );
        //
        //        assert_eq!(
        //            solve_part_2(
        //                "..#....
        //....#..
        //.#....#
        //...#...
        //#....#.
        //..#....
        //....#.."
        //            ),
        //            6
        //        );

        assert_eq!(
            solve_part_2(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5
        );
    }

    const INPUT: &'static str = "#.#.#
.....
#.#.#
.....
#.#.#";
}
