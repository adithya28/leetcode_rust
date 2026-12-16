// Problem: Letter Combinations of a Phone Number (Medium)
// Old phone keypads map digits to letters. List all possible strings.

fn letter_combinations(digits: String) -> Vec<String> {
    let keypad: Vec<&str> = vec![
        "", "", "abc", "def", "ghi", "jkl", "mno", "pqrs", "tuv", "wxyz",
    ];

    if digits.len() == 0 {
        return Vec::new();
    }

    let mut results: Vec<String> = Vec::new();
    let mut current: Vec<char> = Vec::new();
    let digit_chars: Vec<u32> = digits.chars().map(|c| c as u32 - '0' as u32).collect();

    backtrack(&keypad, &digit_chars, 0, &mut current, &mut results);

    return results;
}

fn backtrack(keypad: &Vec<&str>, digits: &Vec<u32>, pos: usize,
             current: &mut Vec<char>, results: &mut Vec<String>) {
    if pos == digits.len() {
        let s: String = current.iter().collect();
        results.push(s);
        return;
    }

    let letters: Vec<char> = keypad[digits[pos] as usize].chars().collect();
    for c in letters {
        current.push(c);
        backtrack(keypad, digits, pos + 1, current, results);
        current.pop();
    }
}

fn main() {
    let combos = letter_combinations("23".to_string());
    for c in combos {
        println!("{}", c); // ad ae af bd be bf cd ce cf
    }
}
