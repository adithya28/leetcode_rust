// Problem: Count and Say (Medium)
// Build the sequence: 1, 11, 21, 1211, 111221, ...
// Each term describes the previous one by counting groups of digits.

fn count_and_say(n: i32) -> String {
    let mut current = "1".to_string();

    for _ in 2..=n {
        let chars: Vec<char> = current.chars().collect();
        let mut next = String::new();

        let mut i = 0;
        while i < chars.len() {
            let digit = chars[i];
            let mut count = 0;
            while i < chars.len() && chars[i] == digit {
                count = count + 1;
                i = i + 1;
            }
            next = next + &count.to_string();
            next.push(digit);
        }

        current = next;
    }

    return current;
}

fn main() {
    println!("{}", count_and_say(1)); // 1
    println!("{}", count_and_say(4)); // 1211
    println!("{}", count_and_say(5)); // 111221
}
