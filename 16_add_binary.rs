// Problem: Add Binary (Easy)
// Add two binary strings and return the sum as a binary string.

fn add_binary(a: String, b: String) -> String {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();

    let mut i = a_chars.len() as i32 - 1;
    let mut j = b_chars.len() as i32 - 1;
    let mut carry = 0;
    let mut result: Vec<char> = Vec::new();

    while i >= 0 || j >= 0 || carry > 0 {
        let mut sum = carry;
        if i >= 0 && a_chars[i as usize] == '1' {
            sum = sum + 1;
        }
        if j >= 0 && b_chars[j as usize] == '1' {
            sum = sum + 1;
        }

        if sum % 2 == 0 {
            result.push('0');
        } else {
            result.push('1');
        }

        carry = sum / 2;
        i = i - 1;
        j = j - 1;
    }

    result.reverse();
    return result.iter().collect::<String>();
}

fn main() {
    println!("{}", add_binary("11".to_string(), "1".to_string())); // 100
    println!("{}", add_binary("1010".to_string(), "1011".to_string())); // 10101
}
