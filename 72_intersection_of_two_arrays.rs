// Problem: Intersection of Two Arrays (Easy)
// Return the values that appear in both arrays, without duplicates.

fn intersection(nums1: Vec<i32>, nums2: Vec<i32>) -> Vec<i32> {
    let mut result: Vec<i32> = Vec::new();

    for num in nums1.iter() {
        // skip if we already added it
        let mut already_added = false;
        for r in result.iter() {
            if *r == *num {
                already_added = true;
            }
        }
        if already_added {
            continue;
        }

        // check if it exists in the other array
        for other in nums2.iter() {
            if *other == *num {
                result.push(*num);
                break;
            }
        }
    }

    return result;
}

fn main() {
    println!("{:?}", intersection(vec![1, 2, 2, 1], vec![2, 2])); // [2]
    println!("{:?}", intersection(vec![4, 9, 5], vec![9, 4, 9, 8, 4])); // [4, 9]
}
