// Problem: Find Peak Element (Medium)
// Find any index whose value is bigger than both neighbors (edges count too).

fn find_peak_element(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    if n == 1 {
        return 0;
    }

    let mut left = 0;
    let mut right = n - 1;

    while left < right {
        let mid = (left + right) / 2;

        let left_val: i64 = if mid > 0 { nums[mid - 1] as i64 } else { -2147483649 };
        let right_val: i64 = if mid + 1 < n { nums[mid + 1] as i64 } else { -2147483649 };

        if nums[mid] as i64 > left_val && nums[mid] as i64 > right_val {
            return mid as i32;
        }

        // move toward the bigger neighbor side
        if right_val > nums[mid] as i64 {
            left = mid + 1;
        } else {
            if mid == 0 { return 0; }
            right = mid - 1;
        }
    }

    return left as i32;
}

fn main() {
    println!("{}", find_peak_element(vec![1, 2, 3, 1])); // 2
    println!("{}", find_peak_element(vec![1, 2, 1, 3, 5, 6, 4])); // 5
}
