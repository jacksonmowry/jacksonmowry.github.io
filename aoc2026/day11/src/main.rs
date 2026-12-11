use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet},
};

use rayon::prelude::*;

const INPUT: &str = include_str!("../.part1.input");

fn main() {
    println!("part1: {}", part1(INPUT, 2026));
    println!("part2: {}", part2(INPUT, 2026));
}

enum Conditional {
    Gt(i128),
    Lt(i128),
}

fn part1(program: &str, item: i64) -> i64 {
    let mut acc = item;

    let lines = program.trim().chars().filter(|c| *c == '\n').count();
    for (idx, line) in program.trim().lines().enumerate() {
        eprintln!("{idx}/{}", lines);
        let parts = line.split(' ').collect::<Vec<_>>();
        if parts.len() > 5 {
            let val = parts.last().unwrap().parse::<i64>().unwrap();
            let cond = match parts[7] {
                "<" => acc < val,
                ">" => acc > val,
                _ => panic!(),
            };

            if !cond {
                continue;
            }
        }

        match parts[3] {
            "+" => acc += parts[4].parse::<i64>().unwrap(),
            "-" => acc = parts[2].parse::<i64>().unwrap() - acc,
            _ => panic!(),
        };
    }

    acc
}

type Piece = (i128, i128, u128);

fn normalize(domains: Vec<Piece>) -> Vec<Piece> {
    let mut new: Vec<Piece> = Vec::with_capacity(domains.len() * 2);
    let mut q: BinaryHeap<(Reverse<i128>, i128, u128)> = domains
        .into_iter()
        .map(|(lo, hi, count)| (Reverse(lo), hi, count))
        .collect();

    while q.len() > 1 {
        let a = q.pop().unwrap();
        let b = q.pop().unwrap();

        if a.1 < b.0.0 {
            if let Some(last) = new.last_mut()
                && last.1 + 1 == a.0.0
                && last.2 == a.2
            {
                // Merge into previous region if we touch, and count is the same
                last.1 = a.1;
            } else {
                new.push((a.0.0, a.1, a.2));
                q.push(b);
            }
        } else {
            // Head, middle, tail
            if a.0.0 < b.0.0 {
                // Head
                new.push((a.0.0, b.0.0 - 1, a.2));
            }

            q.push((b.0, a.1.min(b.1), a.2 + b.2));

            if a.1 != b.1 {
                q.push((
                    Reverse(a.1.min(b.1) + 1),
                    a.1.max(b.1),
                    if a.1 > b.1 { a.2 } else { b.2 },
                ));
            }
        }
    }

    if q.len() == 1 {
        let head = q.pop().unwrap();
        new.push((head.0.0, head.1, head.2));
    }

    new
}

fn part2(program: &str, target: i64) -> usize {
    let mut domains: Vec<Piece> = Vec::from([(i64::MIN as i128, i64::MAX as i128, 1)]);

    for line in program.trim().lines() {
        let parts = line.split(' ').collect::<Vec<_>>();

        let cond = if parts.len() > 5 {
            let val = parts.last().unwrap().parse::<i64>().unwrap();
            match parts[7] {
                "<" => Some(Conditional::Lt(val.into())),
                ">" => Some(Conditional::Gt(val.into())),
                _ => panic!(),
            }
        } else {
            None
        };

        let plus = parts[3] == "+";
        let operand = if plus {
            parts[4].parse::<i128>().unwrap()
        } else {
            parts[2].parse::<i128>().unwrap()
        };
        let next = |(lo, hi, count): Piece| -> Piece {
            if plus {
                (lo + operand, hi + operand, count)
            } else {
                (operand - hi, operand - lo, count)
            }
        };

        let next: Vec<Piece> = match cond {
            None => domains.into_iter().map(|d| next(d)).collect(),
            Some(Conditional::Lt(rhs)) => domains
                .into_iter()
                .flat_map(|(lo, hi, count)| {
                    // Section off into the parts of the range that meet and don't meet the conditional
                    let passes =
                        (lo <= hi.min(rhs - 1)).then(|| next((lo, hi.min(rhs - 1), count)));
                    let fails = (lo.max(rhs) <= hi).then(|| (lo.max(rhs), hi, count));
                    passes.into_iter().chain(fails)
                })
                .collect(),
            Some(Conditional::Gt(rhs)) => domains
                .into_iter()
                .flat_map(|(lo, hi, count)| {
                    // Same thing as above, just flipped
                    let passes =
                        (hi >= lo.max(rhs + 1)).then(|| next((lo.max(rhs + 1), hi, count)));
                    let fails = (rhs.min(hi) >= lo).then(|| (lo, hi.min(rhs), count));
                    passes.into_iter().chain(fails)
                })
                .collect(),
        };

        domains = normalize(next);
    }

    domains
        .into_iter()
        .filter(|&(lo, hi, _)| (lo..=hi).contains(&(target as i128)))
        .map(|(_, _, count)| count as usize)
        .sum()
}
