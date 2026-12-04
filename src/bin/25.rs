advent_of_code::solution!(25);

const SEED: u64 = 20151125;
const MULTIPLIER: u64 = 252533;
const DIVISOR: u64 = 33554393;

fn find_iteration_count(row: u64, col: u64) -> u64 {
    let diagonal = (row + col - 1) as u64;
    let prior_iterations = (diagonal - 1) * diagonal / 2;
    (prior_iterations + col as u64) as u64
}

fn process(input: u64) -> u64 {
    (input * MULTIPLIER) % DIVISOR
}

fn solve(row: u64, col: u64) -> u64 {
    let iterations = find_iteration_count(row, col);
    (0..iterations - 1).fold(SEED, |acc, _| process(acc))
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut parts: Vec<&str> = input.trim_end().split(" ").collect();
    let cols = str::parse::<u64>(&parts.last().expect("no inputs").replace(".", ""))
        .expect("Could not parse");
    parts.reverse();
    let rows = str::parse::<u64>(&parts.get(2).expect("no inputs").replace(",", ""))
        .expect("Could not parse");

    solve(rows, cols).into()
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solver() {
        assert_eq!(solve(2, 1), 31916031);
    }

    #[test]
    #[ignore]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    #[ignore]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
