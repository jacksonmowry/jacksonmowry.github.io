use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;
use tap::Pipe;

const INPUT: &str = include_str!("../.part1.input");

fn main() {
    println!("part1: {}", part1(INPUT));
    println!(
        "part2: {:?}",
        part2(INPUT, [(47, 30), (29, 59), (56, 35)], 2026)
    );
}

#[derive(Debug, Clone)]
struct Node {
    connections: HashSet<usize>,
    distance: usize,
}

fn part1(input: &str) -> usize {
    let mut graph = build_graph(input);

    // Find all nodes with `connections.len()` == 4
    // Then we create a new graph for all nodes where that is true
    // Repeat until we have 1 node
    loop {
        let subgraph = graph
            .iter()
            .filter(|x| x.1.connections.len() == 4)
            .collect::<HashMap<_, _>>();

        let mut new_graph = HashMap::<usize, Node>::new();

        for node in subgraph.iter() {
            new_graph.insert(
                **node.0,
                Node {
                    connections: node
                        .1
                        .connections
                        .iter()
                        .filter(|x| subgraph.contains_key(x))
                        .map(|x| *x)
                        .collect(),
                    distance: usize::MAX,
                },
            );
        }

        if new_graph.len() == 1 {
            let x = new_graph.iter().next().unwrap();

            return *x.0;
        } else if new_graph.len() == 0 {
            unreachable!();
        }

        graph = new_graph;
    }
}

fn part2(input: &str, constraints: [(isize, isize); 3], find: usize) -> (isize, isize) {
    let mut graph = build_graph(input);

    let corners = graph
        .iter()
        .filter(|x| x.1.connections.len() == 2)
        .map(|x| *x.0)
        .collect::<Vec<_>>();

    let corner_possible_locations = corners
        .iter()
        .map(|corner_id| {
            let posb = distances_from(&mut graph, &vec![1, 2, 3], *corner_id);

            (
                *corner_id,
                constraints
                    .iter()
                    .zip(posb)
                    .map(|x| circle(*x.0, x.1 as isize))
                    .reduce(|acc, x| &acc & &x)
                    .unwrap()
                    .into_iter()
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<HashMap<usize, Vec<(isize, isize)>>>();

    let (w, h) = {
        let distances = [
            distances_from_single(&mut graph, corners[0], corners[1]),
            distances_from_single(&mut graph, corners[0], corners[2]),
            distances_from_single(&mut graph, corners[0], corners[3]),
        ]
        .into_iter()
        .sorted()
        .collect::<Vec<_>>();

        (distances[0], distances[1])
    };

    corners
        .iter()
        .permutations(2)
        .map(|x| {
            (
                &corner_possible_locations[x[0]],
                &corner_possible_locations[x[1]],
                *x[0],
            )
        })
        .map(|x| {
            (
                x.2,
                x.0.iter()
                    .filter(|y| {
                        x.1.iter().any(|z| {
                            let dist = manhattan_dist(**y, *z);
                            (dist == w || dist == h) && (y.0 == z.0 || y.1 == z.1)
                        })
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .filter(|x| x.1.len() == 1)
        .map(|x| (x.0, **x.1.first().unwrap()))
        .unique_by(|x| x.1)
        .into_iter()
        .collect::<Vec<(usize, (isize, isize))>>()
        .into_iter()
        .chain([1usize, 2, 3].into_iter().zip(constraints))
        .collect::<Vec<_>>()
        .pipe(|x| {
            x.iter()
                .map(|y| y.1)
                .zip(distances_from(
                    &mut graph,
                    &x.iter().map(|y| y.0).collect(),
                    find,
                ))
                .collect::<Vec<_>>()
        })
        .iter()
        .map(|x| circle(x.0, x.1 as isize))
        .reduce(|acc, s| &acc & &s)
        .unwrap()
        .into_iter()
        .next()
        .unwrap()
}

fn distances_from(graph: &mut HashMap<usize, Node>, known: &Vec<usize>, from: usize) -> Vec<usize> {
    let mut q = VecDeque::<usize>::from([from]);
    for (_k, v) in graph.iter_mut() {
        v.distance = usize::MAX;
    }
    graph.get_mut(&from).unwrap().distance = 0;

    while !q.is_empty() {
        let head = q.pop_front().unwrap();
        let cur_dist = graph.get(&head).unwrap().distance;

        for c in graph.get(&head).unwrap().connections.clone() {
            let con = graph.get_mut(&c).unwrap();

            if cur_dist + 1 < con.distance {
                con.distance = cur_dist + 1;
                q.push_back(c);
            }
        }
    }

    known
        .iter()
        .map(|x| {
            let n = graph.get(&x).unwrap();
            n.distance
        })
        .collect()
}

fn distances_from_single(graph: &mut HashMap<usize, Node>, from: usize, to: usize) -> usize {
    let mut q = VecDeque::<usize>::from([from]);
    for (_k, v) in graph.iter_mut() {
        v.distance = usize::MAX;
    }
    graph.get_mut(&from).unwrap().distance = 0;

    while !q.is_empty() {
        let head = q.pop_front().unwrap();
        let cur_dist = graph.get(&head).unwrap().distance;

        for c in graph.get(&head).unwrap().connections.clone() {
            let con = graph.get_mut(&c).unwrap();

            if cur_dist + 1 < con.distance {
                con.distance = cur_dist + 1;
                q.push_back(c);
            }
        }
    }

    graph.get(&to).unwrap().distance
}

fn circle(p: (isize, isize), dist: isize) -> HashSet<(isize, isize)> {
    (-dist..=dist)
        .flat_map(|x| {
            let dy = (dist).abs_diff(x.abs()) as isize;
            [-dy, dy]
                .iter()
                .map(|&y| (x + p.0 as isize, y + p.1 as isize))
                .collect::<Vec<_>>()
        })
        .unique()
        .collect()
}

fn manhattan_dist(a: (isize, isize), b: (isize, isize)) -> usize {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}

fn build_graph(input: &str) -> HashMap<usize, Node> {
    let mut graph = HashMap::<usize, Node>::new();

    for line in input.trim().lines() {
        let (id, rest) = line.split_once('-').unwrap();
        let id = id.parse::<usize>().unwrap();
        let rest = rest
            .split(',')
            .map(|x| x.parse::<usize>().unwrap())
            .collect::<HashSet<_>>();

        for c in rest.iter() {
            if let Some(x) = graph.get_mut(&c) {
                x.connections.insert(id);
            } else {
                // Turns out the LHS of the input does not contain all nodes
                // This bit me at first, so we need to insert new nodes for
                // our connections if they don't yet exist
                graph.insert(
                    *c,
                    Node {
                        connections: HashSet::from([id]),
                        distance: usize::MAX,
                    },
                );
            }
        }

        graph.insert(
            id,
            Node {
                connections: rest,
                distance: usize::MAX,
            },
        );
    }

    for id in graph.clone().keys() {
        let node_connections = graph.get(id).unwrap().connections.clone();
        for connected_id in node_connections {
            graph
                .get_mut(&connected_id)
                .unwrap()
                .connections
                .insert(*id);
        }
    }

    graph
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn example() {
        assert_eq!(part1(INPUT), 6);
    }

    #[test]
    fn example2() {
        assert_eq!(part2(INPUT, [(11, 20), (10, 22), (12, 20)], 7), (12, 22));
    }
}
