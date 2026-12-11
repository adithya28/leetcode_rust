// Problem: Move Zeroes (Easy)
// Move all zeroes in the array to the end, keeping other order.

fn move_zeroes(nums: &mut Vec<i32>) {
    let mut position = 0;

    for i in 0..nums.len() {
        if nums[i] != 0 {
            nums[position] = nums[i];
            position = position + 1;
        }
    }

    for i in position..nums.len() {
        nums[i] = 0;
    }
}

fn main() {
    let mut nums = vec![0, 1, 0, 3, 12];
    move_zeroes(&mut nums);
    println!("{:?}", nums); // [1, 3, 12, 0, 0]
}
