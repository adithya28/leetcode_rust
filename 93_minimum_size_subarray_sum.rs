// Problem: Minimum Size Subarray Sum (Medium)
// Find the shortest contiguous subarray with sum at least target.

fn min_sub_array_len(target: i32, nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut best = -1;

    for start in 0..n {
        let mut sum = 0;
        for end in start..n {
            sum = sum + nums[end];
            if sum >= target {
                let length = (end - start + 1) as i32;
                if best == -1 || length < best {
                    best = length;
                }
                break;
            }
        }
    }

    return if best == -1 { 0 } else { best };
}

fn main() {
    println!("{}", min_sub_array_len(7, vec![2, 3, 1, 2, 4, 3])); // 2
    println!("{}", min_sub_array_len(4, vec![1, 4, 4])); // 1
    println!("{}", min_sub_array_len(11, vec![1, 1, 1, 1, 1, 1, 1, 1])); // 0
}
