// Problem: Longest Consecutive Sequence (Medium)
// Find the length of the longest run of consecutive numbers, in any order.

fn longest_consecutive(nums: Vec<i32>) -> i32 {
    if nums.len() == 0 {
        return 0;
    }

    let mut sorted = nums.clone();
    sorted.sort();

    let mut best = 1;
    let mut current = 1;

    for i in 1..sorted.len() {
        if sorted[i] == sorted[i - 1] {
            continue; // skip duplicates
        }
        if sorted[i] == sorted[i - 1] + 1 {
            current = current + 1;
            if current > best {
                best = current;
            }
        } else {
            current = 1;
        }
    }

    return best;
}

fn main() {
    println!("{}", longest_consecutive(vec![100, 4, 200, 1, 3, 2])); // 4
}
