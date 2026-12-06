use helper::solved;
use std::collections::{HashMap, HashSet};

const TEST_INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
const INPUT: &str = include_str!("in.txt");
const ANCHORS: [(i32, i32); 3] = [(47, 30), (29, 59), (56, 35)];
const TARGET: usize = 2026;

fn parse(input: &str) -> HashMap<usize, Vec<usize>> {
    let mut neighbors = HashMap::<_, Vec<_>>::new();
    for line in input.lines() {
        let (a, rest) = line.split_once('-').unwrap();
        let a = a.parse().unwrap();
        for b in rest.split(',').map(|b| b.parse().unwrap()) {
            neighbors.entry(a).or_default().push(b);
            neighbors.entry(b).or_default().push(a);
        }
    }
    neighbors
}

fn grid(input: &str) -> Vec<Vec<usize>> {
    let neighbors = parse(input);
    let size = (neighbors.len() as f64).sqrt() as usize;
    let corner = *neighbors.iter().find(|(_, ns)| ns.len() == 2).unwrap().0;
    let mut row = vec![corner];
    let mut used = HashSet::from([corner]);

    while row.len() < size {
        let next = *neighbors[row.last().unwrap()]
            .iter()
            .find(|n| !used.contains(*n) && neighbors[n].len() < 4)
            .unwrap();
        row.push(next);
        used.insert(next);
    }

    let mut grid = vec![row];
    while grid.len() < size {
        let row: Vec<_> = grid
            .last()
            .unwrap()
            .iter()
            .map(|n| *neighbors[n].iter().find(|n| !used.contains(*n)).unwrap())
            .collect();
        used.extend(row.iter().copied());
        grid.push(row);
    }
    grid
}

fn position(grid: &[Vec<usize>], id: usize) -> (i32, i32) {
    let index = grid.iter().flatten().position(|&n| n == id).unwrap();
    let size = grid.len();
    ((index % size) as i32, (index / size) as i32)
}

fn part_one(input: &str) -> usize {
    let grid = grid(input);
    grid[grid.len() / 2][grid.len() / 2]
}

fn part_two(input: &str) -> String {
    let grid = grid(input);
    let (ox, oy) = position(&grid, 1);

    for swap in [false, true] {
        for (sx, sy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let placed = |id| {
                let (x, y) = position(&grid, id);
                let (x, y) = (x - ox, y - oy);
                let (x, y) = if swap { (y, x) } else { (x, y) };
                (ANCHORS[0].0 + sx * x, ANCHORS[0].1 + sy * y)
            };

            if placed(2) == ANCHORS[1] && placed(3) == ANCHORS[2] {
                let (x, y) = placed(TARGET);
                return format!("{x},{y}");
            }
        }
    }
    unreachable!()
}

fn main() {
    assert_eq!(part_one(TEST_INPUT), 6);
    solved!("Day 6 part one {}", part_one(INPUT), 1245);

    solved!("Day 6 part two {}", part_two(INPUT), "39,40");
}
