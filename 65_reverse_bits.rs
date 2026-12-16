// Problem: Reverse Bits (Easy)
// Reverse the 32 bits of a number and return the new number.

fn reverse_bits(n: u32) -> u32 {
    let mut n = n;
    let mut result: u32 = 0;

    for _ in 0..32 {
        result = result * 2 + (n % 2);
        n = n / 2;
    }

    return result;
}

fn main() {
    // binary 00000010100101000001111010011100
    println!("{}", reverse_bits(43261596)); // 964176192
}
