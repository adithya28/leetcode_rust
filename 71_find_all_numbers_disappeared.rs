// Problem: Find All Numbers Disappeared in an Array (Easy)
// Array holds numbers 1 to n, some repeated. Find which numbers are missing.

fn find_disappeared_numbers(nums: Vec<i32>) -> Vec<i32> {
    let n = nums.len();
    let mut present: Vec<bool> = vec![false; n + 1];

    for num in nums.iter() {
        present[*num as usize] = true;
    }

    let mut result: Vec<i32> = Vec::new();
    for i in 1..=n {
        if !present[i] {
            result.push(i as i32);
        }
    }

    return result;
}

fn main() {
    println!("{:?}", find_disappeared_numbers(vec![4, 3, 2, 7, 8, 2, 3, 1])); // [5, 6]
}
