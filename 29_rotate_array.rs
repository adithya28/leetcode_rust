// Problem: Rotate Array (Medium)
// Rotate the array to the right by k steps.

fn rotate(nums: &mut Vec<i32>, k: i32) {
    let n = nums.len() as i32;
    let k = k % n;
    if k == 0 {
        return;
    }

    // make a copy, then place each element at its new position
    let copy = nums.clone();
    for i in 0..n {
        let new_index = (i + k) % n;
        nums[new_index as usize] = copy[i as usize];
    }
}

fn main() {
    let mut nums = vec![1, 2, 3, 4, 5, 6, 7];
    rotate(&mut nums, 3);
    println!("{:?}", nums); // [5,6,7,1,2,3,4]
}
