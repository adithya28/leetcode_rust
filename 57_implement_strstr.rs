// Problem: Implement strStr() (Easy)
// Return the index of the first occurrence of needle in haystack, or -1.

fn str_str(haystack: String, needle: String) -> i32 {
    let h: Vec<char> = haystack.chars().collect();
    let nd: Vec<char> = needle.chars().collect();

    if nd.len() == 0 {
        return 0;
    }

    for i in 0..h.len() {
        if i + nd.len() > h.len() {
            break;
        }
        let mut matched = true;
        for j in 0..nd.len() {
            if h[i + j] != nd[j] {
                matched = false;
                break;
            }
        }
        if matched {
            return i as i32;
        }
    }

    return -1;
}

fn main() {
    println!("{}", str_str("sadbutsad".to_string(), "sad".to_string())); // 0
    println!("{}", str_str("leetcode".to_string(), "leeto".to_string())); // -1
}
