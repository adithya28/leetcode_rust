// Problem: Excel Sheet Column Number (Easy)
// Convert a column title like "AB" into its number (like base-26).

fn title_to_number(s: String) -> i32 {
    let mut result: i64 = 0;

    for c in s.chars() {
        let letter_value = (c as u32 - 'A' as u32 + 1) as i64;
        result = result * 26 + letter_value;
    }

    return result as i32;
}

fn main() {
    println!("{}", title_to_number("A".to_string())); // 1
    println!("{}", title_to_number("AB".to_string())); // 28
    println!("{}", title_to_number("ZY".to_string())); // 701
}
