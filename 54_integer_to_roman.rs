// Problem: Integer to Roman (Medium)
// Convert an integer (1 to 3999) into a Roman numeral string.

fn int_to_roman(num: i32) -> String {
    let values: Vec<i32> = vec![1000, 900, 500, 400, 100, 90, 50, 40, 10, 9, 5, 4, 1];
    let symbols: Vec<&str> = vec!["M", "CM", "D", "CD", "C", "XC", "L", "XL",
                                  "X", "IX", "V", "IV", "I"];

    let mut num = num;
    let mut result = String::new();

    for i in 0..values.len() {
        while num >= values[i] {
            result = result + symbols[i];
            num = num - values[i];
        }
    }

    return result;
}

fn main() {
    println!("{}", int_to_roman(3)); // III
    println!("{}", int_to_roman(58)); // LVIII
    println!("{}", int_to_roman(1994)); // MCMXCIV
}
