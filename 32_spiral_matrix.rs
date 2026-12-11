// Problem: Spiral Matrix (Medium)
// Print matrix elements in spiral order (right, down, left, up, repeat).

fn spiral_order(matrix: Vec<Vec<i32>>) -> Vec<i32> {
    let mut result: Vec<i32> = Vec::new();
    if matrix.len() == 0 {
        return result;
    }

    let mut top = 0;
    let mut bottom = matrix.len() - 1;
    let mut left = 0;
    let mut right = matrix[0].len() - 1;

    while top <= bottom && left <= right {
        // go right along the top row
        for j in left..=right {
            result.push(matrix[top][j]);
        }
        top = top + 1;

        // go down along the right column
        for i in top..=bottom {
            result.push(matrix[i][right]);
        }
        if right == 0 { break; }
        right = right - 1;

        // go left along the bottom row
        if top <= bottom {
            let mut j = right as i32;
            while j >= left as i32 {
                result.push(matrix[bottom][j as usize]);
                j = j - 1;
            }
            if bottom == 0 { break; }
            bottom = bottom - 1;
        }

        // go up along the left column
        if left <= right {
            let mut i = bottom as i32;
            while i >= top as i32 {
                result.push(matrix[i as usize][left]);
                i = i - 1;
            }
            left = left + 1;
        }
    }

    return result;
}

fn main() {
    let matrix = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
    println!("{:?}", spiral_order(matrix)); // [1,2,3,6,9,8,7,4,5]
}
