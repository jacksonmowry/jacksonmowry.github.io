const INPUT: &str = include_str!("../.part1.input");

fn main() {
    println!("part1: {}", part1(INPUT));
    println!("part2: {}", part2(INPUT));
}

fn part1(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|line| minimum_instructions(line))
        .sum()
}

fn part2(input: &str) -> usize {
    let b = input
        .trim()
        .as_bytes()
        .iter()
        .filter(|x| **x != b'\n')
        .map(|x| x.clone())
        .into_iter()
        .collect::<Vec<_>>();
    part1(&String::from_utf8(b).unwrap())
}

fn minimum_instructions(line: &str) -> usize {
    let line = line.as_bytes();

    for length in 1..line.len() {
        let mut valid = true;
        let mut vec = vec![None; length];

        for i in 0..line.len() {
            let elem = vec.get_mut(i % length).unwrap();
            match elem {
                Some(x) => {
                    if *x == b'?' {
                        if line[i] != b'?' {
                            // insert this char instead of the ?
                            vec[i % length] = Some(line[i]);
                        }

                        continue;
                    }

                    if line[i] == b'?' {
                        continue;
                    }

                    if *x != line[i] {
                        valid = false;
                        break;
                    }
                }
                None => *elem = Some(line[i]),
            }
        }

        if valid {
            return length;
        }
    }

    return line.len();
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const LONG_LINES: &str = "
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    const LONG: &str = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    #[test]
    fn rbg() {
        assert_eq!(minimum_instructions("rgbrgbrgbr"), 3);
    }

    #[test]
    fn rv() {
        assert_eq!(minimum_instructions("?rv"), 2);
    }

    #[test]
    fn ovy() {
        assert_eq!(minimum_instructions("o??v???y"), 5);
    }

    #[test]
    fn bgv() {
        assert_eq!(minimum_instructions("??bg?v??"), 4);
    }

    #[test]
    fn b() {
        assert_eq!(minimum_instructions("??b?????"), 1);
    }

    #[test]
    fn nothing() {
        assert_eq!(minimum_instructions("???"), 1);
    }

    #[test]
    fn part1_works() {
        assert_eq!(part1(TEST_INPUT), 16);
    }

    #[test]
    fn long() {
        assert_eq!(minimum_instructions(LONG), 16);
    }

    #[test]
    fn p2() {
        assert_eq!(part2(LONG_LINES), 16);
    }
}
