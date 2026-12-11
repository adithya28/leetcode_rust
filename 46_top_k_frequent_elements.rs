// Problem: Top K Frequent Elements (Medium)
// Return the k most frequent values in the array.

fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
    let mut values: Vec<i32> = Vec::new();
    let mut counts: Vec<i32> = Vec::new();

    // count occurrences of each distinct value
    for num in nums.iter() {
        let mut found = false;
        for i in 0..values.len() {
            if values[i] == *num {
                counts[i] = counts[i] + 1;
                found = true;
                break;
            }
        }
        if !found {
            values.push(*num);
            counts.push(1);
        }
    }

    // simple selection: pick the k values with highest counts
    let mut result: Vec<i32> = Vec::new();
    let k = k as usize;
    let mut used: Vec<bool> = vec![false; values.len()];

    for _ in 0..k {
        let mut best_index = -1;
        for i in 0..values.len() {
            if !used[i] && (best_index == -1 || counts[i] > counts[best_index as usize]) {
                best_index = i as i32;
            }
        }
        if best_index == -1 {
            break;
        }
        used[best_index as usize] = true;
        result.push(values[best_index as usize]);
    }

    return result;
}

fn main() {
    println!("{:?}", top_k_frequent(vec![1, 1, 1, 2, 2, 3], 2)); // [1, 2]
    println!("{:?}", top_k_frequent(vec![1], 1)); // [1]
}
