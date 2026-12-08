const INPUT: &str = include_str!("../.part1.input");

fn main() {
    println!("part1: {}", part1(INPUT));
    println!("part2: {}", part2(INPUT));
}

fn part1(input: &str) -> String {
    let [seed, start, length] = input
        .trim()
        .lines()
        .map(|line| line.split(' ').last().unwrap())
        .collect::<Vec<_>>()[..]
    else {
        panic!();
    };

    let seed = seed.as_bytes();
    let start = start.parse::<usize>().unwrap();
    let length = length.parse::<usize>().unwrap();

    let mut buf = Vec::with_capacity(length * 2);
    buf.extend(&seed[..]);

    let mut n = 1;
    while buf.len() < (start + length) {
        let copy_start = n - 1;
        let source = buf[copy_start..copy_start + n]
            .iter()
            .map(|c| *c)
            .collect::<Vec<_>>();
        buf.extend(source.iter().rev());

        n += 1;
    }

    return std::str::from_utf8(&buf[(start - 1)..(start - 1) + length])
        .unwrap()
        .to_string();
}

fn part2(input: &str) -> String {
    let [seed, start, length] = input
        .trim()
        .lines()
        .map(|line| line.split(' ').last().unwrap())
        .collect::<Vec<_>>()[..]
    else {
        panic!();
    };

    let seed = seed.as_bytes();
    let start = start.parse::<u128>().unwrap();
    let length = length.parse::<u128>().unwrap();

    let mut answer = vec![b'0'; length as usize];

    let final_indices = (0..length)
        .map(|x| 100000000000000u128 + start - 1 + x)
        .collect::<Vec<_>>();

    for (rel, abs) in final_indices.iter().enumerate() {
        let mut idx = *abs;

        while idx >= seed.len() as u128 {
            // Find which block this maps to
            let without_seed = idx - seed.len() as u128;

            // Solve the quadratic formula to find the start block
            // the inequality (n(n-1)/2) <= x
            // rearrange = n^2 - n - 2x <= 0
            // in polynomial form this is a = 1, b = -1, c = -2x
            // We only care about the positive root
            // So block = (-b + sqrt(b^2 - 4ac))/2a
            //          = (1  + sqrt(1   + 8x))/2
            // where x is equal to our absolute index, minus the seed length
            let block = (1 + (1 + 8 * without_seed).isqrt()) / 2;
            let block_start = start_val(block);
            let relative_idx = without_seed - block_start;

            // Once we know what block we're in the formula for a
            // specific char is 2 * (block_num - 1) - relative_idx
            let new_idx = 2 * (block - 1) - relative_idx;

            idx = new_idx;
        }

        answer[rel] = seed[idx as usize];
    }

    String::from_utf8(answer).unwrap()
}

fn start_val(x: u128) -> u128 {
    (x * (x - 1)) / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn p1() {
        let result = &part1(EXAMPLE);
        assert_eq!(result, &"dceacbed");
    }

    #[test]
    fn p2() {
        let result = &part2(EXAMPLE);
        assert_eq!(result, &"edebcaac");
    }
}
