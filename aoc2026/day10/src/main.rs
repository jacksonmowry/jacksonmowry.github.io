#![feature(iter_map_windows)]
use std::collections::{BTreeMap, BinaryHeap, VecDeque};

use itertools::Itertools;

const INPUT: &str = include_str!("../.part1.input");

fn main() {
    println!("part1: {}", part1(INPUT));
    println!("part2: {}", part2(INPUT));
}

#[derive(Debug)]
enum Tile {
    Path,
    Crystal,
    Shelter,
}

fn part1(input: &str) -> usize {
    input
        .trim()
        .split("\n\n")
        .map(|region| {
            let mut robots = Vec::new();
            let map = region
                .lines()
                .enumerate()
                .map(|(row, line)| {
                    line.chars()
                        .enumerate()
                        .map(|(col, c)| match c {
                            '.' => Tile::Path,
                            '#' => Tile::Crystal,
                            'S' => Tile::Shelter,
                            '@' => {
                                robots.push((row, col));
                                Tile::Path
                            }
                            _ => panic!(),
                        })
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();

            (robots, map)
        })
        .map(|(robots, map)| solve(&map, &robots))
        .product()
}

fn solve(map: &Vec<Vec<Tile>>, robotos: &Vec<(usize, usize)>) -> usize {
    // Strat: for each robot, bfs to a shelter, path len is answer
    // as long as all destinations are unique
    let paths = paths(map, robotos);

    let shelters = paths.iter().map(|p| p.last().unwrap()).collect::<Vec<_>>();
    eprintln!("Chosen shelters: {shelters:?}");
    if shelters.len() != shelters.iter().unique().count() {
        panic!("Multiple robots on one shelter!");
    }

    paths.into_iter().map(|p| p.len()).sum()
}

fn paths(map: &Vec<Vec<Tile>>, robotos: &Vec<(usize, usize)>) -> Vec<Vec<(usize, usize)>> {
    let mut paths = Vec::new();

    for r in robotos {
        let path = bfs(map, *r);
        paths.push(path);
    }

    paths
}

fn bfs(map: &Vec<Vec<Tile>>, position: (usize, usize)) -> Vec<(usize, usize)> {
    let mut q = VecDeque::from([(0, position)]);
    let mut meta: Vec<Vec<(usize, (usize, usize))>> =
        vec![vec![(usize::MAX, (usize::MAX, usize::MAX)); map[0].len()]; map.len()];
    meta[position.0][position.1].0 = 0;
    let mut end = None;

    while !q.is_empty() {
        let (distance, position) = q.pop_front().unwrap();

        for d in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
            let next_row = position.0 as isize + d.0;
            let next_col = position.1 as isize + d.1;

            if !(0..map.len() as isize).contains(&next_row)
                || !(0..map[0].len() as isize).contains(&next_col)
            {
                continue;
            }

            let next_pos = (next_row as usize, next_col as usize);
            let tile_type = &map[next_pos.0][next_pos.1];
            match tile_type {
                Tile::Path => {}
                Tile::Crystal => continue,
                Tile::Shelter => {}
            }

            if meta[next_pos.0][next_pos.1].0 > distance + 1 {
                meta[next_pos.0][next_pos.1] = (distance + 1, position);

                match tile_type {
                    Tile::Path => {}
                    Tile::Crystal => continue,
                    Tile::Shelter => end = Some(next_pos),
                }

                q.push_back((distance + 1, next_pos));
            }
        }
    }

    let mut path = Vec::new();
    let mut cur = end.unwrap();
    while cur != position {
        path.push(cur);
        cur = meta[cur.0][cur.1].1;
    }

    path.reverse();
    path
}

fn part2(input: &str) -> usize {
    input
        .trim()
        .split("\n\n")
        .map(|region| {
            let mut robots = Vec::new();
            let map = region
                .lines()
                .enumerate()
                .map(|(row, line)| {
                    line.chars()
                        .enumerate()
                        .map(|(col, c)| match c {
                            '.' => Tile::Path,
                            '#' => Tile::Crystal,
                            'S' => Tile::Shelter,
                            '@' => {
                                robots.push((row, col));
                                Tile::Path
                            }
                            _ => panic!(),
                        })
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();

            (robots, map)
        })
        .map(|(robots, map)| dbg!(solve2(&map, &robots)))
        .product()
}

#[derive(PartialEq, Eq)]
struct E {
    cost: usize,
    distance: usize,
    positions: Vec<(usize, usize)>,
}

impl Ord for E {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.cost == other.cost {
            self.distance.cmp(&other.distance)
        } else {
            self.cost.cmp(&other.cost).reverse()
        }
    }
}

impl PartialOrd for E {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn solve2(map: &Vec<Vec<Tile>>, robotos: &Vec<(usize, usize)>) -> usize {
    // We need to search with all robots at once, something like a*
    let paths = paths(map, robotos);
    let shelters = paths.iter().map(|p| *p.last().unwrap()).collect::<Vec<_>>();

    let cost = |cur_rob_positions: &[(usize, usize)]| -> usize {
        cur_rob_positions
            .iter()
            .zip(shelters.iter())
            .map(|(&(ry, rx), (sy, sx))| sy.abs_diff(ry) + sx.abs_diff(rx))
            .max()
            .unwrap_or(0)
    };

    // Queue holds cost to sort by, min heap, so we choose lowest cost
    // Cost is estimated above as max manhatten distance from rob to shelter
    let mut q = BinaryHeap::<E>::from([E {
        cost: cost(robotos),
        distance: 0,
        positions: robotos.clone(),
    }]);

    // Cache holds true distance walked
    let mut cache = BTreeMap::<Vec<(usize, usize)>, usize>::from([(robotos.clone(), 0)]);

    while !q.is_empty() {
        let head = q.pop().unwrap();

        if head.positions == shelters {
            break;
        }

        if head.distance > cache[&head.positions] {
            continue;
        }

        let r_positions = head.positions;

        for d in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
            let next_r_positions = r_positions
                .iter()
                .map(|(y, x)| {
                    let next_row = *y as isize + d.0;
                    let next_col = *x as isize + d.1;

                    if !(0..map.len() as isize).contains(&next_row)
                        || !(0..map[0].len() as isize).contains(&next_col)
                    {
                        (*y, *x)
                    } else {
                        let next_pos = (next_row as usize, next_col as usize);
                        let tile_type = &map[next_pos.0][next_pos.1];
                        if matches!(tile_type, Tile::Crystal) {
                            (*y, *x)
                        } else {
                            next_pos
                        }
                    }
                })
                .collect::<Vec<_>>();

            let cost = cost(&next_r_positions);
            let distance = head.distance + 1;

            let cur_dist = cache.entry(next_r_positions.clone()).or_insert(usize::MAX);
            if distance < *cur_dist {
                *cur_dist = distance;

                q.push(E {
                    cost: cost + distance,
                    distance,
                    positions: next_r_positions,
                });
            }
        }
    }

    cache[&shelters]
}
