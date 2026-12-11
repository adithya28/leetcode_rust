// Problem: House Robber (Medium)
// Rob houses for money, but never two adjacent houses. Maximize the loot.

fn rob(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    if n == 0 {
        return 0;
    }

    // dp[i] = best loot from first i houses
    let mut dp: Vec<i32> = vec![0; n + 1];
    dp[1] = nums[0];

    for i in 2..=n {
        let take = dp[i - 2] + nums[i - 1]; // rob this house
        let skip = dp[i - 1];               // skip this house
        if take > skip {
            dp[i] = take;
        } else {
            dp[i] = skip;
        }
    }

    return dp[n];
}

fn main() {
    println!("{}", rob(vec![1, 2, 3, 1])); // 4
    println!("{}", rob(vec![2, 7, 9, 3, 1])); // 12
}
