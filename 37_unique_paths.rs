// Problem: Unique Paths (Medium)
// Count paths from top-left to bottom-right moving only right or down.

fn unique_paths(m: i32, n: i32) -> i32 {
    // grid[i][j] = number of ways to reach cell (i, j)
    let mut grid: Vec<Vec<i64>> = Vec::new();
    for _ in 0..m {
        grid.push(vec![1; n as usize]);
    }

    for i in 1..m as usize {
        for j in 1..n as usize {
            grid[i][j] = grid[i - 1][j] + grid[i][j - 1];
        }
    }

    return grid[(m - 1) as usize][(n - 1) as usize] as i32;
}

fn main() {
    println!("{}", unique_paths(3, 7)); // 28
    println!("{}", unique_paths(3, 2)); // 3
}
