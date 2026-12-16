// Problem: Pascal's Triangle (Easy)
// Build the first n rows of Pascal's triangle.

fn generate(num_rows: i32) -> Vec<Vec<i32>> {
    let mut triangle: Vec<Vec<i32>> = Vec::new();

    for i in 0..num_rows as usize {
        let mut row: Vec<i32> = vec![1; i + 1];

        for j in 1..i {
            row[j] = triangle[i - 1][j - 1] + triangle[i - 1][j];
        }

        triangle.push(row);
    }

    return triangle;
}

fn main() {
    let triangle = generate(5);
    for row in triangle {
        println!("{:?}", row);
    }
}
