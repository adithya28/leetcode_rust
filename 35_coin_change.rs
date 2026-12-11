// Problem: Coin Change (Medium)
// Fewest coins needed to make the amount. Return -1 if impossible.

fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
    let amount = amount as usize;
    // dp[a] = fewest coins to make amount a
    let mut dp: Vec<i32> = vec![-1; amount + 1];
    dp[0] = 0;

    for a in 1..=amount {
        for coin in coins.iter() {
            let coin = *coin as usize;
            if coin <= a && dp[a - coin] != -1 {
                let candidate = dp[a - coin] + 1;
                if dp[a] == -1 || candidate < dp[a] {
                    dp[a] = candidate;
                }
            }
        }
    }

    return dp[amount];
}

fn main() {
    println!("{}", coin_change(vec![1, 2, 5], 11)); // 3
    println!("{}", coin_change(vec![2], 3)); // -1
}
