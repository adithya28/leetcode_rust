// Problem: Climbing Stairs (Easy)
// You can climb 1 or 2 steps at a time. How many ways to reach n steps?

fn climb_stairs(n: i32) -> i32 {
    if n <= 2 {
        return n;
    }

    let mut prev = 1; // ways to reach step 1
    let mut curr = 2; // ways to reach step 2

    let mut i = 3;
    while i <= n {
        let next = prev + curr;
        prev = curr;
        curr = next;
        i = i + 1;
    }

    return curr;
}

fn main() {
    println!("{}", climb_stairs(2)); // 2
    println!("{}", climb_stairs(5)); // 8
}
