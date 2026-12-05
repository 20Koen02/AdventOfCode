use helper::solved;

const INPUT: &str = include_str!("in.txt");

fn part_one(input: &str) -> u32 {
    let lines = input.lines().map(str::as_bytes).collect::<Vec<_>>();

    let mut squares = 0;

    for (i, line) in lines.iter().enumerate() {
        for (j, &c) in line.iter().enumerate() {
            if c == b'#' {
                for (k, &pair) in line.iter().enumerate().skip(j + 1) {
                    if pair == b'#' {
                        let distance = k - j;
                        if i + distance >= lines.len() {
                            continue;
                        }
                        let bottom_edge = lines[i + distance];
                        if bottom_edge.get(j) == Some(&b'#') && bottom_edge.get(k) == Some(&b'#') {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    squares
}

fn part_two(input: &str) -> u32 {
    let lines = input.lines().map(str::as_bytes).collect::<Vec<_>>();

    let mut squares = 0;

    for (row1, line) in lines.iter().enumerate() {
        for (col1, &first_cell) in line.iter().enumerate() {
            if first_cell == b'#' {
                // Exactly one clockwise edge of each square moves right without moving up.
                for (row2, second_line) in lines.iter().enumerate().skip(row1) {
                    for (col2, &second_cell) in second_line.iter().enumerate().skip(col1 + 1) {
                        if second_cell == b'#' {
                            let down = col2 - col1;
                            let left = row2 - row1;

                            let bottom_left_row = row1 + down;
                            if bottom_left_row >= lines.len() || col1 < left {
                                continue;
                            }

                            let bottom_left_col = col1 - left;
                            if lines[bottom_left_row].get(bottom_left_col) != Some(&b'#') {
                                continue;
                            }

                            let bottom_right_row = row2 + down;
                            if bottom_right_row >= lines.len() {
                                continue;
                            }

                            let bottom_right_col = col2 - left;
                            if lines[bottom_right_row].get(bottom_right_col) != Some(&b'#') {
                                continue;
                            }

                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    squares
}

fn main() {
    solved!("Day 3 part one {}", part_one(INPUT), 283);
    solved!("Day 3 part two {}", part_two(INPUT), 947);
}
