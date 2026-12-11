// Problem: Ransom Note (Easy)
// Can you build the ransom note from the letters in the magazine?

fn can_construct(ransom: String, magazine: String) -> bool {
    let mut counts: [i32; 26] = [0; 26];

    for c in magazine.chars() {
        let index = (c as u32 - 'a' as u32) as usize;
        counts[index] = counts[index] + 1;
    }

    for c in ransom.chars() {
        let index = (c as u32 - 'a' as u32) as usize;
        counts[index] = counts[index] - 1;
        if counts[index] < 0 {
            return false; // ran out of this letter
        }
    }

    return true;
}

fn main() {
    println!("{}", can_construct("a".to_string(), "b".to_string())); // false
    println!("{}", can_construct("aa".to_string(), "aab".to_string())); // true
}
