// Problem: Reverse String (Easy)
// Reverse a string in place using two pointers.

fn reverse_string(s: &mut Vec<char>) {
    let mut left = 0;
    let mut right = s.len() - 1;

    while left < right {
        let temp = s[left];
        s[left] = s[right];
        s[right] = temp;
        left = left + 1;
        right = right - 1;
    }
}

fn main() {
    let mut chars: Vec<char> = "hello".chars().collect();
    reverse_string(&mut chars);
    println!("{}", chars.iter().collect::<String>()); // olleh

    let mut chars: Vec<char> = "rust".chars().collect();
    reverse_string(&mut chars);
    println!("{}", chars.iter().collect::<String>()); // tsur
}
