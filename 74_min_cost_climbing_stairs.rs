// Problem: Min Cost Climbing Stairs (Easy)
// Each step has a cost. You can start at 0 or 1 and climb 1 or 2 steps.
// Find the cheapest total cost to reach the top.

fn min_cost_climbing_stairs(cost: Vec<i32>) -> i32 {
    let n = cost.len();

    // best[i] = cheapest cost to stand on step i
    let mut best: Vec<i32> = vec![0; n];
    best[0] = cost[0];
    best[1] = cost[1];

    for i in 2..n {
        if best[i - 1] <= best[i - 2] {
            best[i] = best[i - 1] + cost[i];
        } else {
            best[i] = best[i - 2] + cost[i];
        }
    }

    // the top can be reached from either of the last two steps
    if best[n - 1] < best[n - 2] {
        return best[n - 1];
    }
    return best[n - 2];
}

fn main() {
    println!("{}", min_cost_climbing_stairs(vec![10, 15, 20])); // 15
    println!("{}", min_cost_climbing_stairs(vec![1, 100, 1, 1, 1, 100, 1, 1, 100, 1])); // 6
}
