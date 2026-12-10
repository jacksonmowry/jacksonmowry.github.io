use std::fmt::Write;

const INPUT: &str = include_str!("../.part1.input");

fn main() {
    println!("part1: {}", part1(INPUT));
    println!("part2: {}", part2(INPUT));
}

enum TileType {
    F,
    Seven,
    L,
    J,
    Pipe,
    Dash,
    Damaged,
    Unknown,
}

/// Each field indicate if we can have connection in that direction
/// As soon as we have 2 connections we're done
#[derive(Debug, PartialEq, Eq, Clone)]
struct Tile {
    left: bool,
    down: bool,
    up: bool,
    right: bool,
    fixed: bool,
}

impl Tile {
    /// From 'F'
    fn tile_f() -> Self {
        Self {
            left: false,
            down: true,
            up: false,
            right: true,
            fixed: true,
        }
    }

    /// From '7'
    fn tile_7() -> Self {
        Self {
            left: true,
            down: true,
            up: false,
            right: false,
            fixed: true,
        }
    }

    /// From 'L'
    fn tile_l() -> Self {
        Self {
            left: false,
            down: false,
            up: true,
            right: true,
            fixed: true,
        }
    }

    /// From 'J'
    fn tile_j() -> Self {
        Self {
            left: true,
            down: false,
            up: true,
            right: false,
            fixed: true,
        }
    }

    /// From '|'
    fn tile_pipe() -> Self {
        Self {
            left: false,
            down: true,
            up: true,
            right: false,
            fixed: true,
        }
    }

    /// From '-'
    fn tile_dash() -> Self {
        Self {
            left: true,
            down: false,
            up: false,
            right: true,
            fixed: true,
        }
    }

    fn unknown() -> Self {
        Self {
            left: true,
            down: true,
            up: true,
            right: true,
            fixed: false,
        }
    }

    fn damaged() -> Self {
        Self {
            left: false,
            down: false,
            up: false,
            right: false,
            fixed: true,
        }
    }

    fn connections(&self) -> usize {
        self.left as usize + self.down as usize + self.up as usize + self.right as usize
    }

    fn is_unknown(&self) -> bool {
        self.connections() > 2
    }

    fn classify(&self) -> TileType {
        if self.down && self.right && !self.up && !self.left {
            TileType::F
        } else if self.down && self.left && !self.up && !self.right {
            TileType::Seven
        } else if self.up && self.right && !self.down && !self.left {
            TileType::L
        } else if self.up && self.left && !self.down && !self.right {
            TileType::J
        } else if self.up && self.down && !self.left && !self.right {
            TileType::Pipe
        } else if self.left && self.right && !self.down && !self.up {
            TileType::Dash
        } else if !self.up && !self.down && !self.left && !self.right {
            TileType::Damaged
        } else {
            TileType::Unknown
        }
    }
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self.classify() {
            TileType::F => 'F',
            TileType::Seven => '7',
            TileType::L => 'L',
            TileType::J => 'J',
            TileType::Pipe => '|',
            TileType::Dash => '-',
            TileType::Damaged => '#',
            TileType::Unknown => '.',
        };

        f.write_char(c)
    }
}

fn part1(input: &str) -> usize {
    let mut pcb = input
        .trim()
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    'F' => Tile::tile_f(),
                    '7' => Tile::tile_7(),
                    'L' => Tile::tile_l(),
                    'J' => Tile::tile_j(),
                    '|' => Tile::tile_pipe(),
                    '-' => Tile::tile_dash(),
                    '.' => Tile::unknown(),
                    '#' => Tile::damaged(),
                    _ => panic!(),
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    loop {
        let mut changed = 0usize;

        for row in 0..pcb.len() {
            for col in 0..pcb[row].len() {
                if pcb[row][col].fixed {
                    // We cannot modify a tile that was given to us
                    continue;
                }

                let neighbors = |row: usize, col: usize| {
                    [
                        if col > 0 {
                            pcb[row][col - 1].right && !pcb[row][col - 1].is_unknown()
                        } else {
                            false
                        },
                        if row < pcb.len() - 1 {
                            pcb[row + 1][col].up && !pcb[row + 1][col].is_unknown()
                        } else {
                            false
                        },
                        if row > 0 {
                            pcb[row - 1][col].down && !pcb[row - 1][col].is_unknown()
                        } else {
                            false
                        },
                        if col < pcb[row].len() - 1 {
                            pcb[row][col + 1].left && !pcb[row][col + 1].is_unknown()
                        } else {
                            false
                        },
                    ]
                };

                // If exactly 2 of our neighbors are not unknown && `true` then we must be
                // the shape that fits those 2
                // [left, down, up, right]
                let pattern = neighbors(row, col);
                let count = pattern
                    .iter()
                    .fold(0usize, |acc, x| if *x { acc + 1 } else { acc });
                if count == 2 {
                    pcb[row][col] = match pattern {
                        [true, true, false, false] => Tile::tile_7(),
                        [false, true, false, true] => Tile::tile_f(),
                        [false, false, true, true] => Tile::tile_l(),
                        [true, false, true, false] => Tile::tile_j(),
                        [false, true, true, false] => Tile::tile_pipe(),
                        [true, false, false, true] => Tile::tile_dash(),
                        _ => panic!(),
                    };

                    continue;
                }

                // Left
                if col > 0 {
                    let left_tile = &pcb[row][col - 1];
                    if !left_tile.right && pcb[row][col].left {
                        changed += 1;
                        pcb[row][col].left = false;
                    }
                } else if pcb[row][col].left {
                    // We know we can never have a connection to the left
                    changed += 1;
                    pcb[row][col].left = false;
                }

                // Down
                if row < pcb.len() - 1 {
                    let down_tile = &pcb[row + 1][col];
                    if !down_tile.up && pcb[row][col].down {
                        changed += 1;
                        pcb[row][col].down = false;
                    }
                } else if pcb[row][col].down {
                    // We know we can never have a connection to the down
                    changed += 1;
                    pcb[row][col].down = false;
                }

                // Up
                if row > 0 {
                    let up_tile = &pcb[row - 1][col];
                    if !up_tile.down && pcb[row][col].up {
                        changed += 1;
                        pcb[row][col].up = false;
                    }
                } else if pcb[row][col].up {
                    // We know we can never have a connection up
                    changed += 1;
                    pcb[row][col].up = false;
                }

                // Right
                if col < pcb[row].len() - 1 {
                    let right_tile = &pcb[row][col + 1];
                    if !right_tile.left && pcb[row][col].right {
                        changed += 1;
                        pcb[row][col].right = false;
                    }
                } else if pcb[row][col].right {
                    // We know we can never have a connection to the right
                    changed += 1;
                    pcb[row][col].right = false;
                }
            }
        }

        eprintln!("Changed: {changed}");

        if changed == 0 {
            break;
        }
    }

    cost(&pcb)
}

fn part2(input: &str) -> usize {
    let mut pcb = input
        .trim()
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    'F' => Tile::tile_f(),
                    '7' => Tile::tile_7(),
                    'L' => Tile::tile_l(),
                    'J' => Tile::tile_j(),
                    '|' => Tile::tile_pipe(),
                    '-' => Tile::tile_dash(),
                    '.' => Tile::unknown(),
                    '#' => Tile::damaged(),
                    _ => panic!(),
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    loop {
        let mut changed = 0usize;

        for row in 0..pcb.len() {
            for col in 0..pcb[row].len() {
                if pcb[row][col].fixed {
                    // We cannot modify a tile that was given to us
                    continue;
                }

                let neighbors = |row: usize, col: usize| {
                    [
                        if col > 0 {
                            pcb[row][col - 1].right && !pcb[row][col - 1].is_unknown()
                        } else {
                            false
                        },
                        if row < pcb.len() - 1 {
                            pcb[row + 1][col].up && !pcb[row + 1][col].is_unknown()
                        } else {
                            false
                        },
                        if row > 0 {
                            pcb[row - 1][col].down && !pcb[row - 1][col].is_unknown()
                        } else {
                            false
                        },
                        if col < pcb[row].len() - 1 {
                            pcb[row][col + 1].left && !pcb[row][col + 1].is_unknown()
                        } else {
                            false
                        },
                    ]
                };

                // If exactly 2 of our neighbors are not unknown && `true` then we must be
                // the shape that fits those 2
                // [left, down, up, right]
                let pattern = neighbors(row, col);
                let count = pattern
                    .iter()
                    .fold(0usize, |acc, x| if *x { acc + 1 } else { acc });
                if count == 2 {
                    changed += 1;
                    pcb[row][col] = match pattern {
                        [true, true, false, false] => Tile::tile_7(),
                        [false, true, false, true] => Tile::tile_f(),
                        [false, false, true, true] => Tile::tile_l(),
                        [true, false, true, false] => Tile::tile_j(),
                        [false, true, true, false] => Tile::tile_pipe(),
                        [true, false, false, true] => Tile::tile_dash(),
                        _ => panic!(),
                    };

                    continue;
                }

                // Left
                if col > 0 {
                    let left_tile = &pcb[row][col - 1];
                    if !left_tile.right && pcb[row][col].left {
                        changed += 1;
                        pcb[row][col].left = false;
                    }
                } else if pcb[row][col].left {
                    // We know we can never have a connection to the left
                    changed += 1;
                    pcb[row][col].left = false;
                }

                // Down
                if row < pcb.len() - 1 {
                    let down_tile = &pcb[row + 1][col];
                    if !down_tile.up && pcb[row][col].down {
                        changed += 1;
                        pcb[row][col].down = false;
                    }
                } else if pcb[row][col].down {
                    // We know we can never have a connection to the down
                    changed += 1;
                    pcb[row][col].down = false;
                }

                // Up
                if row > 0 {
                    let up_tile = &pcb[row - 1][col];
                    if !up_tile.down && pcb[row][col].up {
                        changed += 1;
                        pcb[row][col].up = false;
                    }
                } else if pcb[row][col].up {
                    // We know we can never have a connection up
                    changed += 1;
                    pcb[row][col].up = false;
                }

                // Right
                if col < pcb[row].len() - 1 {
                    let right_tile = &pcb[row][col + 1];
                    if !right_tile.left && pcb[row][col].right {
                        changed += 1;
                        pcb[row][col].right = false;
                    }
                } else if pcb[row][col].right {
                    // We know we can never have a connection to the right
                    changed += 1;
                    pcb[row][col].right = false;
                }
            }
        }

        eprintln!("Changed: {changed}");

        if changed == 0 {
            break;
        }
    }

    eprintln!("Part 2 pre-fill:");
    for row in 0..pcb.len() {
        for col in 0..pcb[row].len() {
            print!("{}", pcb[row][col]);
        }

        println!("");
    }

    // Now fill in the remaining unknown cells, region by region.
    let connected = solve_regions(&mut pcb);
    if !connected {
        eprintln!("Failed to connect graph for part 2");
    }
    eprintln!("Part 2 post-fill:");
    for row in 0..pcb.len() {
        for col in 0..pcb[row].len() {
            print!("{}", pcb[row][col]);
        }

        println!("");
    }

    cost(&pcb)
}

// ---- Region based solver -------------------------------------------------
// Directions, same order as Tile::pattern(): left, down, up, right.
// Opposite of direction d is 3 - d.
const DR: [i32; 4] = [0, 1, -1, 0];
const DC: [i32; 4] = [-1, 0, 0, 1];

fn has(t: &Tile, d: usize) -> bool {
    [t.left, t.down, t.up, t.right][d]
}

/// A (non-fixed) tile connecting exactly directions a and b.
fn shape(a: usize, b: usize) -> Tile {
    let mut t = Tile::damaged();
    t.fixed = false;
    for d in [a, b] {
        match d {
            0 => t.left = true,
            1 => t.down = true,
            2 => t.up = true,
            _ => t.right = true,
        }
    }
    t
}

/// Neighbor of (r, c) in direction d, if it is on the board.
fn step(pcb: &[Vec<Tile>], r: usize, c: usize, d: usize) -> Option<(usize, usize)> {
    let (nr, nc) = (r as i32 + DR[d], c as i32 + DC[d]);
    if nr < 0 || nc < 0 || nr as usize >= pcb.len() || nc as usize >= pcb[0].len() {
        None
    } else {
        Some((nr as usize, nc as usize))
    }
}

/// Does `t` agree with every neighbor that is already decided?
/// A neighbor with more than 2 flags is still undecided, so it can't object.
fn fits(pcb: &[Vec<Tile>], r: usize, c: usize, t: &Tile) -> bool {
    (0..4).all(|d| match step(pcb, r, c, d) {
        None => !has(t, d),
        Some((nr, nc)) => {
            let n = &pcb[nr][nc];
            n.is_unknown() || has(t, d) == has(n, 3 - d)
        }
    })
}

/// Collect every consistent way to fill `cells` (all shapes, not just the first).
fn all_fillings(
    pcb: &mut Vec<Vec<Tile>>,
    cells: &[(usize, usize)],
    i: usize,
    cur: &mut Vec<Tile>,
    out: &mut Vec<Vec<Tile>>,
) {
    if i == cells.len() {
        out.push(cur.clone());
        return;
    }
    let (r, c) = cells[i];
    let og = pcb[r][c].clone();
    for a in 0..4 {
        for b in (a + 1)..4 {
            if !has(&og, a) || !has(&og, b) {
                continue;
            }
            let t = shape(a, b);
            if !fits(pcb, r, c, &t) {
                continue;
            }
            pcb[r][c] = t.clone();
            cur.push(t);
            all_fillings(pcb, cells, i + 1, cur, out);
            cur.pop();
        }
    }
    pcb[r][c] = og; // undo
}

/// Number of separate loops (every decided tile has exactly 2 connections).
fn components(pcb: &[Vec<Tile>]) -> usize {
    let mut seen = vec![vec![false; pcb[0].len()]; pcb.len()];
    let mut n = 0;
    for r in 0..pcb.len() {
        for c in 0..pcb[r].len() {
            if seen[r][c] || pcb[r][c].connections() == 0 {
                continue;
            }
            n += 1;
            seen[r][c] = true;
            let mut stack = vec![(r, c)];
            while let Some((a, b)) = stack.pop() {
                for d in 0..4 {
                    if !has(&pcb[a][b], d) {
                        continue;
                    }
                    if let Some((x, y)) = step(pcb, a, b, d) {
                        if !seen[x][y] {
                            seen[x][y] = true;
                            stack.push((x, y));
                        }
                    }
                }
            }
        }
    }
    n
}

fn solve_regions(pcb: &mut Vec<Vec<Tile>>) -> bool {
    // 1. Flood fill: group undecided cells into regions (4-neighbor adjacency).
    let mut seen = vec![vec![false; pcb[0].len()]; pcb.len()];
    let mut regions: Vec<(Vec<(usize, usize)>, Vec<Vec<Tile>>)> = vec![];
    for r in 0..pcb.len() {
        for c in 0..pcb[r].len() {
            if seen[r][c] || !pcb[r][c].is_unknown() {
                continue;
            }
            seen[r][c] = true;
            let (mut cells, mut stack) = (vec![], vec![(r, c)]);
            while let Some((a, b)) = stack.pop() {
                cells.push((a, b));
                for d in 0..4 {
                    if let Some((x, y)) = step(pcb, a, b, d) {
                        if pcb[x][y].is_unknown() && !seen[x][y] {
                            seen[x][y] = true;
                            stack.push((x, y));
                        }
                    }
                }
            }
            cells.sort();

            // 2. Every valid filling of just this region.
            let mut fillings = vec![];
            all_fillings(pcb, &cells, 0, &mut vec![], &mut fillings);
            regions.push((cells, fillings));
        }
    }

    let apply =
        |pcb: &mut Vec<Vec<Tile>>, region: &(Vec<(usize, usize)>, Vec<Vec<Tile>>), k: usize| {
            for (i, &(r, c)) in region.0.iter().enumerate() {
                pcb[r][c] = region.1[k][i].clone();
            }
        };

    // 3. Start from the first filling everywhere: a set of separate loops.
    let mut choice = vec![0usize; regions.len()];
    for region in &regions {
        apply(pcb, region, 0);
    }
    let mut loops = components(pcb);
    eprintln!("regions: {}, initial loops: {loops}", regions.len());

    // 4. Greedily switch region fillings while it reduces the number of loops.
    while loops > 1 {
        let mut improved = false;
        for (i, region) in regions.iter().enumerate() {
            let mut best = (loops, choice[i]);
            for k in 0..region.1.len() {
                apply(pcb, region, k);
                let n = components(pcb);
                if n < best.0 {
                    best = (n, k);
                }
            }
            apply(pcb, region, best.1);
            if best.0 < loops {
                loops = best.0;
                choice[i] = best.1;
                improved = true;
            }
        }
        eprintln!("loops: {loops}");
        if !improved {
            break;
        }
    }

    // 5. One loop through every non-damaged tile means we're done.
    loops == 1
}

fn cost(map: &Vec<Vec<Tile>>) -> usize {
    let mut cost = 0usize;

    for row in 0..map.len() {
        for col in 0..map.len() {
            let cost_factor = 1 + (row) + (col * 1000);

            cost += cost_factor
                * match map[row][col].classify() {
                    TileType::F => 5,
                    TileType::Seven => 7,
                    TileType::L => 11,
                    TileType::J => 13,
                    TileType::Pipe => 2,
                    TileType::Dash => 3,
                    TileType::Damaged | TileType::Unknown => 0,
                }
        }
    }

    cost
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiny() {
        let pcb = vec![
            vec![Tile::tile_f(), Tile::tile_dash(), Tile::tile_7()],
            vec![Tile::tile_pipe(), Tile::damaged(), Tile::tile_pipe()],
            vec![Tile::tile_l(), Tile::tile_dash(), Tile::tile_j()],
        ];

        assert_eq!(cost(&pcb), 50104);
    }
}
