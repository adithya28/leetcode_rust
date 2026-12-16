// Problem: Next Permutation (Medium)
// Rearrange numbers into the next bigger permutation.
// If none exists, rearrange into the smallest (sorted) one.

fn next_permutation(nums: &mut Vec<i32>) {
    let n = nums.len();

    // step 1: find the first pair from the right where nums[i] < nums[i+1]
    let mut i = n as i32 - 2;
    while i >= 0 && nums[i as usize] >= nums[(i + 1) as usize] {
        i = i - 1;
    }

    if i >= 0 {
        // step 2: find the smallest value bigger than nums[i], from the right
        let mut j = n - 1;
        while nums[j] <= nums[i as usize] {
            j = j - 1;
        }

        // step 3: swap them
        let temp = nums[i as usize];
        nums[i as usize] = nums[j];
        nums[j] = temp;
    }

    // step 4: reverse the part after i
    let mut left = (i + 1) as usize;
    if left > n { left = n; }
    let mut right = n;
    if right > 0 { right = right - 1; }

    while left < right {
        let temp = nums[left];
        nums[left] = nums[right];
        nums[right] = temp;
        left = left + 1;
        if right == 0 { break; }
        right = right - 1;
    }
}

fn main() {
    let mut nums = vec![1, 2, 3];
    next_permutation(&mut nums);
    println!("{:?}", nums); // [1, 3, 2]

    let mut nums = vec![3, 2, 1];
    next_permutation(&mut nums);
    println!("{:?}", nums); // [1, 2, 3]
}
