use std::{cmp::Reverse, collections::BinaryHeap};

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

struct Range(i128, i128);

fn merge_ranges(ranges: Vec<Range>) -> Vec<Range> {
    let mut sorted_ranges = ranges;
    sorted_ranges.sort_by_key(|r| r.0);

    let mut merged: Vec<Range> = Vec::new();

    for range in sorted_ranges {
        if let Some(last) = merged.last_mut() {
            if last.1 >= range.0 - 1 {
                last.1 = last.1.max(range.1);
            } else {
                merged.push(range);
            }
        } else {
            merged.push(range);
        }
    }

    merged
}

fn part2(program: &str, target: i128) -> i128 {
    let mut ranges: Vec<Range> = Vec::from([Range(target, target)]);

    for line in program.trim().lines().rev() {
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

        let next = |Range(lo, hi): Range| -> Range {
            if plus {
                Range(lo - operand, hi - operand)
            } else {
                Range(operand - hi, operand - lo)
            }
        };

        let next: Vec<Range> = match cond {
            None => ranges.into_iter().map(|r| next(r)).collect(),
            Some(Conditional::Lt(rhs)) => ranges
                .into_iter()
                .flat_map(|Range(lo, hi)| {
                    let new_r = next(Range(lo, hi));
                    let passes = (new_r.0 <= rhs - 1).then(|| Range(new_r.0, new_r.1.min(rhs - 1)));
                    let fails = (hi >= rhs).then(|| Range(lo.max(rhs), hi));
                    passes.into_iter().chain(fails)
                })
                .collect(),
            Some(Conditional::Gt(rhs)) => ranges
                .into_iter()
                .flat_map(|Range(lo, hi)| {
                    let new_r = next(Range(lo, hi));
                    let passes = (new_r.1 >= rhs + 1).then(|| Range(new_r.0.max(rhs + 1), new_r.1));
                    let fails = (lo <= rhs).then(|| Range(lo, hi.min(rhs)));
                    passes.into_iter().chain(fails)
                })
                .collect(),
        };

        ranges = merge_ranges(next);
    }

    ranges
        .into_iter()
        .map(|Range(lo, hi)| hi - lo + 1)
        .sum::<i128>()
}
