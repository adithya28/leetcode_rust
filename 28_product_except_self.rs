// Problem: Product of Array Except Self (Medium)
// For each position, output the product of all other numbers (no division).

fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
    let n = nums.len();
    let mut result: Vec<i32> = vec![1; n];

    // result[i] = product of everything to the left of i
    let mut left_product = 1;
    for i in 0..n {
        result[i] = left_product;
        left_product = left_product * nums[i];
    }

    // multiply by product of everything to the right of i
    let mut right_product = 1;
    let mut i = n - 1;
    loop {
        result[i] = result[i] * right_product;
        right_product = right_product * nums[i];
        if i == 0 {
            break;
        }
        i = i - 1;
    }

    return result;
}

fn main() {
    println!("{:?}", product_except_self(vec![1, 2, 3, 4])); // [24,12,8,6]
}
