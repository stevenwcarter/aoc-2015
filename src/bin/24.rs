advent_of_code::solution!(24);
use itertools::Itertools;

fn has_subset_sum(weights: &[u64], target: u64) -> bool {
    let target = target as usize;
    let mut reachable = vec![false; target + 1];
    reachable[0] = true;
    for &w in weights {
        let w = w as usize;
        for s in (w..=target).rev() {
            if reachable[s - w] {
                reachable[s] = true;
            }
        }
    }
    reachable[target]
}

fn solve(input: &str, groupings: u64) -> Option<u64> {
    let gifts: Vec<u64> = input
        .trim_end()
        .lines()
        .map(|l| str::parse::<u64>(l).expect("should be a number"))
        .collect();
    let total: u64 = gifts.iter().sum();
    if total % groupings != 0 {
        return None;
    }
    let target = total / groupings;

    (1..=gifts.len()).find_map(|k| {
        gifts
            .iter()
            .copied()
            .combinations(k)
            .filter(|group1| group1.iter().sum::<u64>() == target)
            .filter(|group1| {
                let rest: Vec<u64> = gifts
                    .iter()
                    .copied()
                    .filter(|w| !group1.contains(w))
                    .collect();
                has_subset_sum(&rest, target)
            })
            .map(|group1| group1.iter().product::<u64>())
            .min()
    })
}

pub fn part_one(input: &str) -> Option<u64> {
    solve(input, 3)
}

pub fn part_two(input: &str) -> Option<u64> {
    solve(input, 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(99));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(44));
    }
}
