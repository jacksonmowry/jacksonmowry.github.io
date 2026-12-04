const INPUT: &str = include_str!("../.part1.input");

fn main() {
    let a = part1(INPUT);
    println!("{a}");

    let a = part2(INPUT);
    println!("{a}");
}

fn part1(input: &str) -> i64 {
    let f = input
        .trim()
        .lines()
        .map(|inst| (&inst[..1], inst[1..].parse::<i64>().unwrap()))
        .fold(('E', 0, 0), |acc, x| match x.0 {
            "N" => (acc.0, acc.1, acc.2 + x.1),
            "S" => (acc.0, acc.1, acc.2 - x.1),
            "E" => (acc.0, acc.1 + x.1, acc.2),
            "W" => (acc.0, acc.1 - x.1, acc.2),
            "L" => (change_dir(acc.0, true, x.1), acc.1, acc.2),
            "R" => (change_dir(acc.0, false, x.1), acc.1, acc.2),
            "F" => {
                let (x, y) = move_units((acc.1, acc.2), acc.0, x.1);
                (acc.0, x, y)
            }
            _ => panic!(),
        });

    f.1.abs() + f.2.abs()
}

fn change_dir(dir: char, left: bool, angle: i64) -> char {
    let dirs = ['N', 'E', 'S', 'W'];
    let cur = dirs.iter().position(|x| *x == dir).unwrap() as i64;

    let steps = angle / 90;

    if left {
        dirs[(cur - steps) as usize % dirs.len()]
    } else {
        dirs[(cur + steps) as usize % dirs.len()]
    }
}

fn move_units(cur: (i64, i64), dir: char, units: i64) -> (i64, i64) {
    match dir {
        'N' => (cur.0, cur.1 + units),
        'S' => (cur.0, cur.1 - units),
        'E' => (cur.0 + units, cur.1),
        'W' => (cur.0 - units, cur.1),
        _ => panic!(),
    }
}

fn part2(input: &str) -> i64 {
    let f = input
        .trim()
        .lines()
        .map(|inst| (&inst[..1], inst[1..].parse::<i64>().unwrap()))
        .fold(('E', 10, 1, 0, 0), |acc, x| match x.0 {
            "N" => (acc.0, acc.1, acc.2 + x.1, acc.3, acc.4),
            "S" => (acc.0, acc.1, acc.2 - x.1, acc.3, acc.4),
            "E" => (acc.0, acc.1 + x.1, acc.2, acc.3, acc.4),
            "W" => (acc.0, acc.1 - x.1, acc.2, acc.3, acc.4),
            "L" => {
                let rot = rotate((acc.1, acc.2), true, x.1);
                (acc.0, rot.0, rot.1, acc.3, acc.4)
            }
            "R" => {
                let rot = rotate((acc.1, acc.2), false, x.1);
                (acc.0, rot.0, rot.1, acc.3, acc.4)
            }
            "F" => {
                let (x, y) = move_ship((acc.3, acc.4), (acc.1, acc.2), x.1);
                (acc.0, acc.1, acc.2, x, y)
            }
            _ => panic!(),
        });

    eprintln!("{f:?}");
    f.3.abs() + f.4.abs()
}

fn rotate(xy: (i64, i64), left: bool, deg: i64) -> (i64, i64) {
    match deg {
        0 => xy,
        90 => {
            if left {
                (-xy.1, xy.0)
            } else {
                (xy.1, -xy.0)
            }
        }
        180 => (-xy.0, -xy.1),
        270 => {
            if left {
                (xy.1, -xy.0)
            } else {
                (-xy.1, xy.0)
            }
        }
        _ => panic!(),
    }
}

fn move_ship(xy: (i64, i64), waypoint: (i64, i64), times: i64) -> (i64, i64) {
    (xy.0 + waypoint.0 * times, xy.1 + waypoint.1 * times)
}
