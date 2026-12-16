// Problem: Word Break (Medium)
// Can the string be split into words from the dictionary (words can repeat)?

fn word_break(s: String, word_dict: Vec<String>) -> bool {
    let n = s.len();

    // can[i] = true if the first i characters can be built
    let mut can: Vec<bool> = vec![false; n + 1];
    can[0] = true;

    for i in 1..=n {
        for j in 0..i {
            if !can[j] {
                continue;
            }
            // check if s[j..i] is a dictionary word
            let part = substring(&s, j, i);
            for word in word_dict.iter() {
                if *word == part {
                    can[i] = true;
                    break;
                }
            }
        }
    }

    return can[n];
}

fn substring(s: &String, start: usize, end: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut result = String::new();
    for k in start..end {
        result.push(chars[k]);
    }
    return result;
}

fn main() {
    println!("{}", word_break("leetcode".to_string(),
        vec!["leet".to_string(), "code".to_string()])); // true
    println!("{}", word_break("catsandog".to_string(),
        vec!["cats".to_string(), "dog".to_string(), "sand".to_string(),
             "and".to_string(), "cat".to_string()])); // false
}
