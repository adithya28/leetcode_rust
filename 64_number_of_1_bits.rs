// Problem: Number of 1 Bits (Easy)
// Count how many 1s are in the binary form of a number.

fn hamming_weight(n: u32) -> i32 {
    let mut n = n;
    let mut count = 0;

    while n > 0 {
        if n % 2 == 1 {
            count = count + 1;
        }
        n = n / 2;
    }

    return count;
}

fn main() {
    println!("{}", hamming_weight(11)); // 3 (binary 1011)
    println!("{}", hamming_weight(128)); // 1 (binary 10000000)
}
