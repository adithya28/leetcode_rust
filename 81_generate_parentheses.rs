// Problem: Generate Parentheses (Medium)
// List all combinations of n pairs of brackets that are balanced.

fn generate_parenthesis(n: i32) -> Vec<String> {
    let mut results: Vec<String> = Vec::new();
    let mut current: Vec<char> = Vec::new();

    backtrack(n, 0, 0, &mut current, &mut results);

    return results;
}

fn backtrack(n: i32, open_count: i32, close_count: i32,
             current: &mut Vec<char>, results: &mut Vec<String>) {
    if close_count == n {
        let s: String = current.iter().collect();
        results.push(s);
        return;
    }

    // we can add '(' if we still have some left
    if open_count < n {
        current.push('(');
        backtrack(n, open_count + 1, close_count, current, results);
        current.pop();
    }

    // we can add ')' if it closes an open '('
    if close_count < open_count {
        current.push(')');
        backtrack(n, open_count, close_count + 1, current, results);
        current.pop();
    }
}

fn main() {
    let combos = generate_parenthesis(3);
    for c in combos {
        println!("{}", c); // ((())) (()()) (())() ()(()) ()()()
    }
}
