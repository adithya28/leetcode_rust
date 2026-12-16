// Problem: Find First and Last Position of Element in Sorted Array (Medium)
// Return the first and last index of a target value, or [-1, -1].

fn search_range(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let first = find_first(&nums, target);
    if first == -1 {
        return vec![-1, -1];
    }
    let last = find_last(&nums, target);
    return vec![first, last];
}

fn find_first(nums: &Vec<i32>, target: i32) -> i32 {
    let mut left = 0;
    let mut right = nums.len() as i32 - 1;
    let mut answer = -1;

    while left <= right {
        let mid = (left + right) / 2;
        if nums[mid as usize] == target {
            answer = mid;
            right = mid - 1; // keep looking on the left side
        } else if nums[mid as usize] < target {
            left = mid + 1;
        } else {
            right = mid - 1;
        }
    }

    return answer;
}

fn find_last(nums: &Vec<i32>, target: i32) -> i32 {
    let mut left = 0;
    let mut right = nums.len() as i32 - 1;
    let mut answer = -1;

    while left <= right {
        let mid = (left + right) / 2;
        if nums[mid as usize] == target {
            answer = mid;
            left = mid + 1; // keep looking on the right side
        } else if nums[mid as usize] < target {
            left = mid + 1;
        } else {
            right = mid - 1;
        }
    }

    return answer;
}

fn main() {
    println!("{:?}", search_range(vec![5, 7, 7, 8, 8, 10], 8)); // [3, 4]
    println!("{:?}", search_range(vec![5, 7, 7, 8, 8, 10], 6)); // [-1, -1]
}
