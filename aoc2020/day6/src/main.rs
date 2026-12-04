use std::collections::{BTreeSet, HashSet};

const INPUT: &str = include_str!("../.part1.input");

fn main() {
    part1();
    part2();
}

fn part1() {
    let sum = count::<BTreeSet<_>>(|a, b| a | b);
    println!("{sum}");
}

fn part2() {
    let sum = count::<HashSet<_>>(|a, b| a & b);
    println!("{sum}");
}

fn count<T>(op: impl Fn(&T, &T) -> T) -> usize
where
    T: FromIterator<char> + IntoIterator,
{
    INPUT
        .trim_end()
        .split("\n\n")
        .filter(|x| x.len() != 0)
        .filter_map(|group| {
            group
                .lines()
                .map(|line| line.chars().collect::<T>())
                .reduce(|a, b| op(&a, &b))
        })
        .map(|x| x.into_iter().count())
        .sum::<usize>()
}
