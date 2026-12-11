// Problem: Minimum Path Sum (Medium)
// Find the cheapest path from top-left to bottom-right, moving right or down.

fn min_path_sum(grid: Vec<Vec<i32>>) -> i32 {
    let rows = grid.len();
    let cols = grid[0].len();

    // cost[i][j] = cheapest cost to reach cell (i, j)
    let mut cost: Vec<Vec<i32>> = Vec::new();
    for _ in 0..rows {
        cost.push(vec![0; cols]);
    }

    cost[0][0] = grid[0][0];

    for j in 1..cols {
        cost[0][j] = cost[0][j - 1] + grid[0][j];
    }
    for i in 1..rows {
        cost[i][0] = cost[i - 1][0] + grid[i][0];
    }

    for i in 1..rows {
        for j in 1..cols {
            if cost[i - 1][j] < cost[i][j - 1] {
                cost[i][j] = cost[i - 1][j] + grid[i][j];
            } else {
                cost[i][j] = cost[i][j - 1] + grid[i][j];
            }
        }
    }

    return cost[rows - 1][cols - 1];
}

fn main() {
    let grid = vec![vec![1, 3, 1], vec![1, 5, 1], vec![4, 2, 1]];
    println!("{}", min_path_sum(grid)); // 7
}
