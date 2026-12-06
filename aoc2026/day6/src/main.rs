use std::collections::{HashMap, HashSet, VecDeque};

use itertools::{iproduct, Itertools};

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
        let dead: HashSet<usize> = graph
            .iter()
            .filter(|(_, n)| n.connections.len() != 4)
            .map(|(&id, _)| id)
            .collect();

        graph.retain(|id, _| !dead.contains(id));

        for n in graph.values_mut() {
            n.connections.retain(|x| !dead.contains(x));
        }

        match graph.len() {
            1 => return *graph.keys().next().unwrap(),
            0 => unreachable!(),
            _ => {}
        }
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
            let posb = distances_from(&mut graph, [1, 2, 3], *corner_id);

            (
                *corner_id,
                constraints
                    .iter()
                    .zip(posb)
                    .map(|x| circle(*x.0, x.1 as isize))
                    .reduce(|acc, x| &acc & &x)
                    .unwrap(),
            )
        })
        .collect::<HashMap<usize, HashSet<(isize, isize)>>>();

    let (w, h) = {
        let mut distances = [
            distances_from_single(&mut graph, corners[0], corners[1]),
            distances_from_single(&mut graph, corners[0], corners[2]),
            distances_from_single(&mut graph, corners[0], corners[3]),
        ];
        distances.sort_unstable();

        (distances[0], distances[1])
    };

    let node_id_and_coord: Vec<(usize, (isize, isize))> = iproduct!(&corners, &corners)
        .filter(|(a, b)| a != b)
        .map(|(a, b)| {
            (
                &corner_possible_locations[a],
                &corner_possible_locations[b],
                *a,
            )
        })
        .filter_map(|(a, b, id)| {
            a.iter()
                .filter(|&&y| {
                    b.iter().any(|&z| {
                        let dist = manhattan_dist(y, z);
                        (dist == w || dist == h) && (y.0 == z.0 || y.1 == z.1)
                    })
                })
                .exactly_one()
                .ok()
                .map(|&p| (id, p))
        })
        .unique_by(|x| x.1)
        .chain([1, 2, 3].into_iter().zip(constraints))
        .collect();

    let dists = distances_from(&mut graph, node_id_and_coord.iter().map(|x| x.0), find);

    node_id_and_coord
        .iter()
        .map(|x| x.1)
        .zip(dists)
        .map(|x| circle(x.0, x.1 as isize))
        .reduce(|acc, s| &acc & &s)
        .unwrap()
        .into_iter()
        .next()
        .unwrap()
}

fn distances_from(
    graph: &mut HashMap<usize, Node>,
    known: impl IntoIterator<Item = usize>,
    from: usize,
) -> Vec<usize> {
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
        .into_iter()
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
                .into_iter()
                .map(move |y| (x + p.0 as isize, y + p.1 as isize))
        })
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
        for c in rest.split(',') {
            let c = c.parse::<usize>().unwrap();

            graph
                .entry(id)
                .or_insert(Node {
                    connections: HashSet::new(),
                    distance: usize::MAX,
                })
                .connections
                .insert(c);
            graph
                .entry(c)
                .or_insert(Node {
                    connections: HashSet::new(),
                    distance: usize::MAX,
                })
                .connections
                .insert(id);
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
