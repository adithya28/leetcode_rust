// Problem: Remove Duplicates from Sorted Array (Easy)
// Remove duplicates in place so each value appears once. Return new length.

fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
    if nums.len() == 0 {
        return 0;
    }

    let mut write = 1; // where to write the next unique value

    for i in 1..nums.len() {
        if nums[i] != nums[write - 1] {
            nums[write] = nums[i];
            write = write + 1;
        }
    }

    return write as i32;
}

fn main() {
    let mut nums = vec![0, 0, 1, 1, 1, 2, 2, 3, 3, 4];
    let n = remove_duplicates(&mut nums);
    println!("length = {}", n); // 5
    for i in 0..n as usize {
        print!("{} ", nums[i]); // 0 1 2 3 4
    }
    println!("");
}
