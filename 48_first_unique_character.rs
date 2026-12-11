// Problem: First Unique Character in a String (Easy)
// Find the index of the first character that appears only once.

fn first_unique_char(s: String) -> i32 {
    let chars: Vec<char> = s.chars().collect();

    for i in 0..chars.len() {
        let mut count = 0;
        for j in 0..chars.len() {
            if chars[j] == chars[i] {
                count = count + 1;
            }
        }
        if count == 1 {
            return i as i32;
        }
    }

    return -1;
}

fn main() {
    println!("{}", first_unique_char("leetcode".to_string())); // 0
    println!("{}", first_unique_char("loveleetcode".to_string())); // 2
}
