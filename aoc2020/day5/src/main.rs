use std::collections::BTreeSet;

const INPUT: &str = include_str!("../.part1.input");

fn main() {
    part1();
    part2();
}

fn part1() {
    let highest = INPUT
        .split("\n")
        .filter(|x| x.len() != 0)
        .map(|x| x.as_bytes())
        .map(|x| {
            x.iter()
                .map(|x| *x == b'B' || *x == b'R')
                .enumerate()
                .fold(0, |acc, x| {
                    let shift = 9 - x.0;
                    acc | ((x.1 as i64) << shift)
                })
        })
        .max()
        .unwrap();

    println!("{highest}");
}

fn part2() {
    let mut taken = Vec::new();
    taken.resize(1 << 10, false);

    let _ = INPUT
        .split("\n")
        .filter(|x| x.len() != 0)
        .map(|x| x.as_bytes())
        .map(|x| {
            x.iter()
                .map(|x| *x == b'B' || *x == b'R')
                .enumerate()
                .fold(0, |acc, x| {
                    let shift = 9 - x.0;
                    acc | ((x.1 as usize) << shift)
                })
        })
        .for_each(|x| {
            taken[x] = true;
        });

    // Add 1 to the final value, because windows only gives whole windows and will therefore skip the first seat at the middle
    let seat = taken
        .windows(3)
        .enumerate()
        .filter(|x| x.1[0] && !x.1[1] && x.1[2])
        .map(|x| x.0)
        .sum::<usize>()
        + 1usize;

    println!("{seat}");
}
