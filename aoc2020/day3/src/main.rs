const INPUT: &str = include_str!("../.part1.input");

fn main() {
    let map: Vec<Vec<bool>> = INPUT
        .split("\n")
        .filter(|x| x.len() != 0)
        .map(|line| line.as_bytes().iter().map(|c| *c == b'#').collect())
        .collect();

    part1(&map);
    part2(&map);
}

fn part1(map: &Vec<Vec<bool>>) {
    let trees = check_trees(map, &(3, 1));
    println!("{trees}");
}

fn part2(map: &Vec<Vec<bool>>) {
    let slopes = [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)];

    let trees = slopes
        .iter()
        .map(|x| check_trees(map, x))
        .fold(1, |acc, x| acc * x);

    println!("{trees}");
}

fn check_trees(map: &Vec<Vec<bool>>, slope: &(usize, usize)) -> usize {
    let mut row = 0usize;
    let mut col = 0usize;

    let cols = map.first().unwrap().len();
    let rows = map.len();

    let mut trees = 0usize;
    while row != rows - 1 {
        row += slope.1;
        col += slope.0;
        col %= cols;

        if map[row][col] {
            trees += 1;
        }
    }

    trees
}
