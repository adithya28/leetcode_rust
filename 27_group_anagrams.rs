// Problem: Group Anagrams (Medium)
// Group words that are anagrams of each other.

fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
    let mut groups: Vec<Vec<String>> = Vec::new();
    let mut keys: Vec<Vec<i32>> = Vec::new(); // letter counts for each group

    for s in strs {
        // count letters a-z in this word
        let mut counts: Vec<i32> = vec![0; 26];
        for c in s.chars() {
            let index = (c as u32 - 'a' as u32) as usize;
            counts[index] = counts[index] + 1;
        }

        // find an existing group with the same letter counts
        let mut found = false;
        for i in 0..keys.len() {
            if keys[i] == counts {
                groups[i].push(s.clone());
                found = true;
                break;
            }
        }

        if !found {
            keys.push(counts);
            groups.push(vec![s]);
        }
    }

    return groups;
}

fn main() {
    let words = vec!["eat".to_string(), "tea".to_string(), "tan".to_string(),
                     "ate".to_string(), "nat".to_string(), "bat".to_string()];
    println!("{:?}", group_anagrams(words));
}
