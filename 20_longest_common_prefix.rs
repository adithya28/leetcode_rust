// Problem: Longest Common Prefix (Easy)
// Find the longest prefix shared by all strings in a list.

fn longest_common_prefix(strs: Vec<String>) -> String {
    if strs.len() == 0 {
        return "".to_string();
    }

    let first: Vec<char> = strs[0].chars().collect();
    let mut prefix = String::new();

    for i in 0..first.len() {
        let c = first[i];
        for s in strs {
            let chars: Vec<char> = s.chars().collect();
            if i >= chars.len() || chars[i] != c {
                return prefix;
            }
        }
        prefix.push(c);
    }

    return prefix;
}

fn main() {
    let words = vec!["flower".to_string(), "flow".to_string(), "flight".to_string()];
    println!("{}", longest_common_prefix(words)); // "fl"
}
