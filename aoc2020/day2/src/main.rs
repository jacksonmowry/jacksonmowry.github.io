const INPUT: &str = include_str!("../.part1.input");

fn main() {
    part1();
    part2();
}

fn part1() {
    let s: i64 = INPUT
        .split("\n")
        .filter(|x| x.len() != 0)
        .map(|x| x.split(" "))
        .map(|x| {
            let parts = x.collect::<Vec<_>>();
            match parts[..] {
                [limits, c, pword] => {
                    let (lower, upper) = limits.split_once('-').unwrap();
                    let lo = lower.parse::<usize>().unwrap();
                    let hi = upper.parse::<usize>().unwrap();
                    let c = c.as_bytes().first().unwrap();

                    let count: usize = pword.as_bytes().iter().filter(|x| *x == c).count();

                    if count >= lo && count <= hi {
                        1
                    } else {
                        0
                    }
                }
                _ => panic!("nope"),
            }
        })
        .sum();

    println!("{s}");
}

fn part2() {
    let s: i64 = INPUT
        .split("\n")
        .filter(|x| x.len() != 0)
        .map(|x| x.split(" "))
        .map(|x| {
            let parts = x.collect::<Vec<_>>();
            match parts[..] {
                [limits, c, pword] => {
                    let (lower, upper) = limits.split_once('-').unwrap();
                    let lo = lower.parse::<usize>().unwrap() - 1;
                    let hi = upper.parse::<usize>().unwrap() - 1;
                    let c = c.as_bytes().first().unwrap();

                    let count = (pword.as_bytes()[lo] == *c) ^ (pword.as_bytes()[hi] == *c);

                    count as i64
                }
                _ => panic!("nope"),
            }
        })
        .sum();

    println!("{s}");
}
