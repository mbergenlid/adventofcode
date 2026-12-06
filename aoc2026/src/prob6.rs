use std::{collections::HashSet, fmt::Display};

use aoc_lib::graph::{AdjacencyListGraph, DirectedGraph};
use itertools::Itertools;

pub fn solve_part_1(input: &str) -> usize {
    let grid = create_grid(input);
    let size = grid.len();
    assert!(size.trailing_zeros() == 0);
    grid[size / 2][size / 2]
}

pub fn solve_part_2(input: &str) -> Coordinate {
    let grid = create_grid(input);

    for r in &grid {
        println!("{:?}", r);
    }

    let mut part2 = Part2::new(grid);

    for _ in 0..2 {
        for _ in 0..2 {
            for _ in 0..4 {
                if part2.verify() {
                    part2.print();
                    #[cfg(test)]
                    return part2.coordinate_of(7);
                    #[cfg(not(test))]
                    return part2.coordinate_of(2026);
                }
                part2.rotate();
            }
            part2.flip_horizontally();
        }
        part2.flip_vertically();
    }
    todo!()
}

struct Part2 {
    id_1: Coordinate,
    id_2: Coordinate,
    id_3: Coordinate,
    grid: Vec<Vec<usize>>,
}

impl Part2 {
    fn new(grid: Vec<Vec<usize>>) -> Self {
        let size = grid.len();
        let mut id_1 = Coordinate(0, 0);
        let mut id_2 = Coordinate(0, 0);
        let mut id_3 = Coordinate(0, 0);
        for row in 0..size {
            for col in 0..size {
                let value = grid[row][col];
                if value == 1 {
                    id_1 = Coordinate(col as i64, row as i64);
                } else if value == 2 {
                    id_2 = Coordinate(col as i64, row as i64);
                } else if value == 3 {
                    id_3 = Coordinate(col as i64, row as i64);
                }
            }
        }
        Self {
            id_1,
            id_2,
            id_3,
            grid,
        }
    }

    fn rotate(&mut self) {
        let size = self.grid.len();
        self.id_1 = Coordinate(size as i64 - 1 - self.id_1.1, self.id_1.0);
        self.id_2 = Coordinate(size as i64 - 1 - self.id_2.1, self.id_2.0);
        self.id_3 = Coordinate(size as i64 - 1 - self.id_3.1, self.id_3.0);

        let old_grid = self.grid.clone();
        for r in 0..size {
            for c in 0..size {
                self.grid[c][size - 1 - r] = old_grid[r][c];
            }
        }
    }

    fn flip_horizontally(&mut self) {
        let size = self.grid.len();
        self.id_1 = Coordinate(size as i64 - 1 - self.id_1.0, self.id_1.1);
        self.id_2 = Coordinate(size as i64 - 1 - self.id_2.0, self.id_2.1);
        self.id_3 = Coordinate(size as i64 - 1 - self.id_3.0, self.id_3.1);
        let old_grid = self.grid.clone();
        for r in 0..size {
            for c in 0..size {
                self.grid[r][size - 1 - c] = old_grid[r][c];
            }
        }
    }

    fn flip_vertically(&mut self) {
        let size = self.grid.len();
        self.id_1 = Coordinate(self.id_1.0, size as i64 - 1 - self.id_1.1);
        self.id_2 = Coordinate(self.id_2.0, size as i64 - 1 - self.id_2.1);
        self.id_3 = Coordinate(self.id_3.0, size as i64 - 1 - self.id_3.1);
        let old_grid = self.grid.clone();
        for r in 0..size {
            for c in 0..size {
                self.grid[size - 1 - r][c] = old_grid[r][c];
            }
        }
    }

    fn verify(&self) -> bool {
        #[cfg(test)]
        let expected_2 = Coordinate(10, 22);
        #[cfg(test)]
        let expected_3 = Coordinate(12, 20);

        #[cfg(not(test))]
        let expected_2 = Coordinate(29, 59);
        #[cfg(not(test))]
        let expected_3 = Coordinate(56, 35);

        let (delta_x, delta_y) = self.delta_x_y();

        println!("{}, {}, {}", self.id_1, self.id_2, self.id_3);

        if self.id_2.translate(delta_x, delta_y) == expected_2
            && self.id_3.translate(delta_x, delta_y) == expected_3
        {
            return true;
        }

        return false;
    }

    fn delta_x_y(&self) -> (i64, i64) {
        #[cfg(test)]
        let expected_1 = Coordinate(11, 20);

        #[cfg(not(test))]
        let expected_1 = Coordinate(47, 30);
        let delta_x = expected_1.0 - self.id_1.0;
        let delta_y = expected_1.1 - self.id_1.1;

        return (delta_x, delta_y);
    }

    fn print(&self) {
        for r in &self.grid {
            println!("{:?}", r);
        }
    }

    fn coordinate_of(&self, arg: usize) -> Coordinate {
        for r in 0..self.grid.len() {
            for c in 0..self.grid.len() {
                if self.grid[r][c] == arg {
                    let (delta_x, delta_y) = self.delta_x_y();
                    return Coordinate(c as i64, r as i64).translate(delta_x, delta_y);
                }
            }
        }
        panic!("No coordinate found")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coordinate(i64, i64);

impl Coordinate {
    fn translate(&self, delta_x: i64, delta_y: i64) -> Coordinate {
        Coordinate(self.0 + delta_x, self.1 + delta_y)
    }
}

impl Display for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

fn create_grid(input: &str) -> Vec<Vec<usize>> {
    let mut edges = Vec::new();
    for line in input.lines() {
        let (first, list) = line.split("-").collect_tuple().unwrap();
        let first = first.parse::<usize>().unwrap();
        for second in list.split(",") {
            let second = second.parse().unwrap();
            edges.push((first, second));
            edges.push((second, first));
        }
    }
    let graph = AdjacencyListGraph::new(edges);
    let corner = graph
        .nodes()
        .min_by_key(|node| graph.outgoing_edges(node).count())
        .unwrap();

    let mut visited = HashSet::new();
    let size = graph.nodes().count().isqrt();
    let mut grid = vec![vec![0; size]; size];
    visited.insert(*corner);
    grid[0][0] = *corner;
    for col_i in 1..size {
        let left = &grid[0][col_i - 1];
        let (_, next) = graph
            .outgoing_edges(left)
            .find(|(_, n)| !visited.contains(n) && graph.outgoing_edges(n).count() != 4)
            .expect(&format!("No edge neighbour found for {}", col_i));
        visited.insert(*next);
        grid[0][col_i] = *next;
    }
    for row_i in 1..size {
        let up = grid[row_i - 1][0];
        let (_, next) = graph
            .outgoing_edges(&up)
            .find(|(_, n)| !visited.contains(n) && graph.outgoing_edges(n).count() != 4)
            .expect(&format!("No edge neighbour found for {}", up));
        visited.insert(*next);
        grid[row_i][0] = *next;
        for col_i in 1..size {
            let left = grid[row_i][col_i - 1];
            let up = grid[row_i - 1][col_i];
            let (_, next) = graph
                .outgoing_edges(&left)
                .find(|(_, n)| {
                    !visited.contains(n) && graph.outgoing_edges(n).any(|(_, n2)| *n2 == up)
                })
                .expect(&format!("Couldn't find neighbour {} and {}", left, up));
            visited.insert(*next);
            grid[row_i][col_i] = *next;
        }
    }

    return grid;
}

#[cfg(test)]
mod test {
    use crate::prob6::{solve_part_1, solve_part_2, Coordinate};

    #[test]
    fn test_1() {
        assert_eq!(solve_part_1(INPUT), 6);
    }

    #[test]
    fn test_2() {
        assert_eq!(solve_part_2(INPUT), Coordinate(12, 22));
    }

    const INPUT: &'static str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
}
