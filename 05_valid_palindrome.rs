// Problem: Valid Palindrome (Easy)
// Check if a string is a palindrome, ignoring non-letter characters and case.

fn is_palindrome(s: String) -> bool {
    let chars: Vec<char> = s.chars().collect();
    let mut cleaned: Vec<char> = Vec::new();

    for c in chars {
        if c.is_alphanumeric() {
            cleaned.push(c.to_ascii_lowercase());
        }
    }

    let mut left = 0;
    let mut right = cleaned.len();
    if right > 0 {
        right = right - 1;
    }

    while left < right {
        if cleaned[left] != cleaned[right] {
            return false;
        }
        left = left + 1;
        right = right - 1;
    }

    return true;
}

fn main() {
    println!("{}", is_palindrome("A man, a plan, a canal: Panama".to_string())); // true
    println!("{}", is_palindrome("race a car".to_string())); // false
}
