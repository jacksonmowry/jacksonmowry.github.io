const INPUT: &str = include_str!("../.part1.input");

fn main() {
    let target = part1();
    part2(INPUT, target);
    part2_fast(INPUT, target);
}

fn part1() -> usize {
    let first = scan(25);
    println!("part1: {first}");

    first
}

fn scan(previous: usize) -> usize {
    let nums = INPUT
        .trim()
        .lines()
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<Vec<_>>();

    for slice in nums.windows(previous + 1) {
        let mut found = false;
        let last = slice.last().unwrap();
        let operands = &slice[..slice.len() - 1];

        for i in 0..operands.len() {
            for j in i..operands.len() {
                let l = operands[i];
                let r = operands[j];

                if l + r == *last {
                    found = true;
                    break;
                }
            }
        }

        if !found {
            return *slice.last().unwrap();
        }
    }

    todo!()
}

#[derive(Debug)]
struct Element {
    value: usize,
    sum: usize,
    min: usize,
    max: usize,
}

fn part2(input: &str, target: usize) -> usize {
    let mut nums = input
        .trim()
        .lines()
        .map(|x| {
            let val = x.parse::<usize>().unwrap();
            Element {
                value: val,
                sum: val,
                min: val,
                max: val,
            }
        })
        .collect::<Vec<_>>();
    let nums_vals = nums.iter().map(|x| x.value).collect::<Vec<_>>();

    for width in 1..nums.len() {
        for (idx, elem) in nums.iter_mut().enumerate() {
            let left: Option<usize> = {
                if let Some(idx) = idx.checked_sub(width) &&
                let Some(left_elem) = nums_vals.get(idx) {
                    if elem.sum + left_elem == target {
                        println!("{elem:?}");
                        println!("part2: {}", elem.min.min(*left_elem) + elem.max.max(*left_elem));
                        return elem.min.min(*left_elem) + elem.max.max(*left_elem);
                    }

                    Some(*left_elem)
                } else {
                    None
                }
            };

            let right = {
                if let Some(idx) = idx.checked_add(width) &&
                    let Some(right_elem) = nums_vals.get(idx) {
                    if elem.sum + right_elem == target {
                        elem.min = elem.min.min(*right_elem);
                        elem.max = elem.max.max(*right_elem);

                        println!("part2: {}", elem.min + elem.max);
                        return elem.min.min(*right_elem) + elem.max.max(*right_elem);
                    }

                    Some(*right_elem)
                } else {
                    None
                }
            };

            if let Some(left) = left {
                elem.sum += left;
                elem.min = elem.min.min(left);
                elem.max = elem.max.max(left);
            }

            if let Some(right) = right {
                elem.sum += right;
                elem.min = elem.min.min(right);
                elem.max = elem.max.max(right);
            }

            if elem.sum == target {
                        println!("part2: {}", elem.min + elem.max);
                        return elem.min+ elem.max;
            }
        }
    }

    todo!()
}

fn part2_fast(input: &str, target: usize) -> usize {
    let nums = input
        .trim()
        .lines()
        .map(|x| {
            x.parse::<usize>().unwrap()
        })
        .collect::<Vec<_>>();

    let mut sum = nums[0];

    let mut l = 0usize;
    let mut r = 0usize;

    loop {
        if sum < target {
            r += 1;
            sum += nums[r];
        } else if sum > target {
            sum -= nums[l];
            l += 1;
        } else if sum == target {
            let slice = &nums[l..=r];
            let min = slice.iter().min().unwrap();
            let max = slice.iter().max().unwrap();

            println!("part2: {}", min+max);
            return min+max;
        }
    }
}

mod tests {
    use super::*;

    #[test]
    fn test_part2() {
    let answer =    part2("10\n20\n30\n40\n50\n", 50);
        assert_eq!(answer, 50);
    }

    #[test]
    fn test_part2_short() {
    let answer =    part2("20\n30\n40\n50\n", 50);
        assert_eq!(answer, 50);
    }

    #[test]
    fn test_part2_140() {
    let answer =    part2("20\n30\n40\n50\n", 140);
        assert_eq!(answer, 70);
    }

    #[test]
    fn test_part2_90() {
    let answer =    part2("1\n20\n30\n40\n100", 90);
        assert_eq!(answer, 60);
    }
}
