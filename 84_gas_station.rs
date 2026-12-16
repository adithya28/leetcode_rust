// Problem: Gas Station (Medium)
// Driving in a circle, gas[i] is gas at station i and cost[i] to reach i+1.
// Return the starting station that completes the loop, or -1.

fn can_complete_circuit(gas: Vec<i32>, cost: Vec<i32>) -> i32 {
    let n = gas.len();
    let mut start = 0;
    let mut tank = 0;
    let mut total = 0;

    for i in 0..n {
        tank = tank + gas[i] - cost[i];
        total = total + gas[i] - cost[i];

        // if we run dry here, no station in between can work either
        if tank < 0 {
            start = i + 1;
            tank = 0;
        }
    }

    if total >= 0 {
        return start as i32;
    }
    return -1;
}

fn main() {
    println!("{}", can_complete_circuit(vec![1, 2, 3, 4, 5], vec![3, 4, 5, 1, 2])); // 3
    println!("{}", can_complete_circuit(vec![2, 3, 4], vec![3, 4, 3])); // -1
}
