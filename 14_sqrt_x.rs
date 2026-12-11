// Problem: Sqrt(x) (Easy)
// Compute the integer square root of a non-negative number.

fn my_sqrt(x: i32) -> i32 {
    if x < 2 {
        return x;
    }

    let mut left = 1;
    let mut right = x;
    let mut answer = 0;

    while left <= right {
        let mid = left + (right - left) / 2;
        if mid <= x / mid {
            answer = mid;
            left = mid + 1;
        } else {
            right = mid - 1;
        }
    }

    return answer;
}

fn main() {
    println!("{}", my_sqrt(4)); // 2
    println!("{}", my_sqrt(8)); // 2
}
