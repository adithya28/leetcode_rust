// Problem: Next Greater Element I (Easy)
// For each value in nums1, find the first bigger value that appears after it in nums2.

fn next_greater(nums1: Vec<i32>, nums2: Vec<i32>) -> Vec<i32> {
    let mut result: Vec<i32> = Vec::new();

    for target in nums1 {
        // find where target is in nums2
        let mut answer = -1;
        let mut i = 0;
        while i < nums2.len() {
            if nums2[i] == target {
                // scan forward for the first bigger value
                let mut j = i + 1;
                while j < nums2.len() {
                    if nums2[j] > target {
                        answer = nums2[j];
                        break;
                    }
                    j = j + 1;
                }
                break;
            }
            i = i + 1;
        }
        result.push(answer);
    }

    return result;
}

fn main() {
    println!("{:?}", next_greater(vec![4, 1, 2], vec![1, 3, 4, 2])); // [-1, 3, -1]
}
