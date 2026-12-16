// Problem: Roman to Integer (Easy)
// Convert a Roman numeral string to an integer.

fn roman_to_int(s: String) -> i32 {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    let mut total = 0;

    for i in 0..n {
        let value = match chars[i] {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            'D' => 500,
            'M' => 1000,
            _ => 0,
        };

        // if a smaller value comes before a bigger one, subtract it
        if i + 1 < n {
            let next = match chars[i + 1] {
                'I' => 1,
                'V' => 5,
                'X' => 10,
                'L' => 50,
                'C' => 100,
                'D' => 500,
                'M' => 1000,
                _ => 0,
            };
            if value < next {
                total = total - value;
            } else {
                total = total + value;
            }
        } else {
            total = total + value;
        }
    }

    return total;
}

fn main() {
    println!("{}", roman_to_int("III".to_string())); // 3
    println!("{}", roman_to_int("IV".to_string())); // 4
    println!("{}", roman_to_int("MCMXCIV".to_string())); // 1994
}
