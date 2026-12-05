use helper::solved;
use itertools::Itertools;
use std::{
    collections::{HashSet, VecDeque},
    iter::repeat_n,
};

const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
const INPUT: &str = include_str!("in.txt");

#[derive(Debug)]
enum Button {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn parse(token: &str) -> Self {
        let value = token.trim_matches(['[', ']']);

        match value {
            "oct" => Self::Oct,
            "bksp" => Self::Bksp,
            s if s.starts_with('*') => Self::Mul(s[1..].parse().unwrap()),
            s if s.starts_with('/') => Self::Div(s[1..].parse().unwrap()),
            s if s.contains("->") => {
                let (from, to) = s.split_once("->").unwrap();
                Self::Replace(
                    from.parse::<usize>().unwrap().to_string(),
                    to.parse::<usize>().unwrap().to_string(),
                )
            }
            s => Self::Append(s.parse().unwrap()),
        }
    }

    fn apply(&self, value: usize) -> usize {
        let result = match self {
            Self::Append(a) => value * 10 + a,
            Self::Mul(a) => value * a,
            Self::Div(a) => value / a,
            Self::Replace(from, to) => value.to_string().replace(from, to).parse().unwrap(),
            Self::Oct => format!("{value:o}").parse().unwrap(),
            Self::Bksp => value / 10,
        };
        if result > 9999 { value } else { result }
    }
}

// Enumeration
fn part_one(input: &str) -> usize {
    let buttons = input.split_whitespace().map(Button::parse).collect_vec();
    let mut reachable = HashSet::from([0]);

    for length in 1..=3 {
        for presses in repeat_n(buttons.iter(), length).multi_cartesian_product() {
            let value = presses
                .into_iter()
                .fold(0, |value, button| button.apply(value));
            reachable.insert(value);
        }
    }

    reachable.into_iter().sum()
}

// BFS
fn part_two(input: &str) -> usize {
    let buttons = input.split_whitespace().map(Button::parse).collect_vec();
    let mut visited = [false; 10000]; // 0-9999
    visited[0] = true;
    let mut queue = VecDeque::from([0]);
    let mut sum = 0;

    while let Some(value) = queue.pop_front() {
        for button in &buttons {
            let next = button.apply(value);
            if !visited[next] {
                visited[next] = true;
                sum += next;
                queue.push_back(next);
            }
        }
    }

    sum
}

fn main() {
    assert_eq!(part_one(TEST_INPUT), 4268);
    solved!("Day 5 part one {}", part_one(INPUT), 23691);

    assert_eq!(part_two(TEST_INPUT), 35332647);
    solved!("Day 5 part two {}", part_two(INPUT), 41317490);
}
