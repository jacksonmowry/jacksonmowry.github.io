use std::{cmp::Reverse, collections::BinaryHeap};

use itertools::Itertools;
use tap::Pipe;

const INPUT: &str = include_str!("../part1.input");

fn main() {
    let (p1, p2) = solve(INPUT);

    println!("part1: {p1}");
    println!("part2: {p2}");
}

fn solve(input: &str) -> (u64, u64) {
    input
        .trim()
        .lines()
        .map(|x| x.parse::<u64>().unwrap())
        .counts()
        .into_iter()
        .fold(
            (BinaryHeap::new(), BinaryHeap::new()),
            |mut acc, (value, count)| {
                // .0 is 3 smallest
                // .1 is 3 largest
                acc.0.push((count, value));
                acc.1.push(Reverse((count, value)));

                if acc.0.len() > 3 {
                    acc.0.pop();
                }

                if acc.1.len() > 3 {
                    acc.1.pop();
                }

                acc
            },
        )
        .pipe(|(front, back)| {
            (
                back.iter().map(|Reverse((_, value))| value).product(),
                front.iter().map(|(_, x)| x).product(),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = "57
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
76
";

    #[test]
    fn examples() {
        let (part1, part2) = solve(EXAMPLE_INPUT);

        assert_eq!(part1, 186276);
        assert_eq!(part2, 193050);
    }
}
