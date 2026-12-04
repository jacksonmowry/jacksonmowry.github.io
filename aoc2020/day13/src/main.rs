const INPUT: &str = include_str!("../.part1.input");

fn main() {
    let a = part1(INPUT);
    println!("part1: {a}");

    let a = part2(INPUT);
    println!("part2: {a}");
}

fn part1(input: &str) -> usize {
    let (us, routes) = input.trim().split_once("\n").unwrap();
    let us = us.parse::<usize>().unwrap();
    let routes = routes
        .split(",")
        .filter(|x| *x != "x")
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<Vec<_>>();

    let mut best = usize::MAX;
    let mut route_num = 0;
    for route in routes {
        let time = us.div_ceil(route) * route;

        if time < best {
            best = time;
            route_num = route;
        }
    }

    (best - us) * route_num
}

fn ext_gcd(a: i128, b: i128) -> (i128, i128, i128) {
    if b == 0 {
        (a, 1, 0)
    } else {
        let (g, x, y) = ext_gcd(b, a % b);
        (g, y, x - (a / b) * y)
    }
}

fn merge(r1: i128, m1: i128, r2: i128, m2: i128) -> (i128, i128) {
    let (g, p, _) = ext_gcd(m1, m2);
    let diff = r2 - r1;
    let m2g = m2 / g;

    let k = ((diff / g) % m2g * (p % m2g)).rem_euclid(m2g);
    let lcm = m1 / g * m2;
    ((r1 + m1 * k).rem_euclid(lcm), lcm)
}

fn solve_congruences(eqs: &[(i128, i128)]) -> (i128, i128) {
    let mut acc = (0, 1);
    for &(r, m) in eqs {
        acc = merge(acc.0, acc.1, r.rem_euclid(m), m);
    }

    acc
}

fn smallest_positive_t(system: &[(i128, i128)]) -> i128 {
    let congruences: Vec<(i128, i128)> = system.iter().map(|&(a, c)| (-c, a)).collect();
    let (r, m) = solve_congruences(&congruences);

    r
}

fn part2(input: &str) -> i128 {
    let (_us, routes) = input.trim().split_once("\n").unwrap();
    let routes = routes
        .split(",")
        .enumerate()
        .filter(|x| x.1 != "x")
        .map(|x| (x.1.parse::<i128>().unwrap(), (x.0 as i128)))
        .collect::<Vec<_>>();

    smallest_positive_t(&routes)
}
