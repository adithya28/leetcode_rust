// Problem: Number of Islands (Medium)
// '1' is land, '0' is water. Count connected pieces of land.

fn num_islands(grid: Vec<Vec<char>>) -> i32 {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut visited: Vec<Vec<bool>> = Vec::new();
    for _ in 0..rows {
        visited.push(vec![false; cols]);
    }

    let mut count = 0;

    for i in 0..rows {
        for j in 0..cols {
            if grid[i][j] == '1' && !visited[i][j] {
                count = count + 1;
                flood_fill(&grid, &mut visited, i as i32, j as i32, rows as i32, cols as i32);
            }
        }
    }

    return count;
}

fn flood_fill(grid: &Vec<Vec<char>>, visited: &mut Vec<Vec<bool>>,
              i: i32, j: i32, rows: i32, cols: i32) {
    // out of bounds, water, or already seen: stop
    if i < 0 || i >= rows || j < 0 || j >= cols {
        return;
    }
    if grid[i as usize][j as usize] != '1' {
        return;
    }
    if visited[i as usize][j as usize] {
        return;
    }

    visited[i as usize][j as usize] = true;

    // visit all four neighbors
    flood_fill(grid, visited, i - 1, j, rows, cols);
    flood_fill(grid, visited, i + 1, j, rows, cols);
    flood_fill(grid, visited, i, j - 1, rows, cols);
    flood_fill(grid, visited, i, j + 1, rows, cols);
}

fn main() {
    let grid = vec![
        vec!['1', '1', '0', '0', '0'],
        vec!['1', '1', '0', '0', '0'],
        vec!['0', '0', '1', '0', '0'],
        vec!['0', '0', '0', '1', '1'],
    ];
    println!("{}", num_islands(grid)); // 3
}
