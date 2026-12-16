// Problem: Daily Temperatures (Medium)
// For each day, how many days until a warmer temperature?

fn daily_temperatures(temps: Vec<i32>) -> Vec<i32> {
    let n = temps.len();
    let mut answer: Vec<i32> = vec![0; n];

    // for each day, scan forward for the first warmer day
    for i in 0..n {
        let mut j = i + 1;
        while j < n {
            if temps[j] > temps[i] {
                answer[i] = (j - i) as i32;
                break;
            }
            j = j + 1;
        }
    }

    return answer;
}

fn main() {
    println!("{:?}", daily_temperatures(vec![73, 74, 75, 71, 69, 72, 76, 73]));
    // [1, 1, 4, 2, 1, 1, 0, 0]
}
