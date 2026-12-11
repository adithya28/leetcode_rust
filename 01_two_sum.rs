// Problem: Two Sum (Easy)
// Given an array of numbers and a target, return the indices of the two
// numbers that add up to the target.

fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let n = nums.len();
    for i in 0..n {
        for j in (i + 1)..n {
            if nums[i] + nums[j] == target {
                return vec![i as i32, j as i32];
            }
        }
    }
    return vec![];
}

fn main() {
    let result = two_sum(vec![2, 7, 11, 15], 9);
    println!("two_sum([2,7,11,15], 9) = {:?}", result); // [0, 1]

    let result = two_sum(vec![3, 2, 4], 6);
    println!("two_sum([3,2,4], 6) = {:?}", result); // [1, 2]
}
