// Problem: Permutation in String (Medium)
// Check if s2 contains any permutation of s1 as a substring.

fn check_inclusion(s1: String, s2: String) -> bool {
    let a: Vec<char> = s1.chars().collect();
    let b: Vec<char> = s2.chars().collect();
    let m = a.len();
    let n = b.len();

    if m > n {
        return false;
    }

    for start in 0..(n - m + 1) {
        if same_letters(&a, &b, start, m) {
            return true;
        }
    }

    return false;
}

fn same_letters(a: &Vec<char>, b: &Vec<char>, start: usize, m: usize) -> bool {
    let mut counts: [i32; 26] = [0; 26];

    for i in 0..m {
        let ai = (a[i] as u32 - 'a' as u32) as usize;
        let bi = (b[start + i] as u32 - 'a' as u32) as usize;
        counts[ai] = counts[ai] + 1;
        counts[bi] = counts[bi] - 1;
    }

    for c in counts.iter() {
        if *c != 0 {
            return false;
        }
    }
    return true;
}

fn main() {
    println!("{}", check_inclusion("ab".to_string(), "eidbaooo".to_string())); // true
    println!("{}", check_inclusion("ab".to_string(), "eidboaoo".to_string())); // false
}
