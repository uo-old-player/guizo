//! Solves each sudoku of the input, with 0 for an empty square, or says why it cannot.
// By shipsfromrio.

use std::io::Read;

type Board = [[u8; 9]; 9];

/// Reads nine lines of nine digits.
fn read_board(lines: &[&str]) -> Result<Board, String> {
    if lines.len() != 9 {
        return Err(format!("{} lines instead of 9", lines.len()));
    }
    let mut board = [[0; 9]; 9];
    for (r, (row, line)) in board.iter_mut().zip(lines).enumerate() {
        let digits: Vec<u8> = line.chars().filter_map(|c| c.to_digit(10)).map(|d| d as u8).collect();
        if digits.len() != 9 || line.chars().count() != 9 {
            return Err(format!("line {} is not nine digits", r + 1));
        }
        row.copy_from_slice(&digits);
    }
    Ok(board)
}

/// Whether `digit` is in neither the row, the column nor the box of this square.
fn fits(board: &Board, row: usize, column: usize, digit: u8) -> bool {
    let (top, left) = (row / 3 * 3, column / 3 * 3);
    let in_box = board[top..top + 3].iter().any(|line| line[left..left + 3].contains(&digit));
    !in_box && !board[row].contains(&digit) && board.iter().all(|line| line[column] != digit)
}

/// The first square whose digit is also somewhere else where it may not be.
fn clash(board: &Board) -> Option<(usize, usize)> {
    for row in 0..9 {
        for column in 0..9 {
            let digit = board[row][column];
            if digit != 0 {
                let mut without = *board;
                without[row][column] = 0;
                if !fits(&without, row, column, digit) {
                    return Some((row, column));
                }
            }
        }
    }
    None
}

/// Fills the first empty square with each digit that fits, and takes the guess back if it leads nowhere.
fn solve(mut board: Board) -> Option<Board> {
    let empty = (0..81).map(|k| (k / 9, k % 9)).find(|&(r, c)| board[r][c] == 0);
    let Some((row, column)) = empty else {
        return Some(board);
    };
    for digit in 1..=9 {
        if fits(&board, row, column, digit) {
            board[row][column] = digit;
            if let Some(solved) = solve(board) {
                return Some(solved);
            }
        }
    }
    None
}

fn print_board(board: &Board) {
    for (r, row) in board.iter().enumerate() {
        if r == 3 || r == 6 {
            println!("------+-------+------");
        }
        let thirds: Vec<String> = row
            .chunks(3)
            .map(|third| third.iter().map(u8::to_string).collect::<Vec<_>>().join(" "))
            .collect();
        println!("{}", thirds.join(" | "));
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        println!("the input is not text");
        return;
    }
    let lines: Vec<&str> = input.lines().map(str::trim).collect();
    let boards = lines.split(|line| line.is_empty()).filter(|block| !block.is_empty());
    for (number, block) in boards.enumerate() {
        println!("sudoku {}", number + 1);
        match read_board(block) {
            Err(why) => println!("not a board: {why}"),
            Ok(board) => match clash(&board) {
                Some((row, column)) => println!(
                    "no solution: the {} in line {}, column {} is given twice",
                    board[row][column],
                    row + 1,
                    column + 1
                ),
                None => match solve(board) {
                    Some(solved) => print_board(&solved),
                    None => println!("no solution"),
                },
            },
        }
    }
}
