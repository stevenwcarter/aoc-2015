advent_of_code::solution!(15);

const TEASPOONS: i64 = 100;

/// Each ingredient is `[capacity, durability, flavor, texture, calories]`.
type Ingredient = [i64; 5];

fn parse(input: &str) -> Vec<Ingredient> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let mut props = [0i64; 5];
            let (_, rest) = line.split_once(": ").expect("ingredient name");
            for (slot, part) in props.iter_mut().zip(rest.split(", ")) {
                *slot = part
                    .rsplit_once(' ')
                    .and_then(|(_, n)| n.parse().ok())
                    .expect("property value");
            }
            props
        })
        .collect()
}

fn best(
    ingredients: &[Ingredient],
    remaining: i64,
    totals: [i64; 5],
    calories: Option<i64>,
) -> u64 {
    let Some((first, rest)) = ingredients.split_first() else {
        return 0;
    };
    let add = |amount: i64| {
        let mut t = totals;
        for (t, p) in t.iter_mut().zip(first) {
            *t += p * amount;
        }
        t
    };

    if rest.is_empty() {
        let t = add(remaining);
        if calories.is_some_and(|c| c != t[4]) {
            return 0;
        }
        return t[..4].iter().map(|&v| v.max(0) as u64).product();
    }

    (0..=remaining)
        .map(|amount| best(rest, remaining - amount, add(amount), calories))
        .max()
        .unwrap_or(0)
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(best(&parse(input), TEASPOONS, [0; 5], None))
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(best(&parse(input), TEASPOONS, [0; 5], Some(500)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(62842880));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(57600000));
    }
}
