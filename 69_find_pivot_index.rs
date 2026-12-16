// Problem: Find Pivot Index (Easy)
// Find an index where the sum of numbers on the left equals the sum on the right.

fn pivot_index(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut total = 0;
    for num in nums.iter() {
        total = total + num;
    }

    let mut left_sum = 0;
    for i in 0..n {
        let right_sum = total - left_sum - nums[i];
        if left_sum == right_sum {
            return i as i32;
        }
        left_sum = left_sum + nums[i];
    }

    return -1;
}

fn main() {
    println!("{}", pivot_index(vec![1, 7, 3, 6, 5, 6])); // 3
    println!("{}", pivot_index(vec![1, 2, 3])); // -1
}
