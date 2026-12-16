// Problem: Backspace String Compare (Easy)
// Typing "#" deletes the previous character. Check if both strings type out equal.

fn backspace_compare(s: String, t: String) -> bool {
    let s_final = type_out(s);
    let t_final = type_out(t);
    return s_final == t_final;
}

fn type_out(s: String) -> Vec<char> {
    let mut result: Vec<char> = Vec::new();

    for c in s.chars() {
        if c == '#' {
            if result.len() > 0 {
                result.pop();
            }
        } else {
            result.push(c);
        }
    }

    return result;
}

fn main() {
    println!("{}", backspace_compare("ab#c".to_string(), "ad#c".to_string())); // true
    println!("{}", backspace_compare("ab##".to_string(), "c#d#".to_string())); // true
    println!("{}", backspace_compare("a#c".to_string(), "b".to_string())); // false
}
