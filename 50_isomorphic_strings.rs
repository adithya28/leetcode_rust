// Problem: Isomorphic Strings (Easy)
// Two strings are isomorphic if letters map consistently both ways.

fn is_isomorphic(s: String, t: String) -> bool {
    let s_chars: Vec<char> = s.chars().collect();
    let t_chars: Vec<char> = t.chars().collect();

    if s_chars.len() != t_chars.len() {
        return false;
    }

    // map from s -> t and t -> s
    let mut map_forward: Vec<(char, char)> = Vec::new();
    let mut map_backward: Vec<(char, char)> = Vec::new();

    for i in 0..s_chars.len() {
        let a = s_chars[i];
        let b = t_chars[i];

        let mut forward_ok = false;
        for j in 0..map_forward.len() {
            if map_forward[j].0 == a {
                if map_forward[j].1 == b {
                    forward_ok = true;
                }
                break;
            }
        }
        if map_forward.len() > 0 && !forward_ok {
            // check it wasn't just missing
            let mut exists = false;
            for j in 0..map_forward.len() {
                if map_forward[j].0 == a {
                    exists = true;
                }
            }
            if exists {
                return false;
            }
        }
        if !forward_ok {
            map_forward.push((a, b));
        }

        let mut backward_ok = false;
        for j in 0..map_backward.len() {
            if map_backward[j].0 == b {
                if map_backward[j].1 == a {
                    backward_ok = true;
                }
                break;
            }
        }
        if map_backward.len() > 0 && !backward_ok {
            let mut exists = false;
            for j in 0..map_backward.len() {
                if map_backward[j].0 == b {
                    exists = true;
                }
            }
            if exists {
                return false;
            }
        }
        if !backward_ok {
            map_backward.push((b, a));
        }
    }

    return true;
}

fn main() {
    println!("{}", is_isomorphic("egg".to_string(), "add".to_string())); // true
    println!("{}", is_isomorphic("foo".to_string(), "bar".to_string())); // false
}
