// Problem: 3Sum (Medium)
// Find all unique triplets in the array that add up to zero.

fn three_sum(nums: Vec<i32>) -> Vec<Vec<i32>> {
    let mut nums = nums;
    nums.sort();
    let n = nums.len();
    let mut result: Vec<Vec<i32>> = Vec::new();

    for i in 0..n {
        if i > 0 && nums[i] == nums[i - 1] {
            continue; // skip duplicate first values
        }
        let mut left = i + 1;
        let mut right = n - 1;

        while left < right {
            let sum = nums[i] + nums[left] + nums[right];
            if sum == 0 {
                result.push(vec![nums[i], nums[left], nums[right]]);
                left = left + 1;
                right = right - 1;
                // skip duplicates
                while left < right && nums[left] == nums[left - 1] {
                    left = left + 1;
                }
                while left < right && nums[right] == nums[right + 1] {
                    right = right - 1;
                }
            } else if sum < 0 {
                left = left + 1;
            } else {
                right = right - 1;
            }
        }
    }

    return result;
}

fn main() {
    let result = three_sum(vec![-1, 0, 1, 2, -1, -4]);
    println!("{:?}", result); // [[-1,-1,2],[-1,0,1]]
}
