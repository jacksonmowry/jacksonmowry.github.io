use std::collections::{BTreeMap, HashMap};

use itertools::Itertools;

const INPUT: &str = include_str!("../.part1.input");

fn main() {
    let mut locs = build_locs(INPUT);
    println!("part1: {:?}", rec(&mut locs, &"SHOVEL".to_string()));

    let mut locs2 = build_locs2(INPUT);
    println!(
        "part2: {:?}",
        solve_start(INPUT, &mut locs2, &"X".to_string())
    );
}

#[derive(Clone, Debug)]
enum Location {
    At(isize, isize),
    Relative((isize, isize), String),
    Between(String, String),
}

fn build_locs(input: &str) -> BTreeMap<String, Location> {
    input
        .trim()
        .lines()
        .map(|line| {
            // X is...
            //      at x,y
            //      +x,-y from Y
            //      between Y and Z
            let parts = line.split(' ').collect::<Vec<_>>();

            let name = parts[0].to_string();

            match parts[2] {
                "at" => {
                    let coords = parts[3].split(',').collect::<Vec<_>>();
                    let x = coords[0].parse::<isize>().unwrap();
                    let y = coords[1].parse::<isize>().unwrap();

                    (name, Location::At(x, y))
                }
                "between" => {
                    let a = parts[3].to_string();
                    let b = parts[5].to_string();

                    (name, Location::Between(a, b))
                }
                _ => {
                    let coords = parts[2].split(',').collect::<Vec<_>>();
                    let x = coords[0].parse::<isize>().unwrap();
                    let y = coords[1].parse::<isize>().unwrap();

                    let anchor = parts[4].to_string();

                    (name, Location::Relative((x, y), anchor))
                }
            }
        })
        .collect()
}

fn rec(locs: &mut BTreeMap<String, Location>, find: &String) -> (isize, isize) {
    let Some(entry) = locs.get(find).cloned() else {
        panic!("Can't find {find}")
    };

    match entry {
        Location::At(x, y) => (x, y),
        Location::Relative((x, y), from) => {
            let from_loc = rec(locs, &from);

            *locs.get_mut(find).unwrap() = Location::At(from_loc.0 + x, from_loc.1 + y);

            (from_loc.0 + x, from_loc.1 + y)
        }
        Location::Between(a, b) => {
            let a_loc = rec(locs, &a);
            let b_loc = rec(locs, &b);

            *locs.get_mut(find).unwrap() =
                Location::At((a_loc.0 + b_loc.0) / 2, (a_loc.1 + b_loc.1) / 2);

            ((a_loc.0 + b_loc.0) / 2, (a_loc.1 + b_loc.1) / 2)
        }
    }
}

#[derive(Clone, Debug)]
struct Location2 {
    at: Option<(isize, isize)>,
    constraints: Vec<Constraint>,
}

#[derive(Clone, Debug)]
enum Constraint {
    Relative((isize, isize), String),
    Between(String, String),
}

fn build_locs2(input: &str) -> BTreeMap<String, Location2> {
    input
        .trim()
        .lines()
        .map(|line| {
            // X is...
            //      at x,y
            //      +x,-y from Y
            //      between Y and Z
            let parts = line.split(' ').collect::<Vec<_>>();

            let name = parts[0].to_string();

            match parts[2] {
                "at" => {
                    let coords = parts[3].split(',').collect::<Vec<_>>();
                    let x = coords[0].parse::<isize>().unwrap();
                    let y = coords[1].parse::<isize>().unwrap();

                    (name, Location::At(x, y))
                }
                "between" => {
                    let a = parts[3].to_string();
                    let b = parts[5].to_string();

                    (name, Location::Between(a, b))
                }
                _ => {
                    let coords = parts[2].split(',').collect::<Vec<_>>();
                    let x = coords[0].parse::<isize>().unwrap();
                    let y = coords[1].parse::<isize>().unwrap();

                    let anchor = parts[4].to_string();

                    (name, Location::Relative((x, y), anchor))
                }
            }
        })
        .into_group_map()
        .into_iter()
        .map(|(name, locs)| {
            let mut at = None;
            let mut constraints = Vec::new();

            for l in locs {
                match l {
                    Location::At(x, y) => at = Some((x, y)),
                    Location::Relative(rel, from) => {
                        constraints.push(Constraint::Relative(rel, from))
                    }
                    Location::Between(a, b) => constraints.push(Constraint::Between(a, b)),
                }
            }

            (name, Location2 { at, constraints })
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
enum Equation<'a> {
    Relative {
        x: &'a str,
        from: &'a str,
        delta: (isize, isize),
    },
    Between {
        x: &'a str,
        a: &'a str,
        b: &'a str,
    },
}

struct Point<'a> {
    fixed: Option<(f64, f64)>,
    constraints: Vec<Thing<'a>>,
    point: (f64, f64),
}

enum Thing<'a> {
    Relative(&'a str, (isize, isize)),
    Between(Option<&'a str>, Option<&'a str>, Option<&'a str>),
}

fn iterative_relaxation(locs: &BTreeMap<String, Location2>, find: &str) -> (isize, isize) {
    let mut points = BTreeMap::<&str, _>::new();
    let mut known: BTreeMap<&str, (isize, isize)> = BTreeMap::new();
    let mut eqs: Vec<Equation> = Vec::new();

    for (name, loc) in locs {
        if let Some((x, y)) = loc.at {
            points.insert(
                name,
                Point {
                    fixed: Some((x as f64, y as f64)).into(),
                    constraints: Vec::new(),
                    point: (x as f64, y as f64).into(),
                },
            );
            known.insert(name, (x, y));
        } else {
            points.insert(
                name,
                Point {
                    fixed: None.into(),
                    constraints: Vec::new(),
                    point: (0., 0.).into(),
                },
            );
        }

        for c in &loc.constraints {
            eqs.push(match c {
                Constraint::Relative(rel, from) => Equation::Relative {
                    x: name,
                    from,
                    delta: *rel,
                },
                Constraint::Between(a, b) => Equation::Between { x: name, a, b },
            });
        }
    }

    for &eq in eqs.iter() {
        match eq {
            Equation::Relative { x, from, delta } => {
                points
                    .entry(x)
                    .or_insert(Point {
                        fixed: None.into(),
                        constraints: Vec::new(),
                        point: (0., 0.).into(),
                    })
                    .constraints
                    .push(Thing::Relative(from, delta));
                points
                    .entry(from)
                    .or_insert(Point {
                        fixed: None.into(),
                        constraints: Vec::new(),
                        point: (0., 0.).into(),
                    })
                    .constraints
                    .push(Thing::Relative(x, (-delta.0, -delta.1)));
            }
            Equation::Between { x, a, b } => {
                points
                    .entry(x)
                    .or_insert(Point {
                        fixed: None.into(),
                        constraints: Vec::new(),
                        point: (0., 0.).into(),
                    })
                    .constraints
                    .push(Thing::Between(None, Some(a), Some(b)));
                points
                    .entry(a)
                    .or_insert(Point {
                        fixed: None.into(),
                        constraints: Vec::new(),
                        point: (0., 0.).into(),
                    })
                    .constraints
                    .push(Thing::Between(Some(x), None, Some(b)));
                points
                    .entry(b)
                    .or_insert(Point {
                        fixed: None.into(),
                        constraints: Vec::new(),
                        point: (0., 0.).into(),
                    })
                    .constraints
                    .push(Thing::Between(Some(x), Some(a), None));
            }
        }
    }

    loop {
        let mut absolute_error = 0.0f64;

        for p_key in points.keys().map(|x| x.to_string()).collect_vec() {
            let p = &points[p_key.as_str()];
            if p.fixed.is_some() {
                continue;
            }

            let mut delta = (0., 0.);

            for c in &p.constraints {
                match c {
                    Thing::Relative(from, offset) => {
                        let from_p = points[from].point;
                        let us = p.point;

                        let delta_us = (
                            from_p.0 + offset.0 as f64 - us.0,
                            from_p.1 + offset.1 as f64 - us.1,
                        );

                        delta.0 += delta_us.0;
                        delta.1 += delta_us.1;
                    }
                    Thing::Between(a, b, c) => match (a, b, c) {
                        (None, Some(b), Some(c)) => {
                            // We're the midpoint, b/c are the ends
                            let bp = points[b].point;
                            let cp = points[c].point;
                            let us = p.point;

                            let delta_us = ((bp.0 + cp.0) / 2. - us.0, (bp.1 + cp.1) / 2. - us.1);

                            delta.0 += delta_us.0;
                            delta.1 += delta_us.1;
                        }
                        (Some(a), None, Some(c)) => {
                            // We're the left edge, a is middle, c is right end (assuming we're looking at a diagonal vector going up and to the right)
                            let ap = points[a].point;
                            let cp = points[c].point;
                            let us = p.point;

                            let delta_us =
                                (ap.0 + (ap.0 - cp.0) - us.0, ap.1 + (ap.1 - cp.1) - us.1);

                            delta.0 += delta_us.0;
                            delta.1 += delta_us.1;
                        }
                        (Some(a), Some(b), None) => {
                            // We're the right edge
                            let ap = points[a].point;
                            let bp = points[b].point;
                            let us = p.point;

                            let delta_us =
                                (ap.0 + (ap.0 - bp.0) - us.0, ap.1 + (ap.1 - bp.1) - us.1);

                            delta.0 += delta_us.0;
                            delta.1 += delta_us.1;
                        }
                        _ => panic!(),
                    },
                }
            }

            delta.0 /= p.constraints.len() as f64;
            delta.1 /= p.constraints.len() as f64;

            let old = p.point;

            points.get_mut(p_key.as_str()).unwrap().point =
                (old.0 + delta.0 * 1., old.1 + delta.1 * 1.);

            absolute_error += delta.0.abs() + delta.1.abs();
        }

        let mae = absolute_error / (points.len() as f64);
        if mae < 1e-6 {
            let p = points[find].point;
            return (p.0.round() as isize, p.1.round() as isize);
        }
    }
}

fn solve_start(input: &str, locs: &BTreeMap<String, Location2>, find: &str) -> (isize, isize) {
    let mut known: BTreeMap<&str, (f64, f64)> = BTreeMap::new();

    for (name, loc) in locs {
        if let Some((x, y)) = loc.at {
            known.insert(name, (x as f64, y as f64));
        }
    }

    solve(input, &known, find)
}

fn solve(input: &str, known: &BTreeMap<&str, (f64, f64)>, target: &str) -> (isize, isize) {
    let mut col: HashMap<&str, usize> = HashMap::new();
    let mut rows: Vec<(HashMap<usize, f64>, (f64, f64))> = Vec::new();

    for line in input.trim().lines() {
        if line.contains(" at ") {
            continue;
        }

        let (terms, mut rhs) = pattern(line);
        let mut row: HashMap<usize, f64> = HashMap::new();

        for (node, coef) in terms {
            if let Some(known_node) = known.get(node) {
                rhs.0 -= coef * known_node.0;
                rhs.1 -= coef * known_node.1;
            } else {
                let next = col.len();
                let c = *col.entry(node).or_insert(next);

                *row.entry(c).or_insert(0.0) += coef;
            }
        }

        rows.push((row, rhs));
    }

    let mut matrix: Vec<Vec<f64>> = Vec::new();
    for (nodes, (x, y)) in rows {
        let mut dense_row = vec![0.; col.len() + 2];
        let cols = dense_row.len();

        for (col_idx, coeff) in nodes {
            dense_row[col_idx] = coeff;
        }

        dense_row[cols - 2] = x;
        dense_row[cols - 1] = y;

        matrix.push(dense_row);
    }

    let mut r = 0usize;

    for c in 0..col.len() {
        let pivot = matrix
            .iter()
            .map(|row| row[c])
            .enumerate()
            .skip(r)
            .max_by(|(_aidx, aval), (_bidx, bval)| aval.abs().total_cmp(&bval.abs()))
            .map(|(idx, _val)| idx)
            .unwrap();

        if matrix[pivot][c].abs() < 1e-9 {
            continue;
        }

        matrix.swap(r, pivot);

        let divisor = matrix[r][c];
        for i in 0..matrix[r].len() {
            matrix[r][i] /= divisor;
        }

        for i in 0..matrix.len() {
            if i == r {
                continue;
            }

            let factor = matrix[i][c];
            if factor != 0. {
                for j in 0..matrix[i].len() {
                    matrix[i][j] -= factor * matrix[r][j];
                }
            }
        }

        r += 1;
    }

    let c = col[target];

    for row in matrix {
        if row[c].round() != 1. {
            continue;
        }

        let mut valid = true;
        for col in 0..row.len() - 2 {
            if col == c {
                continue;
            }

            if row[col].abs() > 1e-9 {
                valid = false;
                break;
            }
        }

        if valid {
            return (
                row[row.len() - 2].round() as isize,
                row[row.len() - 1].round() as isize,
            );
        }
    }

    todo!()
}

fn pattern(line: &str) -> (Vec<(&str, f64)>, (f64, f64)) {
    let parts = line.split(' ').collect_vec();
    // X is...
    //      at x,y
    //      +x,-y from Y
    //      between Y and Z
    if parts[2] == "between" {
        (
            vec![(parts[0], 2.), (parts[3], -1.), (parts[5], -1.)],
            (0., 0.),
        )
    } else {
        let deltas = parts[2].split(',').collect_vec();
        let delta = (
            deltas[0].parse::<f64>().unwrap(),
            deltas[1].parse::<f64>().unwrap(),
        );
        (vec![(parts[0], 1.), (parts[4], -1.)], delta)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn example_1() {
        let mut locs = build_locs(EXAMPLE);
        assert_eq!(rec(&mut locs, &"SHOVEL".to_string()), (10185, 13797));
    }
}
