// Problem: Best Time to Buy and Sell Stock (Easy)
// Find the biggest profit possible from buying once and selling once later.

fn max_profit(prices: Vec<i32>) -> i32 {
    if prices.len() == 0 {
        return 0;
    }

    let mut min_price = prices[0];
    let mut best_profit = 0;

    for i in 1..prices.len() {
        let profit = prices[i] - min_price;
        if profit > best_profit {
            best_profit = profit;
        }
        if prices[i] < min_price {
            min_price = prices[i];
        }
    }

    return best_profit;
}

fn main() {
    println!("{}", max_profit(vec![7, 1, 5, 3, 6, 4])); // 5
    println!("{}", max_profit(vec![7, 6, 4, 3, 1])); // 0
}
