// Problem: Remove K Digits (Medium)
// Remove k digits from a number string so the remaining number is smallest.

fn remove_k_digits(num: String, k: i32) -> String {
    let chars: Vec<char> = num.chars().collect();
    let mut stack: Vec<char> = Vec::new();
    let mut k = k;

    for c in chars {
        // while we can still remove, keep the stack increasing
        while k > 0 && stack.len() > 0 && *stack.last().unwrap() > c {
            stack.pop();
            k = k - 1;
        }
        stack.push(c);
    }

    // if removals remain, drop from the end
    while k > 0 && stack.len() > 0 {
        stack.pop();
        k = k - 1;
    }

    // skip leading zeroes
    let mut start = 0;
    while start < stack.len() && stack[start] == '0' {
        start = start + 1;
    }

    if start == stack.len() {
        return "0".to_string();
    }

    let mut result = String::new();
    for i in start..stack.len() {
        result.push(stack[i]);
    }
    return result;
}

fn main() {
    println!("{}", remove_k_digits("1432219".to_string(), 3)); // 1219
    println!("{}", remove_k_digits("10200".to_string(), 1)); // 200
    println!("{}", remove_k_digits("10".to_string(), 2)); // 0
}
