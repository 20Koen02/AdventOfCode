use helper::solved;

const TEST_INPUT: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
const TEST_INPUT_2: &str = "rro??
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
const INPUT: &str = include_str!("in.txt");

fn pattern_length(line: &str) -> usize {
    for k in 1..=line.len() {
        let mut slots = vec![None; k];

        let valid = line
            .chars()
            .enumerate()
            .all(|(i, c)| c == '?' || *slots[i % k].get_or_insert(c) == c);

        if valid {
            return k;
        }
    }

    unreachable!()
}

fn part_one(input: &str) -> usize {
    input.trim().lines().map(pattern_length).sum()
}

fn part_two(input: &str) -> usize {
    let line = input.trim().lines().collect::<String>();
    pattern_length(&line)
}

fn main() {
    assert_eq!(part_one(TEST_INPUT), 16);
    solved!("Day 3 part one {}", part_one(INPUT), 7960);

    assert_eq!(part_two(TEST_INPUT_2), 16);
    solved!("Day 3 part two {}", part_two(INPUT), 1681);
}
