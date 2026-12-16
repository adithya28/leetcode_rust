// Problem: Power of Two (Easy)
// Check if a number is a power of two.

fn is_power_of_two(n: i32) -> bool {
    if n <= 0 {
        return false;
    }

    let mut n = n;
    while n % 2 == 0 {
        n = n / 2;
    }

    return n == 1;
}

fn main() {
    println!("{}", is_power_of_two(16)); // true
    println!("{}", is_power_of_two(18)); // false
    println!("{}", is_power_of_two(1)); // true
}
