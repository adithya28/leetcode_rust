// Problem: Valid Parentheses (Easy)
// Check if a string of brackets () [] {} is balanced.

fn is_valid(s: String) -> bool {
    let chars: Vec<char> = s.chars().collect();
    let mut stack: Vec<char> = Vec::new();

    for c in chars {
        if c == '(' || c == '[' || c == '{' {
            stack.push(c);
        } else {
            if stack.len() == 0 {
                return false;
            }
            let top = stack.pop().unwrap();
            if c == ')' && top != '(' {
                return false;
            }
            if c == ']' && top != '[' {
                return false;
            }
            if c == '}' && top != '{' {
                return false;
            }
        }
    }

    return stack.len() == 0;
}

fn main() {
    println!("is_valid(\"()\") = {}", is_valid("()".to_string())); // true
    println!("is_valid(\"(]\",  = {}", is_valid("(]".to_string())); // false
    println!("is_valid(\"{[]}\") = {}", is_valid("{[]}".to_string())); // true
}
