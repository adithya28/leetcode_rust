// Problem: Maximum Subarray (Medium)
// Find the contiguous subarray with the largest sum (Kadane's algorithm).

fn max_subarray(nums: Vec<i32>) -> i32 {
    let mut best = nums[0];
    let mut current = nums[0];

    for i in 1..nums.len() {
        if current + nums[i] > nums[i] {
            current = current + nums[i];
        } else {
            current = nums[i];
        }
        if current > best {
            best = current;
        }
    }

    return best;
}

fn main() {
    println!("{}", max_subarray(vec![-2, 1, -3, 4, -1, 2, 1, -5, 4])); // 6
    println!("{}", max_subarray(vec![5, 4, -1, 7, 8])); // 23
}
