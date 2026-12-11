// Problem: Longest Substring Without Repeating Characters (Medium)
// Find the length of the longest substring with all unique characters.

fn length_of_longest_substring(s: String) -> i32 {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    let mut best = 0;

    for i in 0..n {
        let mut seen: Vec<char> = Vec::new();
        for j in i..n {
            if seen.contains(&chars[j]) {
                break;
            }
            seen.push(chars[j]);
            if seen.len() > best {
                best = seen.len();
            }
        }
    }

    return best as i32;
}

fn main() {
    println!("{}", length_of_longest_substring("abcabcbb".to_string())); // 3
    println!("{}", length_of_longest_substring("bbbbb".to_string())); // 1
}
