// Problem: Sort Colors (Medium)
// Sort an array containing only 0s, 1s, and 2s (Dutch national flag).

fn sort_colors(nums: &mut Vec<i32>) {
    let mut counts: [i32; 3] = [0; 3];

    // count how many of each value we have
    for num in nums.iter() {
        counts[*num as usize] = counts[*num as usize] + 1;
    }

    // write them back in order
    let mut index = 0;
    for value in 0..3 {
        for _ in 0..counts[value] {
            nums[index] = value as i32;
            index = index + 1;
        }
    }
}

fn main() {
    let mut nums = vec![2, 0, 2, 1, 1, 0];
    sort_colors(&mut nums);
    println!("{:?}", nums); // [0,0,1,1,2,2]
}
