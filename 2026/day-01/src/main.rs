use std::{cmp::Reverse, collections::HashMap};

use helper::solved;

const TEST_INPUT: &str = "57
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
const INPUT: &str = include_str!("in.txt");

fn ranked_product(input: &str, most_common: bool) -> u32 {
    let mut counts = HashMap::new();

    for line in input.trim().lines() {
        let number = line.parse::<u32>().unwrap();
        *counts.entry(number).or_insert(0u32) += 1;
    }

    let mut ranked: Vec<_> = counts.into_iter().collect();
    if most_common {
        ranked.sort_unstable_by_key(|&(number, count)| (Reverse(count), number));
    } else {
        ranked.sort_unstable_by_key(|&(number, count)| (count, number));
    }

    ranked[..3].iter().map(|&(number, _)| number).product()
}

fn part_one(input: &str) -> u32 {
    ranked_product(input, true)
}

fn part_two(input: &str) -> u32 {
    ranked_product(input, false)
}

fn main() {
    assert_eq!(part_one(TEST_INPUT), 186276);
    solved!("Day 1 part one {}", part_one(INPUT), 689672100);

    assert_eq!(part_two(TEST_INPUT), 193050);
    solved!("Day 1 part two {}", part_two(INPUT), 157068288);
}
