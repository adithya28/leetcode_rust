// Problem: Reverse Integer (Medium)
// Reverse the digits of a 32-bit integer. Return 0 if it overflows.

fn reverse(x: i32) -> i32 {
    let mut x = x;
    let mut result: i64 = 0;
    let mut negative = false;

    if x < 0 {
        negative = true;
        x = -x;
    }

    while x > 0 {
        let digit = x % 10;
        result = result * 10 + digit as i64;
        x = x / 10;
    }

    if negative {
        result = -result;
    }

    if result < -2147483648 || result > 2147483647 {
        return 0;
    }

    return result as i32;
}

fn main() {
    println!("{}", reverse(123)); // 321
    println!("{}", reverse(-123)); // -321
    println!("{}", reverse(1534236469)); // 0 (overflow)
}
