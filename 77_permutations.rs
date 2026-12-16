// Problem: Permutations (Medium)
// Return all orderings of the numbers in the array.

fn permute(nums: Vec<i32>) -> Vec<Vec<i32>> {
    let mut results: Vec<Vec<i32>> = Vec::new();
    let mut current: Vec<i32> = Vec::new();
    let mut used: Vec<bool> = vec![false; nums.len()];

    backtrack(&nums, &mut used, &mut current, &mut results);

    return results;
}

fn backtrack(nums: &Vec<i32>, used: &mut Vec<bool>, current: &mut Vec<i32>, results: &mut Vec<Vec<i32>>) {
    if current.len() == nums.len() {
        results.push(current.clone());
        return;
    }

    for i in 0..nums.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        current.push(nums[i]);
        backtrack(nums, used, current, results);
        current.pop();
        used[i] = false;
    }
}

fn main() {
    let perms = permute(vec![1, 2, 3]);
    for p in perms {
        println!("{:?}", p);
    }
}
