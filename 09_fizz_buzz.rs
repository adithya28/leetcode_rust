// Problem: Fizz Buzz (Easy)
// Print numbers 1 to n, but multiples of 3 say "Fizz",
// multiples of 5 say "Buzz", multiples of both say "FizzBuzz".

fn fizz_buzz(n: i32) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();

    for i in 1..=n {
        if i % 15 == 0 {
            result.push("FizzBuzz".to_string());
        } else if i % 3 == 0 {
            result.push("Fizz".to_string());
        } else if i % 5 == 0 {
            result.push("Buzz".to_string());
        } else {
            result.push(i.to_string());
        }
    }

    return result;
}

fn main() {
    let result = fizz_buzz(15);
    println!("{:?}", result);
}
