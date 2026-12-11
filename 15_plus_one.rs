// Problem: Plus One (Easy)
// Given digits of a number as an array, add one to the number.

fn plus_one(digits: Vec<i32>) -> Vec<i32> {
    let mut digits = digits;
    let mut i = digits.len() - 1;

    while i >= 0 {
        if digits[i] < 9 {
            digits[i] = digits[i] + 1;
            return digits;
        }
        digits[i] = 0;
        if i == 0 {
            break;
        }
        i = i - 1;
    }

    let mut result: Vec<i32> = vec![1];
    for d in digits {
        result.push(d);
    }
    return result;
}

fn main() {
    println!("{:?}", plus_one(vec![1, 2, 3])); // [1,2,4]
    println!("{:?}", plus_one(vec![9, 9])); // [1,0,0]
}
