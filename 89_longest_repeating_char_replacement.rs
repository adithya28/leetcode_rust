// Problem: Longest Repeating Character Replacement (Medium)
// You may change at most k characters. Find the longest same-letter substring.

fn character_replacement(s: String, k: i32) -> i32 {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    let mut best = 0;

    for i in 0..n {
        for j in i..n {
            // count each letter in the window
            let mut counts: [i32; 26] = [0; 26];
            let mut window_len = 0;
            for x in i..(j + 1) {
                let idx = (chars[x] as u32 - 'A' as u32) as usize;
                counts[idx] = counts[idx] + 1;
                window_len = window_len + 1;
            }

            // the most frequent letter in this window
            let mut max_count = 0;
            for c in counts.iter() {
                if *c > max_count {
                    max_count = *c;
                }
            }

            // changes needed = window length minus the most frequent letter
            if window_len - max_count <= k {
                if window_len > best {
                    best = window_len;
                }
            }
        }
    }

    return best as i32;
}

fn main() {
    println!("{}", character_replacement("ABAB".to_string(), 2)); // 4
    println!("{}", character_replacement("AABABBA".to_string(), 1)); // 4
}
