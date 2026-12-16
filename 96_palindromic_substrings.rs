// Problem: Palindromic Substrings (Medium)
// Count how many substrings are palindromes.

fn count_substrings(s: String) -> i32 {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    let mut count = 0;

    for i in 0..n {
        for j in i..n {
            if is_palindrome(&chars, i, j) {
                count = count + 1;
            }
        }
    }

    return count;
}

fn is_palindrome(chars: &Vec<char>, start: usize, end: usize) -> bool {
    let mut a = start;
    let mut b = end;

    while a < b {
        if chars[a] != chars[b] {
            return false;
        }
        a = a + 1;
        if b == 0 { break; }
        b = b - 1;
    }

    return true;
}

fn main() {
    println!("{}", count_substrings("abc".to_string())); // 3
    println!("{}", count_substrings("aaa".to_string())); // 6
}
