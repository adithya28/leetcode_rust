// Problem: Happy Number (Easy)
// Repeatedly replace n with the sum of squares of its digits.
// If it reaches 1, it is happy. If it loops forever, it is not.

fn is_happy(n: i32) -> bool {
    let mut n = n;
    let mut seen: Vec<i32> = Vec::new();

    while n != 1 {
        // if we already saw this value, we are stuck in a cycle
        for s in seen.iter() {
            if *s == n {
                return false;
            }
        }
        seen.push(n);

        // sum of squares of digits
        let mut total = 0;
        while n > 0 {
            let digit = n % 10;
            total = total + digit * digit;
            n = n / 10;
        }
        n = total;
    }

    return true;
}

fn main() {
    println!("{}", is_happy(19)); // true
    println!("{}", is_happy(2)); // false
}
