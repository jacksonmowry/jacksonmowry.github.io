use itertools::Itertools;

const INPUT: &str = include_str!("../.part1.input");

fn main() {
    // println!("part1: {}", part1(INPUT));
    // println!("part2: {}", part2(INPUT));
    println!("{:?}", solve(INPUT));
}

fn part1(input: &str) -> usize {
    let map = input
        .trim()
        .lines()
        .map(|line| {
            line.as_bytes()
                .iter()
                .map(|c| *c == b'#')
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let rows = map.len();
    let cols = map[0].len();

    let mut count = 0usize;
    // A square cannot start in the last row or column
    for y1 in 0..rows - 1 {
        for x1 in 0..cols - 1 {
            if !map[y1][x1] {
                continue;
            }

            // An unbounded range is fine here b/c as soon as either
            // row or col goes out of bounds we know that side length is done
            for side_len in 1.. {
                if x1 + side_len >= cols || y1 + side_len >= rows {
                    break;
                }

                if map[y1][x1 + side_len]
                    && map[y1 + side_len][x1]
                    && map[y1 + side_len][x1 + side_len]
                {
                    count += 1;
                }
            }
        }
    }

    count
}

fn part2(input: &str) -> usize {
    let map = input
        .trim()
        .lines()
        .map(|line| {
            line.as_bytes()
                .iter()
                .map(|c| *c == b'#')
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let rows = map.len() as isize;
    let cols = map[0].len() as isize;

    let mut count = 0usize;
    // A square cannot start in the last row or column
    for y1 in 0..rows - 1 {
        for x1 in 0..cols - 1 {
            if !map[y1 as usize][x1 as usize] {
                continue;
            }

            let max_side_len = cols.max(rows);
            for side_len in 1isize..=max_side_len {
                // Rotation by side_len itself would be 90degrees, which would just put us at differ corner of the square
                for rotation in 0..=side_len - 1 {
                    // View: https://www.desmos.com/calculator/xv3jiwqwpo for a visual
                    // or https://www.desmos.com/calculator/7atzidr5wu for the CW winding approach
                    let top_right = (y1 + rotation, x1 + side_len - rotation);
                    let bot_left = (y1 + side_len - rotation, x1 - rotation);
                    let bot_right = (y1 + side_len, x1 + side_len - rotation - rotation);

                    // Is every coordinate in bounds, we already checked the top left above
                    if top_right.0 >= cols
                        || top_right.1 >= rows
                        || top_right.0 < 0
                        || top_right.1 < 0
                        || bot_left.0 >= cols
                        || bot_left.1 >= rows
                        || bot_left.0 < 0
                        || bot_left.1 < 0
                        || bot_right.0 >= cols
                        || bot_right.1 >= rows
                        || bot_right.0 < 0
                        || bot_right.1 < 0
                    {
                        continue;
                    }

                    if map[top_right.0 as usize][top_right.1 as usize]
                        && map[bot_left.0 as usize][bot_left.1 as usize]
                        && map[bot_right.0 as usize][bot_right.1 as usize]
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn solve(input: &str) -> (usize, usize) {
    let map = input
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.bytes()
                .enumerate()
                .filter(|(_col, c)| *c == b'#')
                .map(move |(col, _)| (row as isize, col as isize))
        })
        .collect::<Vec<_>>();

    let mut part1 = 0usize;
    let mut part2 = 0usize;
    for [a, b] in map.iter().array_combinations::<2>() {
        if b.1 <= a.1 || b.0 < a.0 {
            continue;
        }

        let dy = b.0 - a.0;
        let dx = b.1 - a.1;

        let bot_left = (a.0 + dx, a.1 - dy);
        let bot_right = (b.0 + dx, b.1 - dy);

        if map.binary_search(&bot_left).is_ok() && map.binary_search(&bot_right).is_ok() {
            part1 += (dy == 0) as usize;
            part2 += 1;
        }
    }

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = "
#.###
.##.#
##.##
.#.#.
.##.#";

    const INPUT1_SIMPLE: &str = "
#...#
.....
.....
.....
#...#";

    const INPUT1_ROT: &str = "
.#...
....#
.....
#....
...#.";

    const INPUT2: &str = "
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const INPUT5: &str = "
#.#.#
.....
#.#.#
.....
#.#.#";

    const INPUT6_SIMPLE: &str = "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    const INPUT6: &str = "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    const INPUT30: &str = "
#####
#####
#####
#####
#####";

    #[test]
    fn simple() {
        assert_eq!(part1(INPUT1), 1);
        assert_eq!(part1(INPUT2), 2);
        assert_eq!(part1(INPUT5), 5);
        assert_eq!(part1(INPUT30), 30);
    }

    #[test]
    fn rotation() {
        assert_eq!(part2(INPUT1_SIMPLE), 1);
        assert_eq!(part2(INPUT1_ROT), 1);
        assert_eq!(part2(INPUT6_SIMPLE), 6);
        assert_eq!(part2(INPUT6), 6);
    }

    #[test]
    fn solve_fast() {
        let (part1, _) = solve(INPUT1);
        assert_eq!(part1, 1);

        let (part1, _) = solve(INPUT2);
        assert_eq!(part1, 2);

        let (part1, _) = solve(INPUT5);
        assert_eq!(part1, 5);

        let (part1, _) = solve(INPUT30);
        assert_eq!(part1, 30);

        let (_, part2) = solve(INPUT1_SIMPLE);
        assert_eq!(part2, 1);

        let (_, part2) = solve(INPUT1_ROT);
        assert_eq!(part2, 1);

        let (_, part2) = solve(INPUT6_SIMPLE);
        assert_eq!(part2, 6);

        let (_, part2) = solve(INPUT6);
        assert_eq!(part2, 6);
    }
}
