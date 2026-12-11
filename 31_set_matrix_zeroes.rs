// Problem: Set Matrix Zeroes (Medium)
// If a cell is 0, set its whole row and column to 0.

fn set_zeroes(matrix: &mut Vec<Vec<i32>>) {
    let rows = matrix.len();
    let cols = matrix[0].len();

    // remember which rows and columns need to be zeroed
    let mut zero_rows: Vec<bool> = vec![false; rows];
    let mut zero_cols: Vec<bool> = vec![false; cols];

    for i in 0..rows {
        for j in 0..cols {
            if matrix[i][j] == 0 {
                zero_rows[i] = true;
                zero_cols[j] = true;
            }
        }
    }

    for i in 0..rows {
        for j in 0..cols {
            if zero_rows[i] || zero_cols[j] {
                matrix[i][j] = 0;
            }
        }
    }
}

fn main() {
    let mut matrix = vec![vec![1, 1, 1], vec![1, 0, 1], vec![1, 1, 1]];
    set_zeroes(&mut matrix);
    for row in matrix {
        println!("{:?}", row); // middle row and column become 0
    }
}
