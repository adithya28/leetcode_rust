// Problem: Kth Largest Element in an Array (Medium)
// Find the k-th largest element.

fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
    let mut sorted = nums.clone();
    sorted.sort();
    sorted.reverse();

    return sorted[(k - 1) as usize];
}

fn main() {
    println!("{}", find_kth_largest(vec![3, 2, 1, 5, 6, 4], 2)); // 5
    println!("{}", find_kth_largest(vec![3, 2, 3, 1, 2, 4, 5, 5, 6], 4)); // 4
}
