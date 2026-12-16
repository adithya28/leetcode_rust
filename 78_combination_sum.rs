// Problem: Combination Sum (Medium)
// Numbers can be reused any number of times. Find all combinations summing to target.

fn combination_sum(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
    let mut results: Vec<Vec<i32>> = Vec::new();
    let mut current: Vec<i32> = Vec::new();

    backtrack(&candidates, 0, target, &mut current, &mut results);

    return results;
}

fn backtrack(candidates: &Vec<i32>, start: usize, remaining: i32,
             current: &mut Vec<i32>, results: &mut Vec<Vec<i32>>) {
    if remaining == 0 {
        results.push(current.clone());
        return;
    }
    if remaining < 0 {
        return;
    }

    for i in start..candidates.len() {
        current.push(candidates[i]);
        backtrack(candidates, i, remaining - candidates[i], current, results);
        current.pop();
    }
}

fn main() {
    let combos = combination_sum(vec![2, 3, 6, 7], 7);
    for c in combos {
        println!("{:?}", c); // [2,2,3] and [7]
    }
}
