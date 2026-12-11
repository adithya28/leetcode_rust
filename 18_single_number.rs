// Problem: Single Number (Easy)
// Every element appears twice except one. Find that single element.

fn single_number(nums: Vec<i32>) -> i32 {
    let mut result = 0;
    for num in nums {
        result = result ^ num; // XOR cancels out pairs
    }
    return result;
}

fn main() {
    println!("{}", single_number(vec![4, 1, 2, 1, 2])); // 4
    println!("{}", single_number(vec![2, 2, 1])); // 1
}
