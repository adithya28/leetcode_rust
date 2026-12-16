// Problem: Length of Last Word (Easy)
// Given a sentence, return the length of the last word.

fn length_of_last_word(s: String) -> i32 {
    let chars: Vec<char> = s.chars().collect();
    let mut count = 0;

    // scan from the end
    let mut i = chars.len() as i32 - 1;

    // skip trailing spaces
    while i >= 0 && chars[i as usize] == ' ' {
        i = i - 1;
    }

    // count letters until a space or the start
    while i >= 0 && chars[i as usize] != ' ' {
        count = count + 1;
        i = i - 1;
    }

    return count;
}

fn main() {
    println!("{}", length_of_last_word("Hello World".to_string())); // 5
    println!("{}", length_of_last_word("   fly me   to   the moon  ".to_string())); // 4
}
