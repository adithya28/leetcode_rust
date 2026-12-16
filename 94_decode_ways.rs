// Problem: Decode Ways (Medium)
// "1" = A, "2" = B, ..., "26" = Z. Count how many ways to decode the string.

fn num_decodings(s: String) -> i32 {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    if n == 0 || chars[0] == '0' {
        return 0;
    }

    // ways[i] = number of ways to decode the first i characters
    let mut ways: Vec<i64> = vec![0; n + 1];
    ways[0] = 1;
    ways[1] = 1;

    for i in 2..=n {
        // single digit
        let one = chars[i - 1] as u32 - '0' as u32;
        if one >= 1 {
            ways[i] = ways[i] + ways[i - 1];
        }

        // two digits
        let two = (chars[i - 2] as u32 - '0' as u32) * 10 + one;
        if two >= 10 && two <= 26 {
            ways[i] = ways[i] + ways[i - 2];
        }
    }

    return ways[n] as i32;
}

fn main() {
    println!("{}", num_decodings("12".to_string())); // 2 ("AB" or "L")
    println!("{}", num_decodings("226".to_string())); // 3
    println!("{}", num_decodings("06".to_string())); // 0
}
