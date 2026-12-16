// Problem: Sort Characters by Frequency (Medium)
// Rebuild the string with the most frequent letters first.

fn frequency_sort(s: String) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut present: Vec<char> = Vec::new();
    let mut counts: Vec<i32> = Vec::new();

    // count each distinct letter
    for c in chars.iter() {
        let mut found = false;
        for i in 0..present.len() {
            if present[i] == *c {
                counts[i] = counts[i] + 1;
                found = true;
                break;
            }
        }
        if !found {
            present.push(*c);
            counts.push(1);
        }
    }

    // selection sort by count, biggest first
    let n = present.len();
    for i in 0..n {
        for j in (i + 1)..n {
            if counts[j] > counts[i] {
                let tc = counts[i]; counts[i] = counts[j]; counts[j] = tc;
                let tp = present[i]; present[i] = present[j]; present[j] = tp;
            }
        }
    }

    // build the answer
    let mut result = String::new();
    for i in 0..n {
        for _ in 0..counts[i] {
            result.push(present[i]);
        }
    }

    return result;
}

fn main() {
    println!("{}", frequency_sort("tree".to_string())); // eert
    println!("{}", frequency_sort("cccaaa".to_string())); // cccaaa
}
