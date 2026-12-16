// Problem: Subsets (Medium)
// Return every possible subset of the array.

fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
    let mut results: Vec<Vec<i32>> = Vec::new();
    let mut current: Vec<i32> = Vec::new();

    backtrack(&nums, 0, &mut current, &mut results);

    return results;
}

fn backtrack(nums: &Vec<i32>, start: usize, current: &mut Vec<i32>, results: &mut Vec<Vec<i32>>) {
    // every partial choice is a valid subset
    results.push(current.clone());

    for i in start..nums.len() {
        current.push(nums[i]);
        backtrack(nums, i + 1, current, results);
        current.pop();
    }
}

fn main() {
    let sets = subsets(vec![1, 2, 3]);
    for s in sets {
        println!("{:?}", s);
    }
}
