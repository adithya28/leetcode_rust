// Problem: Longest Increasing Subsequence (Medium)
// Find the length of the longest strictly increasing subsequence.

fn length_of_lis(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    if n == 0 {
        return 0;
    }

    // best[i] = length of the longest subsequence ending at index i
    let mut best: Vec<i32> = vec![1; n];

    for i in 0..n {
        for j in 0..i {
            if nums[j] < nums[i] {
                let candidate = best[j] + 1;
                if candidate > best[i] {
                    best[i] = candidate;
                }
            }
        }
    }

    let mut answer = 0;
    for b in best.iter() {
        if *b > answer {
            answer = *b;
        }
    }

    return answer;
}

fn main() {
    println!("{}", length_of_lis(vec![10, 9, 2, 5, 3, 7, 101, 18])); // 4
    println!("{}", length_of_lis(vec![7, 7, 7, 7])); // 1
}
