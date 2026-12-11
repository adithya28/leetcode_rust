// Problem: Longest Palindromic Substring (Medium)
// Find the longest part of the string that reads the same backwards.

fn longest_palindrome(s: String) -> String {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    if n == 0 {
        return "".to_string();
    }

    let mut start = 0;
    let mut max_len = 1;

    // table[i][j] is true if s[i..=j] is a palindrome
    let mut table: Vec<Vec<bool>> = Vec::new();
    for _ in 0..n {
        table.push(vec![false; n]);
    }

    for i in 0..n {
        table[i][i] = true; // single characters are palindromes
    }

    for length in 2..=n {
        for i in 0..(n - length + 1) {
            let j = i + length - 1;
            if chars[i] != chars[j] {
                table[i][j] = false;
            } else if length == 2 {
                table[i][j] = true;
            } else {
                table[i][j] = table[i + 1][j - 1];
            }
            if table[i][j] && length > max_len {
                max_len = length;
                start = i;
            }
        }
    }

    let mut result = String::new();
    for k in start..(start + max_len) {
        result.push(chars[k]);
    }
    return result;
}

fn main() {
    println!("{}", longest_palindrome("babad".to_string())); // "bab"
    println!("{}", longest_palindrome("cbbd".to_string())); // "bb"
}
