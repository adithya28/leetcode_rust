// Problem: Reverse Words in a String III (Easy)
// Reverse each word in a sentence, keeping word order and spaces.

fn reverse_words(s: String) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut result = String::new();

    let mut i = 0;
    while i < chars.len() {
        // collect one word
        let mut word: Vec<char> = Vec::new();
        while i < chars.len() && chars[i] != ' ' {
            word.push(chars[i]);
            i = i + 1;
        }

        // add it reversed
        let mut j = word.len() as i32 - 1;
        while j >= 0 {
            result.push(word[j as usize]);
            j = j - 1;
        }

        // add the space if there is one
        if i < chars.len() {
            result.push(' ');
            i = i + 1;
        }
    }

    return result;
}

fn main() {
    println!("{}", reverse_words("Let's take LeetCode contest".to_string()));
    // "s'teL ekat edoCteeL tsetnoc"
}
