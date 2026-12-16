// Problem: Multiply Strings (Medium)
// Multiply two big numbers given as strings, without converting them to int.

fn multiply(a: String, b: String) -> String {
    let a_digits = to_digits(a);
    let b_digits = to_digits(b);
    let n = a_digits.len();
    let m = b_digits.len();

    // result has at most n + m digits
    let mut result: Vec<i32> = vec![0; n + m];

    for i in 0..n {
        for j in 0..m {
            result[i + j] = result[i + j] + a_digits[n - 1 - i] * b_digits[m - 1 - j];
        }
    }

    // handle carries
    for k in 0..(n + m - 1) {
        let carry = result[k] / 10;
        result[k] = result[k] % 10;
        result[k + 1] = result[k + 1] + carry;
    }

    // build the answer, skipping leading zeroes
    let mut answer = String::new();
    let mut started = false;
    let mut k = n + m;
    while k > 0 {
        k = k - 1;
        if result[k] == 0 && !started {
            continue;
        }
        started = true;
        answer = answer + &result[k].to_string();
    }

    if answer.len() == 0 {
        return "0".to_string();
    }
    return answer;
}

fn to_digits(s: String) -> Vec<i32> {
    let mut digits: Vec<i32> = Vec::new();
    for c in s.chars() {
        digits.push(c as i32 - '0' as i32);
    }
    return digits;
}

fn main() {
    println!("{}", multiply("123".to_string(), "456".to_string())); // 56088
    println!("{}", multiply("2".to_string(), "3".to_string())); // 6
}
