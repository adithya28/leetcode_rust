// Problem: Subarray Sum Equals K (Medium)
// Count how many contiguous subarrays add up exactly to k.

fn subarray_sum(nums: Vec<i32>, k: i32) -> i32 {
    let n = nums.len();
    let mut count = 0;

    for start in 0..n {
        let mut sum = 0;
        for end in start..n {
            sum = sum + nums[end];
            if sum == k {
                count = count + 1;
            }
        }
    }

    return count;
}

fn main() {
    println!("{}", subarray_sum(vec![1, 1, 1], 2)); // 2
    println!("{}", subarray_sum(vec![1, 2, 3], 3)); // 2
}
