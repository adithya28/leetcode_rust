// Problem: Majority Element (Easy)
// Find the element that appears more than n/2 times (it always exists).

fn majority_element(nums: Vec<i32>) -> i32 {
    let mut candidate = nums[0];
    let mut count = 0;

    for num in nums {
        if count == 0 {
            candidate = num;
        }
        if num == candidate {
            count = count + 1;
        } else {
            count = count - 1;
        }
    }

    return candidate;
}

fn main() {
    println!("{}", majority_element(vec![3, 2, 3])); // 3
    println!("{}", majority_element(vec![2, 2, 1, 1, 1, 2, 2])); // 2
}
