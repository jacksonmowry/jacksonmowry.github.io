#[derive(Debug)]
struct Node {
    x: i32,
    y: i32,
    edges: Vec<i32>,
}

fn walk(current_idx: i32, path: &mut Vec<i32>, graph: &Vec<Node>) -> i32 {
    if current_idx as usize == graph.len() - 1 {
        return 1;
    }

    let mut sum = 0;

    for edge in &graph[current_idx as usize].edges {
        if !path.contains(edge as &i32) {
            path.push(*edge);
            sum += walk(*edge, path, graph);
            path.pop();
        }
    }

    return sum;
}

fn main() {
    let mut graph: Vec<_> = std::io::stdin()
        .lines()
        .into_iter()
        .filter(|line| line.as_ref().unwrap().starts_with("#"))
        .map(|line| {
            let unwrapped = line.unwrap();
            let parts: Vec<&str> = unwrapped.split(" ").collect();

            Node {
                x: i32::from_str_radix(parts[1].split("X").last().unwrap(), 10).unwrap(),
                y: i32::from_str_radix(parts[2].split("Y").last().unwrap(), 10).unwrap(),
                edges: vec![],
            }
        })
        .collect();

    for i in 0..graph.len() {
        for j in 0..graph.len() {
            if i == j {
                continue;
            }

            let dist = i32::abs(graph[i].x - graph[j].x) + i32::abs(graph[i].y - graph[j].y);

            if dist <= 5 {
                graph[i].edges.push(j.try_into().unwrap());
            }
        }
    }

    let mut path = vec![0];
    let part1 = walk(0, &mut path, &graph);

    println!("part1: {}", part1);
}
