// Problem: Two Sum II - Input Array Is Sorted (Medium)
// Sorted array, find two numbers adding to target, return 1-based indices.

fn two_sum_sorted(numbers: Vec<i32>, target: i32) -> Vec<i32> {
    let mut left = 0;
    let mut right = numbers.len() - 1;

    while left < right {
        let sum = numbers[left] + numbers[right];
        if sum == target {
            return vec![(left + 1) as i32, (right + 1) as i32];
        } else if sum < target {
            left = left + 1;
        } else {
            right = right - 1;
        }
    }

    return vec![];
}

fn main() {
    println!("{:?}", two_sum_sorted(vec![2, 7, 11, 15], 9)); // [1, 2]
    println!("{:?}", two_sum_sorted(vec![2, 3, 4], 6)); // [1, 3]
}
