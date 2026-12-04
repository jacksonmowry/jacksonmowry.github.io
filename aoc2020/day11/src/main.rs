const INPUT: &str = include_str!("../.part1.input");

fn main() {
    part1();
    part2();
}

fn part1() {
    let mut board = INPUT
        .trim()
        .lines()
        .map(|line| line.as_bytes().iter().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut change = true;
    while change {
        change = false;

        let mut board_copy = board.clone();

        for row in 0..board.len() {
            for col in 0..board[row].len() {
                if *board[row][col] == b'L' && occupancy(&board, row, col) == 0 {
                    board_copy[row][col] = &b'#';
                    change = true;
                } else if *board[row][col] == b'#' && occupancy(&board, row, col) >= 4 {
                    board_copy[row][col] = &b'L';
                    change = true;
                }
            }
        }

        board = board_copy;
    }

    let count = board
        .iter()
        .map(|line| line.iter().filter(|x| ***x == b'#').count())
        .sum::<usize>();

    println!("part1: {count}");
}

fn occupancy(board: &Vec<Vec<&u8>>, row: usize, col: usize) -> usize {
    let rows = board.len() as isize;
    let cols = board[0].len() as isize;

    let mut count = 0;

    let deltas = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];

    for delta in deltas {
        let delta_r = (row as isize) + delta.0;
        let delta_c = (col as isize) + delta.1;

        if delta_r >= 0 && delta_r < rows && delta_c >= 0 && delta_c < cols {
            let occupied = *board[delta_r as usize][delta_c as usize] == b'#';

            if occupied {
                count += 1;
            }
        }
    }

    count
}

fn part2() {
    let mut board = INPUT
        .trim()
        .lines()
        .map(|line| line.as_bytes().iter().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut change = true;
    while change {
        change = false;

        let mut board_copy = board.clone();

        for row in 0..board.len() {
            for col in 0..board[row].len() {
                if *board[row][col] == b'L' && occupancy_line(&board, row, col) == 0 {
                    board_copy[row][col] = &b'#';
                    change = true;
                } else if *board[row][col] == b'#' && occupancy_line(&board, row, col) >= 5 {
                    board_copy[row][col] = &b'L';
                    change = true;
                }
            }
        }

        board = board_copy;
    }

    let count = board
        .iter()
        .map(|line| line.iter().filter(|x| ***x == b'#').count())
        .sum::<usize>();

    println!("part2: {count}");
}

fn occupancy_line(board: &Vec<Vec<&u8>>, row: usize, col: usize) -> usize {
    let rows = board.len() as isize;
    let cols = board[0].len() as isize;

    let mut count = 0;

    let deltas = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];

    for delta in deltas {
        let mut delta_r = (row as isize) + delta.0;
        let mut delta_c = (col as isize) + delta.1;

        loop {
            if delta_r >= 0 && delta_r < rows && delta_c >= 0 && delta_c < cols {
                let cell = *board[delta_r as usize][delta_c as usize];

                if cell == b'.' {
                    delta_r += delta.0;
                    delta_c += delta.1;
                    continue;
                } else if cell == b'L' {
                    break;
                } else if cell == b'#' {
                    count += 1;
                    break;
                }
            } else {
                break;
            }
        }
    }

    count
}
