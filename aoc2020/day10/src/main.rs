use std::collections::{BTreeMap, HashMap, HashSet};

const INPUT1: &str = include_str!("../.part1.input");
const INPUT2: &str = include_str!("../part2.input");

fn main() {
    let a = part1(INPUT1);
    let b = part1(INPUT2);

    println!("part1: a: {a}, b: {b}");

    let a = part2(INPUT1);
    let b = part2(INPUT2);

    println!("\npart2: a: {a}, b: {b}");
}

fn part1(input: &str) -> usize {
    let mut adaptors = input
        .trim()
        .lines()
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    adaptors.sort();
    let phone_jolts = adaptors.last().unwrap() + 3;
    adaptors.push(phone_jolts);

    let acc = adaptors.iter().fold((0, 0, 0), |acc, x| {
        let mut old_acc = acc;
        if x.abs_diff(acc.0) == 1 {
            old_acc.1 += 1;
        } else if x.abs_diff(acc.0) == 3 {
            old_acc.2 += 1;
        }

        old_acc.0 = *x;

        old_acc
    });

    acc.1 * acc.2
}

fn part2(input: &str) -> usize {
    let mut adaptors = input
        .trim()
        .lines()
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    adaptors.sort();
    let phone = adaptors.last().unwrap() + 3;
    adaptors.push(phone);
    adaptors.insert(0, 0);

    let mut paths = HashMap::<usize, usize>::new();
    paths.insert(0, 1);

    for adaptor in &adaptors {
        if !paths.contains_key(&adaptor) {
            paths.insert(*adaptor, 0);
        }
        for diff in 1..=3 {
            let next_adaptor = adaptor + diff;
            if adaptors.contains(&next_adaptor) {
                if !paths.contains_key(&next_adaptor) {
                    paths.insert(next_adaptor, 0);
                }

                let incoming = paths[&adaptor];
                *paths.get_mut(&next_adaptor).unwrap() += incoming;
            }
        }
    }

    eprintln!("{paths:?}");
    paths[&phone]
}
