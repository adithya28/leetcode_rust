// Problem: Find Minimum in Rotated Sorted Array (Medium)
// A sorted array was rotated. Find the smallest value.

fn find_min(nums: Vec<i32>) -> i32 {
    let mut left = 0;
    let mut right = nums.len() - 1;

    while left < right {
        let mid = (left + right) / 2;
        if nums[mid] > nums[right] {
            // minimum is in the right half
            left = mid + 1;
        } else {
            // minimum is at mid or in the left half
            right = mid;
        }
    }

    return nums[left];
}

fn main() {
    println!("{}", find_min(vec![3, 4, 5, 1, 2])); // 1
    println!("{}", find_min(vec![11, 13, 15, 17])); // 11
}
