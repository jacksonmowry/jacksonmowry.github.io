use std::collections::HashSet;

use itertools::Itertools;

const INPUT: &str = include_str!("../.part1.input");

#[derive(Debug, Clone)]
enum Button {
    Num(u64),
    MulNum(u64),
    DivNum(u64),
    Replace(char, String),
    Octal,
    Backspace,
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        let inner = value.trim_start_matches('[').trim_end_matches(']');

        if inner == "bksp" {
            return Self::Backspace;
        } else if inner == "oct" {
            return Self::Octal;
        } else if inner.contains("->") {
            let (from, to) = inner.split_once("->").unwrap();

            return Self::Replace(from.chars().next().unwrap(), to.to_string());
        } else if inner.starts_with('/') {
            let num = inner.trim_start_matches('/');

            return Self::DivNum(num.parse::<u64>().unwrap());
        } else if inner.starts_with('*') {
            let num = inner.trim_start_matches('*');

            return Self::MulNum(num.parse::<u64>().unwrap());
        } else {
            return Self::Num(inner.parse::<u64>().unwrap());
        }
    }
}

impl Button {
    fn can_start(&self) -> bool {
        match self {
            Button::Num(_) | Button::Replace(_, _) => true,
            _ => false,
        }
    }
}

fn next(acc: u64, button: &Button) -> u64 {
    match button {
        Button::Num(n) => {
            if acc == 0 {
                *n
            } else {
                acc * 10 + n
            }
        }
        Button::MulNum(n) => acc * n,
        Button::DivNum(n) => acc / n,
        Button::Replace(f, t) => {
            let s = format!("{acc}");
            s.replace(*f, t).parse::<u64>().unwrap()
        }
        Button::Octal => {
            let s = format!("{acc:o}");
            s.parse::<u64>().unwrap()
        }
        Button::Backspace => acc / 10,
    }
}

fn main() {
    println!("part1: {}", part1(INPUT));
    println!("part2: {}", part2(INPUT));
}

fn part1(input: &str) -> u64 {
    let buttons = input
        .trim()
        .split(" ")
        .map(|x| Button::from(x))
        .collect::<Vec<_>>();

    (1..=3)
        .flat_map(|len| (0..len).map(|_| buttons.iter()).multi_cartesian_product())
        .filter(|x| x[0].can_start())
        .map(|x| x.iter().fold(0u64, |acc, e| next(acc, e)))
        .unique()
        .sum()
}

fn part2(input: &str) -> usize {
    let buttons = input
        .trim()
        .split(" ")
        .map(|x| Button::from(x))
        .collect::<Vec<_>>();
    let mut set = vec![false; 10000];

    for b in buttons.iter() {
        if b.can_start() {
            rec(0, &buttons, &mut set);
        }
    }

    set.iter().enumerate().map(|(idx, b)| idx).sum()
}

fn rec(acc: u64, buttons: &Vec<Button>, set: &mut Vec<bool>) {
    if acc > 9999 {
        return;
    }

    if set[acc as usize] {
        return;
    }

    set[acc as usize] = true;

    for b in buttons {
        let next_acc = next(acc, b);

        rec(next_acc, buttons, set);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn p1() {
        assert_eq!(part1(EXAMPLE), 4268)
    }

    #[test]
    fn p2() {
        assert_eq!(part2(EXAMPLE), 35332647)
    }
}
