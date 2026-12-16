// Problem: Reverse Words in a String (Medium)
// Reverse word order and clean up extra spaces.

fn reverse_words(s: String) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut words: Vec<String> = Vec::new();

    // split into words manually
    let mut i = 0;
    while i < chars.len() {
        while i < chars.len() && chars[i] == ' ' {
            i = i + 1;
        }
        let mut word = String::new();
        while i < chars.len() && chars[i] != ' ' {
            word.push(chars[i]);
            i = i + 1;
        }
        if word.len() > 0 {
            words.push(word);
        }
    }

    // join them from the end
    let mut result = String::new();
    let mut j = words.len() as i32 - 1;
    while j >= 0 {
        result = result + &words[j as usize];
        if j > 0 {
            result.push(' ');
        }
        j = j - 1;
    }

    return result;
}

fn main() {
    println!("{}", reverse_words("  the sky is   blue ".to_string())); // "blue is sky the"
}
