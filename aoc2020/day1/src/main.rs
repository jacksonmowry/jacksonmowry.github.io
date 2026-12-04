const INPUT: &str = include_str!("../.part1.input");

fn main() {
    part1();
    part2();
}

fn part1() {
    let numbers: Vec<i64> = INPUT
        .split('\n')
        .filter(|x| x.len() != 0)
        .map(|x| x.parse::<i64>().unwrap())
        .collect();

    for first in &numbers {
        for second in &numbers {
            if first + second == 2020 {
                println!("{}", first * second);
                return;
            }
        }
    }
}

fn part2() {
    let numbers: Vec<i64> = INPUT
        .split('\n')
        .filter(|x| x.len() != 0)
        .map(|x| x.parse::<i64>().unwrap())
        .collect();

    for first in &numbers {
        for second in &numbers {
            for third in &numbers {
                if first + second + third == 2020 {
                    println!("{}", first * second * third);
                    return;
                }
            }
        }
    }
}
