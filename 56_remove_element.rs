// Problem: Remove Element (Easy)
// Remove all occurrences of a value in place. Return the new length.

fn remove_element(nums: &mut Vec<i32>, val: i32) -> i32 {
    let mut write = 0;

    for i in 0..nums.len() {
        if nums[i] != val {
            nums[write] = nums[i];
            write = write + 1;
        }
    }

    return write as i32;
}

fn main() {
    let mut nums = vec![3, 2, 2, 3];
    let n = remove_element(&mut nums, 3);
    println!("length = {}", n); // 2
    for i in 0..n as usize {
        print!("{} ", nums[i]); // 2 2
    }
    println!("");
}
