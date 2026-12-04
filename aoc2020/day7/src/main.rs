use std::collections::BTreeMap;

const INPUT: &str = include_str!("../.part1.input");

fn main() {
    part1();
    part2();
}

#[derive(Debug)]
struct Node {
    name: String,
    contains_us: Vec<String>,
    we_contain: Vec<String>,
}

fn part1() {
    let mut bags = BTreeMap::<String, Node>::new();

    INPUT.split("\n").filter(|x| x.len() != 0).for_each(|line| {
        let parts = line.split(' ').collect::<Vec<_>>();

        let name = parts[..2].join(" ").to_string();
        // let mut contains_us = Vec::new();
        let mut we_contain = Vec::new();

        let mut cursor = 4;
        while cursor < parts.len() {
            if parts[cursor] == "no" {
                break;
            }

            let _count = parts[cursor];
            let nested_name = parts[cursor + 1..cursor + 3].join(" ").to_string();
            let donep = parts[cursor + 3];

            we_contain.push(nested_name);

            if donep.ends_with('.') {
                break;
            }

            cursor += 4;
        }

        bags.insert(
            name.clone(),
            Node {
                name: name.clone(),
                contains_us: Vec::new(),
                we_contain,
            },
        );
    });

    let keys = &bags.keys().map(|x| x.to_string()).collect::<Vec<_>>();

    for k in keys {
        let we_contain = bags.get(k).unwrap().we_contain.clone();

        for nested in we_contain {
            let child = bags.get_mut(&nested).unwrap();
            child.contains_us.push(k.to_string());
        }
    }

    let us = "shiny gold".to_string();
    let mut can_contain_us = bags
        .iter()
        .filter(|e| e.1.we_contain.contains(&us))
        .map(|e| e.0.to_owned())
        .collect::<Vec<_>>();

    let mut cursor = 0;
    while cursor < can_contain_us.len() {
        // Search for what can contain this current entry, becasue if it contains us, then its parent can also contain us
        let inner_us = can_contain_us[cursor].to_string();
        let can_contain_inner_us = bags
            .iter()
            .filter(|e| e.1.we_contain.contains(&inner_us))
            .map(|e| e.0.to_owned())
            .collect::<Vec<_>>();

        for elem in can_contain_inner_us {
            if !can_contain_us.contains(&elem) {
                can_contain_us.push(elem);
            }
        }

        cursor += 1;
    }

    println!("part1: {}", can_contain_us.len());
}

#[derive(Debug)]
struct Node2 {
    name: String,
    contains_us: Vec<String>,
    we_contain: Vec<(i64, String)>,
}

fn part2() {
    let mut bags = BTreeMap::<String, Node2>::new();

    INPUT.split("\n").filter(|x| x.len() != 0).for_each(|line| {
        let parts = line.split(' ').collect::<Vec<_>>();

        let name = parts[..2].join(" ").to_string();
        // let mut contains_us = Vec::new();
        let mut we_contain = Vec::new();

        let mut cursor = 4;
        while cursor < parts.len() {
            if parts[cursor] == "no" {
                break;
            }

            let count = parts[cursor].parse::<i64>().unwrap();
            let nested_name = parts[cursor + 1..cursor + 3].join(" ").to_string();
            let donep = parts[cursor + 3];

            we_contain.push((count, nested_name));

            if donep.ends_with('.') {
                break;
            }

            cursor += 4;
        }

        bags.insert(
            name.clone(),
            Node2 {
                name: name.clone(),
                contains_us: Vec::new(),
                we_contain,
            },
        );
    });

    println!(
        "We're shiny gold, we contain {:?}",
        bags[&"shiny gold".to_string()].we_contain
    );
    let we_contain = contain_count(&bags, &"shiny gold".to_string());

    println!("part2: {we_contain}");
}

fn contain_count(bags: &BTreeMap<String, Node2>, key: &String) -> i64 {
    if bags[key].we_contain.is_empty() {
        return 0;
    }

    let us = bags[key].we_contain.clone();
    let mut total_count = 0;

    for (count, bag) in us {
        let inner = contain_count(bags, &bag);
        println!("{bag} bags contain {inner} other bags.");
        total_count += count * inner + count;
    }
    println!("");

    total_count
}
