// Problem: Missing Number (Easy)
// An array has n distinct numbers from 0 to n. One is missing. Find it.

fn missing_number(nums: Vec<i32>) -> i32 {
    let n = nums.len() as i32;
    let mut expected_sum = 0;
    for i in 0..=n {
        expected_sum = expected_sum + i;
    }

    let mut actual_sum = 0;
    for num in nums {
        actual_sum = actual_sum + num;
    }

    return expected_sum - actual_sum;
}

fn main() {
    println!("{}", missing_number(vec![3, 0, 1])); // 2
    println!("{}", missing_number(vec![0, 1])); // 2
}
