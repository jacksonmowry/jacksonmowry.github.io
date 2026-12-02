use std::{borrow::Borrow, collections::HashMap};

use itertools::Itertools;

const INPUT: &str = include_str!("../part1.input");

fn main() {
    println!("part1: {}", distance(str_to_bytes(INPUT)));
    println!("part2: {}", part2(str_to_bytes(INPUT)));
}

const FORWARD: [u16; 6] = [6, 1, 2, 3, 4, 5];
const FURTHEST: [u16; 6] = [0, 5, 4, 3, 2, 1];

fn distance(
    program: impl Iterator<Item = impl Borrow<u16> + std::cmp::Eq + std::hash::Hash>,
) -> u16 {
    program
        .fold((0, 0), |acc, x| {
            let xu16 = *x.borrow();
            let base =
                ((FORWARD.len() as isize - acc.1 as isize) % FORWARD.len() as isize) as usize;

            (
                acc.0 + FORWARD[(base + xu16 as usize) % FORWARD.len()],
                xu16,
            )
        })
        .0
}

fn str_to_bytes(
    string: &str,
) -> impl Iterator<Item = impl Borrow<u16> + std::cmp::Eq + std::hash::Hash> {
    string.trim().chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    })
}

fn part2(input: impl Iterator<Item = impl Borrow<u16> + std::cmp::Eq + std::hash::Hash>) -> usize {
    let mut program = input.counts().into_iter().collect::<HashMap<_, _>>();

    let mut cur = 0;
    let mut distance = 0;
    loop {
        if program.is_empty() {
            break;
        }

        let base = ((FURTHEST.len() as isize - cur as isize) % FURTHEST.len() as isize) as usize;
        for (idx, desired) in (0..6)
            .map(|x| FURTHEST[(base + x as usize) % FURTHEST.len()])
            .enumerate()
        {
            if program.contains_key(&desired) {
                let count = *program.get(&desired).unwrap();
                distance += (FURTHEST.len() - idx) + FURTHEST.len() * (count - 1);
                program.remove(&desired);

                cur = desired;

                break;
            }
        }
    }

    distance
}

fn search(
    program: &mut HashMap<impl Borrow<u16> + std::cmp::Eq + std::hash::Hash, usize>,
    new_program: &mut Vec<u16>,
    cur: u16,
) {
    let x = |program: &mut HashMap<_, usize>, new_program: &mut Vec<u16>, key| {
        new_program.push(key);
        let count = *program.get(&key).unwrap();

        if count == 1 {
            program.remove(&key);
        } else {
            *program.get_mut(&key).unwrap() -= 1;
        }
    };

    let base = ((FURTHEST.len() as isize - cur as isize) % FURTHEST.len() as isize) as usize;
    for desired in (0..6).map(|x| FURTHEST[(base + x as usize) % FURTHEST.len()]) {
        if program.contains_key(&desired) {
            x(program, new_program, desired);
            return;
        }
    }

    todo!()
}

fn rearrange_bytes(
    input: impl Iterator<Item = impl Borrow<u16> + std::cmp::Eq + std::hash::Hash>,
) -> impl Iterator<Item = u16> {
    let mut program = input.counts().into_iter().collect::<HashMap<_, _>>();
    let mut new_program: Vec<u16> = Vec::new();

    let mut cur = 0;
    loop {
        if program.is_empty() {
            break;
        }

        search(&mut program, &mut new_program, cur);

        cur = *new_program.last().unwrap();
    }

    new_program.into_iter().map(|x| x as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part2_bytes() {
        assert_eq!(distance(rearrange_bytes(str_to_bytes("rybryb"))), 32);
        assert_eq!(distance(rearrange_bytes(str_to_bytes("vrvbvg"))), 33);
        assert_eq!(distance(rearrange_bytes(str_to_bytes("groovyyoyo"))), 55);
        assert_eq!(
            distance(rearrange_bytes(str_to_bytes("roygbvroygbvroygbv"))),
            103
        );
    }

    #[test]
    fn part2_const() {
        assert_eq!(part2(str_to_bytes("rybryb")), 32);
        assert_eq!(part2(str_to_bytes("vrvbvg")), 33);
        assert_eq!(part2(str_to_bytes("groovyyoyo")), 55);
        assert_eq!(part2(str_to_bytes("roygbvroygbvroygbv")), 103);
    }

    #[test]
    fn part2_two_ways() {
        assert_eq!(
            part2(str_to_bytes("rybryb")),
            distance(rearrange_bytes(str_to_bytes("rybryb"))).into()
        );
        assert_eq!(
            part2(str_to_bytes("vrvbvg")),
            distance(rearrange_bytes(str_to_bytes("vrvbvg"))).into()
        );
        assert_eq!(
            part2(str_to_bytes("groovyyoyo")),
            distance(rearrange_bytes(str_to_bytes("groovyyoyo"))).into()
        );
        assert_eq!(
            part2(str_to_bytes("roygbvroygbvroygbv")),
            distance(rearrange_bytes(str_to_bytes("roygbvroygbvroygbv"))).into()
        );
    }
}
