const INPUT: &str = include_str!("../.part1.input");

fn main() {
    part1();
    part2();
}

fn part1() {
    let num_valid = INPUT
        .split("\n\n")
        .filter(|x| x.len() != 0)
        .map(|x| {
            x.split(char::is_whitespace)
                .filter(|x| x.len() != 0)
                .fold([0, 0, 0, 0, 0, 0, 0, 1], |acc, x| {
                    let (key, _val) = x.split_once(":").unwrap();
                    let mut old_acc = acc.clone();

                    match key {
                        "byr" => old_acc[0] ^= 1,
                        "iyr" => old_acc[1] ^= 1,
                        "eyr" => old_acc[2] ^= 1,
                        "hgt" => old_acc[3] ^= 1,
                        "hcl" => old_acc[4] ^= 1,
                        "ecl" => old_acc[5] ^= 1,
                        "pid" => old_acc[6] ^= 1,
                        "cid" => old_acc[7] = 1,
                        _ => panic!(),
                    }

                    return old_acc;
                })
                .iter()
                .sum::<usize>()
        })
        .filter(|x| *x == 8)
        .count();

    println!("{num_valid}");
}

fn part2() {
    let num_valid = INPUT
        .split("\n\n")
        .filter(|x| x.len() != 0)
        .map(|x| {
            x.split(char::is_whitespace)
                .filter(|x| x.len() != 0)
                .fold([0, 0, 0, 0, 0, 0, 0, 1], |acc, x| {
                    let (key, val) = x.split_once(":").unwrap();
                    let mut old_acc = acc.clone();

                    match key {
                        "byr" => {
                            let year = val.parse::<i64>().unwrap();
                            if (1920..=2002).contains(&year) {
                                old_acc[0] ^= 1;
                            }
                        }
                        "iyr" => {
                            let year = val.parse::<i64>().unwrap();
                            if (2010..=2020).contains(&year) {
                                old_acc[1] ^= 1;
                            }
                        }
                        "eyr" => {
                            let year = val.parse::<i64>().unwrap();
                            if (2020..=2030).contains(&year) {
                                old_acc[2] ^= 1;
                            }
                        }
                        "hgt" => {
                            let contains = val.contains("cm") || val.contains("in");

                            if contains {
                                let (num, units) = val.split_once(char::is_alphabetic).unwrap();
                                let num = num.parse::<i32>().unwrap();
                                let valid = match units {
                                    "m" => (150..=193).contains(&num),
                                    "n" => (59..=76).contains(&num),
                                    _ => panic!(),
                                };
                                if valid {
                                    old_acc[3] ^= 1;
                                }
                            }
                        }
                        "hcl" => {
                            let hash = val.starts_with("#");
                            let hex = val.chars().skip(1).filter(char::is_ascii_hexdigit).count();

                            if hash && hex == 6 {
                                old_acc[4] ^= 1;
                            }
                        }
                        "ecl" => {
                            if ["amb", "blu", "brn", "gry", "grn", "hzl", "oth"].contains(&val) {
                                old_acc[5] ^= 1;
                            }
                        }
                        "pid" => {
                            if val.chars().filter(char::is_ascii_digit).count() == 9 {
                                old_acc[6] ^= 1;
                            }
                        }
                        "cid" => {
                            old_acc[7] = 1;
                        }
                        _ => panic!(),
                    }

                    return old_acc;
                })
                .iter()
                .sum::<usize>()
        })
        .filter(|x| *x == 8)
        .count();

    println!("{num_valid}");
}
