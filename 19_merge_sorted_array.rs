// Problem: Merge Sorted Array (Easy)
// Merge nums2 into nums1, both sorted. nums1 has extra space at the end.

fn merge(nums1: &mut Vec<i32>, m: i32, nums2: Vec<i32>, n: i32) {
    let mut i = m - 1; // last real element in nums1
    let mut j = n - 1; // last element in nums2
    let mut k = m + n - 1; // last slot in nums1

    while j >= 0 {
        if i >= 0 && nums1[i as usize] > nums2[j as usize] {
            nums1[k as usize] = nums1[i as usize];
            i = i - 1;
        } else {
            nums1[k as usize] = nums2[j as usize];
            j = j - 1;
        }
        k = k - 1;
    }
}

fn main() {
    let mut nums1 = vec![1, 2, 3, 0, 0, 0];
    merge(&mut nums1, 3, vec![2, 5, 6], 3);
    println!("{:?}", nums1); // [1,2,2,3,5,6]
}
