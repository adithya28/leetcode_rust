// Problem: Search a 2D Matrix (Medium)
// Each row is sorted and rows come one after another. Find if a value exists.

fn search_matrix(matrix: Vec<Vec<i32>>, target: i32) -> bool {
    let rows = matrix.len();
    if rows == 0 {
        return false;
    }
    let cols = matrix[0].len();

    // treat the whole matrix as one long sorted array
    let mut left = 0;
    let mut right = (rows * cols) as i32 - 1;

    while left <= right {
        let mid = (left + right) / 2;
        let row = (mid / cols as i32) as usize;
        let col = (mid % cols as i32) as usize;

        if matrix[row][col] == target {
            return true;
        } else if matrix[row][col] < target {
            left = mid + 1;
        } else {
            right = mid - 1;
        }
    }

    return false;
}

fn main() {
    let matrix = vec![
        vec![1, 3, 5, 7],
        vec![10, 11, 16, 20],
        vec![23, 30, 34, 60],
    ];
    println!("{}", search_matrix(matrix, 3)); // true
    println!("{}", search_matrix(matrix, 13)); // false
}
