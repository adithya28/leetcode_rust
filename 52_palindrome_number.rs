// Problem: Palindrome Number (Easy)
// Check if an integer reads the same backwards, without turning it into a string.

fn is_palindrome(x: i32) -> bool {
    if x < 0 {
        return false;
    }

    let original = x;
    let mut reversed: i64 = 0;
    let mut x = x;

    while x > 0 {
        let digit = x % 10;
        reversed = reversed * 10 + digit as i64;
        x = x / 10;
    }

    return reversed == original as i64;
}

fn main() {
    println!("{}", is_palindrome(121)); // true
    println!("{}", is_palindrome(-121)); // false
    println!("{}", is_palindrome(10)); // false
}
