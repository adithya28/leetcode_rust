// Problem: Max Consecutive Ones (Easy)
// Find the longest run of 1s in a binary array.

fn find_max_consecutive_ones(nums: Vec<i32>) -> i32 {
    let mut best = 0;
    let mut current = 0;

    for num in nums {
        if num == 1 {
            current = current + 1;
            if current > best {
                best = current;
            }
        } else {
            current = 0;
        }
    }

    return best;
}

fn main() {
    println!("{}", find_max_consecutive_ones(vec![1, 1, 0, 1, 1, 1])); // 3
}
