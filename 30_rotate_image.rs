// Problem: Rotate Image (Medium)
// Rotate an n x n matrix by 90 degrees clockwise, in place.

fn rotate(matrix: &mut Vec<Vec<i32>>) {
    let n = matrix.len();

    // step 1: transpose (swap rows and columns)
    for i in 0..n {
        for j in (i + 1)..n {
            let temp = matrix[i][j];
            matrix[i][j] = matrix[j][i];
            matrix[j][i] = temp;
        }
    }

    // step 2: reverse each row
    for i in 0..n {
        let mut left = 0;
        let mut right = n - 1;
        while left < right {
            let temp = matrix[i][left];
            matrix[i][left] = matrix[i][right];
            matrix[i][right] = temp;
            left = left + 1;
            right = right - 1;
        }
    }
}

fn main() {
    let mut matrix = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
    rotate(&mut matrix);
    for row in matrix {
        println!("{:?}", row); // [7,4,1] [8,5,2] [9,6,3]
    }
}
