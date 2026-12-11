// Problem: Valid Anagram (Easy)
// Check if two strings contain the same letters with the same counts.

fn is_anagram(s: String, t: String) -> bool {
    if s.len() != t.len() {
        return false;
    }

    let mut counts: [i32; 26] = [0; 26];

    for c in s.chars() {
        let index = (c as u32 - 'a' as u32) as usize;
        counts[index] = counts[index] + 1;
    }

    for c in t.chars() {
        let index = (c as u32 - 'a' as u32) as usize;
        counts[index] = counts[index] - 1;
        if counts[index] < 0 {
            return false;
        }
    }

    return true;
}

fn main() {
    println!("{}", is_anagram("anagram".to_string(), "nagaram".to_string())); // true
    println!("{}", is_anagram("rat".to_string(), "car".to_string())); // false
}
