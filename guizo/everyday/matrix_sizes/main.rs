//! Multiplies a 2 by 3 matrix with a 3 by 2 one, transposes them, and prints them.
// By rr-develop.

use std::fmt;
use std::ops::{Index, IndexMut, Mul};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Matrix<const ROWS: usize, const COLS: usize> {
    cells: [[i64; COLS]; ROWS],
}

impl<const ROWS: usize, const COLS: usize> Default for Matrix<ROWS, COLS> {
    fn default() -> Self {
        Matrix {
            cells: [[0; COLS]; ROWS],
        }
    }
}

impl<const ROWS: usize, const COLS: usize> Index<(usize, usize)> for Matrix<ROWS, COLS> {
    type Output = i64;

    fn index(&self, (row, col): (usize, usize)) -> &i64 {
        &self.cells[row][col]
    }
}

impl<const ROWS: usize, const COLS: usize> IndexMut<(usize, usize)> for Matrix<ROWS, COLS> {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut i64 {
        &mut self.cells[row][col]
    }
}

impl<const ROWS: usize, const COLS: usize> Matrix<ROWS, COLS> {
    fn transpose(&self) -> Matrix<COLS, ROWS> {
        let mut out = Matrix::<COLS, ROWS>::default();
        for row in 0..ROWS {
            for col in 0..COLS {
                out[(col, row)] = self[(row, col)];
            }
        }
        out
    }
}

// A ROWS by MID matrix times a MID by COLS matrix. The inner sizes must agree, or the
// product does not compile: there is no other way to write it.
impl<const ROWS: usize, const MID: usize, const COLS: usize> Mul<Matrix<MID, COLS>>
    for Matrix<ROWS, MID>
{
    type Output = Matrix<ROWS, COLS>;

    fn mul(self, other: Matrix<MID, COLS>) -> Matrix<ROWS, COLS> {
        let mut out = Matrix::<ROWS, COLS>::default();
        for row in 0..ROWS {
            for col in 0..COLS {
                for inner in 0..MID {
                    out[(row, col)] += self[(row, inner)] * other[(inner, col)];
                }
            }
        }
        out
    }
}

impl<const ROWS: usize, const COLS: usize> fmt::Display for Matrix<ROWS, COLS> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..ROWS {
            let line: Vec<String> = (0..COLS)
                .map(|col| format!("{:>5}", self[(row, col)]))
                .collect();
            writeln!(f, "[{}]", line.join(""))?;
        }
        Ok(())
    }
}

fn main() {
    let a = Matrix {
        cells: [[1, 2, 3], [4, 5, 6]],
    };
    let b = Matrix {
        cells: [[7, 8], [9, 10], [11, 12]],
    };

    println!("a, 2 by 3:");
    print!("{a}");
    println!("b, 3 by 2:");
    print!("{b}");

    let product = a * b;
    println!("a times b, 2 by 2:");
    print!("{product}");

    println!("a transposed, 3 by 2:");
    print!("{}", a.transpose());
    println!("a times b transposed, 2 by 2:");
    print!("{}", product.transpose());
    println!("b transposed, 2 by 3:");
    print!("{}", b.transpose());

    let mut identity = Matrix::<2, 2>::default();
    identity[(0, 0)] = 1;
    identity[(1, 1)] = 1;
    println!(
        "a times b times the identity is unchanged: {}",
        product * identity == product
    );
    println!(
        "transposing twice gives back a: {}",
        a.transpose().transpose() == a
    );
}
