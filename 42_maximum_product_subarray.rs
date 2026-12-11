// Problem: Maximum Product Subarray (Medium)
// Find the contiguous subarray with the largest product.

fn max_product(nums: Vec<i32>) -> i32 {
    let mut best = nums[0];
    let mut max_here = nums[0]; // biggest product ending here
    let mut min_here = nums[0]; // smallest product ending here (can flip sign)

    for i in 1..nums.len() {
        let num = nums[i];
        let a = max_here * num;
        let b = min_here * num;

        // new max is the best of: start fresh, extend max, or extend min
        if num >= a && num >= b {
            max_here = num;
        } else if a >= b {
            max_here = a;
        } else {
            max_here = b;
        }

        if num <= a && num <= b {
            min_here = num;
        } else if a <= b {
            min_here = a;
        } else {
            min_here = b;
        }

        if max_here > best {
            best = max_here;
        }
    }

    return best;
}

fn main() {
    println!("{}", max_product(vec![2, 3, -2, 4])); // 6
    println!("{}", max_product(vec![-2, 0, -1])); // 0
}
