// Problem: Search Insert Position (Easy)
// Find where target fits in a sorted array (index if found, else insert point).

fn search_insert(nums: Vec<i32>, target: i32) -> i32 {
    let mut left = 0;
    let mut right = nums.len() as i32;

    while left < right {
        let mid = (left + right) / 2;
        if nums[mid as usize] < target {
            left = mid + 1;
        } else {
            right = mid;
        }
    }

    return left as i32;
}

fn main() {
    println!("{}", search_insert(vec![1, 3, 5, 6], 5)); // 2
    println!("{}", search_insert(vec![1, 3, 5, 6], 2)); // 1
    println!("{}", search_insert(vec![1, 3, 5, 6], 7)); // 4
}
