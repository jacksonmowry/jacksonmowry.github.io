use std::cmp::Ordering;

#[derive(Debug)]
struct X {
    occupied: bool,
    dist: i32,
    cost: i32,
}

#[derive(Copy, Clone, Eq, PartialEq, PartialOrd)]
struct Y {
    dist: i32,
    row: i32,
    col: i32,
}

impl Ord for Y {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .dist
            .cmp(&self.dist)
            .then_with(|| self.row.cmp(&other.row))
            .then_with(|| self.col.cmp(&other.col))
    }
}

fn main() {
    let mut map: Vec<Vec<X>> = std::io::stdin()
        .lines()
        .into_iter()
        .map(|line| {
            line.unwrap()
                .chars()
                .map(|c| X {
                    occupied: c == '#',
                    dist: i32::MAX,
                    cost: 1,
                })
                .collect()
        })
        .collect();

    for row in 0..map.len() {
        for col in 0..map[0].len() {
            // Check all 8
            if row != 0 {
                map[row][col].cost += map[row - 1][col].occupied as i32;
            }
            if row < map.len() - 1 {
                map[row][col].cost += map[row + 1][col].occupied as i32;
            }
            if col != 0 {
                map[row][col].cost += map[row][col - 1].occupied as i32;
            }
            if col < map[0].len() - 1 {
                map[row][col].cost += map[row][col + 1].occupied as i32;
            }
            if row != 0 && col != 0 {
                map[row][col].cost += map[row - 1][col - 1].occupied as i32;
            }
            if row != 0 && col < map[0].len() - 1 {
                map[row][col].cost += map[row - 1][col + 1].occupied as i32;
            }
            if row < map.len() - 1 && col != 0 {
                map[row][col].cost += map[row + 1][col - 1].occupied as i32;
            }
            if row < map.len() - 1 && col < map[0].len() - 1 {
                map[row][col].cost += map[row + 1][col + 1].occupied as i32;
            }

            if map[row][col].cost > 2 {
                map[row][col].cost = 2;
            }
        }
    }

    let mut q = std::collections::BinaryHeap::new();
    q.push(Y {
        dist: 0,
        row: 0,
        col: 0,
    });

    while q.len() > 0 {
        let item = q.pop().unwrap();

        if item.dist < map[item.row as usize][item.col as usize].dist {
            map[item.row as usize][item.col as usize].dist = item.dist;
        }

        if item.row != 0
            && !map[item.row as usize - 1][item.col as usize].occupied
            && map[item.row as usize - 1][item.col as usize].dist > item.dist + 1
        {
            q.push(Y {
                dist: item.dist + 1,
                row: item.row - 1,
                col: item.col,
            });
        }
        if item.row < map.len() as i32 - 1
            && !map[item.row as usize + 1][item.col as usize].occupied
            && map[item.row as usize + 1][item.col as usize].dist > item.dist + 1
        {
            q.push(Y {
                dist: item.dist + 1,
                row: item.row + 1,
                col: item.col,
            });
        }
        if item.col != 0
            && !map[item.row as usize][item.col as usize - 1].occupied
            && map[item.row as usize][item.col as usize - 1].dist > item.dist + 1
        {
            q.push(Y {
                dist: item.dist + 1,
                row: item.row,
                col: item.col - 1,
            });
        }
        if item.col < map[0].len() as i32 - 1
            && !map[item.row as usize][item.col as usize + 1].occupied
            && map[item.row as usize][item.col as usize + 1].dist > item.dist + 1
        {
            q.push(Y {
                dist: item.dist + 1,
                row: item.row,
                col: item.col + 1,
            });
        }
    }

    println!("part1: {}", map.last().unwrap().last().unwrap().dist);
    drop(q);

    for row in &mut map {
        for col in row {
            col.dist = i32::MAX;
        }
    }

    let mut q = std::collections::BinaryHeap::new();
    q.push(Y {
        dist: 0,
        row: 0,
        col: 0,
    });

    while q.len() > 0 {
        let item = q.pop().unwrap();

        if item.dist < map[item.row as usize][item.col as usize].dist {
            map[item.row as usize][item.col as usize].dist = item.dist;
        }

        if item.row != 0
            && !map[item.row as usize - 1][item.col as usize].occupied
            && map[item.row as usize - 1][item.col as usize].dist
                > item.dist + map[item.row as usize - 1][item.col as usize].cost
        {
            q.push(Y {
                dist: item.dist + map[item.row as usize - 1][item.col as usize].cost,
                row: item.row - 1,
                col: item.col,
            });
        }
        if item.row < map.len() as i32 - 1
            && !map[item.row as usize + 1][item.col as usize].occupied
            && map[item.row as usize + 1][item.col as usize].dist
                > item.dist + map[item.row as usize + 1][item.col as usize].cost
        {
            q.push(Y {
                dist: item.dist + map[item.row as usize + 1][item.col as usize].cost,
                row: item.row + 1,
                col: item.col,
            });
        }
        if item.col != 0
            && !map[item.row as usize][item.col as usize - 1].occupied
            && map[item.row as usize][item.col as usize - 1].dist
                > item.dist + map[item.row as usize][item.col as usize - 1].cost
        {
            q.push(Y {
                dist: item.dist + map[item.row as usize][item.col as usize - 1].cost,
                row: item.row,
                col: item.col - 1,
            });
        }
        if item.col < map[0].len() as i32 - 1
            && !map[item.row as usize][item.col as usize + 1].occupied
            && map[item.row as usize][item.col as usize + 1].dist
                > item.dist + map[item.row as usize][item.col as usize + 1].cost
        {
            q.push(Y {
                dist: item.dist + map[item.row as usize][item.col as usize + 1].cost,
                row: item.row,
                col: item.col + 1,
            });
        }
    }

    println!("part2: {}", map.last().unwrap().last().unwrap().dist);
}
