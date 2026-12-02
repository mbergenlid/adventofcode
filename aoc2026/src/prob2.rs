pub fn solve_part_1(input: &str) -> usize {
    let mut robot = Robot::default();
    for w in input.trim().chars().map(|c| c.try_into().unwrap()) {
        robot.travel_to(&w);
    }
    robot.total_distance
}

pub fn solve_part_2(input: &str) -> usize {
    let mut robot = Robot::default();
    let mut program = input
        .trim()
        .chars()
        .map(|c| c.try_into().unwrap())
        .collect::<Vec<_>>();
    while !program.is_empty() {
        let index = program
            .iter()
            .enumerate()
            .max_by_key(|(_, w)| robot.current.distance_to(w))
            .map(|(index, _)| index)
            .expect("Must be at least one waypoint");
        let next = program.swap_remove(index);

        robot.travel_to(&next);
        dbg!(program.len());
    }
    robot.total_distance
}

#[derive(Default, Debug)]
struct Robot {
    current: Waypoint,
    total_distance: usize,
}
impl Robot {
    fn travel_to(&mut self, w: &Waypoint) {
        let distance = self.current.distance_to(w);
        self.total_distance += distance;
        self.current = *w;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Waypoint {
    Red = 0,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
impl Waypoint {
    fn distance_to(&self, w: &Waypoint) -> usize {
        let self_value = *self as usize;
        let other_value = *w as usize;

        if other_value > self_value {
            other_value - self_value
        } else {
            other_value + 6 - self_value
        }
    }
}

impl Default for Waypoint {
    fn default() -> Self {
        Waypoint::Red
    }
}

impl TryFrom<char> for Waypoint {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(format!("Invalid waypoint {}", value)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::prob2::{solve_part_1, solve_part_2};

    #[test]
    fn test_1() {
        assert_eq!(solve_part_1(INPUT), 16);
    }

    #[test]
    fn test_2() {
        assert_eq!(solve_part_2(INPUT), 0);
    }

    const INPUT: &'static str = "obbvb";
}
