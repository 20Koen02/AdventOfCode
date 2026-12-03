use helper::solved;
use std::iter::repeat;

const TEST_INPUT: &str = "obbvb";
const TEST_INPUT_2: &str = "rybryb";
const INPUT: &str = include_str!("in.txt");

fn color_index(color: u8) -> usize {
    match color {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn total_distance(colors: impl Iterator<Item = usize>) -> u32 {
    let mut previous = 0;
    let mut distance = 0;

    for current in colors {
        let steps = if current > previous {
            current - previous
        } else {
            6 - previous + current
        };

        distance += steps as u32;
        previous = current;
    }

    distance
}

fn part_one(input: &str) -> u32 {
    total_distance(input.trim().bytes().map(color_index))
}

fn part_two(input: &str) -> u32 {
    let mut counts = [0; 6];
    for color in input.trim().bytes() {
        counts[color_index(color)] += 1;
    }

    let colors = [0, 5, 4, 3, 2, 1]
        .into_iter()
        .flat_map(|index| repeat(index).take(counts[index]));

    total_distance(colors)
}

fn main() {
    assert_eq!(part_one(TEST_INPUT), 16);
    solved!("Day 2 part one {}", part_one(INPUT), 3270);

    assert_eq!(part_two(TEST_INPUT_2), 32);
    solved!("Day 2 part two {}", part_two(INPUT), 5431);
}
