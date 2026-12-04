use std::io;

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd, Clone)]
struct X {
    off: Option<i32>,
    on: Option<i32>,
    id: i32,
}

fn main() {
    let mut xs: Vec<X> = vec![];
    let mut last_ts = 0;

    let lines = io::stdin().lines();
    for line in lines {
        let unwrapped = line.unwrap();
        let parts = unwrapped.split(" ").collect::<Vec<&str>>();

        let time = i32::from_str_radix(parts[0].split("=").last().unwrap(), 10).unwrap();
        let id = i32::from_str_radix(parts[1].split("#").last().unwrap(), 10).unwrap();
        let state = parts[2];
        last_ts = std::cmp::max(last_ts, time);

        let mut found: bool = false;
        for i in (0..xs.len()).rev() {
            let x = &mut xs[i];

            // Checking for an existing entry that is current off that we need to turn back on
            if state == "enabled" && x.on.is_none() && x.id == id {
                x.on = Some(time);
                found = true;
            }
        }

        if !found {
            // Insert
            xs.push({
                X {
                    off: Some(time),
                    on: None,
                    id: id,
                }
            });
        }
    }

    last_ts += 1;

    // Go through any entries which have an empty `on` and set them to last_ts
    for x in &mut xs {
        if x.on.is_none() {
            x.on = Some(last_ts);
        }
    }

    let max = xs
        .clone()
        .into_iter()
        .map(|x| x.on.unwrap() - x.off.unwrap())
        .max();
    println!("part1: {}", max.unwrap());

    xs.sort();
    for i in 1..xs.len() {
        assert!(xs[i - 1] < xs[i]);
    }

    let mut max_off = 0i64;
    let mut counter = 0i64;
    let mut len = 0;
    for t in 0..=last_ts {
        let count_start = counter;

        for r in &xs {
            assert!(r.off.is_some() && r.on.is_some());

            if r.off.unwrap() > t && r.on.unwrap() > t {
                break;
            }

            if r.off.unwrap() == t {
                counter += 1;
            }
            if r.on.unwrap() == t {
                counter -= 1;
            }
        }

        if max_off == counter && count_start == counter {
            len += 1;
        } else if max_off == counter && count_start != counter {
            len = 1;
        } else if counter > max_off {
            max_off = counter;
            len = 1;
        }
    }

    println!("part2: {}", len);
}
