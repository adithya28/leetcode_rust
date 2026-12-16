// Problem: Add Strings (Easy)
// Add two non-negative numbers given as strings, without converting to int.

fn add_strings(a: String, b: String) -> String {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();

    let mut i = a_chars.len() as i32 - 1;
    let mut j = b_chars.len() as i32 - 1;
    let mut carry = 0;
    let mut result: Vec<char> = Vec::new();

    while i >= 0 || j >= 0 || carry > 0 {
        let mut sum = carry;
        if i >= 0 {
            sum = sum + (a_chars[i as usize] as u32 - '0' as u32) as i32;
            i = i - 1;
        }
        if j >= 0 {
            sum = sum + (b_chars[j as usize] as u32 - '0' as u32) as i32;
            j = j - 1;
        }

        let digit = (sum % 10) as u32;
        result.push((digit + '0' as u32) as u8 as char);
        carry = sum / 10;
    }

    result.reverse();
    return result.iter().collect::<String>();
}

fn main() {
    println!("{}", add_strings("11".to_string(), "123".to_string())); // 134
    println!("{}", add_strings("456".to_string(), "77".to_string())); // 533
}
