// Problem: Contains Duplicate (Easy)
// Return true if any value appears at least twice in the array.

fn contains_duplicate(nums: Vec<i32>) -> bool {
    for i in 0..nums.len() {
        for j in (i + 1)..nums.len() {
            if nums[i] == nums[j] {
                return true;
            }
        }
    }
    return false;
}

fn main() {
    println!("{}", contains_duplicate(vec![1, 2, 3, 1])); // true
    println!("{}", contains_duplicate(vec![1, 2, 3, 4])); // false
}
